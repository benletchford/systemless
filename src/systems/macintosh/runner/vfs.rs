//! VFS file summary and inspection records.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VfsFileSummary {
    pub path: String,
    pub data_len: usize,
    pub resource_len: usize,
    pub data_hash: u64,
    pub resource_hash: u64,
    pub file_type: u32,
    pub creator: u32,
    pub finder_flags: u16,
    pub created_date: u32,
    pub modified_date: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VfsFileStat {
    pub path: String,
    pub data_len: usize,
    pub resource_len: usize,
    pub file_type: u32,
    pub creator: u32,
    pub finder_flags: u16,
    pub created_date: u32,
    pub modified_date: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VfsFileSnapshot {
    pub path: String,
    pub data_fork: Vec<u8>,
    pub resource_fork: Vec<u8>,
    pub file_type: u32,
    pub creator: u32,
    pub finder_flags: u16,
    pub created_date: u32,
    pub modified_date: u32,
}

/// Persistent Finder metadata for a directory. Catalog IDs are session-local.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VfsDirectorySnapshot {
    pub path: String,
    pub file_type: u32,
    pub creator: u32,
    pub finder_flags: u16,
}

impl From<&crate::systems::macintosh::process_context::ProcessVfsDirectory>
    for VfsDirectorySnapshot
{
    fn from(directory: &crate::systems::macintosh::process_context::ProcessVfsDirectory) -> Self {
        Self {
            path: directory.path.clone(),
            file_type: directory.file_type,
            creator: directory.creator,
            finder_flags: directory.finder_flags,
        }
    }
}

pub(crate) fn vfs_fork_hash(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Finder coordinates are in guest order (vertical, horizontal). Missing
/// fields preserve the guest value when restoring an older layout.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct VfsFileLayout {
    pub icon_location: Option<[i16; 2]>,
    pub folder: Option<i16>,
    pub backup_date: Option<u32>,
    pub extended_finder_info: Option<[u8; 16]>,
}

/// Directory bounds are in top, left, bottom, right order. Scroll and icon
/// location are vertical, horizontal pairs in the folder's coordinate system.
/// Catalog dates are seconds since 1904; missing fields preserve the guest
/// value when restoring an older snapshot.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct VfsDirectoryLayout {
    pub window_bounds: Option<[i16; 4]>,
    pub view: Option<i16>,
    pub scroll: Option<[i16; 2]>,
    pub icon_location: Option<[i16; 2]>,
    pub created_date: Option<u32>,
    pub modified_date: Option<u32>,
    pub backup_date: Option<u32>,
}

/// Serializable companion to the original snapshot records. Older records
/// deserialize with an empty layout patch.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VfsSnapshotWithLayout<T, L: Default> {
    #[serde(flatten)]
    pub record: T,
    #[serde(default)]
    pub layout: L,
}

impl From<crate::process_context::DirectoryFinderLayout> for VfsDirectoryLayout {
    fn from(layout: crate::process_context::DirectoryFinderLayout) -> Self {
        Self {
            window_bounds: Some(words(&layout.bounds)),
            view: Some(words::<1>(&layout.location_and_view[4..])[0]),
            scroll: Some(words(&layout.extended)),
            icon_location: Some(words(&layout.location_and_view)),
            created_date: None,
            modified_date: None,
            backup_date: None,
        }
    }
}

impl VfsDirectoryLayout {
    fn with_dates(mut self, dates: [u32; 3]) -> Self {
        self.created_date = Some(dates[0]);
        self.modified_date = Some(dates[1]);
        self.backup_date = Some(dates[2]);
        self
    }
}

fn words<const N: usize>(bytes: &[u8]) -> [i16; N] {
    std::array::from_fn(|i| i16::from_be_bytes([bytes[2 * i], bytes[2 * i + 1]]))
}

fn restore_words<const N: usize>(bytes: &mut [u8], values: Option<[i16; N]>) {
    if let Some(values) = values {
        for (pair, value) in bytes.chunks_exact_mut(2).zip(values) {
            pair.copy_from_slice(&value.to_be_bytes());
        }
    }
}

impl super::FixtureRunner {
    /// Inspect Finder metadata independently of file forks and their hashes.
    pub fn vfs_file_layout(&mut self, path: &str) -> Option<VfsFileLayout> {
        let meta = self.dispatcher.vfs_file_metadata(path)?;
        let bytes = meta.finder_location_and_folder;
        Some(VfsFileLayout {
            icon_location: Some(words(&bytes)),
            folder: Some(words::<1>(&bytes[4..])[0]),
            backup_date: Some(meta.backup_date),
            extended_finder_info: Some(meta.extended_finder_info),
        })
    }

    /// Apply saved layout after importing the corresponding file snapshot.
    pub fn import_vfs_file_layout(
        &mut self,
        path: &str,
        layout: VfsFileLayout,
    ) -> Result<(), String> {
        let path = crate::trap::TrapDispatcher::normalize_vfs_path(path);
        if self.dispatcher.vfs_path_lock_error(&path).is_some() {
            return Err("file is on a locked volume".into());
        }
        self.dispatcher
            .vfs_file_metadata(&path)
            .ok_or("file does not exist")?;
        self.dispatcher.vfs_metadata.update(&path, |meta| {
            let bytes = &mut meta.finder_location_and_folder;
            restore_words(bytes, layout.icon_location);
            restore_words(&mut bytes[4..], layout.folder.map(|v| [v]));
            if let Some(backup_date) = layout.backup_date {
                meta.backup_date = backup_date;
            }
            if let Some(extended_finder_info) = layout.extended_finder_info {
                meta.extended_finder_info = extended_finder_info;
            }
        });
        Ok(())
    }

    /// Inspect the layout belonging to a directory snapshot by guest path.
    pub fn vfs_directory_layout(&mut self, path: &str) -> Option<VfsDirectoryLayout> {
        Some(self.vfs_directory_snapshot_with_layout(path)?.layout)
    }

    /// Apply saved fields after importing the corresponding directory snapshot.
    pub fn import_vfs_directory_layout(
        &mut self,
        path: &str,
        saved: VfsDirectoryLayout,
    ) -> Result<(), String> {
        let path = self
            .vfs_directory_snapshot(path)
            .ok_or("directory does not exist")?
            .path;
        if self.dispatcher.vfs_path_lock_error(&path).is_some() {
            return Err("directory is on a locked volume".into());
        }
        self.dispatcher.vfs_directories.with_mut(|dirs| {
            let directory = dirs
                .iter_mut()
                .find(|d| d.path == path)
                .expect("looked up directory");
            directory.dirty = true;
            let id = directory.dir_id;
            let mut layout = dirs.finder_layout(id);
            restore_words(&mut layout.bounds, saved.window_bounds);
            restore_words(&mut layout.location_and_view, saved.icon_location);
            restore_words(&mut layout.location_and_view[4..], saved.view.map(|v| [v]));
            restore_words(&mut layout.extended, saved.scroll);
            dirs.set_finder_layout(id, layout);
            if saved.created_date.is_some()
                || saved.modified_date.is_some()
                || saved.backup_date.is_some()
            {
                let mut dates = dirs.dates(id);
                if let Some(created) = saved.created_date {
                    dates[0] = created;
                }
                if let Some(modified) = saved.modified_date {
                    dates[1] = modified;
                }
                if let Some(backup) = saved.backup_date {
                    dates[2] = backup;
                }
                dirs.set_dates(id, dates);
            }
        });
        Ok(())
    }

    pub fn vfs_file_snapshot_with_layout(
        &mut self,
        path: &str,
    ) -> Option<VfsSnapshotWithLayout<VfsFileSnapshot, VfsFileLayout>> {
        Some(VfsSnapshotWithLayout {
            record: self.vfs_file_snapshot(path)?,
            layout: self.vfs_file_layout(path)?,
        })
    }

    pub fn import_vfs_file_with_layout(
        &mut self,
        snapshot: &VfsSnapshotWithLayout<VfsFileSnapshot, VfsFileLayout>,
    ) -> Result<(), String> {
        let path = crate::trap::TrapDispatcher::normalize_vfs_path(&snapshot.record.path);
        if path.is_empty() || path.starts_with(crate::trap::TrapDispatcher::RESOURCE_FORK_PREFIX) {
            return Err("invalid file path".into());
        }
        if self.dispatcher.vfs_path_lock_error(&path).is_some() {
            return Err("file is on a locked volume".into());
        }
        self.import_vfs_file(&snapshot.record);
        self.import_vfs_file_layout(&path, snapshot.layout)
    }

    pub fn vfs_directory_snapshot_with_layout(
        &mut self,
        path: &str,
    ) -> Option<VfsSnapshotWithLayout<VfsDirectorySnapshot, VfsDirectoryLayout>> {
        let path = crate::trap::TrapDispatcher::normalize_vfs_path(path);
        if path.is_empty() || path.starts_with(crate::trap::TrapDispatcher::RESOURCE_FORK_PREFIX) {
            return None;
        }
        self.dispatcher.ensure_vfs_catalog();
        let dirs = &self.dispatcher.vfs_directories;
        let directory = dirs.iter().find(|d| d.path.eq_ignore_ascii_case(&path))?;
        Some(VfsSnapshotWithLayout {
            record: directory.into(),
            layout: VfsDirectoryLayout::from(dirs.finder_layout(directory.dir_id))
                .with_dates(dirs.dates(directory.dir_id)),
        })
    }

    pub fn import_vfs_directory_with_layout(
        &mut self,
        snapshot: &VfsSnapshotWithLayout<VfsDirectorySnapshot, VfsDirectoryLayout>,
    ) -> Result<(), String> {
        self.import_vfs_directory(&snapshot.record)?;
        self.import_vfs_directory_layout(&snapshot.record.path, snapshot.layout)
    }

    /// Collect directory snapshots with layout in the same stable path order
    /// as the legacy directory snapshot API.
    pub fn vfs_directory_snapshots_with_layout(
        &mut self,
    ) -> Vec<VfsSnapshotWithLayout<VfsDirectorySnapshot, VfsDirectoryLayout>> {
        self.dispatcher.ensure_vfs_catalog();
        let dirs = &self.dispatcher.vfs_directories;
        let mut records: Vec<_> = dirs
            .iter()
            .filter(|dir| !dir.path.is_empty() && !dir.path.starts_with(crate::trap::TrapDispatcher::RESOURCE_FORK_PREFIX))
            .map(|dir| VfsSnapshotWithLayout {
                record: VfsDirectorySnapshot::from(dir),
                layout: VfsDirectoryLayout::from(dirs.finder_layout(dir.dir_id))
                    .with_dates(dirs.dates(dir.dir_id)),
            })
            .collect();
        records.sort_by(|a, b| a.record.path.cmp(&b.record.path));
        records
    }

    /// Select files to export before copying either fork.
    pub fn vfs_file_snapshots_with_layout_where(
        &mut self,
        mut include: impl FnMut(&str) -> bool,
    ) -> Vec<VfsSnapshotWithLayout<VfsFileSnapshot, VfsFileLayout>> {
        self.vfs_file_paths()
            .into_iter()
            .filter(|path| include(path))
            .filter_map(|path| self.vfs_file_snapshot_with_layout(&path))
            .collect()
    }

    /// Compare Finder metadata even when both forks and timestamps are unchanged.
    pub fn vfs_file_stats_with_layout_where(
        &mut self,
        include: impl FnMut(&str) -> bool,
    ) -> Vec<VfsSnapshotWithLayout<VfsFileStat, VfsFileLayout>> {
        self.vfs_file_stats_where(include)
            .into_iter()
            .filter_map(|record| {
                Some(VfsSnapshotWithLayout {
                    layout: self.vfs_file_layout(&record.path)?,
                    record,
                })
            })
            .collect()
    }

    pub fn vfs_file_summaries_with_layout_where(
        &mut self,
        include: impl FnMut(&str) -> bool,
    ) -> Vec<VfsSnapshotWithLayout<VfsFileSummary, VfsFileLayout>> {
        self.vfs_file_summaries_where(include)
            .into_iter()
            .filter_map(|record| {
                Some(VfsSnapshotWithLayout {
                    layout: self.vfs_file_layout(&record.path)?,
                    record,
                })
            })
            .collect()
    }
}
