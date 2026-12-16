use systemless::systems::macintosh::{game, runner::FixtureRunner};

// A wasm32 Vec<u8> cannot span more than isize::MAX bytes.
pub(crate) fn check_image_size(size: f64) -> Result<(), String> {
    if size > f64::from(i32::MAX) {
        return Err("Choose a disc image smaller than 2 GiB for browser play.".into());
    }
    Ok(())
}

pub(crate) fn copy_image(bytes: &js_sys::Uint8Array) -> Result<Vec<u8>, String> {
    let len = bytes.length();
    check_image_size(f64::from(len))?;
    let mut image = Vec::new();
    image
        .try_reserve_exact(len as usize)
        .map_err(|_| "Not enough memory to load this disc image.".to_owned())?;
    image.resize(len as usize, 0);
    bytes.copy_to(&mut image);
    Ok(image)
}

#[derive(Default)]
pub(crate) struct Discs {
    mounted: Vec<(i16, String)>,
    changed: bool,
}

impl Discs {
    pub fn insert(&mut self, runner: &mut FixtureRunner, bytes: Vec<u8>) -> Result<(), String> {
        let volume = game::insert_owned_volume_image(runner, bytes)?;
        self.mounted.push((volume.ref_num, volume.name));
        self.changed = true;
        Ok(())
    }

    pub fn remove(&mut self, runner: &mut FixtureRunner, reference: i16) -> Result<(), String> {
        if !self.mounted.iter().any(|(id, _)| *id == reference) {
            return Err("This disc is no longer mounted".into());
        }
        runner
            .unmount_removable_volume(reference)
            .map_err(|code| match code {
                -47 => "The game is using this disc. Close its files and try again.".into(),
                _ => format!("The File Manager could not remove the disc (error {code})"),
            })
    }

    pub fn take_changes(&mut self, runner: &mut FixtureRunner) -> Option<&[(i16, String)]> {
        if !self.mounted.is_empty() {
            for volume in runner.take_unmounted_volumes() {
                let len = self.mounted.len();
                self.mounted.retain(|(id, _)| *id != volume.ref_num);
                self.changed |= self.mounted.len() != len;
            }
        }
        std::mem::take(&mut self.changed).then_some(&self.mounted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disc_size_is_checked_before_narrowing_to_wasm32() {
        let limit = f64::from(i32::MAX);
        assert!(check_image_size(limit).is_ok());
        assert!(check_image_size(limit + 1.0).is_err());
        assert!(check_image_size(f64::from(u32::MAX) + 1.0).is_err());
    }

    #[test]
    fn browser_disc_list_follows_guest_and_host_removal() {
        let mut runner = FixtureRunner::new(16 * 1024 * 1024, Default::default());
        let mut discs = Discs::default();
        let mut image = hfsplus::testutil::HfsPlusImageBuilder::new();
        image.add_file("Movie", b"disc movie", 0o100644);
        let bytes = image.build();
        discs.insert(&mut runner, bytes.clone()).unwrap();
        let (first, name) = discs.take_changes(&mut runner).unwrap()[0].clone();
        assert_eq!(
            runner
                .vfs_file_snapshot(&format!("{name}/Movie"))
                .unwrap()
                .data_fork,
            b"disc movie"
        );
        assert!(runner
            .dispatcher()
            .vfs_path_is_read_only(&format!("{name}/Movie")));
        assert!(discs.insert(&mut runner, bytes.clone()).is_err());
        assert!(discs.take_changes(&mut runner).is_none());
        runner.unmount_removable_volume(first).unwrap();
        assert!(discs.take_changes(&mut runner).unwrap().is_empty());
        discs.insert(&mut runner, bytes).unwrap();
        let second = discs.take_changes(&mut runner).unwrap()[0].0;
        assert_ne!(first, second);
        assert!(discs.remove(&mut runner, first).is_err());
        discs.remove(&mut runner, second).unwrap();
        assert!(discs.take_changes(&mut runner).unwrap().is_empty());
        assert!(discs.take_changes(&mut runner).is_none());
    }
}
