//! Shared game loading and initialization for all Systemless frontends.
//!
//! Consolidates application loading (BinHex, MacBinary, StuffIt, and web
//! packs), runner initialization, and post-load configuration so all
//! frontends behave identically.

use crate::disk_image::HfsPlusRoot;
use crate::loader::cfrg::{
    parse_cfrg_resource, select_powerpc_application_fragment, ARCH_POWERPC, LOCATION_ON_DISK_FLAT,
    USAGE_LIB, WHOLE_FORK,
};
use crate::loader::pef::{parse_pef_header, parse_pef_loader_header, resolve_pef_main_entry};
use crate::loader::ppc::{
    PpcCfmLibraryFragment, PpcVfsDirectory, PpcVfsFileRecord, PpcVfsResourceFileRecord,
    PpcVfsResourceRecord, PpcVfsVolumeRecord,
};
use crate::loader::LoadedApp;
use crate::managers::resource::ResourceFork;
use crate::runner::{FixtureRunner, FixtureRunnerConfig};
use crate::systems::macintosh::process_context::{ProcessForkBytes, SharedImageRange};
use std::io::{Cursor, Read};
use std::path::Component;
use stuffit::{SitArchive, SitEntry};

const LEGACY_WEB_PACK_MAGIC: &[u8; 4] = b"KPK1";
const WEB_PACK_MAGIC: &[u8; 4] = b"KPK2";
const VOLUME_WEB_PACK_MAGIC: &[u8; 4] = b"KPK3";
const WEB_PACK_INITIAL_FORK_RESERVE_BYTES: usize = 1024 * 1024;
const MAX_ZIP_ENTRIES: usize = 4096;
const MAX_ZIP_ENTRY_BYTES: u64 = 512 * 1024 * 1024;
const MAX_ZIP_TOTAL_BYTES: u64 = 1024 * 1024 * 1024;

fn is_web_pack(file_data: &[u8]) -> bool {
    file_data.starts_with(VOLUME_WEB_PACK_MAGIC)
        || file_data.starts_with(WEB_PACK_MAGIC)
        || file_data.starts_with(LEGACY_WEB_PACK_MAGIC)
}

fn is_zip_archive(file_data: &[u8]) -> bool {
    file_data.starts_with(b"PK\x03\x04")
        || file_data.starts_with(b"PK\x05\x06")
        || file_data.starts_with(b"PK\x07\x08")
}

/// Standard frontend RAM size from the canonical machine profile.
pub const RAM_SIZE: u32 = crate::machine_profile::REFERENCE_MACHINE_PROFILE.ram_size_bytes;

/// Max instructions to execute per GUI/WASM frame.
/// Must be large enough to complete a full PICT draw (~500K instructions)
/// in one frame, otherwise the user sees partially-rendered intermediate states.
pub const MAX_INSTRUCTIONS_PER_FRAME: usize = 2_000_000;

/// Create a new FixtureRunner with standard configuration.
pub fn new_runner() -> FixtureRunner {
    new_runner_with_addressing(true)
}

/// Create a runner in either the default 32-bit addressing mode or classic
/// 24-bit mode, where the upper address byte is ignored by memory accesses.
pub fn new_runner_with_addressing(addressing_32_bit: bool) -> FixtureRunner {
    let config = FixtureRunnerConfig {
        load_address: 0x10000,
        max_instructions: MAX_INSTRUCTIONS_PER_FRAME,
        addressing_32_bit,
        ..FixtureRunnerConfig::default()
    };
    FixtureRunner::new(
        crate::machine_profile::reference_machine_profile().ram_size_bytes as usize,
        config,
    )
}

/// Create a standard runner with one explicit indexed depth for both 68K and
/// native PowerPC launches.
pub fn new_runner_with_screen_depth(screen_depth: u16) -> FixtureRunner {
    new_runner_with_configuration(true, screen_depth)
}

/// Create a standard runner with explicit addressing and one indexed display
/// depth applied to both 68K and native PowerPC launches.
pub fn new_runner_with_configuration(addressing_32_bit: bool, screen_depth: u16) -> FixtureRunner {
    new_runner_with_display(addressing_32_bit, screen_depth, None)
}

/// Create a runner with explicit addressing, depth and initial screen size.
pub fn new_runner_with_display(addressing_32_bit: bool, screen_depth: u16, screen_size: Option<(u16, u16)>) -> FixtureRunner {
    let config = FixtureRunnerConfig {
        load_address: 0x10000,
        max_instructions: MAX_INSTRUCTIONS_PER_FRAME,
        addressing_32_bit,
        screen_size,
        ..FixtureRunnerConfig::default()
    }
    .with_screen_depth(screen_depth)
    .expect("frontend selected an unsupported screen depth");
    let mut runner = FixtureRunner::new(
        crate::machine_profile::reference_machine_profile().ram_size_bytes as usize,
        config,
    );
    runner
        .set_powerpc_screen_depth(screen_depth)
        .expect("frontend selected an unsupported PowerPC screen depth");
    runner
}

/// Load an application from BinHex, MacBinary, StuffIt, web-pack, or raw
/// resource-fork bytes.
///
/// Handles StuffIt archives (populates VFS with all entries, finds executable),
/// MacBinary files, and macOS resource fork paths. Returns the LoadedApp on success.
pub fn load_game(runner: &mut FixtureRunner, file_data: &[u8]) -> Result<LoadedApp, String> {
    runner.clear_executable_candidates();
    if is_web_pack(file_data) {
        load_web_pack(runner, file_data)
    } else if is_stuffit_archive(file_data) {
        load_stuffit(runner, file_data)
    } else if is_zip_archive(file_data) {
        load_zip(runner, file_data)
    } else if crate::binhex::looks_like_binhex(file_data) {
        load_binhex(runner, file_data)
    } else if crate::disk_image::looks_like_dc42_or_hfs(file_data) {
        load_disk_image(runner, file_data)
    } else {
        load_macbinary(runner, file_data)
    }
}

/// Prepack a StuffIt archive into a lightweight format for faster web startup.
///
/// The packed format stores fully decompressed data/resource forks for each file,
/// so loading avoids runtime archive decompression in Wasm.
pub fn pack_stuffit_for_web(file_data: &[u8]) -> Result<Vec<u8>, String> {
    let archive = super::stuffit_paths::parse(file_data)
        .map_err(|e| format!("Failed to parse StuffIt: {e}"))?;

    let payload = payload_from_stuffit_archive(&archive, 1)?;
    pack_payload_for_web(payload)
}

/// Prepack one or more supported game containers into a single web pack.
///
/// This is useful for CD-based games whose application and read-only data
/// volume were distributed separately. Optional path prefixes retain only the
/// runtime files needed from large compilation discs.
pub fn pack_game_sources_for_web(
    sources: &[&[u8]],
    include_prefixes: &[&str],
) -> Result<Vec<u8>, String> {
    let mut payload = Payload {
        dirs: Vec::new(),
        files: Vec::new(),
        volumes: Vec::new(),
        installer_roots: Vec::new(),
        skipped_disk_image_errors: Vec::new(),
        packed_originals: Vec::new(),
    };
    for source in sources {
        let source_payload = if is_stuffit_archive(source) {
            let archive = super::stuffit_paths::parse(source)
                .map_err(|e| format!("Failed to parse StuffIt: {e}"))?;
            payload_from_stuffit_archive(&archive, 1)?
        } else if let Some(image) = crate::disk_image::extract_dc42_or_hfs(source)? {
            payload_from_disk_image(image, 1)?
        } else if is_zip_archive(source) {
            collect_zip_payload(source)?
        } else if crate::binhex::looks_like_binhex(source) {
            let file = crate::binhex::decode(source)?
                .ok_or_else(|| "Not a BinHex file".to_string())?;
            payload_from_forks(
                &file.name,
                file.data,
                file.rsrc,
                file.file_type,
                file.creator,
                file.finder_flags,
                1,
            )?
        } else if looks_like_macbinary(source) {
            let file = parse_macbinary_payload(source, "", 1)?;
            payload_from_forks(
                &file.name,
                file.data,
                file.rsrc,
                file.file_type,
                file.creator,
                file.finder_flags,
                file.executable_priority,
            )?
        } else {
            return Err(
                "Game source is not a StuffIt archive, ZIP archive, HFS disk image, BinHex file, or MacBinary file".to_string(),
            );
        };
        merge_payload(&mut payload, source_payload);
    }

    if !include_prefixes.is_empty() {
        let normalized_prefixes = include_prefixes
            .iter()
            .map(|prefix| crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(prefix))
            .collect::<Vec<_>>();
        payload.files.retain(|entry| {
            let path = crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(&entry.name);
            normalized_prefixes
                .iter()
                .any(|prefix| vfs_path_matches_remove(&path, prefix))
        });
        let retained_paths = payload
            .files
            .iter()
            .map(|entry| crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(&entry.name))
            .collect::<Vec<_>>();
        payload.volumes.retain(|(volume_name, _)| {
            let volume_name =
                crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(volume_name);
            retained_paths
                .iter()
                .any(|path| vfs_path_matches_remove(path, &volume_name))
        });
    }

    if payload.files.is_empty() {
        return Err("No files matched the requested game sources".to_string());
    }

    pack_payload_for_web(payload)
}

fn pack_payload_files_for_web(file_entries: Vec<PayloadFile>) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    out.extend_from_slice(WEB_PACK_MAGIC);
    out.extend_from_slice(&(file_entries.len() as u32).to_be_bytes());

    append_web_pack_files(&mut out, file_entries)?;
    Ok(out)
}

fn pack_payload_for_web(mut payload: Payload) -> Result<Vec<u8>, String> {
    let output_directory = installer_output_directory(&payload);
    stage_bbkr_installer_files(&mut payload, &output_directory);
    place_installer_outputs_on_boot_volume(&mut payload, &output_directory);
    keep_media_packed_for_installer(&mut payload, None);
    if payload.volumes.is_empty() {
        return pack_payload_files_for_web(payload.files);
    }

    let mut out = Vec::new();
    out.extend_from_slice(VOLUME_WEB_PACK_MAGIC);
    out.extend_from_slice(&(payload.volumes.len() as u32).to_be_bytes());
    for (name, info) in payload.volumes {
        let name_bytes = name.as_bytes();
        if name_bytes.len() > u16::MAX as usize {
            return Err(format!(
                "Volume name too long for web pack: {name} ({} bytes)",
                name_bytes.len()
            ));
        }
        out.extend_from_slice(&(name_bytes.len() as u16).to_be_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(&info.attributes.to_be_bytes());
        out.extend_from_slice(&info.file_count.to_be_bytes());
        out.extend_from_slice(&info.allocation_block_count.to_be_bytes());
        out.extend_from_slice(&info.allocation_block_size.to_be_bytes());
        out.extend_from_slice(&info.clump_size.to_be_bytes());
        out.extend_from_slice(&info.free_blocks.to_be_bytes());
        out.extend_from_slice(&info.bitmap_start.to_be_bytes());
        out.extend_from_slice(&info.allocation_pointer.to_be_bytes());
        out.extend_from_slice(&info.allocation_start.to_be_bytes());
        out.extend_from_slice(&info.next_catalog_id.to_be_bytes());
        out.extend_from_slice(&info.created_date.to_be_bytes());
        out.extend_from_slice(&info.modified_date.to_be_bytes());
    }
    out.extend_from_slice(&(payload.files.len() as u32).to_be_bytes());
    append_web_pack_files(&mut out, payload.files)?;
    Ok(out)
}

fn append_web_pack_files(out: &mut Vec<u8>, file_entries: Vec<PayloadFile>) -> Result<(), String> {
    for entry in file_entries {
        let name_bytes = entry.name.as_bytes();
        if name_bytes.len() > u16::MAX as usize {
            return Err(format!(
                "Entry name too long for web pack: {} ({} bytes)",
                entry.name,
                name_bytes.len()
            ));
        }

        out.extend_from_slice(&(name_bytes.len() as u16).to_be_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(&entry.file_type);
        out.extend_from_slice(&entry.creator);
        out.extend_from_slice(&entry.finder_flags.to_be_bytes());
        out.extend_from_slice(&(entry.data.len() as u32).to_be_bytes());
        out.extend_from_slice(&entry.data);
        out.extend_from_slice(&(entry.rsrc.len() as u32).to_be_bytes());
        out.extend_from_slice(&entry.rsrc);
    }

    Ok(())
}

/// A host file's bytes, memory-mapped where the platform allows.
///
/// Disk images can be hundreds of megabytes. Their contents are copied into
/// the VFS while they are parsed, so a heap copy of the whole image would only
/// add a transient buffer the size of the image, which the allocator may keep
/// resident after it is freed. Mapped pages are file-backed and clean, and
/// leave with the mapping.
enum HostFileBytes {
    #[cfg(not(target_arch = "wasm32"))]
    Mapped(memmap2::Mmap),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Read(Vec<u8>),
}

impl AsRef<[u8]> for HostFileBytes {
    fn as_ref(&self) -> &[u8] {
        self
    }
}

impl std::ops::Deref for HostFileBytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Self::Mapped(map) => map,
            Self::Read(bytes) => bytes,
        }
    }
}

fn read_host_file(path: &std::path::Path) -> Result<HostFileBytes, String> {
    let error = |e: std::io::Error| format!("Failed to read {}: {e}", path.display());
    #[cfg(not(target_arch = "wasm32"))]
    {
        let file = std::fs::File::open(path).map_err(error)?;
        // An empty file cannot be mapped; read it instead.
        if file.metadata().map_err(error)?.len() > 0 {
            // SAFETY: `Mmap::map` is unsafe because the mapped file can change
            // underneath the returned slice. The mapping is read-only. A disk
            // image launched or mounted from it can keep it for the session,
            // serving contiguous file data from it, so borrows of the mapping
            // can outlive the load. If another host process truncates or
            // rewrites the image meanwhile, reads can observe changed bytes or
            // fault (SIGBUS on Unix); a user replacing a disk image while it is
            // in use is not supported.
            if let Ok(map) = unsafe { memmap2::Mmap::map(&file) } {
                return Ok(HostFileBytes::Mapped(map));
            }
        }
    }
    std::fs::read(path).map(HostFileBytes::Read).map_err(error)
}

/// Load a game from a file or an extracted host directory, trying explicit
/// containers before macOS resource forks.
pub fn load_game_from_path(
    runner: &mut FixtureRunner,
    path: &std::path::Path,
) -> Result<LoadedApp, String> {
    runner.clear_executable_candidates();
    if let Ok(folder) = std::env::var("SYSTEMLESS_INSTALL_FOLDER") {
        let image = std::rc::Rc::new(read_host_file(path)?);
        let (contents, shared) = extract_shared_disk_image(image, HfsPlusRoot::LaunchPath)?
            .ok_or_else(|| "--install-folder requires an HFS disk image".to_owned())?;
        return launch_installed_disc_folder(runner, contents, shared, &folder);
    }
    // A directory is an extracted host tree: load the whole folder, taking
    // resource forks from macOS extended attributes (or sidecars) and decoding
    // any MacBinary members.
    if path.is_dir() {
        return load_game_directory(runner, path);
    }

    let file_data = read_host_file(path)?;

    // Explicit containers in the data fork win over any host macOS resource
    // fork. DiskCopy images extracted by unar, for example, can carry a small
    // Finder metadata resource fork on the host; that is not the launchable app.
    if is_web_pack(&file_data)
        || is_stuffit_archive(&file_data)
        || is_zip_archive(&file_data)
        || crate::binhex::looks_like_binhex(&file_data)
    {
        return load_game(runner, &file_data);
    }
    if crate::disk_image::looks_like_dc42_or_hfs(&file_data) {
        return load_shared_disk_image(runner, std::rc::Rc::new(file_data));
    }

    // Try loading resource fork from macOS extended attribute path first
    let rsrc_path = path.join("..namedfork/rsrc");
    if let Ok(rsrc_data) = std::fs::read(&rsrc_path) {
        if !rsrc_data.is_empty() {
            if crate::runner::trace_load_enabled() {
                eprintln!("[LOAD] Loading resource fork from {}", rsrc_path.display());
            }
            let app_name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("FixtureGen");
            runner.dispatcher_mut().set_launched_app_path(app_name);
            let fork = ResourceFork::parse(&rsrc_data).ok_or("Failed to parse Resource Fork")?;
            return runner
                .load_app(&fork)
                .ok_or_else(|| "Failed to load app".to_string());
        }
    }

    if let Some((root, app_rel, rsrc_data)) = find_exported_resource_sidecar(path) {
        if crate::runner::trace_load_enabled() {
            eprintln!(
                "[LOAD] Loading exported host tree from {} with app {}",
                root.display(),
                app_rel
            );
        }
        return load_exported_host_tree(runner, &root, &app_rel, file_data.to_vec(), rsrc_data);
    }

    // Fall back to detecting MacBinary/raw resource-fork style payloads.
    load_game(runner, &file_data)
}

/// `ioVAtrb` bit 7: the volume is locked by hardware, as a CD-ROM is. File
/// Manager mutations on such a volume fail with `wPrErr` rather than the
/// software-lock `vLckdErr`. Inside Macintosh: Files (1992), pp. 2-127 and 2-144.
const VOLUME_HARDWARE_LOCK: u16 = 0x0080;

/// A volume mounted beside the launched application's own media.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MountedVolume {
    /// Volume name reported by the File Manager and used in full pathnames.
    pub name: String,
    /// File Manager volume reference number (negative, unique per volume).
    pub ref_num: i16,
    /// Number of files mounted on the volume.
    pub file_count: usize,
}

/// Load a game from `path` with additional media mounted as separate volumes.
///
/// Each entry of `volumes` is mounted, in order, as a hardware-locked volume
/// with [`mount_locked_volume_from_path`] before the game is loaded, so both
/// 68K and PowerPC File Managers see them. The game's own media is loaded and
/// its executable chosen exactly as by [`load_game_from_path`]; applications on
/// the additional volumes are never launch candidates. A volume whose name is
/// also used by the game's media is rejected rather than merged.
pub fn load_game_from_path_with_volumes<P: AsRef<std::path::Path>>(
    runner: &mut FixtureRunner,
    path: &std::path::Path,
    volumes: &[P],
) -> Result<(LoadedApp, Vec<MountedVolume>), String> {
    let mut mounted = Vec::with_capacity(volumes.len());
    for volume in volumes {
        let volume = volume.as_ref();
        let entry = mount_locked_volume_from_path(runner, volume)
            .map_err(|error| format!("Cannot mount {}: {error}", volume.display()))?;
        let forks = vfs_forks_on_volume(runner, &entry.name);
        mounted.push((entry, forks));
    }

    let app = load_game_from_path(runner, path)?;

    for (volume, forks) in &mounted {
        let launched_from_volume = runner
            .dispatcher()
            .launched_app_path()
            .is_some_and(|app| vfs_path_matches_remove(app, &volume.name));
        if launched_from_volume || vfs_forks_on_volume(runner, &volume.name) != *forks {
            return Err(format!(
                "{} and an additional volume both use the volume name {:?}",
                path.display(),
                volume.name
            ));
        }
    }
    Ok((app, mounted.into_iter().map(|(volume, _)| volume).collect()))
}

/// Insert media between guest execution slices and post a disk insertion
/// event after its contents are available through the File Manager.
pub fn insert_locked_volume_from_path(
    runner: &mut FixtureRunner,
    path: &std::path::Path,
) -> Result<MountedVolume, String> {
    let volume = if path.is_dir() {
        mount_locked_volume_from_path(runner, path)?
    } else {
        let image = std::rc::Rc::new(read_host_file(path)?);
        mount_locked_volume_shared_image(runner, image, HfsPlusRoot::VolumeName)?
    };
    runner.notify_disk_insertion(volume.ref_num);
    Ok(volume)
}

/// Insert an in-memory disk image between guest execution slices.
pub fn insert_locked_volume_image(
    runner: &mut FixtureRunner,
    bytes: &[u8],
) -> Result<MountedVolume, String> {
    let (image, _) = crate::disk_image::extract_disk_image(bytes, false, HfsPlusRoot::VolumeName)?
        .ok_or_else(|| "not a supported disk image".to_string())?;
    let volume = mount_locked_volume_contents(runner, image)?;
    runner.notify_disk_insertion(volume.ref_num);
    Ok(volume)
}

/// Insert an image owned by the host. Contiguous file extents retain the
/// image as their backing storage for the lifetime of the mounted disk.
pub fn insert_owned_volume_image(
    runner: &mut FixtureRunner,
    bytes: Vec<u8>,
) -> Result<MountedVolume, String> {
    let volume = mount_locked_volume_shared_image(runner, std::rc::Rc::new(bytes), HfsPlusRoot::VolumeName)?;
    runner.notify_disk_insertion(volume.ref_num);
    Ok(volume)
}

/// Mount a disk image or host folder as an additional hardware-locked volume.
///
/// Disk images are those accepted by [`mount_locked_volume_image`]. A folder
/// becomes a volume named after the folder; its files keep both forks and
/// Finder metadata (read as for a folder passed to [`load_game_from_path`]),
/// but archives, installers and disk images inside it are mounted as files,
/// not expanded.
pub fn mount_locked_volume_from_path(
    runner: &mut FixtureRunner,
    path: &std::path::Path,
) -> Result<MountedVolume, String> {
    if !path.is_dir() {
        let image: std::rc::Rc<dyn AsRef<[u8]>> = std::rc::Rc::new(read_host_file(path)?);
        return mount_locked_volume_shared_image(runner, image, HfsPlusRoot::LaunchPath);
    }

    let canonical = std::fs::canonicalize(path)
        .map_err(|e| format!("Failed to resolve {}: {e}", path.display()))?;
    let name = canonical
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| {
            format!(
                "{} has no folder name to use as a volume name",
                path.display()
            )
        })?;
    let mut payload = Payload {
        dirs: Vec::new(),
        files: Vec::new(),
        volumes: Vec::new(),
        installer_roots: Vec::new(),
        skipped_disk_image_errors: Vec::new(),
        packed_originals: Vec::new(),
    };
    collect_host_directory(path, path, &mut payload, HostContainers::Preserve)?;
    let bytes: u64 = payload
        .files
        .iter()
        .map(|file| (file.data.len() + file.rsrc.len()) as u64)
        .sum();
    // A folder has no volume header. Describe a full, read-only volume large
    // enough for its contents, using allocation blocks that keep the 16-bit
    // block count in range (Inside Macintosh: Files (1992), p. 2-144).
    let allocation_block_size = u32::try_from(bytes.div_ceil(u64::from(u16::MAX)))
        .unwrap_or(u32::MAX)
        .max(512)
        .next_multiple_of(512);
    let info = crate::disk_image::DiskImageVolumeInfo {
        attributes: VOLUME_HARDWARE_LOCK,
        file_count: payload.files.len().min(usize::from(u16::MAX)) as u16,
        allocation_block_count: bytes
            .div_ceil(u64::from(allocation_block_size))
            .min(u64::from(u16::MAX)) as u16,
        allocation_block_size,
        clump_size: allocation_block_size,
        ..Default::default()
    };
    let prefix = |relative: &str| format!("{name}/{relative}");
    let dirs = std::iter::once(name.clone())
        .chain(payload.dirs.iter().map(|dir| prefix(dir)))
        .collect();
    let files = payload
        .files
        .into_iter()
        .map(|file| crate::disk_image::DiskImageFile {
            path: prefix(&file.name),
            data: file.data.into_vec(),
            rsrc: file.rsrc,
            file_type: file.file_type,
            creator: file.creator,
            finder_flags: file.finder_flags,
            created_date: 0,
            modified_date: 0,
        })
        .collect();
    mount_locked_volume_contents(
        runner,
        crate::disk_image::DiskImageContents {
            volume_name: name,
            volume_info: info,
            dirs,
            files,
        },
    )
}

/// Mount a DiskCopy 4.2, raw HFS/HFS+, Apple-partitioned (including hybrid
/// CD-ROM) or UDIF disk image as an additional hardware-locked volume.
///
/// The volume keeps its own name and header fields, and every file keeps both
/// forks and its Finder metadata. Contents are mounted as they are on the
/// disk: archives and installers are not expanded. The volume is reported
/// locked by hardware whatever its header says, as for a mounted CD-ROM.
pub fn mount_locked_volume_image(
    runner: &mut FixtureRunner,
    bytes: &[u8],
) -> Result<MountedVolume, String> {
    let image = crate::disk_image::extract_dc42_or_hfs(bytes)?.ok_or_else(|| {
        "not a supported disk image (DiskCopy 4.2, raw HFS or HFS+, Apple partition map, or UDIF)"
            .to_string()
    })?;
    mount_locked_volume_contents(runner, image)
}

/// Mount a disk image that stays alive for the session, as
/// [`mount_locked_volume_image`] does, but serve each data fork held whole in
/// one extent straight from `image` instead of copying it. The volume is
/// locked, so those forks are only copied if a program writes to one anyway.
fn mount_locked_volume_shared_image(
    runner: &mut FixtureRunner,
    image: std::rc::Rc<dyn AsRef<[u8]>>,
    root: HfsPlusRoot,
) -> Result<MountedVolume, String> {
    let (contents, shared) = extract_shared_disk_image(image, root)?.ok_or_else(|| {
        "not a supported disk image (DiskCopy 4.2, raw HFS or HFS+, Apple partition map, or UDIF)"
            .to_string()
    })?;
    mount_locked_volume_contents_with_shared_data(runner, contents, shared)
}

fn mount_locked_volume_contents(
    runner: &mut FixtureRunner,
    image: crate::disk_image::DiskImageContents,
) -> Result<MountedVolume, String> {
    let shared = std::iter::repeat_with(|| None)
        .take(image.files.len())
        .collect();
    mount_locked_volume_contents_with_shared_data(runner, image, shared)
}

fn mount_locked_volume_contents_with_shared_data(
    runner: &mut FixtureRunner,
    image: crate::disk_image::DiskImageContents,
    shared_data: Vec<Option<SharedImageRange>>,
) -> Result<MountedVolume, String> {
    use crate::trap::dispatch::TrapDispatcher;

    let crate::disk_image::DiskImageContents {
        volume_name,
        volume_info: info,
        dirs,
        files,
    } = image;
    let name = TrapDispatcher::normalize_vfs_path(&volume_name);
    if name.is_empty() || name.contains('/') {
        return Err(format!("invalid volume name {volume_name:?}"));
    }
    // A root with a resource-fork prefix would alias another volume
    // during lock checks and unmount. Reject it before publishing any files.
    // Match the ASCII case folding used by volume lookup.
    if TrapDispatcher::resource_fork_backing_path(&name.to_ascii_lowercase()).is_some() {
        return Err(format!("reserved volume name {volume_name:?}"));
    }
    // Both disk images and host folders can contain distinct names that
    // resolve to the same guest path. Validate before publishing any entry.
    let mut targets = std::collections::HashMap::new();
    for (raw, is_file) in dirs
        .iter()
        .map(|dir| (dir, false))
        .chain(files.iter().map(|file| (&file.path, true)))
    {
        let path = TrapDispatcher::normalize_vfs_path(raw);
        // Lock checks and unmount both use the first path component.
        // An entry outside this root would survive removal of the disc.
        if path.split('/').next() != Some(name.as_str())
            || (is_file && path == name)
            || targets.insert(path.to_ascii_lowercase(), is_file).is_some()
        {
            return Err(format!("ambiguous guest path on mounted volume: {path:?}"));
        }
    }
    // A colon can introduce implicit directories. Check after collecting all
    // entries so the result does not depend on host directory iteration order.
    for path in targets.keys() {
        for (end, _) in path.match_indices('/') {
            if targets.get(&path[..end]) == Some(&true) {
                return Err(format!("file used as a directory on mounted folder: {path:?}"));
            }
        }
    }

    // Volumes are top-level VFS directories, so any existing volume, folder or
    // file of the same name would merge with this one.
    let dispatcher = runner.dispatcher();
    let in_use = name.eq_ignore_ascii_case(TrapDispatcher::boot_volume_name())
        || dispatcher.vfs_volume_by_name(&name).is_some()
        || dispatcher
            .vfs_directories
            .iter()
            .any(|directory| vfs_path_matches_remove(&directory.path, &name))
        || !vfs_files_on_volume(runner, &name).is_empty();
    if in_use {
        return Err(format!("volume name {name:?} is already in use"));
    }

    // The File Manager also exposes the magnitude of this reference as a
    // positive signed drive number. Reusing a released reference could make
    // a stale working directory address a different disc.
    if *dispatcher.next_vfs_volume_ref_num == i16::MIN {
        return Err("no more drive numbers are available in this session".into());
    }

    let dispatcher = runner.dispatcher_mut();
    for dir in &dirs {
        dispatcher.ensure_vfs_directory(&TrapDispatcher::normalize_vfs_path(dir));
    }
    let ref_num = dispatcher.mount_vfs_volume(
        &name,
        info.attributes | VOLUME_HARDWARE_LOCK,
        info.file_count,
        info.allocation_block_count,
        info.allocation_block_size,
        info.clump_size,
        info.free_blocks,
        info.bitmap_start,
        info.allocation_pointer,
        info.allocation_start,
        info.next_catalog_id,
        info.created_date,
        info.modified_date,
    );
    let file_count = files.len();
    for (file, shared) in files.into_iter().zip(shared_data) {
        let path = TrapDispatcher::normalize_vfs_path(&file.path);
        if !file.rsrc.is_empty() {
            dispatcher.vfs_rsrc.insert(path.clone(), file.rsrc);
        }
        match shared {
            Some(range) => {
                dispatcher.vfs.insert(path.clone(), ProcessForkBytes::from(range));
            }
            None => {
                dispatcher.vfs.insert(path.clone(), file.data);
            }
        }
        dispatcher.set_vfs_entry_metadata(&path, file.file_type, file.creator, file.finder_flags);
        if file.created_date != 0 || file.modified_date != 0 {
            dispatcher.set_vfs_entry_dates(&path, file.created_date, file.modified_date);
        }
    }
    dispatcher.register_removable_volume(ref_num);
    Ok(MountedVolume {
        name,
        ref_num,
        file_count,
    })
}

/// Normalized paths of every data or resource fork stored under `volume`.
/// Both forks of every file on one volume, keyed by (is resource fork, path).
type VolumeForks = std::collections::BTreeMap<
    (bool, String),
    crate::systems::macintosh::process_context::ProcessForkBytes,
>;

/// Snapshot both forks of every file on `volume`, keyed by fork and path.
///
/// Fork bytes share their backing store, so the snapshot is cheap. Comparing
/// it after GAME loads catches a same-named volume whose files were replaced,
/// not only one whose file set changed.
fn vfs_forks_on_volume(runner: &FixtureRunner, volume: &str) -> VolumeForks {
    let dispatcher = runner.dispatcher();
    let data = dispatcher.vfs.iter().map(|(path, fork)| (false, path, fork));
    let rsrc = dispatcher.vfs_rsrc.iter().map(|(path, fork)| (true, path, fork));
    data.chain(rsrc)
        .map(|(is_rsrc, path, fork)| {
            let path = crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(path);
            ((is_rsrc, path), fork.clone())
        })
        .filter(|((_, path), _)| vfs_path_matches_remove(path, volume))
        .collect()
}

fn vfs_files_on_volume(runner: &FixtureRunner, volume: &str) -> std::collections::BTreeSet<String> {
    let dispatcher = runner.dispatcher();
    dispatcher
        .vfs
        .keys()
        .chain(dispatcher.vfs_rsrc.keys())
        .map(|path| crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(path))
        .filter(|path| vfs_path_matches_remove(path, volume))
        .collect()
}

/// Initialize a runner after loading: run init_app then clear the
/// screen so the initial framebuffer is a known state for screenshots.
pub fn init_game(runner: &mut FixtureRunner, app: &LoadedApp) {
    runner.init_app(app);
    runner.clear_startup_framebuffer();
}

/// Initialize a one-shot launch without retaining or copying its native image.
pub fn init_game_owned(runner: &mut FixtureRunner, app: LoadedApp) {
    runner.init_app_owned(app);
    runner.clear_startup_framebuffer();
}

/// Decompress the forks of every file entry, in archive order.
///
/// Fork decompression dominates a desktop launch -- EV Override's 10.8 MB
/// SIT-5 archive costs ~1.5 s of arithmetic decoding on one core, 29% of the
/// whole boot (Instruments, from first instruction) -- and every entry is
/// independent: `SitEntry::decompressed_forks` takes `&self` and is
/// documented for parallel use. Decode with one worker per available core,
/// handing out entries through a shared counter so a few large forks cannot
/// strand the other workers. Results (and the first error, if any) come back
/// in entry order, so callers behave exactly as the sequential loop did. On
/// wasm32 (no threads) and for single-entry archives this is the plain
/// sequential loop.
type DecodedForks = Vec<Result<(Vec<u8>, Vec<u8>), stuffit::SitError>>;
fn decompress_file_entries(entries: &[&SitEntry]) -> DecodedForks {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let workers = std::thread::available_parallelism()
            .map(|cores| cores.get())
            .unwrap_or(1)
            .min(entries.len());
        if workers > 1 {
            let next = std::sync::atomic::AtomicUsize::new(0);
            let mut decoded: DecodedForks = Vec::with_capacity(entries.len());
            decoded.resize_with(entries.len(), || Ok((Vec::new(), Vec::new())));
            std::thread::scope(|scope| {
                let handles: Vec<_> = (0..workers)
                    .map(|_| {
                        scope.spawn(|| {
                            let mut local = Vec::new();
                            loop {
                                let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                let Some(entry) = entries.get(index) else {
                                    break;
                                };
                                local.push((index, entry.decompressed_forks()));
                            }
                            local
                        })
                    })
                    .collect();
                for handle in handles {
                    for (index, result) in handle.join().expect("fork-decode worker panicked") {
                        decoded[index] = result;
                    }
                }
            });
            return decoded;
        }
    }
    entries
        .iter()
        .map(|entry| entry.decompressed_forks())
        .collect()
}

fn load_stuffit(runner: &mut FixtureRunner, file_data: &[u8]) -> Result<LoadedApp, String> {
    let archive = super::stuffit_paths::parse(file_data)
        .map_err(|e| format!("Failed to parse StuffIt: {e}"))?;

    let file_entries: Vec<&SitEntry> = archive
        .entries
        .iter()
        .filter(|entry| !entry.is_folder)
        .collect();
    let mut decoded = decompress_file_entries(&file_entries).into_iter();

    let mut executable_entry: Option<ExecutableCandidate> = None;
    let mut skipped_disk_image_errors = Vec::new();
    let mut payload = Payload {
        dirs: Vec::new(),
        files: Vec::new(),
        volumes: Vec::new(),
        installer_roots: Vec::new(),
        skipped_disk_image_errors: Vec::new(),
        packed_originals: Vec::new(),
    };

    for entry in &archive.entries {
        if entry.is_folder {
            payload.dirs.push(entry.name.clone());
            continue;
        }

        let (data, rsrc) = decoded
            .next()
            .expect("one decoded fork pair per file entry")
            .map_err(|e| format!("Decompress error: {:?}", e))?;

        let entry_payload = payload_from_forks(
            &entry.name,
            data,
            rsrc,
            entry.file_type,
            entry.creator,
            entry.finder_flags,
            1,
        )?;
        payload
            .installer_roots
            .extend(entry_payload.installer_roots);
        payload.dirs.extend(entry_payload.dirs);
        payload.files.extend(entry_payload.files);
        payload.volumes.extend(entry_payload.volumes);
        payload
            .skipped_disk_image_errors
            .extend(entry_payload.skipped_disk_image_errors);
        payload
            .packed_originals
            .extend(entry_payload.packed_originals);
    }
    let payload = expand_split_vise_payloads(payload)?;
    reject_filter_suite_without_host(&payload, runner)?;
    skipped_disk_image_errors.extend(payload.skipped_disk_image_errors.iter().cloned());
    insert_payload_into_vfs(runner, payload, &mut executable_entry);
    // StuffIt records each file's Finder dates; keep them for the catalog.
    for entry in archive.entries.iter().filter(|entry| !entry.is_folder) {
        runner.dispatcher_mut().set_vfs_entry_dates(
            &entry.name,
            entry.creation_date,
            entry.modification_date,
        );
    }

    log_vfs(runner);

    let executable =
        executable_entry.ok_or_else(|| no_executable_archive_error(&skipped_disk_image_errors))?;
    if crate::runner::trace_load_enabled() {
        eprintln!("[LOAD] Selected executable: {}", executable.name);
    }
    load_selected_executable(runner, &executable)
}

fn load_binhex(runner: &mut FixtureRunner, file_data: &[u8]) -> Result<LoadedApp, String> {
    let file = crate::binhex::decode(file_data)?.ok_or_else(|| "Not a BinHex file".to_string())?;

    if crate::runner::trace_load_enabled() {
        eprintln!("[LOAD] Decoded BinHex file: {}", file.name);
    }
    if is_stuffit_archive(&file.data) {
        return load_stuffit(runner, &file.data);
    }
    if crate::disk_image::looks_like_dc42_or_hfs(&file.data) {
        if crate::runner::trace_load_enabled() {
            eprintln!("[LOAD] BinHex data fork contains HFS disk image");
        }
        return load_disk_image(runner, &file.data);
    }

    let mut executable_entry: Option<ExecutableCandidate> = None;
    insert_payload_into_vfs(
        runner,
        payload_from_forks(
            &file.name,
            file.data,
            file.rsrc,
            file.file_type,
            file.creator,
            file.finder_flags,
            2,
        )?,
        &mut executable_entry,
    );
    log_vfs(runner);

    let executable = executable_entry.ok_or("No executable found in BinHex file")?;
    if crate::runner::trace_load_enabled() {
        eprintln!("[LOAD] Selected executable: {}", executable.name);
    }
    load_selected_executable(runner, &executable)
}

fn load_macbinary(runner: &mut FixtureRunner, file_data: &[u8]) -> Result<LoadedApp, String> {
    let payload = parse_macbinary_payload(file_data, "", 2)?;
    if is_stuffit_archive(&payload.data) {
        if crate::runner::trace_load_enabled() {
            eprintln!("[LOAD] MacBinary data fork contains StuffIt archive");
        }
        return load_stuffit(runner, &payload.data);
    }
    if crate::disk_image::looks_like_dc42_or_hfs(&payload.data) {
        if crate::runner::trace_load_enabled() {
            eprintln!("[LOAD] MacBinary data fork contains HFS disk image");
        }
        return load_disk_image(runner, &payload.data);
    }

    let mut executable = None;
    let payload = payload_from_forks(
        &payload.name,
        payload.data,
        payload.rsrc,
        payload.file_type,
        payload.creator,
        payload.finder_flags,
        payload.executable_priority,
    )?;
    insert_payload_into_vfs(runner, payload, &mut executable);
    let executable = executable.ok_or("No executable found in MacBinary file")?;
    load_selected_executable(runner, &executable)
}

fn load_zip(runner: &mut FixtureRunner, file_data: &[u8]) -> Result<LoadedApp, String> {
    let mut executable = None;
    let payload = collect_zip_payload(file_data)?;
    reject_filter_suite_without_host(&payload, runner)?;
    let skipped_disk_image_errors = payload.skipped_disk_image_errors.clone();
    insert_payload_into_vfs(runner, payload, &mut executable);
    log_vfs(runner);

    let executable =
        executable.ok_or_else(|| no_executable_archive_error(&skipped_disk_image_errors))?;
    if crate::runner::trace_load_enabled() {
        eprintln!("[LOAD] Selected executable: {}", executable.name);
    }
    load_selected_executable(runner, &executable)
}

fn no_executable_archive_error(skipped_disk_image_errors: &[String]) -> String {
    skipped_disk_image_errors.first().map_or_else(
        || "No executable found in archive".to_string(),
        |err| format!("No executable found in archive; skipped nested disk image: {err}"),
    )
}

fn load_disk_image(runner: &mut FixtureRunner, file_data: &[u8]) -> Result<LoadedApp, String> {
    let image = crate::disk_image::extract_dc42_or_hfs(file_data)?
        .ok_or_else(|| "Not a DC42/raw HFS disk image".to_string())?;
    load_disk_image_payload(runner, payload_from_disk_image(image, 1)?)
}

/// Load a disk image that stays alive for the session, as [`load_disk_image`]
/// does, but serve each data fork held whole in one extent straight from
/// `image` instead of copying it. A program that writes to one of those forks
/// gets its own copy first.
fn load_shared_disk_image(
    runner: &mut FixtureRunner,
    image: std::rc::Rc<dyn AsRef<[u8]>>,
) -> Result<LoadedApp, String> {
    let (contents, shared) = extract_shared_disk_image(image, HfsPlusRoot::LaunchPath)?
        .ok_or_else(|| "Not a DC42/raw HFS disk image".to_string())?;
    load_disk_image_payload(
        runner,
        payload_from_disk_image_with_shared_data(contents, shared, 1)?,
    )
}

/// Copy just the selected directory to the startup volume. Mount the original
/// media as data so helpers elsewhere on the CD never enter executable selection.
fn launch_installed_disc_folder(
    runner: &mut FixtureRunner,
    image: crate::disk_image::DiskImageContents,
    shared_data: Vec<Option<SharedImageRange>>,
    requested: &str,
) -> Result<LoadedApp, String> {
    use crate::trap::dispatch::TrapDispatcher;
    let normalize = TrapDispatcher::normalize_vfs_path;
    let requested = normalize(requested);
    let folder = image
        .dirs
        .iter()
        .map(|dir| normalize(dir))
        .find(|dir| dir.eq_ignore_ascii_case(&requested))
        .ok_or_else(|| format!("No directory {requested:?} in {:?}", image.volume_name))?;
    let (volume, _) = folder
        .split_once('/')
        .ok_or("Select a directory inside the disc")?;
    if !volume.eq_ignore_ascii_case(&image.volume_name)
        || folder.split('/').any(|part| part == "..")
    {
        return Err(format!("Invalid installation folder {folder:?}"));
    }
    let root = "Installed Applications";
    if image.volume_name.eq_ignore_ascii_case(root)
        || runner.dispatcher().vfs_volume_by_name(root).is_some()
    {
        return Err(format!(
            "A mounted volume already uses the installation directory name {root:?}"
        ));
    }
    let destination = format!("{root}/{}", folder.rsplit('/').next().unwrap());
    let installed_path = |name: &str| {
        let path = normalize(name);
        (vfs_path_matches_remove(&path, &folder) && !path.split('/').any(|p| p == ".."))
            .then(|| format!("{destination}{}", &path[folder.len()..]))
    };
    let dirs = image
        .dirs
        .iter()
        .filter_map(|dir| installed_path(dir))
        .collect();
    let files = image
        .files
        .iter()
        .zip(&shared_data)
        .filter_map(|(file, shared)| {
            let name = installed_path(&file.path)?;
            Some(PayloadFile {
                name,
                data: shared.clone().map_or_else(
                    || ProcessForkBytes::from(file.data.as_slice()),
                    ProcessForkBytes::from,
                ),
                rsrc: file.rsrc.clone(),
                file_type: file.file_type,
                creator: file.creator,
                finder_flags: file.finder_flags,
                executable_priority: 1,
                created_date: file.created_date,
                modified_date: file.modified_date,
            })
        })
        .collect();
    let payload = Payload {
        dirs,
        files,
        volumes: Vec::new(),
        installer_roots: Vec::new(),
        skipped_disk_image_errors: Vec::new(),
        packed_originals: Vec::new(),
    };
    mount_locked_volume_contents_with_shared_data(runner, image, shared_data)?;
    load_disk_image_payload(runner, payload)
}

/// Parse `image`, leaving each data fork held whole in one extent unread and
/// returning, per file, the range of `image` that holds it.
fn extract_shared_disk_image(
    image: std::rc::Rc<dyn AsRef<[u8]>>,
    root: HfsPlusRoot,
) -> Result<
    Option<(
        crate::disk_image::DiskImageContents,
        Vec<Option<SharedImageRange>>,
    )>,
    String,
> {
    let Some((contents, ranges)) =
        crate::disk_image::extract_disk_image((*image).as_ref(), true, root)?
    else {
        return Ok(None);
    };
    let shared = ranges
        .into_iter()
        .map(|range| {
            range
                .map(|range| {
                    SharedImageRange::new(std::rc::Rc::clone(&image), range.start, range.len())
                        .ok_or_else(|| format!("data fork range {range:?} lies outside the image"))
                })
                .transpose()
        })
        .collect::<Result<_, String>>()?;
    Ok(Some((contents, shared)))
}

fn load_disk_image_payload(runner: &mut FixtureRunner, payload: Payload) -> Result<LoadedApp, String> {
    let mut executable_entry: Option<ExecutableCandidate> = None;
    reject_filter_suite_without_host(&payload, runner)?;
    insert_payload_into_vfs(runner, payload, &mut executable_entry);
    log_vfs(runner);

    let executable = executable_entry.ok_or("No executable found in disk image")?;
    if crate::runner::trace_load_enabled() {
        eprintln!("[LOAD] Selected executable: {}", executable.name);
    }
    load_selected_executable(runner, &executable)
}

fn load_web_pack(runner: &mut FixtureRunner, file_data: &[u8]) -> Result<LoadedApp, String> {
    let mut loader =
        WebPackLoader::new(runner, file_data)?.ok_or_else(|| "Not a web pack".to_string())?;
    while !loader.load_next_chunk(runner, usize::MAX)? {}
    loader.finish(runner)
}

/// Incremental loader for Systemless web packs (`KPK1`, `KPK2`, and `KPK3`).
///
/// The standard `load_game` path consumes the whole pack synchronously. Browser
/// frontends can use this loader to copy large data/resource forks in bounded
/// chunks and yield to the event loop between calls.
pub struct WebPackLoader<'a> {
    file_data: &'a [u8],
    offset: usize,
    total_entries: usize,
    loaded_entries: usize,
    executable_entry: Option<ExecutableCandidate>,
    pending: Option<WebPackPendingEntry>,
    remove_paths: Vec<String>,
    has_finder_metadata: bool,
    filter_suite: FilterSuiteContents,
}

impl<'a> WebPackLoader<'a> {
    pub fn new(runner: &mut FixtureRunner, file_data: &'a [u8]) -> Result<Option<Self>, String> {
        Self::new_with_remove_paths(runner, file_data, &[])
    }

    pub fn new_with_remove_paths(
        runner: &mut FixtureRunner,
        file_data: &'a [u8],
        remove_paths: &[&str],
    ) -> Result<Option<Self>, String> {
        if !is_web_pack(file_data) {
            return Ok(None);
        }
        runner.clear_executable_candidates();

        let mut offset = WEB_PACK_MAGIC.len();
        let has_volumes = file_data.starts_with(VOLUME_WEB_PACK_MAGIC);
        let has_finder_metadata = has_volumes || file_data.starts_with(WEB_PACK_MAGIC);
        let volumes = if has_volumes {
            let volume_count = read_u32_be(file_data, &mut offset)? as usize;
            let mut volumes = Vec::new();
            for _ in 0..volume_count {
                let name_len = read_u16_be(file_data, &mut offset)? as usize;
                let name_bytes = read_exact(file_data, &mut offset, name_len)?;
                let name = String::from_utf8(name_bytes.to_vec())
                    .map_err(|_| "Invalid UTF-8 in web pack volume name".to_string())?;
                let info = crate::disk_image::DiskImageVolumeInfo {
                    attributes: read_u16_be(file_data, &mut offset)?,
                    file_count: read_u16_be(file_data, &mut offset)?,
                    allocation_block_count: read_u16_be(file_data, &mut offset)?,
                    allocation_block_size: read_u32_be(file_data, &mut offset)?,
                    clump_size: read_u32_be(file_data, &mut offset)?,
                    free_blocks: read_u16_be(file_data, &mut offset)?,
                    bitmap_start: read_u16_be(file_data, &mut offset)?,
                    allocation_pointer: read_u16_be(file_data, &mut offset)?,
                    allocation_start: read_u16_be(file_data, &mut offset)?,
                    next_catalog_id: read_u32_be(file_data, &mut offset)?,
                    created_date: read_u32_be(file_data, &mut offset)?,
                    modified_date: read_u32_be(file_data, &mut offset)?,
                };
                volumes.push((name, info));
            }
            volumes
        } else {
            Vec::new()
        };
        let total_entries = read_u32_be(file_data, &mut offset)? as usize;
        {
            let dispatcher = runner.dispatcher_mut();
            dispatcher.vfs.reserve(total_entries);
            dispatcher.vfs_rsrc.reserve(total_entries);
            dispatcher.vfs_metadata.reserve(total_entries);
            for (name, info) in volumes {
                dispatcher.mount_vfs_volume(
                    &name,
                    info.attributes,
                    info.file_count,
                    info.allocation_block_count,
                    info.allocation_block_size,
                    info.clump_size,
                    info.free_blocks,
                    info.bitmap_start,
                    info.allocation_pointer,
                    info.allocation_start,
                    info.next_catalog_id,
                    info.created_date,
                    info.modified_date,
                );
            }
        }

        Ok(Some(Self {
            file_data,
            offset,
            total_entries,
            loaded_entries: 0,
            executable_entry: None,
            pending: None,
            filter_suite: FilterSuiteContents::default(),
            has_finder_metadata,
            remove_paths: remove_paths
                .iter()
                .map(|path| crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(path))
                .filter(|path| !path.is_empty())
                .collect(),
        }))
    }

    pub fn total_entries(&self) -> usize {
        self.total_entries
    }

    pub fn loaded_entries(&self) -> usize {
        self.loaded_entries
    }

    pub fn archive_bytes_total(&self) -> usize {
        self.file_data.len()
    }

    pub fn archive_bytes_loaded(&self) -> usize {
        self.pending
            .as_ref()
            .map_or(self.offset, WebPackPendingEntry::archive_bytes_loaded)
    }

    /// Copy and mount up to `max_bytes` of fork payload. Returns `true` once
    /// all entries have been mounted and `finish` can be called.
    pub fn load_next_chunk(
        &mut self,
        runner: &mut FixtureRunner,
        max_bytes: usize,
    ) -> Result<bool, String> {
        let mut remaining = max_bytes.max(1);

        while remaining > 0 && self.loaded_entries < self.total_entries {
            if self.pending.is_none() {
                let header = self.read_next_entry_header()?;
                if self.should_skip_entry(&header.name) {
                    self.loaded_entries += 1;
                    continue;
                }
                self.pending = Some(WebPackPendingEntry::new(header));
            }

            let copied = {
                let pending = self.pending.as_mut().expect("pending web-pack entry");
                pending.copy_next_chunk(self.file_data, remaining)
            };
            remaining = remaining.saturating_sub(copied);

            if self
                .pending
                .as_ref()
                .is_some_and(WebPackPendingEntry::is_complete)
            {
                let pending = self.pending.take().expect("complete web-pack entry");
                self.filter_suite
                    .record(&pending.name, pending.file_type_code, pending.creator_code);
                if maybe_select_executable_with_preference(
                    &mut self.executable_entry,
                    &pending.name,
                    &pending.data,
                    &pending.rsrc,
                    pending.is_appl,
                    pending.data_len,
                    pending.creator_code,
                    1,
                    runner.prefers_powerpc_executables() || prefer_powerpc(),
                    runner.preferred_executable_path(),
                ) {
                    runner.record_executable_candidate(&pending.name);
                }
                insert_forks_into_vfs(
                    runner,
                    &pending.name,
                    pending.data,
                    pending.rsrc,
                    pending.file_type_code,
                    pending.creator_code,
                    pending.finder_flags,
                );
                self.loaded_entries += 1;
            } else if copied == 0 {
                break;
            }
        }

        Ok(self.loaded_entries == self.total_entries && self.pending.is_none())
    }

    pub fn finish(self, runner: &mut FixtureRunner) -> Result<LoadedApp, String> {
        if self.loaded_entries != self.total_entries || self.pending.is_some() {
            return Err("Web pack load is not complete".to_string());
        }

        self.filter_suite.reject_without_host(runner)?;
        log_vfs(runner);

        let executable = self
            .executable_entry
            .ok_or("No executable found in web pack")?;
        if crate::runner::trace_load_enabled() {
            eprintln!("[LOAD] Selected executable: {}", executable.name);
        }
        load_selected_executable(runner, &executable)
    }

    fn read_next_entry_header(&mut self) -> Result<WebPackEntryHeader, String> {
        let name_len = read_u16_be(self.file_data, &mut self.offset)? as usize;
        let name_bytes = read_exact(self.file_data, &mut self.offset, name_len)?;
        let name = String::from_utf8(name_bytes.to_vec())
            .map_err(|_| "Invalid UTF-8 in web pack entry name".to_string())?;

        let file_type = read_exact(self.file_data, &mut self.offset, 4)?;
        let mut file_type_code = [0u8; 4];
        file_type_code.copy_from_slice(file_type);
        let (creator_code, finder_flags) = if self.has_finder_metadata {
            let creator = read_exact(self.file_data, &mut self.offset, 4)?;
            let mut creator_code = [0u8; 4];
            creator_code.copy_from_slice(creator);
            let finder_flags = read_u16_be(self.file_data, &mut self.offset)?;
            (creator_code, finder_flags)
        } else {
            (*b"????", 0)
        };

        let data_len = read_u32_be(self.file_data, &mut self.offset)? as usize;
        let data_start = self.offset;
        read_exact(self.file_data, &mut self.offset, data_len)?;

        let rsrc_len = read_u32_be(self.file_data, &mut self.offset)? as usize;
        let rsrc_start = self.offset;
        read_exact(self.file_data, &mut self.offset, rsrc_len)?;

        Ok(WebPackEntryHeader {
            name,
            file_type_code,
            creator_code,
            finder_flags,
            is_appl: file_type_code == *b"APPL",
            data_start,
            data_len,
            rsrc_start,
            rsrc_len,
        })
    }

    fn should_skip_entry(&self, name: &str) -> bool {
        if self.remove_paths.is_empty() {
            return false;
        }

        let normalized = crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(name);
        for remove_path in &self.remove_paths {
            if vfs_path_matches_remove(&normalized, remove_path) {
                return true;
            }

            let Some(executable) = self.executable_entry.as_ref() else {
                continue;
            };
            let parent =
                crate::trap::dispatch::TrapDispatcher::vfs_parent_path(&executable.vfs_key);
            if parent.is_empty() {
                if vfs_path_matches_remove(&normalized, remove_path) {
                    return true;
                }
                continue;
            }

            let mut resolved = String::with_capacity(parent.len() + 1 + remove_path.len());
            resolved.push_str(parent);
            resolved.push('/');
            resolved.push_str(remove_path);
            if vfs_path_matches_remove(&normalized, &resolved) {
                return true;
            }
        }

        false
    }
}

struct WebPackEntryHeader {
    name: String,
    file_type_code: [u8; 4],
    creator_code: [u8; 4],
    finder_flags: u16,
    is_appl: bool,
    data_start: usize,
    data_len: usize,
    rsrc_start: usize,
    rsrc_len: usize,
}

struct WebPackPendingEntry {
    name: String,
    file_type_code: [u8; 4],
    creator_code: [u8; 4],
    finder_flags: u16,
    is_appl: bool,
    data_start: usize,
    data_len: usize,
    data_copied: usize,
    data: Vec<u8>,
    rsrc_start: usize,
    rsrc_len: usize,
    rsrc_copied: usize,
    rsrc: Vec<u8>,
}

impl WebPackPendingEntry {
    fn new(header: WebPackEntryHeader) -> Self {
        Self {
            name: header.name,
            file_type_code: header.file_type_code,
            creator_code: header.creator_code,
            finder_flags: header.finder_flags,
            is_appl: header.is_appl,
            data_start: header.data_start,
            data_len: header.data_len,
            data_copied: 0,
            data: Vec::with_capacity(initial_web_pack_fork_capacity(header.data_len)),
            rsrc_start: header.rsrc_start,
            rsrc_len: header.rsrc_len,
            rsrc_copied: 0,
            rsrc: Vec::with_capacity(initial_web_pack_fork_capacity(header.rsrc_len)),
        }
    }

    fn copy_next_chunk(&mut self, file_data: &[u8], max_bytes: usize) -> usize {
        let mut remaining = max_bytes;

        if self.data_copied < self.data_len && remaining > 0 {
            let chunk = remaining.min(self.data_len - self.data_copied);
            let start = self.data_start + self.data_copied;
            self.data
                .extend_from_slice(&file_data[start..start + chunk]);
            self.data_copied += chunk;
            remaining -= chunk;
        }

        if self.rsrc_copied < self.rsrc_len && remaining > 0 {
            let chunk = remaining.min(self.rsrc_len - self.rsrc_copied);
            let start = self.rsrc_start + self.rsrc_copied;
            self.rsrc
                .extend_from_slice(&file_data[start..start + chunk]);
            self.rsrc_copied += chunk;
            remaining -= chunk;
        }

        max_bytes - remaining
    }

    fn is_complete(&self) -> bool {
        self.data_copied == self.data_len && self.rsrc_copied == self.rsrc_len
    }

    fn archive_bytes_loaded(&self) -> usize {
        if self.data_copied < self.data_len {
            self.data_start + self.data_copied
        } else {
            self.rsrc_start + self.rsrc_copied
        }
    }
}

fn vfs_path_matches_remove(path: &str, remove_path: &str) -> bool {
    if path.eq_ignore_ascii_case(remove_path) {
        return true;
    }
    if path.as_bytes().get(remove_path.len()) != Some(&b'/') {
        return false;
    }
    path.get(..remove_path.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(remove_path))
}

fn initial_web_pack_fork_capacity(len: usize) -> usize {
    len.min(WEB_PACK_INITIAL_FORK_RESERVE_BYTES)
}

fn insert_forks_into_vfs(
    runner: &mut FixtureRunner,
    name: &str,
    data: impl Into<ProcessForkBytes>,
    rsrc: Vec<u8>,
    file_type: [u8; 4],
    creator: [u8; 4],
    finder_flags: u16,
) {
    let data = data.into();
    let normalized_name = crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(name);
    // If data fork is empty but resource fork doesn't parse as a resource fork,
    // use resource fork bytes as data fork (some archives have forks swapped).
    if data.is_empty() && !rsrc.is_empty() && !ResourceFork::has_valid_layout(&rsrc) {
        runner
            .dispatcher_mut()
            .vfs
            .insert(normalized_name.clone(), rsrc.clone());
    } else {
        runner
            .dispatcher_mut()
            .vfs
            .insert(normalized_name.clone(), data);
    }

    // Some tooling (ResForge, `Rez -o` on non-Mac hosts) exports a resource
    // fork as a flat blob in the data fork, using `.rsrc`/`.rsrx` names. If the
    // bytes parse as a resource fork, mirror them into the resource-fork slot.
    let lower_name = name.to_ascii_lowercase();
    let data_backed_rsrc = rsrc.is_empty()
        && (lower_name.ends_with(".rsrc") || lower_name.ends_with(".rsrx"))
        && ResourceFork::has_valid_layout(
            runner
                .dispatcher()
                .vfs
                .get(&normalized_name)
                .map_or(&[][..], |bytes| bytes.as_ref()),
        );

    if !rsrc.is_empty() {
        runner
            .dispatcher_mut()
            .vfs_rsrc
            .insert(normalized_name.clone(), rsrc);
    } else if data_backed_rsrc {
        let data = runner
            .dispatcher()
            .vfs
            .get(&normalized_name)
            .map(<[u8]>::to_vec)
            .unwrap_or_default();
        runner
            .dispatcher_mut()
            .vfs_rsrc
            .insert(normalized_name.clone(), data);
    }

    runner.dispatcher_mut().set_vfs_entry_metadata(
        &normalized_name,
        file_type,
        creator,
        finder_flags,
    );
}

fn exported_host_file_is_harness_artifact(rel_name: &str) -> bool {
    let lower = rel_name.to_ascii_lowercase();
    lower.ends_with(".png") || lower.ends_with(".ctx.json")
}

fn find_exported_resource_sidecar(
    path: &std::path::Path,
) -> Option<(std::path::PathBuf, String, Vec<u8>)> {
    let file_name = path.file_name()?;
    if let Some(parent) = path.parent() {
        let sidecar = parent.join(".rsrc").join(file_name);
        if let Ok(bytes) = std::fs::read(&sidecar) {
            if !bytes.is_empty() {
                let root = parent.to_path_buf();
                let app_rel = file_name.to_string_lossy().to_string();
                return Some((root, app_rel, bytes));
            }
        }
    }

    for root in path.ancestors().skip(1) {
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let sidecar = root.join(prefixed_sidecar_path(rel));
        if let Ok(bytes) = std::fs::read(&sidecar) {
            if !bytes.is_empty() {
                return Some((root.to_path_buf(), host_relative_guest_path(rel), bytes));
            }
        }
    }
    None
}

// Sidecars are looked up separately from the directory walk. Apply the
// same no-symlinks policy to each component, including hidden directories.
// As in collect_host_directory, the host tree must be stable during import.
fn read_regular_sidecar(root: &std::path::Path, rel: &std::path::Path) -> Option<Vec<u8>> {
    let mut path = root.to_owned();
    let mut parts = rel.components().peekable();
    while let Some(part) = parts.next() {
        let std::path::Component::Normal(name) = part else {
            return None;
        };
        path.push(name);
        let kind = std::fs::symlink_metadata(&path).ok()?.file_type();
        if parts.peek().is_none() {
            if !kind.is_file() {
                return None;
            }
            return std::fs::read(path).ok().filter(|bytes| !bytes.is_empty());
        }
        if !kind.is_dir() {
            return None;
        }
    }
    None
}

fn prefixed_sidecar_path(rel: &std::path::Path) -> std::path::PathBuf {
    let mut prefixed = std::ffi::OsString::from("__rsrc__");
    prefixed.push(rel.as_os_str());
    prefixed.into()
}

fn read_exported_resource_sidecar_for_rel(
    root: &std::path::Path,
    rel: &std::path::Path,
) -> Option<Vec<u8>> {
    read_regular_sidecar(root, &prefixed_sidecar_path(rel)).or_else(|| {
        let sidecar = rel.parent()?.join(".rsrc").join(rel.file_name()?);
        read_regular_sidecar(root, &sidecar)
    })
}

/// Load a game from an extracted host directory.
///
/// This is the entry point for folders produced by tools such as The
/// Unarchiver. It walks the tree, reads each file's resource fork from the
/// macOS extended attribute (falling back to `.rsrc`/`__rsrc__` sidecars),
/// reads Finder type/creator/flags from `com.apple.FinderInfo`, and decodes
/// MacBinary members so they mount as their constituent forks. Everything is
/// then handed to the same executable-selection and VFS machinery used by the
/// archive loaders.
fn load_game_directory(
    runner: &mut FixtureRunner,
    root: &std::path::Path,
) -> Result<LoadedApp, String> {
    let payload = payload_from_host_directory(root)?;
    load_host_payload(runner, payload, "directory")
}

/// Load an application file whose resource fork is an exported sidecar: the
/// rest of the tree under `root` mounts alongside it, and `app_rel` is the
/// application to launch.
fn load_exported_host_tree(
    runner: &mut FixtureRunner,
    root: &std::path::Path,
    app_rel: &str,
    app_data: Vec<u8>,
    app_rsrc: Vec<u8>,
) -> Result<LoadedApp, String> {
    let mut payload = payload_from_host_directory(root)?;
    match payload
        .files
        .iter_mut()
        .find(|file| file.name.eq_ignore_ascii_case(app_rel))
    {
        Some(app) => {
            app.file_type = *b"APPL";
            app.executable_priority = 2;
        }
        None => payload.files.push(PayloadFile {
            name: app_rel.to_string(),
            data: app_data.into(),
            rsrc: app_rsrc,
            file_type: *b"APPL",
            creator: *b"????",
            finder_flags: 0,
            executable_priority: 2,
            created_date: 0,
            modified_date: 0,
        }),
    }
    load_host_payload(runner, payload, "exported host tree")
}

fn load_host_payload(
    runner: &mut FixtureRunner,
    payload: Payload,
    source: &str,
) -> Result<LoadedApp, String> {
    let mut executable_entry: Option<ExecutableCandidate> = None;
    insert_payload_into_vfs(runner, payload, &mut executable_entry);
    log_vfs(runner);

    let executable = executable_entry.ok_or_else(|| format!("No executable found in {source}"))?;
    if crate::runner::trace_load_enabled() {
        eprintln!("[LOAD] Selected executable: {}", executable.name);
    }
    load_selected_executable(runner, &executable)
}

fn payload_from_host_directory(root: &std::path::Path) -> Result<Payload, String> {
    let mut payload = Payload {
        dirs: Vec::new(),
        files: Vec::new(),
        volumes: Vec::new(),
        installer_roots: Vec::new(),
        skipped_disk_image_errors: Vec::new(),
        packed_originals: Vec::new(),
    };
    collect_host_directory(root, root, &mut payload, HostContainers::Expand)?;
    Ok(payload)
}

/// Whether archives, installers and disk images found in a host tree are
/// expanded (launch media) or mounted as the files they are (a data volume).
#[derive(Clone, Copy, PartialEq, Eq)]
enum HostContainers {
    Expand,
    Preserve,
}

// Host paths use platform separators; payload paths always use `/`. Convert
// components rather than replacing backslashes, which are valid filename
// characters on Unix. Callers supply paths already stripped of their host root.
fn host_relative_guest_path(path: &std::path::Path) -> String {
    path.iter()
        .map(|component| component.to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn collect_host_directory(
    root: &std::path::Path,
    dir: &std::path::Path,
    payload: &mut Payload,
    containers: HostContainers,
) -> Result<(), String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|err| format!("read host directory {}: {}", dir.display(), err))?;
    for entry in entries {
        let entry = entry
            .map_err(|err| format!("read host directory entry in {}: {}", dir.display(), err))?;
        let path = entry.path();
        let rel = match path.strip_prefix(root) {
            Ok(rel) => rel,
            Err(_) => continue,
        };
        let rel_name = host_relative_guest_path(rel);
        if rel_name.is_empty() || host_directory_entry_is_ignored(rel, &rel_name) {
            if crate::runner::trace_load_enabled() && !rel_name.is_empty() {
                eprintln!("[DIR] {}: skipped (metadata/sidecar)", rel_name);
            }
            continue;
        }
        let file_type = entry
            .file_type()
            .map_err(|err| format!("stat host directory entry {}: {}", path.display(), err))?;
        if file_type.is_dir() {
            payload.dirs.push(rel_name.clone());
            collect_host_directory(root, &path, payload, containers)?;
            continue;
        }
        if !file_type.is_file() || exported_host_file_is_harness_artifact(&rel_name) {
            continue;
        }

        let data = std::fs::read(&path)
            .map_err(|err| format!("read host file {}: {}", path.display(), err))?;

        // A MacBinary member carries its own type/creator and forks, so prefer
        // it over reading the raw host file.
        if looks_like_macbinary(&data) {
            let parent = rel
                .parent()
                .map(host_relative_guest_path)
                .unwrap_or_default();
            let decoded = parse_macbinary_payload(&data, &parent, 1)?;
            if crate::runner::trace_load_enabled() {
                eprintln!(
                    "[DIR] {}: MacBinary -> {} data={} rsrc={} type={} creator={}",
                    rel_name,
                    decoded.name,
                    decoded.data.len(),
                    decoded.rsrc.len(),
                    fourcc_lossy(decoded.file_type),
                    fourcc_lossy(decoded.creator),
                );
            }
            payload.files.push(decoded);
            continue;
        }

        let rsrc = read_host_resource_fork(root, rel, &path).unwrap_or_default();
        let (file_type, creator, finder_flags) = match read_host_finder_info(&path) {
            Some((file_type, creator, finder_flags)) => (file_type, creator, finder_flags),
            None if resource_fork_is_application(&rsrc) => (*b"APPL", *b"????", 0),
            None => (*b"????", *b"????", 0),
        };
        if crate::runner::trace_load_enabled() {
            eprintln!(
                "[DIR] {}: data={} rsrc={} type={} creator={} flags={:#06x}",
                rel_name,
                data.len(),
                rsrc.len(),
                fourcc_lossy(file_type),
                fourcc_lossy(creator),
                finder_flags,
            );
        }

        if containers == HostContainers::Preserve {
            payload.files.push(PayloadFile {
                name: rel_name,
                data: data.into(),
                rsrc,
                file_type,
                creator,
                finder_flags,
                executable_priority: 0,
                created_date: 0,
                modified_date: 0,
            });
            continue;
        }
        let entry_payload =
            payload_from_forks(&rel_name, data, rsrc, file_type, creator, finder_flags, 1)?;
        merge_payload(payload, entry_payload);
    }
    Ok(())
}

/// Skip host-tree entries that are not part of the game: metadata files,
/// hidden/AppleDouble files, the resource-fork sidecar namespace, and the
/// classic Mac "Icon\r" files.
fn host_directory_entry_is_ignored(rel: &std::path::Path, rel_name: &str) -> bool {
    if rel_name.starts_with("__rsrc__") {
        return true;
    }
    if rel.components().any(|component| {
        let name = component.as_os_str().to_string_lossy();
        name.starts_with('.')
    }) {
        return true;
    }
    rel_name.starts_with("Icon\r")
        || matches!(rel_name, "Desktop DB" | "Desktop DF")
        || rel_name.to_ascii_lowercase().ends_with(".webloc")
}

/// Read a file's resource fork. macOS exposes it as a named fork; extracted
/// trees on other platforms use `.rsrc/<name>` or `__rsrc__<rel>` sidecars.
fn read_host_resource_fork(
    root: &std::path::Path,
    rel: &std::path::Path,
    path: &std::path::Path,
) -> Option<Vec<u8>> {
    if let Ok(bytes) = std::fs::read(path.join("..namedfork/rsrc")) {
        if !bytes.is_empty() {
            return Some(bytes);
        }
    }
    read_exported_resource_sidecar_for_rel(root, rel)
}

fn resource_fork_is_application(rsrc: &[u8]) -> bool {
    ResourceFork::parse(rsrc)
        .map(|fork| fork.get(*b"cfrg", 0).is_some())
        .unwrap_or(false)
}

#[cfg(target_os = "macos")]
fn read_host_finder_info(path: &std::path::Path) -> Option<([u8; 4], [u8; 4], u16)> {
    use std::os::unix::ffi::OsStrExt;

    let cpath = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let name = std::ffi::CString::new("com.apple.FinderInfo").ok()?;
    let mut buffer = [0u8; 32];
    // SAFETY: `cpath` and `name` are NUL-terminated, and `buffer` is a valid
    // 32-byte output region; `getxattr` writes at most `buffer.len()` bytes.
    let len = unsafe {
        getxattr(
            cpath.as_ptr(),
            name.as_ptr(),
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            0,
            0,
        )
    };
    if len < 10 {
        return None;
    }
    let file_type = buffer[0..4].try_into().ok()?;
    let creator = buffer[4..8].try_into().ok()?;
    let finder_flags = u16::from_be_bytes([buffer[8], buffer[9]]);
    Some((file_type, creator, finder_flags))
}

#[cfg(not(target_os = "macos"))]
fn read_host_finder_info(_path: &std::path::Path) -> Option<([u8; 4], [u8; 4], u16)> {
    None
}

#[cfg(target_os = "macos")]
extern "C" {
    fn getxattr(
        path: *const std::os::raw::c_char,
        name: *const std::os::raw::c_char,
        value: *mut std::os::raw::c_void,
        size: usize,
        position: u32,
        options: i32,
    ) -> isize;
}

#[derive(Clone, Debug)]
struct Payload {
    dirs: Vec<String>,
    files: Vec<PayloadFile>,
    volumes: Vec<(String, crate::disk_image::DiskImageVolumeInfo)>,
    /// Directories produced by expanding installers, rather than source media.
    installer_roots: Vec<String>,
    skipped_disk_image_errors: Vec<String>,
    /// 'SQUZ' files as they are on their media, by name, for files expanded
    /// on load. Installer staging puts these back on the source volumes.
    packed_originals: Vec<PayloadFile>,
}

fn merge_payload(target: &mut Payload, source: Payload) {
    target.installer_roots.extend(source.installer_roots);
    target.dirs.extend(source.dirs);
    target.files.extend(source.files);
    for (name, info) in source.volumes {
        let normalized = crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(&name);
        if target.volumes.iter().any(|(existing, _)| {
            crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(existing)
                .eq_ignore_ascii_case(&normalized)
        }) {
            continue;
        }
        target.volumes.push((name, info));
    }
    target
        .skipped_disk_image_errors
        .extend(source.skipped_disk_image_errors);
    target.packed_originals.extend(source.packed_originals);
}

#[derive(Clone, Debug)]
struct PayloadFile {
    name: String,
    /// Owned bytes, or a range of a launch image kept alive for the session.
    data: ProcessForkBytes,
    rsrc: Vec<u8>,
    file_type: [u8; 4],
    creator: [u8; 4],
    finder_flags: u16,
    executable_priority: u8,
    /// Catalog creation and modification dates (seconds since 1904), or 0
    /// when the source does not record them.
    created_date: u32,
    modified_date: u32,
}

/// A filter suite can also contain registration tools, previewers, and sample
/// applications. An APPL from another publisher is not evidence that the
/// filter suite itself is a standalone application.
#[derive(Default)]
struct FilterSuiteContents {
    filters: Vec<(String, [u8; 4])>,
    applications: Vec<(String, [u8; 4])>,
}

impl FilterSuiteContents {
    fn record(&mut self, name: &str, file_type: [u8; 4], creator: [u8; 4]) {
        if file_type == *b"8BFM" {
            self.filters.push((name.to_string(), creator));
        } else if file_type == *b"APPL" {
            self.applications.push((name.to_string(), creator));
        }
    }

    /// A filter in a subfolder of an application's folder is that host's plug-in.
    fn has_host_folder(&self, filter: &str) -> bool {
        self.applications.iter().any(|(application, _)| {
            application.rsplit_once('/').is_some_and(|(folder, _)| {
                filter
                    .strip_prefix(folder)
                    .and_then(|rest| rest.strip_prefix('/'))
                    .is_some_and(|rest| rest.contains('/'))
            })
        })
    }

    fn reject_without_host(&self, runner: &FixtureRunner) -> Result<(), String> {
        if runner.preferred_executable_path().is_some() || executable_name_override().is_some() {
            return Ok(());
        }
        let mut filter_creators = std::collections::BTreeMap::<[u8; 4], usize>::new();
        for (filter, creator) in &self.filters {
            if !self.has_host_folder(filter) {
                *filter_creators.entry(*creator).or_default() += 1;
            }
        }
        let plugin_suite_without_host = filter_creators.iter().any(|(creator, count)| {
            *count >= 2 && !self.applications.iter().any(|(_, other)| other == creator)
        });
        if plugin_suite_without_host {
            return Err("Archive contains Photoshop-compatible filters but no standalone application for the suite; open the filters with a compatible image editor".to_string());
        }
        Ok(())
    }
}

fn reject_filter_suite_without_host(
    payload: &Payload,
    runner: &FixtureRunner,
) -> Result<(), String> {
    let mut contents = FilterSuiteContents::default();
    for file in &payload.files {
        contents.record(&file.name, file.file_type, file.creator);
    }
    contents.reject_without_host(runner)
}

#[derive(Default)]
struct ZipAppleDouble {
    resource_fork: Vec<u8>,
    finder_info: Option<([u8; 4], [u8; 4], u16)>,
}

// AppleDouble v2 (RFC 1740, Appendix B): resource fork entry 2 and
// Finder information entry 9 accompany, rather than replace, the data file.
fn parse_zip_appledouble(bytes: &[u8]) -> Result<ZipAppleDouble, String> {
    if bytes.len() < 26 || bytes[..4] != [0, 5, 22, 7] {
        return Err("Invalid AppleDouble header".to_string());
    }
    if bytes[4..8] != [0, 2, 0, 0] {
        return Err("Unsupported AppleDouble version".to_string());
    }
    let count = u16::from_be_bytes(bytes[24..26].try_into().unwrap()) as usize;
    let table_end = 26 + count * 12;
    if table_end > bytes.len() {
        return Err("Truncated AppleDouble entry table".to_string());
    }
    let mut metadata = ZipAppleDouble::default();
    let mut resource_seen = false;
    let mut spans = Vec::new();
    for descriptor in bytes[26..table_end].chunks_exact(12) {
        let id = u32::from_be_bytes(descriptor[..4].try_into().unwrap());
        let offset = u32::from_be_bytes(descriptor[4..8].try_into().unwrap()) as usize;
        let size = u32::from_be_bytes(descriptor[8..12].try_into().unwrap()) as usize;
        let end = offset
            .checked_add(size)
            .filter(|end| *end <= bytes.len())
            .ok_or_else(|| "AppleDouble entry outside header file".to_string())?;
        if size != 0 {
            if offset < table_end {
                return Err("AppleDouble entry overlaps its table".to_string());
            }
            spans.push((offset, end));
        }
        let value = &bytes[offset..end];
        match id {
            1 => return Err("AppleDouble header contains a data fork".to_string()),
            2 => {
                if resource_seen {
                    return Err("Duplicate AppleDouble resource fork".to_string());
                }
                resource_seen = true;
                metadata.resource_fork = value.to_vec();
            }
            9 => {
                if metadata.finder_info.is_some() || value.len() < 32 {
                    return Err("Invalid AppleDouble Finder information".to_string());
                }
                metadata.finder_info = Some((
                    value[..4].try_into().unwrap(),
                    value[4..8].try_into().unwrap(),
                    u16::from_be_bytes(value[8..10].try_into().unwrap()),
                ));
            }
            _ => {}
        }
    }
    spans.sort_unstable();
    if spans.windows(2).any(|pair| pair[0].1 > pair[1].0) {
        return Err("Overlapping AppleDouble entries".to_string());
    }
    Ok(metadata)
}

fn zip_appledouble_target(path: &str) -> Option<String> {
    let path = path.strip_prefix("__MACOSX/").unwrap_or(path);
    let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
    let name = name.strip_prefix("._")?;
    if matches!(name, "" | "." | "..") {
        return None;
    }
    Some(if parent.is_empty() {
        name.to_string()
    } else {
        format!("{parent}/{name}")
    })
}

fn zip_path_parents(path: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(path.rsplit_once('/').map(|(parent, _)| parent), |parent| {
        parent.rsplit_once('/').map(|(parent, _)| parent)
    })
}

fn read_zip_member<R: Read>(
    entry: &mut zip::read::ZipFile<'_, R>,
    path: &str,
    prefix: &[u8],
) -> Result<Vec<u8>, String> {
    let declared_size = entry.size();
    let entry_size = usize::try_from(declared_size)
        .map_err(|_| format!("ZIP entry is too large for this platform: {path}"))?;
    let mut data = Vec::new();
    data.try_reserve_exact(entry_size)
        .map_err(|err| format!("Failed to allocate memory for ZIP entry {path}: {err}"))?;
    data.extend_from_slice(prefix);
    entry
        .take(
            declared_size
                .saturating_sub(prefix.len() as u64)
                .saturating_add(1),
        )
        .read_to_end(&mut data)
        .map_err(|err| format!("Failed to decompress ZIP entry {path}: {err}"))?;
    if data.len() as u64 != declared_size {
        return Err(format!(
            "ZIP entry size mismatch for {path}: declared {declared_size}, decoded {}",
            data.len()
        ));
    }
    Ok(data)
}

fn collect_zip_payload(file_data: &[u8]) -> Result<Payload, String> {
    let reader = Cursor::new(file_data);
    let mut archive = zip::ZipArchive::new(reader)
        .map_err(|err| format!("Failed to parse ZIP archive: {err}"))?;
    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(format!(
            "ZIP archive exceeds the {MAX_ZIP_ENTRIES} entry limit"
        ));
    }
    let mut members = Vec::new();
    let mut targets = std::collections::HashSet::new();
    let mut file_targets = std::collections::HashSet::new();
    let mut total_uncompressed_bytes = 0u64;
    // Validate every name and the complete size budget before reading metadata.
    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|err| format!("Failed to read ZIP entry {index}: {err}"))?;
        if entry.encrypted() {
            return Err(format!(
                "Encrypted ZIP entry is not supported: {}",
                entry.name()
            ));
        }
        let path = safe_zip_entry_path(&entry)?;
        if path.is_empty() {
            continue;
        }
        let directory = entry.is_dir();
        if !directory {
            if entry.size() > MAX_ZIP_ENTRY_BYTES {
                return Err(format!(
                    "ZIP entry exceeds the {MAX_ZIP_ENTRY_BYTES} byte extraction limit: {path}"
                ));
            }
            total_uncompressed_bytes = total_uncompressed_bytes
                .checked_add(entry.size())
                .ok_or_else(|| "ZIP uncompressed size overflow".to_string())?;
            if total_uncompressed_bytes > MAX_ZIP_TOTAL_BYTES {
                return Err(format!(
                    "ZIP archive exceeds the {MAX_ZIP_TOTAL_BYTES} byte extraction limit"
                ));
            }
            file_targets.insert(path.clone());
        }
        targets.insert(path.clone());
        targets.extend(zip_path_parents(&path).map(str::to_string));
        members.push((index, path, directory));
    }
    let mut metadata = std::collections::HashMap::new();
    let mut consumed = std::collections::HashSet::new();
    let mut metadata_dirs = std::collections::HashSet::new();
    // Separate pass makes both adjacent and __MACOSX headers order-independent.
    // Orphan headers and ordinary similarly named files remain ordinary members.
    for (index, path, directory) in &members {
        if *directory {
            continue;
        }
        let Some(target) = zip_appledouble_target(path).filter(|target| targets.contains(target))
        else {
            continue;
        };
        let mut entry = archive
            .by_index(*index)
            .map_err(|err| format!("ZIP entry {path}: {err}"))?;
        if entry.size() < 4 {
            continue;
        }
        let mut magic = [0; 4];
        entry
            .read_exact(&mut magic)
            .map_err(|err| format!("ZIP entry {path}: {err}"))?;
        if magic != [0, 5, 22, 7] {
            continue;
        }
        let bytes = read_zip_member(&mut entry, path, &magic)?;
        let header = parse_zip_appledouble(&bytes).map_err(|err| format!("{path}: {err}"))?;
        if !file_targets.contains(&target) && !header.resource_fork.is_empty() {
            return Err(format!(
                "Unsupported AppleDouble directory resource fork: {path}"
            ));
        }
        if metadata.insert(target.clone(), header).is_some() {
            return Err(format!("Duplicate AppleDouble metadata for {target}"));
        }
        consumed.insert(*index);
        metadata_dirs.extend(zip_path_parents(path).map(str::to_string));
    }
    if members
        .iter()
        .any(|(index, path, _)| consumed.contains(index) && metadata.contains_key(path))
    {
        return Err("AppleDouble metadata targets another metadata header".to_string());
    }
    let mut retained_dirs = std::collections::HashSet::new();
    for (index, path, directory) in &members {
        if !consumed.contains(index) && (!directory || !metadata_dirs.contains(path)) {
            retained_dirs.extend(zip_path_parents(path).map(str::to_string));
        }
    }
    let mut payload = Payload {
        dirs: Vec::new(),
        files: Vec::new(),
        volumes: Vec::new(),
        installer_roots: Vec::new(),
        skipped_disk_image_errors: Vec::new(),
        packed_originals: Vec::new(),
    };
    for (index, path, directory) in members {
        if consumed.contains(&index) {
            continue;
        }
        if directory {
            if !metadata_dirs.contains(&path) || retained_dirs.contains(&path) {
                payload.dirs.push(path);
            }
            continue;
        }
        let mut entry = archive
            .by_index(index)
            .map_err(|err| format!("ZIP entry {path}: {err}"))?;
        let data = read_zip_member(&mut entry, &path, &[])?;
        if let Some(header) = metadata.remove(&path) {
            let (file_type, creator, flags) = header.finder_info.unwrap_or((*b"????", *b"????", 0));
            let nested = payload_from_forks(
                &path,
                data,
                header.resource_fork,
                file_type,
                creator,
                flags,
                1,
            )?;
            merge_payload(&mut payload, nested);
        } else if looks_like_macbinary(&data) {
            let parent = path.rsplit_once('/').map_or("", |(parent, _)| parent);
            payload
                .files
                .push(parse_macbinary_payload(&data, parent, 1)?);
        } else {
            let nested = payload_from_forks(&path, data, Vec::new(), *b"????", *b"????", 0, 1)?;
            merge_payload(&mut payload, nested);
        }
    }
    expand_split_vise_payloads(payload)
}

fn safe_zip_entry_path<R: std::io::Read>(
    entry: &zip::read::ZipFile<'_, R>,
) -> Result<String, String> {
    // Legacy Mac ZIP writers sometimes omitted the UTF-8 flag. The ZIP
    // reader also exposes validated Unicode Path extra fields through name_raw,
    // so decoding these bytes preserves explicit Unicode metadata as well.
    let original = std::str::from_utf8(entry.name_raw()).unwrap_or(entry.name());
    if original.contains(['\\', '\0']) {
        return Err(format!("Unsafe ZIP entry path: {original}"));
    }
    entry
        .enclosed_name()
        .ok_or_else(|| format!("Unsafe ZIP entry path: {original}"))?;
    let enclosed = std::path::Path::new(original);
    if enclosed.components().any(|component| {
        matches!(
            component,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        )
    }) {
        return Err(format!("Unsafe ZIP entry path: {original}"));
    }

    Ok(enclosed
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => value.to_str(),
            Component::CurDir => None,
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/"))
}

fn looks_like_macbinary(file_data: &[u8]) -> bool {
    if file_data.len() < 128 || file_data[0] != 0 || file_data[74] != 0 || file_data[82] != 0 {
        return false;
    }
    let name_len = file_data[1] as usize;
    if !(1..=63).contains(&name_len) || file_data[2..2 + name_len].contains(&0) {
        return false;
    }
    parse_macbinary_payload(file_data, "", 1).is_ok()
}

fn parse_macbinary_payload(
    file_data: &[u8],
    parent: &str,
    executable_priority: u8,
) -> Result<PayloadFile, String> {
    if file_data.len() < 128 {
        return Err("File too small for MacBinary".to_string());
    }

    let data_len =
        u32::from_be_bytes([file_data[83], file_data[84], file_data[85], file_data[86]]) as usize;
    let rsrc_len =
        u32::from_be_bytes([file_data[87], file_data[88], file_data[89], file_data[90]]) as usize;
    let data_end = 128usize
        .checked_add(data_len)
        .ok_or_else(|| "MacBinary data offset overflow".to_string())?;
    let data_padded_len = data_len
        .checked_add(127)
        .map(|len| len & !127)
        .ok_or_else(|| "MacBinary data padding overflow".to_string())?;
    // A data-only file has nothing after its data fork, so archives commonly omit
    // the trailing padding to the next 128-byte boundary. Only require that
    // padding when a resource fork follows it.
    let rsrc_start = if rsrc_len == 0 {
        data_end
    } else {
        128usize
            .checked_add(data_padded_len)
            .ok_or_else(|| "MacBinary resource offset overflow".to_string())?
    };
    let rsrc_end = rsrc_start
        .checked_add(rsrc_len)
        .ok_or_else(|| "MacBinary resource offset overflow".to_string())?;
    if data_end > file_data.len() || rsrc_end > file_data.len() {
        return Err("MacBinary truncated".to_string());
    }

    let name_len = (file_data[1] as usize).min(63);
    let name = crate::mac_roman::decode_mac_roman(&file_data[2..2 + name_len]);
    let name = if parent.is_empty() {
        name
    } else {
        format!("{parent}/{name}")
    };
    let file_type = file_data[65..69]
        .try_into()
        .map_err(|_| "MacBinary file type is truncated".to_string())?;
    let creator = file_data[69..73]
        .try_into()
        .map_err(|_| "MacBinary creator is truncated".to_string())?;

    Ok(PayloadFile {
        name,
        data: file_data[128..data_end].to_vec().into(),
        rsrc: file_data[rsrc_start..rsrc_end].to_vec(),
        file_type,
        creator,
        finder_flags: (u16::from(file_data[73]) << 8) | u16::from(file_data[101]),
        executable_priority,
        created_date: 0,
        modified_date: 0,
    })
}

fn payload_from_stuffit_archive(
    archive: &SitArchive,
    executable_priority: u8,
) -> Result<Payload, String> {
    let mut payload = Payload {
        dirs: Vec::new(),
        files: Vec::new(),
        volumes: Vec::new(),
        installer_roots: Vec::new(),
        skipped_disk_image_errors: Vec::new(),
        packed_originals: Vec::new(),
    };
    for entry in archive.entries.iter().filter(|entry| !entry.is_folder) {
        let (data, rsrc) = entry
            .decompressed_forks()
            .map_err(|e| format!("Decompress error: {:?}", e))?;
        let entry_payload = payload_from_forks(
            &entry.name,
            data,
            rsrc,
            entry.file_type,
            entry.creator,
            entry.finder_flags,
            executable_priority,
        )?;
        payload
            .installer_roots
            .extend(entry_payload.installer_roots);
        payload.dirs.extend(entry_payload.dirs);
        payload.files.extend(entry_payload.files);
        payload.volumes.extend(entry_payload.volumes);
        payload
            .skipped_disk_image_errors
            .extend(entry_payload.skipped_disk_image_errors);
        payload
            .packed_originals
            .extend(entry_payload.packed_originals);
    }
    for entry in archive.entries.iter().filter(|entry| entry.is_folder) {
        payload.dirs.push(entry.name.clone());
    }
    expand_split_vise_payloads(payload)
}

fn payload_from_stuffit_bytes(
    name: &str,
    bytes: &[u8],
    executable_priority: u8,
) -> Result<Payload, String> {
    let archive = super::stuffit_paths::parse(bytes)
        .map_err(|e| format!("Nested StuffIt {name}: failed to parse: {e}"))?;
    payload_from_stuffit_archive(&archive, executable_priority)
}

fn expand_squz_payload_file(
    name: &str,
    data: &[u8],
    file_type: [u8; 4],
    creator: [u8; 4],
    finder_flags: u16,
    executable_priority: u8,
) -> Result<Option<PayloadFile>, String> {
    if file_type != *b"SQUZ" || creator != *b"BrSq" {
        return Ok(None);
    }

    let Some(magic_pos) = data.windows(2).position(|window| window == b"KG") else {
        return Ok(None);
    };
    if magic_pos < 12 || magic_pos + 12 > data.len() {
        return Err(format!("SQUZ {name}: invalid header"));
    }
    let method = [data[magic_pos + 2], data[magic_pos + 3]];

    let mut target_type = [0u8; 4];
    target_type.copy_from_slice(&data[4..8]);
    let mut target_creator = [0u8; 4];
    target_creator.copy_from_slice(&data[8..12]);
    let header_finder_flags = u16::from_be_bytes([data[12], data[13]]);
    let target_finder_flags = if header_finder_flags != 0 {
        header_finder_flags
    } else {
        finder_flags
    };
    let resource_like_file = name.to_ascii_lowercase().ends_with(".rsrc");

    let uncompressed_len = u32::from_be_bytes([
        data[magic_pos + 4],
        data[magic_pos + 5],
        data[magic_pos + 6],
        data[magic_pos + 7],
    ]) as usize;
    let compressed_len = u32::from_be_bytes([
        data[magic_pos + 8],
        data[magic_pos + 9],
        data[magic_pos + 10],
        data[magic_pos + 11],
    ]) as usize;
    let stream_start = magic_pos + 12;
    let stream_end = stream_start
        .checked_add(compressed_len)
        .ok_or_else(|| format!("SQUZ {name}: compressed length overflow"))?;
    if stream_end > data.len() {
        return Err(format!(
            "SQUZ {name}: compressed stream truncated ({} > {})",
            stream_end,
            data.len()
        ));
    }

    let expanded = match method {
        [0x00, 0x00] => {
            if compressed_len != uncompressed_len {
                return Err(format!(
                    "SQUZ {name}: uncompressed stream length mismatch ({compressed_len} != {uncompressed_len})"
                ));
            }
            data[stream_start..stream_end].to_vec()
        }
        [0x03, 0x03] => {
            decode_broderbund_squz_0303_stream(&data[stream_start..stream_end], uncompressed_len)
                .map_err(|err| format!("SQUZ {name}: {err}"))?
        }
        [0x03, 0x04] => {
            decode_broderbund_squz_0304_stream(&data[stream_start..stream_end], uncompressed_len)
                .map_err(|err| format!("SQUZ {name}: {err}"))?
        }
        [0x03, 0x05] => {
            decode_broderbund_squz_0305_stream(&data[stream_start..stream_end], uncompressed_len)
                .map_err(|err| format!("SQUZ {name}: {err}"))?
        }
        _ => {
            if target_type == *b"APPL" {
                return Err(format!(
                    "SQUZ {name}: unsupported KG method {:02X}{:02X}",
                    method[0], method[1]
                ));
            }
            if resource_like_file {
                if crate::runner::trace_load_enabled() {
                    eprintln!(
                        "[LOAD] Mounting SQUZ \"{}\" as empty resource fork: unsupported KG method {:02X}{:02X}",
                        name, method[0], method[1]
                    );
                }
                return Ok(Some(PayloadFile {
                    name: name.to_string(),
                    data: ProcessForkBytes::default(),
                    rsrc: empty_resource_fork_bytes(),
                    file_type: target_type,
                    creator: target_creator,
                    finder_flags: target_finder_flags,
                    executable_priority,
                    created_date: 0,
                    modified_date: 0,
                }));
            }
            if crate::runner::trace_load_enabled() {
                eprintln!(
                    "[LOAD] Leaving SQUZ \"{}\" packed: unsupported KG method {:02X}{:02X}",
                    name, method[0], method[1]
                );
            }
            return Ok(None);
        }
    };
    let expanded_is_rsrc = ResourceFork::parse(&expanded).is_some();
    if target_type == *b"APPL" && !expanded_is_rsrc {
        return Err(format!(
            "SQUZ {name}: decoded application resource fork is invalid"
        ));
    }
    let rsrc = if expanded_is_rsrc {
        expanded.clone()
    } else if resource_like_file {
        if crate::runner::trace_load_enabled() {
            eprintln!(
                "[LOAD] Mounting SQUZ \"{}\" as empty resource fork: decoded payload is not a parseable resource fork",
                name
            );
        }
        empty_resource_fork_bytes()
    } else {
        Vec::new()
    };
    let data = if expanded_is_rsrc || resource_like_file {
        Vec::new()
    } else {
        expanded
    };

    if crate::runner::trace_load_enabled() {
        eprintln!(
            "[LOAD] Expanded SQUZ \"{}\" {} -> {} bytes",
            name, compressed_len, uncompressed_len
        );
    }

    Ok(Some(PayloadFile {
        name: name.to_string(),
        data: data.into(),
        rsrc,
        file_type: target_type,
        creator: target_creator,
        finder_flags: target_finder_flags,
        executable_priority,
        created_date: 0,
        modified_date: 0,
    }))
}

fn decode_broderbund_squz_0303_stream(
    stream: &[u8],
    expected_len: usize,
) -> Result<Vec<u8>, String> {
    const WINDOW_SIZE: usize = 8192;
    const LOOKAHEAD_SIZE: usize = 10;

    decode_broderbund_squz_lzss_stream(
        stream,
        expected_len,
        WINDOW_SIZE,
        LOOKAHEAD_SIZE,
        |first, second| {
            let copy_pos = (((first & 0x1F) as usize) << 8) | second as usize;
            let copy_len = ((first >> 5) as usize) + 3;
            (copy_pos, copy_len)
        },
    )
}

fn decode_broderbund_squz_0304_stream(
    stream: &[u8],
    expected_len: usize,
) -> Result<Vec<u8>, String> {
    const WINDOW_SIZE: usize = 4096;
    const LOOKAHEAD_SIZE: usize = 18;

    decode_broderbund_squz_lzss_stream(
        stream,
        expected_len,
        WINDOW_SIZE,
        LOOKAHEAD_SIZE,
        |first, second| {
            let copy_pos = (((first & 0x0F) as usize) << 8) | second as usize;
            let copy_len = ((first >> 4) as usize) + 3;
            (copy_pos, copy_len)
        },
    )
}

fn decode_broderbund_squz_0305_stream(
    stream: &[u8],
    expected_len: usize,
) -> Result<Vec<u8>, String> {
    const WINDOW_SIZE: usize = 2048;
    const LOOKAHEAD_SIZE: usize = 34;

    decode_broderbund_squz_lzss_stream(
        stream,
        expected_len,
        WINDOW_SIZE,
        LOOKAHEAD_SIZE,
        |first, second| {
            let copy_pos = (((first & 0x07) as usize) << 8) | second as usize;
            let copy_len = ((first >> 3) as usize) + 3;
            (copy_pos, copy_len)
        },
    )
}

fn decode_broderbund_squz_lzss_stream<F>(
    stream: &[u8],
    expected_len: usize,
    window_size: usize,
    lookahead_size: usize,
    decode_ref: F,
) -> Result<Vec<u8>, String>
where
    F: Fn(u8, u8) -> (usize, usize),
{
    let mut window = vec![0u8; window_size];
    let window_mask = window_size - 1;
    let mut write_pos = window_size - lookahead_size;
    let mut out = Vec::with_capacity(expected_len);
    let mut pos = 0usize;

    while pos < stream.len() && out.len() < expected_len {
        let flags = stream[pos];
        pos += 1;

        for bit in 0..8 {
            if out.len() >= expected_len {
                break;
            }

            if (flags & (1 << bit)) != 0 {
                let Some(&byte) = stream.get(pos) else {
                    return Err("literal truncated".to_string());
                };
                pos += 1;
                out.push(byte);
                window[write_pos] = byte;
                write_pos = (write_pos + 1) & window_mask;
            } else {
                if pos + 1 >= stream.len() {
                    return Err("back-reference truncated".to_string());
                }
                let first = stream[pos];
                let second = stream[pos + 1];
                pos += 2;

                let (copy_pos, copy_len) = decode_ref(first, second);
                for i in 0..copy_len {
                    if out.len() >= expected_len {
                        break;
                    }
                    let byte = window[(copy_pos + i) & window_mask];
                    out.push(byte);
                    window[write_pos] = byte;
                    write_pos = (write_pos + 1) & window_mask;
                }
            }
        }
    }

    if out.len() != expected_len {
        return Err(format!(
            "decoded {} bytes, expected {}",
            out.len(),
            expected_len
        ));
    }

    Ok(out)
}

fn empty_resource_fork_bytes() -> Vec<u8> {
    let data_offset = 16u32;
    let data_length = 0u32;
    let map_offset = 16u32;
    let map_length = 32u32;

    let mut bytes = vec![0u8; (map_offset + map_length) as usize];
    let mut header = [0u8; 16];
    header[0..4].copy_from_slice(&data_offset.to_be_bytes());
    header[4..8].copy_from_slice(&map_offset.to_be_bytes());
    header[8..12].copy_from_slice(&data_length.to_be_bytes());
    header[12..16].copy_from_slice(&map_length.to_be_bytes());
    bytes[0..16].copy_from_slice(&header);

    let map_start = map_offset as usize;
    bytes[map_start..map_start + 16].copy_from_slice(&header);
    bytes[map_start + 24..map_start + 26].copy_from_slice(&30u16.to_be_bytes());
    bytes[map_start + 26..map_start + 28].copy_from_slice(&32u16.to_be_bytes());
    bytes[map_start + 28..map_start + 30].copy_from_slice(&0xFFFFu16.to_be_bytes());

    bytes
}

fn payload_from_forks(
    name: &str,
    data: impl Into<ProcessForkBytes>,
    rsrc: Vec<u8>,
    file_type: [u8; 4],
    creator: [u8; 4],
    finder_flags: u16,
    executable_priority: u8,
) -> Result<Payload, String> {
    let data = data.into();
    // An archive this loader cannot expand may be unrelated to the application.
    let mut skipped_disk_image_errors = Vec::new();
    if is_stuffit_archive(&data) {
        if crate::runner::trace_load_enabled() {
            eprintln!("[LOAD] Extracting nested StuffIt archive from data fork \"{name}\"");
        }
        match payload_from_stuffit_bytes(name, &data, executable_priority) {
            Ok(payload) => return Ok(payload),
            // A header that fails to parse is an error; contents that fail to
            // decompress (encrypted archives) leave the archive as a plain file.
            Err(err) if err.contains(": failed to parse: ") => return Err(err),
            Err(err) => skipped_disk_image_errors.push(format!("Nested StuffIt {name}: {err}")),
        }
    }

    if is_stuffit_archive(&rsrc) {
        if crate::runner::trace_load_enabled() {
            eprintln!("[LOAD] Extracting nested StuffIt archive from resource fork \"{name}\"");
        }
        match payload_from_stuffit_bytes(name, &rsrc, executable_priority) {
            Ok(payload) => return Ok(payload),
            // A header that fails to parse is an error; contents that fail to
            // decompress (encrypted archives) leave the archive as a plain file.
            Err(err) if err.contains(": failed to parse: ") => return Err(err),
            Err(err) => skipped_disk_image_errors.push(format!("Nested StuffIt {name}: {err}")),
        }
    }

    let compact_pro =
        crate::game::smaller_installer::expand_compact_pro(&data).unwrap_or_else(|err| {
            skipped_disk_image_errors.push(format!("Compact Pro archive {name}: {err}"));
            None
        });
    if let Some(files) = compact_pro {
        let mut payload = Payload {
            dirs: vec![name.to_string()],
            files: Vec::new(),
            volumes: Vec::new(),
            installer_roots: Vec::new(),
            skipped_disk_image_errors: Vec::new(),
            packed_originals: Vec::new(),
        };
        for file in files {
            let embedded = payload_from_forks(
                &format!("{name}/{}", file.name),
                file.data,
                file.rsrc,
                file.file_type,
                file.creator,
                file.finder_flags,
                executable_priority,
            )?;
            merge_payload(&mut payload, embedded);
        }
        return Ok(payload);
    }

    if let Some(payload) = expand_installer_maker_payload(name, &data, executable_priority)? {
        return Ok(payload);
    }

    if file_type == *b"APPL" {
        let smaller_installer = crate::game::smaller_installer::expand(&data, &rsrc)
            .unwrap_or_else(|err| {
                skipped_disk_image_errors.push(format!("Smaller Installer {name}: {err}"));
                None
            });
        if let Some(files) = smaller_installer {
            let mut payload = Payload {
                dirs: vec![name.to_string()],
                files: Vec::new(),
                volumes: Vec::new(),
                installer_roots: vec![name.to_string()],
                skipped_disk_image_errors: Vec::new(),
                packed_originals: Vec::new(),
            };
            for file in files {
                let embedded_name = format!("{name}/{}", file.name);
                let embedded = payload_from_forks(
                    &embedded_name,
                    file.data,
                    file.rsrc,
                    file.file_type,
                    file.creator,
                    file.finder_flags,
                    executable_priority,
                )?;
                merge_payload(&mut payload, embedded);
            }
            return Ok(payload);
        }
    }

    if let Some(parsed) = crate::game::vise::parse_vise(&data) {
        match parsed {
            Ok(_) => match expand_vise_payload(name, &data, executable_priority, &[]) {
                Ok(Some(payload)) => return Ok(payload),
                Ok(None) => {}
                Err(error) => {
                    if crate::runner::trace_load_enabled() {
                        eprintln!(
                        "[LOAD] Preserving Installer VISE payload \"{}\" for possible continuation: {}",
                        name, error
                    );
                    }
                }
            },
            Err(error) => {
                if crate::runner::trace_load_enabled() {
                    eprintln!(
                        "[LOAD] Preserving unexpanded Installer VISE payload \"{}\": {}",
                        name, error
                    );
                }
            }
        }
    }

    if let Some(file) = expand_squz_payload_file(
        name,
        &data,
        file_type,
        creator,
        finder_flags,
        executable_priority,
    )? {
        return Ok(Payload {
            dirs: Vec::new(),
            files: vec![file],
            volumes: Vec::new(),
            installer_roots: Vec::new(),
            skipped_disk_image_errors: Vec::new(),
            packed_originals: vec![PayloadFile {
                name: name.to_string(),
                data,
                rsrc,
                file_type,
                creator,
                finder_flags,
                executable_priority,
                created_date: 0,
                modified_date: 0,
            }],
        });
    }

    match crate::disk_image::extract_forked_image(&data, &rsrc) {
        Ok(Some(image)) => {
            if crate::runner::trace_load_enabled() {
                eprintln!(
                    "[LOAD] Extracting HFS disk image \"{}\" from data fork: volume \"{}\", {} files",
                    name,
                    image.volume_name,
                    image.files.len()
                );
            }
            return payload_from_disk_image(image, executable_priority);
        }
        Ok(None) => {}
        Err(err) => {
            let err = format!("Disk image {name} data fork: {err}");
            if crate::runner::trace_load_enabled() {
                eprintln!("[LOAD] Skipping nested disk image: {err}");
            }
            skipped_disk_image_errors.push(err);
        }
    }

    match crate::disk_image::extract_dc42_or_hfs(&rsrc) {
        Ok(Some(image)) => {
            if crate::runner::trace_load_enabled() {
                eprintln!(
                    "[LOAD] Extracting HFS disk image \"{}\" from resource fork: volume \"{}\", {} files",
                    name,
                    image.volume_name,
                    image.files.len()
                );
            }
            return payload_from_disk_image(image, executable_priority);
        }
        Ok(None) => {}
        Err(err) => {
            let err = format!("Disk image {name} resource fork: {err}");
            if crate::runner::trace_load_enabled() {
                eprintln!("[LOAD] Skipping nested disk image: {err}");
            }
            skipped_disk_image_errors.push(err);
        }
    }

    Ok(Payload {
        dirs: Vec::new(),
        files: vec![PayloadFile {
            name: name.to_string(),
            data,
            rsrc,
            file_type,
            creator,
            finder_flags,
            executable_priority,
            created_date: 0,
            modified_date: 0,
        }],
        volumes: Vec::new(),
        installer_roots: Vec::new(),
        skipped_disk_image_errors,
        packed_originals: Vec::new(),
    })
}

fn expand_installer_maker_payload(
    name: &str,
    data: &[u8],
    executable_priority: u8,
) -> Result<Option<Payload>, String> {
    let Some(container) = crate::game::installer_maker::parse_installer_maker(data) else {
        return Ok(None);
    };

    if crate::runner::trace_load_enabled() {
        eprintln!(
            "[LOAD] Extracting InstallerMaker payload from \"{}\": {} files",
            name,
            container.entries.len()
        );
    }

    let mut payload = Payload {
        dirs: vec![name.to_string()],
        files: Vec::new(),
        volumes: Vec::new(),
        installer_roots: vec![name.to_string()],
        skipped_disk_image_errors: Vec::new(),
        packed_originals: Vec::new(),
    };
    // Installer component variants can have the same HFS path. Retain each
    // original fork under a separate parent instead of overwriting one in VFS.
    // This preserves alternatives; it does not guess installer conditions.
    let key = |path: &str| {
        crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(path).to_ascii_lowercase()
    };
    let mut counts = std::collections::HashMap::new();
    for entry in &container.entries {
        *counts.entry(key(&entry.name)).or_insert(0usize) += 1;
    }
    let roots: std::collections::HashSet<_> = counts
        .keys()
        .filter_map(|path| path.split('/').next())
        .collect();
    let mut variants = "Installer Variants".to_string();
    let mut suffix = 2;
    while roots.contains(key(&variants).as_str()) {
        variants = format!("Installer Variants ({suffix})");
        suffix += 1;
    }
    let check_crc = data.starts_with(b"STi2");
    for (index, entry) in container.entries.into_iter().enumerate() {
        let relative_name = if counts[&key(&entry.name)] > 1 {
            format!("{variants}/{}/{name}", index + 1, name = entry.name)
        } else {
            entry.name.clone()
        };
        let rsrc = decode_installer_fork(
            name,
            &entry.name,
            "resource",
            entry.rsrc_method,
            entry.rsrc_packed,
            entry.rsrc_unpacked_len,
        )?;
        let data = decode_installer_fork(
            name,
            &entry.name,
            "data",
            entry.data_method,
            entry.data_packed,
            entry.data_unpacked_len,
        )?;
        if check_crc {
            for (fork, bytes, expected) in [
                ("resource", rsrc.as_slice(), entry.rsrc_crc16),
                ("data", data.as_slice(), entry.data_crc16),
            ] {
                crate::game::installer_maker::validate_installer_fork_crc(bytes, expected)
                    .map_err(|error| {
                        format!("InstallerMaker {name}/{} {fork} fork: {error}", entry.name)
                    })?;
            }
        }
        let embedded_name = format!("{name}/{relative_name}");
        if crate::runner::trace_load_enabled() {
            eprintln!(
                "[LOAD] Expanded InstallerMaker \"{}\" data={} rsrc={}",
                embedded_name,
                data.len(),
                rsrc.len()
            );
        }
        let vise_fallback = data
            .starts_with(b"SVCT")
            .then(|| (data.clone(), rsrc.clone()));
        let entry_payload = match payload_from_forks(
            &embedded_name,
            data,
            rsrc,
            entry.file_type,
            entry.creator,
            entry.finder_flags,
            executable_priority,
        ) {
            Ok(entry_payload) => entry_payload,
            Err(error) if vise_fallback.is_some() => {
                if crate::runner::trace_load_enabled() {
                    eprintln!(
                        "[LOAD] Preserving unexpanded nested Installer VISE \"{}\": {}",
                        embedded_name, error
                    );
                }
                let (data, rsrc) = vise_fallback.unwrap();
                Payload {
                    dirs: Vec::new(),
                    files: vec![PayloadFile {
                        name: embedded_name,
                        data: data.into(),
                        rsrc,
                        file_type: entry.file_type,
                        creator: entry.creator,
                        finder_flags: entry.finder_flags,
                        executable_priority,
                        created_date: 0,
                        modified_date: 0,
                    }],
                    volumes: Vec::new(),
                    installer_roots: Vec::new(),
                    skipped_disk_image_errors: Vec::new(),
                    packed_originals: Vec::new(),
                }
            }
            Err(error) => return Err(error),
        };
        payload
            .installer_roots
            .extend(entry_payload.installer_roots);
        payload.dirs.extend(entry_payload.dirs);
        payload.files.extend(entry_payload.files);
        payload.volumes.extend(entry_payload.volumes);
        payload
            .skipped_disk_image_errors
            .extend(entry_payload.skipped_disk_image_errors);
        payload
            .packed_originals
            .extend(entry_payload.packed_originals);
    }

    Ok(Some(payload))
}

/// Where an installer's per-language folder lands in the shared application tree.
/// The folder mirrors the application folder: its files sit beside the
/// application and its `RSRC` folder merges into the application's.
// Only the US locale is handled, inferred from the catalog layout rather than the installer's actions.
fn vise_locale_overlay_path(path: &str) -> Option<String> {
    let rest = path.strip_prefix("US/")?;
    Some(format!("Universal/App/{rest}"))
}

fn apply_vise_locale_overlay(entries: &mut Vec<crate::game::vise::ViseEntry<'_>>) {
    if entries
        .iter()
        .any(|entry| entry.path.starts_with("Universal/App/RSRC/"))
    {
        let overlaid = entries
            .iter()
            .filter_map(|entry| vise_locale_overlay_path(&entry.path))
            .collect::<std::collections::HashSet<_>>();
        entries.retain(|entry| !overlaid.contains(&entry.path));
        for entry in entries.iter_mut() {
            if let Some(path) = vise_locale_overlay_path(&entry.path) {
                entry.path = path;
            }
        }
    }
}

fn expand_vise_payload(
    name: &str,
    data: &[u8],
    executable_priority: u8,
    source_files: &[PayloadFile],
) -> Result<Option<Payload>, String> {
    let Some(parsed) = crate::game::vise::parse_vise(data) else {
        return Ok(None);
    };
    let archive = parsed.map_err(|error| format!("Installer VISE {name}: {error}"))?;

    if crate::runner::trace_load_enabled() {
        eprintln!(
            "[LOAD] Extracting Installer VISE payload from \"{}\": {} files",
            name,
            archive.entries.len()
        );
    }

    let mut required_by_stream = std::collections::HashMap::<(usize, usize), usize>::new();
    let mut packed_by_stream = std::collections::HashMap::<(usize, usize), &[u8]>::new();
    for entry in &archive.entries {
        if entry.external {
            continue;
        }
        for (packed_offset, packed, unpacked_offset, unpacked_len) in [
            (
                entry.data_packed_offset,
                entry.data_packed,
                entry.data_unpacked_offset,
                entry.data_unpacked_len,
            ),
            (
                entry.rsrc_packed_offset,
                entry.rsrc_packed,
                entry.rsrc_unpacked_offset,
                entry.rsrc_unpacked_len,
            ),
        ] {
            if unpacked_len == 0 || packed.is_empty() {
                continue;
            }
            let required_len = unpacked_offset.checked_add(unpacked_len).ok_or_else(|| {
                format!(
                    "Installer VISE {name}/{} unpacked fork range overflow",
                    entry.path
                )
            })?;
            let key = (packed_offset, packed.len());
            required_by_stream
                .entry(key)
                .and_modify(|current| *current = (*current).max(required_len))
                .or_insert(required_len);
            packed_by_stream.entry(key).or_insert(packed);
        }
    }
    let mut decoded_by_stream = std::collections::HashMap::new();
    for (key, required_len) in required_by_stream {
        let packed = packed_by_stream
            .get(&key)
            .ok_or_else(|| format!("Installer VISE {name}: missing packed stream {key:?}"))?;
        let decoded = crate::game::vise::decode_vise_fork(packed, required_len)
            .map_err(|error| format!("Installer VISE {name} stream at 0x{:X}: {error}", key.0))?;
        decoded_by_stream.insert(key, decoded);
    }

    let mut payload = Payload {
        dirs: std::iter::once(name.to_string())
            .chain(
                archive
                    .dirs
                    .into_iter()
                    .map(|directory| format!("{name}/{directory}")),
            )
            .collect(),
        files: Vec::new(),
        volumes: Vec::new(),
        installer_roots: vec![name.to_string()],
        skipped_disk_image_errors: Vec::new(),
        packed_originals: Vec::new(),
    };
    let mut entries = archive.entries;
    apply_vise_locale_overlay(&mut entries);
    for entry in entries {
        let extract_fork = |packed_offset: usize,
                            packed: &[u8],
                            unpacked_offset: usize,
                            unpacked_len: usize,
                            fork_name: &str|
         -> Result<Vec<u8>, String> {
            if unpacked_len == 0 {
                return Ok(Vec::new());
            }
            let key = (packed_offset, packed.len());
            let decoded = decoded_by_stream.get(&key).ok_or_else(|| {
                format!(
                    "Installer VISE {name}/{} {fork_name} fork: missing decoded stream",
                    entry.path
                )
            })?;
            let end = unpacked_offset.checked_add(unpacked_len).ok_or_else(|| {
                format!(
                    "Installer VISE {name}/{} {fork_name} fork range overflow",
                    entry.path
                )
            })?;
            decoded
                .get(unpacked_offset..end)
                .map(<[u8]>::to_vec)
                .ok_or_else(|| {
                    format!(
                        "Installer VISE {name}/{} {fork_name} fork range {}..{} exceeds decoded stream {}",
                        entry.path,
                        unpacked_offset,
                        end,
                        decoded.len()
                    )
                })
        };
        let (data, rsrc) = if entry.external {
            let source = find_external_vise_file(name, &entry, source_files)?;
            (source.data.clone(), source.rsrc.clone())
        } else {
            let data = extract_fork(
                entry.data_packed_offset,
                entry.data_packed,
                entry.data_unpacked_offset,
                entry.data_unpacked_len,
                "data",
            )?;
            let rsrc = extract_fork(
                entry.rsrc_packed_offset,
                entry.rsrc_packed,
                entry.rsrc_unpacked_offset,
                entry.rsrc_unpacked_len,
                "resource",
            )?;
            (data.into(), rsrc)
        };
        let embedded_name = format!("{name}/{}", entry.path);
        if crate::runner::trace_load_enabled() {
            eprintln!(
                "[LOAD] Expanded Installer VISE \"{}\" data={} rsrc={}",
                embedded_name,
                data.len(),
                rsrc.len()
            );
        }
        let entry_payload = payload_from_forks(
            &embedded_name,
            data,
            rsrc,
            entry.file_type,
            entry.creator,
            0,
            executable_priority,
        )?;
        payload
            .installer_roots
            .extend(entry_payload.installer_roots);
        payload.dirs.extend(entry_payload.dirs);
        payload.files.extend(entry_payload.files);
        payload.volumes.extend(entry_payload.volumes);
        payload
            .skipped_disk_image_errors
            .extend(entry_payload.skipped_disk_image_errors);
        payload
            .packed_originals
            .extend(entry_payload.packed_originals);
    }

    Ok(Some(payload))
}

fn find_external_vise_file<'a>(
    installer_name: &str,
    entry: &crate::game::vise::ViseEntry<'_>,
    source_files: &'a [PayloadFile],
) -> Result<&'a PayloadFile, String> {
    let parent = installer_name
        .rsplit_once('/')
        .map_or("", |(parent, _)| parent);
    let leaf = entry.path.rsplit('/').next().unwrap_or(&entry.path);
    let expected = if parent.is_empty() {
        leaf.to_string()
    } else {
        format!("{parent}/{leaf}")
    };
    let mut matching = source_files
        .iter()
        .filter(|file| file.name.eq_ignore_ascii_case(&expected));
    let Some(file) = matching.next() else {
        return Err(format!(
            "Installer VISE {installer_name}: missing external file {expected}"
        ));
    };
    if matching.next().is_some() {
        return Err(format!(
            "Installer VISE {installer_name}: ambiguous external file {expected}"
        ));
    }
    if file.data.len() != entry.data_unpacked_len
        || file.rsrc.len() != entry.rsrc_unpacked_len
        || file.file_type != entry.file_type
        || file.creator != entry.creator
    {
        return Err(format!("Installer VISE {installer_name}: external file {expected} does not match catalog metadata"));
    }
    Ok(file)
}

fn expand_split_vise_payloads(mut payload: Payload) -> Result<Payload, String> {
    loop {
        let mut resolved = None;

        'sources: for source_index in 0..payload.files.len() {
            let source = &payload.files[source_index];
            if crate::game::vise::parse_vise(&source.data).is_none()
                || crate::game::vise::continuation_bytes(&source.data).is_some()
            {
                continue;
            }

            let source_name = source.name.clone();
            let executable_priority = source.executable_priority;
            if let Ok(Some(expanded)) = expand_vise_payload(
                &source_name,
                &source.data,
                executable_priority,
                &payload.files,
            ) {
                resolved = Some((source_index, Vec::new(), expanded, source_name));
                break;
            }

            // Multi-disk VISE installers store the catalog in the first file
            // and continue its logical byte stream in VIS* data files on
            // later disks. Join those segments in archive order before
            // parsing so multi-volume installers can be opened directly.
            let mut continuation_indices = Vec::new();
            for (index, file) in payload.files.iter().enumerate().skip(source_index + 1) {
                if (file.file_type[..3] != *b"VIS" && file.creator[..3] != *b"VIS")
                    || crate::game::vise::continuation_bytes(&file.data).is_none()
                {
                    continue;
                }
                continuation_indices.push(index);
                let continuation_data = continuation_indices
                    .iter()
                    .map(|&index| payload.files[index].data.as_slice())
                    .collect::<Vec<_>>();
                let Ok(joined) = crate::game::vise::join_segments(
                    &payload.files[source_index].data,
                    &continuation_data,
                ) else {
                    continue;
                };
                let Ok(Some(expanded)) =
                    expand_vise_payload(&source_name, &joined, executable_priority, &payload.files)
                else {
                    continue;
                };
                resolved = Some((source_index, continuation_indices, expanded, source_name));
                break 'sources;
            }
        }

        let Some((source_index, continuation_indices, expanded, source_name)) = resolved else {
            break;
        };
        if crate::runner::trace_load_enabled() && !continuation_indices.is_empty() {
            eprintln!(
                "[LOAD] Joined {} Installer VISE continuation file(s) for \"{}\"",
                continuation_indices.len(),
                source_name
            );
        }

        let mut remove = vec![false; payload.files.len()];
        remove[source_index] = true;
        for index in continuation_indices {
            remove[index] = true;
        }
        payload.files = payload
            .files
            .into_iter()
            .enumerate()
            .filter_map(|(index, file)| (!remove[index]).then_some(file))
            .collect();
        payload.installer_roots.extend(expanded.installer_roots);
        payload.dirs.extend(expanded.dirs);
        payload.files.extend(expanded.files);
        payload.volumes.extend(expanded.volumes);
        payload
            .skipped_disk_image_errors
            .extend(expanded.skipped_disk_image_errors);
        payload.packed_originals.extend(expanded.packed_originals);
    }

    Ok(payload)
}

fn decode_installer_fork(
    container_name: &str,
    entry_name: &str,
    fork_name: &str,
    method: u8,
    packed: &[u8],
    unpacked_len: usize,
) -> Result<Vec<u8>, String> {
    crate::game::installer_maker::decode_installer_fork(method, packed, unpacked_len)
        .map(std::borrow::Cow::into_owned)
        .map_err(|error| {
            format!("InstallerMaker {container_name}/{entry_name} {fork_name} fork: {error}")
        })
}

fn payload_from_disk_image(
    image: crate::disk_image::DiskImageContents,
    executable_priority: u8,
) -> Result<Payload, String> {
    let shared = std::iter::repeat_with(|| None)
        .take(image.files.len())
        .collect();
    payload_from_disk_image_with_shared_data(image, shared, executable_priority)
}

/// As [`payload_from_disk_image`], taking each file's data fork from the
/// matching entry of `shared_data` where one is given.
fn payload_from_disk_image_with_shared_data(
    image: crate::disk_image::DiskImageContents,
    shared_data: Vec<Option<SharedImageRange>>,
    executable_priority: u8,
) -> Result<Payload, String> {
    let crate::disk_image::DiskImageContents {
        volume_name,
        volume_info,
        dirs,
        files,
    } = image;
    let mut payload = Payload {
        dirs,
        files: Vec::new(),
        volumes: vec![(volume_name, volume_info)],
        installer_roots: Vec::new(),
        skipped_disk_image_errors: Vec::new(),
        packed_originals: Vec::new(),
    };
    for (file, shared) in files.into_iter().zip(shared_data) {
        let data = shared.map_or_else(
            || ProcessForkBytes::from(file.data),
            ProcessForkBytes::from,
        );
        let mut file_payload = payload_from_forks(
            &file.path,
            data,
            file.rsrc,
            file.file_type,
            file.creator,
            file.finder_flags,
            executable_priority,
        )?;
        // Keep the catalog dates on the file itself, and on its packed
        // original where one is kept for installers; files expanded from it
        // are new and get their own.
        for entry in file_payload
            .files
            .iter_mut()
            .chain(file_payload.packed_originals.iter_mut())
            .filter(|entry| entry.name == file.path)
        {
            entry.created_date = file.created_date;
            entry.modified_date = file.modified_date;
        }
        payload.installer_roots.extend(file_payload.installer_roots);
        payload.dirs.extend(file_payload.dirs);
        payload.files.extend(file_payload.files);
        payload.volumes.extend(file_payload.volumes);
        payload
            .skipped_disk_image_errors
            .extend(file_payload.skipped_disk_image_errors);
        payload
            .packed_originals
            .extend(file_payload.packed_originals);
    }
    Ok(payload)
}

/// Automatic installer expansion models an installation onto the boot volume,
/// not files written back onto its source disk. Keep source images immutable:
/// File Manager mutations there must still return wPrErr (Inside Macintosh:
/// Files, pp. 2-127 and 2-144). Ordinary archives already on the boot volume
/// retain their paths, including paths used by existing saved games.
fn place_installer_outputs_on_boot_volume(payload: &mut Payload, destination: &str) {
    use crate::trap::dispatch::TrapDispatcher;

    let roots: Vec<_> = std::mem::take(&mut payload.installer_roots)
        .into_iter()
        .map(|root| TrapDispatcher::normalize_vfs_path(&root))
        .filter(|root| {
            payload.volumes.iter().any(|(volume, _)| {
                vfs_path_matches_remove(root, &TrapDispatcher::normalize_vfs_path(volume))
            })
        })
        .collect();
    if roots.is_empty() {
        return;
    }
    for path in payload
        .dirs
        .iter_mut()
        .chain(payload.files.iter_mut().map(|file| &mut file.name))
    {
        let normalized = TrapDispatcher::normalize_vfs_path(path);
        if roots
            .iter()
            .any(|root| vfs_path_matches_remove(&normalized, root))
        {
            *path = format!("{destination}/{normalized}");
        }
    }
}

/// Apple's Installer application ('APPL', creator 'bbkr').
fn is_apple_installer(file: &PayloadFile) -> bool {
    file.file_type == *b"APPL" && file.creator == *b"bbkr"
}

/// When the executable that will launch is Apple's Installer, it reads its
/// media itself, so every file the load expanded goes back to its packed
/// original, including files no complete manifest staged (for example, one
/// floppy of a set). Otherwise the expanded files stay for direct launches.
/// `launching` is the payload file the executable selection chose.
fn keep_media_packed_for_installer(payload: &mut Payload, launching: Option<&str>) {
    let packed_originals = std::mem::take(&mut payload.packed_originals);
    let launches_installer = launching.is_some_and(|launching| {
        payload
            .files
            .iter()
            .any(|file| file.name == launching && is_apple_installer(file))
    });
    if !launches_installer {
        return;
    }
    for original in packed_originals {
        if let Some(file) = payload
            .files
            .iter_mut()
            .find(|file| file.name == original.name)
        {
            *file = original;
        }
    }
}

/// The top-level boot-volume directory that installer output goes to: the
/// first unused of "Installed Applications", "Installed Applications (2)", …
/// Chosen deterministically, so loading the same archive restores the same
/// paths, and never merged with the payload's own media.
fn installer_output_directory(payload: &Payload) -> String {
    use crate::trap::dispatch::TrapDispatcher;

    let occupied: Vec<_> = payload
        .dirs
        .iter()
        .chain(payload.files.iter().map(|file| &file.name))
        .chain(payload.volumes.iter().map(|(name, _)| name))
        .map(|path| TrapDispatcher::normalize_vfs_path(path))
        .collect();
    let mut destination = "Installed Applications".to_string();
    let mut suffix = 2;
    while occupied
        .iter()
        .any(|path| vfs_path_matches_remove(path, &destination))
    {
        destination = format!("Installed Applications ({suffix})");
        suffix += 1;
    }
    destination
}

/// Classic Installer scripts of type `bbkr` list Pascal paths for files copied
/// from several source disks. Stage those files together on the boot volume so
/// relative opens from the installed application resolve as they do on a Mac.
/// Only accept a complete, unambiguous manifest with an application entry.
fn stage_bbkr_installer_files(payload: &mut Payload, output_directory: &str) {
    let mut staged_files = Vec::new();
    let mut staged_dirs = Vec::new();
    let mut staged_sources = Vec::new();
    for manifest in payload
        .files
        .iter()
        .filter(|file| file.file_type == *b"bbkr")
    {
        let mut destinations = Vec::new();
        for offset in 0..manifest.rsrc.len() {
            let len = manifest.rsrc[offset] as usize;
            if len < 3 || offset + 1 + len > manifest.rsrc.len() {
                continue;
            }
            let text = &manifest.rsrc[offset + 1..offset + 1 + len];
            if text.first() != Some(&b':')
                || text.iter().filter(|&&byte| byte == b':').count() < 2
                || !text
                    .iter()
                    .all(|&byte| byte.is_ascii_graphic() || byte == b' ')
            {
                continue;
            }
            let Some(components) = std::str::from_utf8(text).ok().map(|text| {
                text.split(':')
                    .filter(|component| !component.is_empty())
                    .collect::<Vec<_>>()
            }) else {
                continue;
            };
            if components.len() < 2
                || components.iter().any(|component| {
                    *component == "."
                        || *component == ".."
                        || component.contains('/')
                        || component.contains('\\')
                })
            {
                continue;
            }
            let destination = components.join("/");
            if !destinations.contains(&destination) {
                destinations.push(destination);
            }
        }
        if destinations.len() < 3 {
            continue;
        }

        let Some((install_volume, install_root)) = destinations.iter().find_map(|destination| {
            let (root, name) = destination.split_once('/')?;
            if name.contains('/') {
                return None;
            }
            payload.files.iter().find_map(|file| {
                if file.file_type == *b"APPL" && file.name.rsplit('/').next() == Some(name) {
                    file.name
                        .split('/')
                        .next()
                        .map(|volume| (volume.to_owned(), root.to_owned()))
                } else {
                    None
                }
            })
        }) else {
            continue;
        };
        if !payload
            .volumes
            .iter()
            .any(|(volume, _)| volume.eq_ignore_ascii_case(&install_volume))
        {
            continue;
        }

        let mut installed = Vec::new();
        let mut sources = Vec::new();
        let mut complete = true;
        for destination in destinations
            .iter()
            .filter(|destination| destination.split('/').next() == Some(install_root.as_str()))
        {
            let Some(name) = destination.rsplit('/').next() else {
                continue;
            };
            let matches = payload
                .files
                .iter()
                .filter(|file| file.name.rsplit('/').next() == Some(name))
                .collect::<Vec<_>>();
            if matches.len() != 1 {
                complete = false;
                break;
            }
            sources.push(matches[0].name.clone());
            let mut file = matches[0].clone();
            // Staged copies go straight to the boot volume. The source
            // media keep their own files and folders where they are.
            file.name = crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(&format!(
                "{output_directory}/{install_volume}/{destination}"
            ));
            file.executable_priority = file.executable_priority.saturating_add(1);
            installed.push(file);
        }
        if !complete || installed.len() < 3 {
            continue;
        }
        // Folders come only from an accepted manifest's files, so a rejected
        // manifest leaves nothing on the boot volume.
        for file in &installed {
            let mut parent = file.name.as_str();
            while let Some((dir, _)) = parent.rsplit_once('/') {
                if !staged_dirs.iter().any(|staged: &String| staged == dir) {
                    staged_dirs.push(dir.to_string());
                }
                parent = dir;
            }
        }
        if crate::runner::trace_load_enabled() {
            eprintln!(
                "[LOAD] Staging {} installer files from {} on boot volume",
                installed.len(),
                manifest.name
            );
        }
        staged_files.extend(installed);
        staged_sources.extend(sources);
    }
    // The staged copies are expanded for the installed application. The media
    // keeps each staged file as it is on its disk, so a real Installer run
    // from that media finds its 'SQUZ' files packed and expands them itself.
    for file in payload
        .files
        .iter_mut()
        .filter(|file| staged_sources.contains(&file.name))
    {
        if let Some(original) = payload
            .packed_originals
            .iter()
            .find(|original| original.name == file.name)
        {
            *file = original.clone();
        }
    }
    payload
        .packed_originals
        .retain(|original| !staged_sources.contains(&original.name));
    payload.dirs.extend(staged_dirs);
    payload.files.extend(staged_files);
}

/// The payload file the executable selection below will choose, with the
/// same preferences (the runner's preferred path first, then
/// `SYSTEMLESS_LOAD_EXECUTABLE`).
fn selected_payload_executable(runner: &FixtureRunner, payload: &Payload) -> Option<String> {
    let mut selected = None;
    for file in &payload.files {
        maybe_select_executable_with_preference(
            &mut selected,
            &file.name,
            &file.data,
            &file.rsrc,
            file.file_type == *b"APPL",
            file.data.len(),
            file.creator,
            file.executable_priority,
            runner.prefers_powerpc_executables() || prefer_powerpc(),
            runner.preferred_executable_path(),
        );
    }
    selected.map(|candidate: ExecutableCandidate| candidate.name)
}

fn insert_payload_into_vfs(
    runner: &mut FixtureRunner,
    mut payload: Payload,
    executable_entry: &mut Option<ExecutableCandidate>,
) {
    let output_directory = installer_output_directory(&payload);
    stage_bbkr_installer_files(&mut payload, &output_directory);
    place_installer_outputs_on_boot_volume(&mut payload, &output_directory);
    let launching = selected_payload_executable(runner, &payload);
    keep_media_packed_for_installer(&mut payload, launching.as_deref());
    for dir in payload.dirs {
        let normalized = crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(&dir);
        runner.dispatcher_mut().ensure_vfs_directory(&normalized);
    }

    for (volume, info) in payload.volumes {
        runner.dispatcher_mut().mount_vfs_volume(
            &volume,
            info.attributes,
            info.file_count,
            info.allocation_block_count,
            info.allocation_block_size,
            info.clump_size,
            info.free_blocks,
            info.bitmap_start,
            info.allocation_pointer,
            info.allocation_start,
            info.next_catalog_id,
            info.created_date,
            info.modified_date,
        );
    }

    for file in payload.files {
        let data_len = file.data.len();
        let is_appl = file.file_type == *b"APPL";
        if maybe_select_executable_with_preference(
            executable_entry,
            &file.name,
            &file.data,
            &file.rsrc,
            is_appl,
            data_len,
            file.creator,
            file.executable_priority,
            runner.prefers_powerpc_executables() || prefer_powerpc(),
            runner.preferred_executable_path(),
        ) {
            runner.record_executable_candidate(&file.name);
        }
        insert_forks_into_vfs(
            runner,
            &file.name,
            file.data,
            file.rsrc,
            file.file_type,
            file.creator,
            file.finder_flags,
        );
        // Most sources record no dates; skip publishing the metadata again.
        if file.created_date != 0 || file.modified_date != 0 {
            runner.dispatcher_mut().set_vfs_entry_dates(
                &file.name,
                file.created_date,
                file.modified_date,
            );
        }
    }
}

/// Load the exact VFS application requested by the Process Manager, using the
/// same architecture and CFM setup as initial archive launch.
pub(crate) fn load_application_from_vfs(
    runner: &mut FixtureRunner,
    path: &str,
    prefer_powerpc: bool,
) -> Result<LoadedApp, String> {
    let (path, resource) = runner
        .dispatcher()
        .vfs_rsrc
        .iter()
        .find(|(candidate, _)| candidate.eq_ignore_ascii_case(path))
        .ok_or_else(|| format!("No resource fork for launched application {path:?}"))?;
    let data = runner
        .dispatcher()
        .vfs
        .get(path)
        .unwrap_or(&[]);
    let kind = classify_executable_with_preference(data, resource, true, prefer_powerpc)
        .ok_or_else(|| format!("No executable application in {path:?}"))?;
    let executable = ExecutableCandidate {
        name: path.to_owned(),
        vfs_key: path.to_owned(),
        kind,
        is_appl: true,
        has_data_fork: !data.is_empty(),
        score: 0,
        priority: 0,
        creator: *b"????",
        is_installer: false,
        is_documentation: false,
        is_demo: false,
        version: None,
    };
    load_selected_executable(runner, &executable)
}

fn load_selected_executable(
    runner: &mut FixtureRunner,
    executable: &ExecutableCandidate,
) -> Result<LoadedApp, String> {
    if let Some(expected) = runner.preferred_executable_path() {
        if executable.name != expected {
            return Err(format!(
                "Preferred executable not found in archive: {expected}"
            ));
        }
    }
    runner.record_launch_media_files();
    if executable.is_installer {
        runner.arm_installer_handoff();
    }
    runner
        .dispatcher_mut()
        .set_launched_app_path(&executable.name);

    let rsrc = runner
        .dispatcher()
        .vfs_rsrc
        .get(&executable.vfs_key)
        .map(<[u8]>::to_vec)
        .ok_or_else(|| {
            format!(
                "Selected executable resource fork missing: {}",
                executable.name
            )
        })?;
    match executable.kind {
        ExecutableKind::Classic68k => {
            let fork = ResourceFork::parse(&rsrc).ok_or("Failed to parse resource fork")?;
            let app = runner
                .load_app(&fork)
                .ok_or_else(|| "Failed to load app".to_string())?;
            if let Some(cfrg) = fork
                .get(*b"cfrg", 0)
                .and_then(|resource| parse_cfrg_resource(&resource.data))
            {
                if let Some((fragment, range)) = select_powerpc_application_fragment(
                    &cfrg,
                    runner
                        .dispatcher()
                        .vfs
                        .get(&executable.vfs_key)
                        .map_or(0, <[u8]>::len),
                ) {
                    let fragment_offset = u32::try_from(range.start).unwrap_or(u32::MAX);
                    let fragment_length = u32::try_from(range.len()).unwrap_or(u32::MAX);
                    match load_powerpc_executable(
                        runner,
                        executable,
                        fragment.architecture,
                        fragment_offset,
                        fragment_length,
                        fragment.app_stack_size,
                    ) {
                        Ok(companion) => runner.stage_ppc_companion(companion),
                        Err(error) if crate::runner::trace_load_enabled() => {
                            eprintln!("[LOAD] PowerPC companion unavailable: {error}");
                        }
                        Err(_) => {}
                    }
                }
            }
            merge_launch_resource_companions(runner, executable)?;
            Ok(app)
        }
        ExecutableKind::PowerPcPef {
            architecture,
            fragment_offset,
            fragment_length,
            app_stack_size,
        } => load_powerpc_executable(
            runner,
            executable,
            architecture,
            fragment_offset,
            fragment_length,
            app_stack_size,
        )
        .map(LoadedApp::from_ppc),
    }
}

/// The runtime implements OpenGL natively in place of Apple's OpenGL
/// extensions. Titles locate those files in the Extensions folder and read
/// their 'vers' resource before using OpenGL, so each is present with the
/// implemented OpenGL version unless the archive supplies its own copy.
fn install_native_opengl_extensions(runner: &mut FixtureRunner) {
    // 'vers' (Macintosh Toolbox Essentials (1992), pp. 7-69--7-70): BCD
    // version 1.2.0 final, region 0, then the short and long version strings.
    let mut vers = vec![0x01, 0x20, 0x80, 0x00, 0x00, 0x00];
    for text in ["1.2", "1.2, Systemless OpenGL"] {
        vers.push(text.len() as u8);
        vers.extend_from_slice(text.as_bytes());
    }
    let Some(fork) = crate::managers::resource::serialize_resource_fork(&[
        crate::managers::resource::ResourceForkEntry {
            res_type: *b"vers",
            id: 1,
            name: Vec::new(),
            data: vers,
            attrs: 0,
        },
    ]) else {
        return;
    };
    let dispatcher = runner.dispatcher_mut();
    for name in ["OpenGLEngine", "OpenGLLibrary", "OpenGLUtility", "OpenGLMemory"] {
        let path = crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(&format!(
            "System Folder/Extensions/{name}"
        ));
        if dispatcher.vfs.get(&path).is_some() || dispatcher.vfs_rsrc.get(&path).is_some() {
            continue;
        }
        dispatcher.vfs.insert(path.clone(), Vec::new());
        dispatcher.vfs_rsrc.insert(path.clone(), fork.clone());
        // CFM shared libraries have file type 'shlb'.
        dispatcher.set_vfs_entry_finfo(&path, u32::from_be_bytes(*b"shlb"), 0x3F3F_3F3F, 0);
    }
}

fn load_powerpc_executable(
    runner: &mut FixtureRunner,
    executable: &ExecutableCandidate,
    architecture: [u8; 4],
    fragment_offset: u32,
    fragment_length: u32,
    app_stack_size: u32,
) -> Result<crate::loader::ppc::PpcLoadedApp, String> {
    let data = runner
        .dispatcher()
        .vfs
        .get(&executable.vfs_key)
        .map(<[u8]>::to_vec)
        .ok_or_else(|| format!("Selected executable data fork missing: {}", executable.name))?;
    install_native_opengl_extensions(runner);
    let ppc_vfs = ppc_diagnostic_vfs(runner, Some(&executable.name));
    let pef = pef_fragment_data(&data, fragment_offset, fragment_length).ok_or_else(|| {
        format!(
            "PowerPC PEF executable \"{}\" selected, but cfrg fragment range is outside the data fork (architecture {})",
            executable.name,
            fourcc_lossy(architecture)
        )
    })?;
    if crate::runner::trace_load_enabled() {
        if let Some(details) = pef_diagnostic_details(
            pef,
            fragment_offset,
            fragment_length,
            app_stack_size,
            Some(&ppc_vfs),
        ) {
            eprintln!("[LOAD] PowerPC PEF details: {details}");
        }
    }
    let mut ppc_config =
        crate::loader::ppc::PpcLoadConfig::from_cfrg_app_stack_size(app_stack_size);
    ppc_config.screen_depth = runner.configured_powerpc_screen_depth();
    let system_reservation = runner.powerpc_system_reservation_range().ok_or_else(|| {
        format!(
            "PowerPC PEF executable \"{}\" selected, but runner RAM cannot hold its system reservation",
            executable.name
        )
    })?;
    let (library_fragments, disk_libraries) =
        discover_ppc_cfm_library_fragments_with_locations(&ppc_vfs, Some(&executable.name));
    let fragment_name = runner
        .dispatcher()
        .vfs_rsrc
        .get(&executable.vfs_key)
        .and_then(|resource_data| ResourceFork::parse(resource_data))
        .and_then(|fork| {
            fork.get(*b"cfrg", 0)
                .and_then(|resource| parse_cfrg_resource(&resource.data))
        })
        .and_then(|cfrg| {
            select_powerpc_application_fragment(&cfrg, data.len())
                .filter(|(_, range)| {
                    range.start == fragment_offset as usize
                        && range.len() == fragment_length as usize
                })
                .map(|(fragment, _)| fragment.name.clone())
        });
    let path = crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(&executable.name);
    let (parent, filename) = path.rsplit_once('/').unwrap_or(("", &path));
    let dir_id = ppc_vfs
        .directories
        .iter()
        .find(|directory| directory.path.eq_ignore_ascii_case(parent))
        .map(|directory| directory.dir_id)
        // Flat VFS distributions use the implicit HFS root (directory 2),
        // which need not have an explicit empty-path catalogue record.
        .or_else(|| parent.is_empty().then_some(crate::loader::ppc::PPC_ROOT_DIR_ID))
        .ok_or_else(|| format!("PowerPC executable parent directory missing: {parent}"))?;
    let filename = crate::mac_roman::encode_mac_roman_lossy(filename);
    let mut loaded = crate::loader::ppc::load_pef_application_with_disk_fragment_and_libraries(
        pef,
        ppc_config,
        system_reservation,
        library_fragments,
        fragment_name.as_deref().filter(|name| !name.is_empty()),
        crate::loader::ppc::PpcDiskFragment {
            vref: -1,
            dir_id,
            filename: &filename,
            offset: fragment_offset,
            length: fragment_length,
        },
        &disk_libraries,
    )
    .map_err(|error| {
        format!(
            "PowerPC PEF executable \"{}\" selected, but PPC loading failed: {error:?}",
            executable.name
        )
    })?;
    loaded.seed_vfs_volumes(ppc_vfs.volumes);
    loaded.seed_vfs_directories(
        ppc_vfs.directories,
        ppc_vfs.default_dir_id,
        ppc_vfs.next_dir_id,
    );
    loaded.seed_vfs_files_and_resources(ppc_vfs.files, ppc_vfs.resource_files, ppc_vfs.resources);
    loaded.set_launched_app_path(&executable.name);
    loaded
        .initialize_application_resource_reference()
        .map_err(|error| format!("Failed to open application resource fork: {error}"))?;
    Ok(loaded)
}

fn merge_launch_resource_companions(
    runner: &mut FixtureRunner,
    executable: &ExecutableCandidate,
) -> Result<(), String> {
    let companion_keys = launch_resource_companion_keys(runner.dispatcher(), executable);
    for key in companion_keys {
        let rsrc = runner
            .dispatcher()
            .vfs_rsrc
            .get(&key)
            .map(<[u8]>::to_vec)
            .unwrap_or_default();
        let fork = ResourceFork::parse(&rsrc)
            .ok_or_else(|| format!("Failed to parse launch resource companion {key}"))?;
        let count = runner.merge_resources_into_application(&fork);
        if crate::runner::trace_load_enabled() {
            eprintln!(
                "[LOAD] Merged launch resource companion \"{}\" into application resource map ({} resources)",
                key, count
            );
        }
    }
    Ok(())
}

fn launch_resource_companion_keys(
    dispatcher: &crate::trap::TrapDispatcher,
    executable: &ExecutableCandidate,
) -> Vec<String> {
    let executable_path =
        crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(&executable.name);
    let executable_dir = crate::trap::dispatch::TrapDispatcher::vfs_parent_path(&executable_path);
    let executable_base = executable_path
        .rsplit('/')
        .next()
        .unwrap_or(executable_path.as_str());
    let executable_base_lower = executable_base.to_ascii_lowercase();

    let mut keys: Vec<String> = dispatcher
        .vfs_rsrc
        .keys()
        .filter_map(|key| {
            let normalized = crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(key);
            let dir = crate::trap::dispatch::TrapDispatcher::vfs_parent_path(&normalized);
            if dir != executable_dir {
                return None;
            }

            let base = normalized.rsplit('/').next().unwrap_or(normalized.as_str());
            let base_lower = base.to_ascii_lowercase();
            let companion_stem = base_lower.strip_suffix(" (r)")?;
            if companion_stem != executable_base_lower {
                return None;
            }

            if dispatcher
                .vfs
                .get(&normalized)
                .is_some_and(|data| !data.is_empty())
            {
                return None;
            }

            let rsrc = dispatcher.vfs_rsrc.get(key)?;
            if ResourceFork::parse(rsrc).is_none() {
                return None;
            }

            let creator = dispatcher
                .vfs_metadata
                .get(&normalized)
                .map(|metadata| metadata.creator.to_be_bytes())
                .unwrap_or(*b"????");
            if !creator_matches(executable.creator, creator) {
                return None;
            }

            Some(key.clone())
        })
        .collect();
    keys.sort_unstable();
    keys
}

fn creator_matches(executable: [u8; 4], companion: [u8; 4]) -> bool {
    executable == companion || executable == *b"????" || companion == *b"????"
}

#[cfg(test)]
fn maybe_select_executable(
    executable_entry: &mut Option<ExecutableCandidate>,
    name: &str,
    data: &[u8],
    rsrc: &[u8],
    is_appl: bool,
    data_len: usize,
    creator: [u8; 4],
    executable_priority: u8,
) {
    maybe_select_executable_with_preference(
        executable_entry,
        name,
        data,
        rsrc,
        is_appl,
        data_len,
        creator,
        executable_priority,
        prefer_powerpc(),
        None,
    );
}

fn maybe_select_executable_with_preference(
    executable_entry: &mut Option<ExecutableCandidate>,
    name: &str,
    data: &[u8],
    rsrc: &[u8],
    is_appl: bool,
    data_len: usize,
    creator: [u8; 4],
    executable_priority: u8,
    prefer_powerpc: bool,
    preferred_executable_path: Option<&str>,
) -> bool {
    let executable_override = preferred_executable_path
        .map(str::to_owned)
        .or_else(executable_name_override);
    maybe_select_executable_with_override_and_preference(
        executable_entry,
        name,
        data,
        rsrc,
        is_appl,
        data_len,
        creator,
        executable_priority,
        executable_override.as_deref(),
        prefer_powerpc,
    )
}

#[cfg(test)]
fn maybe_select_executable_with_override(
    executable_entry: &mut Option<ExecutableCandidate>,
    name: &str,
    data: &[u8],
    rsrc: &[u8],
    is_appl: bool,
    data_len: usize,
    creator: [u8; 4],
    executable_priority: u8,
    executable_override: Option<&str>,
) {
    maybe_select_executable_with_override_and_preference(
        executable_entry,
        name,
        data,
        rsrc,
        is_appl,
        data_len,
        creator,
        executable_priority,
        executable_override,
        prefer_powerpc(),
    );
}

fn maybe_select_executable_with_override_and_preference(
    executable_entry: &mut Option<ExecutableCandidate>,
    name: &str,
    data: &[u8],
    rsrc: &[u8],
    is_appl: bool,
    data_len: usize,
    creator: [u8; 4],
    executable_priority: u8,
    executable_override: Option<&str>,
    prefer_powerpc: bool,
) -> bool {
    if rsrc.is_empty() {
        return false;
    }

    let Some(kind) = classify_executable_with_preference(data, rsrc, is_appl, prefer_powerpc)
    else {
        return false;
    };

    // SYSTEMLESS_LOAD_EXECUTABLE: prefer an exact candidate path, then a
    // case-sensitive substring match, then the normal size/APPL heuristic.
    // The substring fallback supports short user-facing names, while exact
    // precedence keeps "Game" from losing to a larger "Game Installer".
    let override_rank = executable_override_match_rank(name, executable_override);
    let prev_override_rank = executable_entry
        .as_ref()
        .map(|prev| executable_override_match_rank(&prev.name, executable_override))
        .unwrap_or(0);

    let candidate = ExecutableCandidate {
        name: name.to_string(),
        vfs_key: crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(name),
        kind,
        is_appl,
        has_data_fork: data_len > 0,
        score: data_len.max(rsrc.len()),
        priority: executable_priority,
        creator,
        is_installer: is_installer_executable(name, creator),
        is_documentation: is_documentation_executable(name),
        is_demo: executable_name_has_role(name, "demo"),
        version: executable_version(rsrc),
    };

    let take = if override_rank != prev_override_rank {
        override_rank > prev_override_rank
    } else {
        match executable_entry.as_ref() {
            Some(prev) => executable_candidate_is_better(&candidate, prev, prefer_powerpc),
            None => true,
        }
    };

    if take {
        *executable_entry = Some(candidate);
    }
    true
}

pub(crate) fn select_installed_application(
    runner: &mut FixtureRunner,
    baseline: &std::collections::BTreeSet<String>,
) -> Option<String> {
    let prefer_powerpc = runner.prefers_powerpc_executables() || prefer_powerpc();
    let mut selected = None;
    for file in runner.vfs_file_stats_where(|path| !baseline.contains(path)) {
        let Some(snapshot) = runner.vfs_file_snapshot(&file.path) else {
            continue;
        };
        maybe_select_executable_with_override_and_preference(
            &mut selected,
            &snapshot.path,
            &snapshot.data_fork,
            &snapshot.resource_fork,
            snapshot.file_type == u32::from_be_bytes(*b"APPL"),
            snapshot.data_fork.len(),
            snapshot.creator.to_be_bytes(),
            1,
            None,
            prefer_powerpc,
        );
    }

    selected
        .filter(|candidate| !candidate.is_installer)
        .map(|candidate| candidate.name)
}

/// Choose an application that restored saved files added to the launch
/// media, whose files `baseline` lists.
///
/// After an installer chosen from the media, the best added application is
/// chosen, such as one the installer wrote in an earlier session. Otherwise
/// only one that `SYSTEMLESS_LOAD_EXECUTABLE` names is. With the override
/// set, an added application must match it more closely than the launched
/// one does, so naming the installer keeps it.
pub(crate) fn select_restored_application(
    runner: &mut FixtureRunner,
    baseline: &std::collections::BTreeSet<String>,
    launched_installer: bool,
) -> Option<String> {
    select_restored_application_with_override(
        runner,
        baseline,
        launched_installer,
        executable_name_override().as_deref(),
    )
}

fn select_restored_application_with_override(
    runner: &mut FixtureRunner,
    baseline: &std::collections::BTreeSet<String>,
    launched_installer: bool,
    executable_override: Option<&str>,
) -> Option<String> {
    if !launched_installer && executable_override.is_none() {
        return None;
    }
    let launched_rank = runner.dispatcher().launched_app_path().map_or(0, |path| {
        executable_override_match_rank(path, executable_override)
    });
    let prefer_powerpc = runner.prefers_powerpc_executables() || prefer_powerpc();
    let mut selected = None;
    for file in runner.vfs_file_stats_where(|path| !baseline.contains(path)) {
        let Some(snapshot) = runner.vfs_file_snapshot(&file.path) else {
            continue;
        };
        maybe_select_executable_with_override_and_preference(
            &mut selected,
            &snapshot.path,
            &snapshot.data_fork,
            &snapshot.resource_fork,
            snapshot.file_type == u32::from_be_bytes(*b"APPL"),
            snapshot.data_fork.len(),
            snapshot.creator.to_be_bytes(),
            1,
            executable_override,
            prefer_powerpc,
        );
    }

    selected
        .filter(|candidate| !candidate.is_installer)
        .filter(|candidate| {
            executable_override.is_none()
                || executable_override_match_rank(&candidate.name, executable_override)
                    > launched_rank
        })
        .map(|candidate| candidate.name)
}

fn executable_override_match_rank(name: &str, executable_override: Option<&str>) -> u8 {
    match executable_override {
        Some(needle) if name == needle => 2,
        Some(needle) if name.contains(needle) => 1,
        _ => 0,
    }
}

fn executable_name_override() -> Option<String> {
    std::env::var("SYSTEMLESS_LOAD_EXECUTABLE")
        .ok()
        .filter(|s| !s.is_empty())
}

pub(crate) fn prefer_powerpc() -> bool {
    matches!(
        std::env::var("SYSTEMLESS_PREFER_POWERPC").ok().as_deref(),
        Some("1" | "true" | "True" | "TRUE" | "yes" | "Yes" | "YES")
    )
}

#[derive(Clone, Debug)]
struct ExecutableCandidate {
    name: String,
    vfs_key: String,
    kind: ExecutableKind,
    is_appl: bool,
    has_data_fork: bool,
    score: usize,
    priority: u8,
    creator: [u8; 4],
    is_installer: bool,
    is_documentation: bool,
    is_demo: bool,
    version: Option<u32>,
}

impl ExecutableCandidate {
    fn selection_key(
        &self,
        prefer_powerpc: bool,
    ) -> (
        u8,
        bool,
        bool,
        bool,
        bool,
        bool,
        bool,
        bool,
        bool,
        u8,
        bool,
        usize,
    ) {
        (
            self.priority,
            self.is_appl,
            !self.is_installer,
            !self.is_documentation,
            !is_registration_executable(&self.name),
            !executable_name_has_role(&self.name, "editor"),
            !self.is_demo,
            !is_system_folder_path(&self.name) && !is_bonus_content_path(&self.name),
            self.name
                .rsplit_once('/')
                .and_then(|(parent, app)| parent.rsplit('/').next().map(|folder| (folder, app)))
                .is_some_and(|(folder, app)| folder.eq_ignore_ascii_case(app)),
            // A PowerPC app may contain a 68K compatibility stub.
            match explicit_cpu_variant(&self.name) {
                Some(powerpc) if powerpc == prefer_powerpc => 4,
                Some(_) => 0,
                None => 2,
            } + u8::from(self.kind.is_powerpc() == prefer_powerpc),
            self.has_data_fork,
            self.score,
        )
    }
}

fn executable_candidate_is_better(
    candidate: &ExecutableCandidate,
    previous: &ExecutableCandidate,
    prefer_powerpc: bool,
) -> bool {
    if candidate.version_selection_class() == previous.version_selection_class()
        && candidate.creator == previous.creator
        && candidate.is_documentation == previous.is_documentation
        && candidate.is_demo == previous.is_demo
        && is_registration_executable(&candidate.name) == is_registration_executable(&previous.name)
        && executable_name_has_role(&candidate.name, "editor")
            == executable_name_has_role(&previous.name, "editor")
        && candidate
            .name
            .rsplit_once('/')
            .map_or("", |(parent, _)| parent)
            .eq_ignore_ascii_case(
                previous
                    .name
                    .rsplit_once('/')
                    .map_or("", |(parent, _)| parent),
            )
    {
        if let (
            Some((candidate_family, candidate_platform)),
            Some((previous_family, previous_platform)),
        ) = (
            explicit_os_platform_variant(&candidate.name),
            explicit_os_platform_variant(&previous.name),
        ) {
            if candidate_family == previous_family && candidate_platform != previous_platform {
                return candidate_platform == ClassicOsPlatform::Classic;
            }
        }
    }

    let candidate_class = candidate.version_selection_class();
    let previous_class = previous.version_selection_class();
    if candidate_class == previous_class && same_application_family(candidate, previous) {
        match (candidate.version, previous.version) {
            (Some(candidate_version), Some(previous_version))
                if candidate_version != previous_version =>
            {
                return candidate_version > previous_version;
            }
            _ => {}
        }
    }

    let mut candidate_key = candidate.selection_key(prefer_powerpc);
    let mut previous_key = previous.selection_key(prefer_powerpc);
    // A demo yields to its full version, not to an unrelated bundled helper
    // such as a matchmaking client that shares no words with its name.
    if candidate.is_demo != previous.is_demo
        && !executable_families_share_a_word(candidate, previous)
    {
        candidate_key.6 = true;
        previous_key.6 = true;
    }
    candidate_key > previous_key
}

fn executable_families_share_a_word(
    left: &ExecutableCandidate,
    right: &ExecutableCandidate,
) -> bool {
    let left = executable_family_name(&left.name);
    let right = executable_family_name(&right.name);
    left.split(' ')
        .any(|word| !word.is_empty() && right.split(' ').any(|other| other == word))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ClassicOsPlatform {
    Classic,
    OsX,
}

fn explicit_cpu_variant(name: &str) -> Option<bool> {
    let application = name.rsplit('/').next()?.to_ascii_lowercase();
    if ["(powerpc)", "(ppc)"].iter().any(|suffix| application.ends_with(suffix)) {
        Some(true)
    } else if ["(68040)", "(68030)", "(68020)", "(68k)", "(680x0)"]
        .iter()
        .any(|suffix| application.ends_with(suffix))
    {
        Some(false)
    } else {
        None
    }
}

fn explicit_os_platform_variant(name: &str) -> Option<(String, ClassicOsPlatform)> {
    let application = name.rsplit('/').next()?.to_ascii_lowercase();
    let (family, suffix) = application
        .split_once(" for mac os ")
        .or_else(|| application.split_once(" for os "))?;
    let version = suffix
        .split(|character: char| !character.is_ascii_alphanumeric())
        .find(|word| !word.is_empty())?;
    let platform = match version {
        "7" | "8" | "9" => ClassicOsPlatform::Classic,
        "x" | "10" => ClassicOsPlatform::OsX,
        _ => return None,
    };
    Some((family.to_string(), platform))
}

impl ExecutableCandidate {
    fn version_selection_class(&self) -> (u8, bool, bool, bool, bool, bool) {
        (
            self.priority,
            self.is_appl,
            !self.is_installer,
            !is_system_folder_path(&self.name),
            self.kind.is_powerpc(),
            self.has_data_fork,
        )
    }
}

fn same_application_family(left: &ExecutableCandidate, right: &ExecutableCandidate) -> bool {
    left.creator == right.creator
        && left.creator != *b"????"
        && left.creator != [0; 4]
        && executable_family_name(&left.name) == executable_family_name(&right.name)
}

fn executable_family_name(name: &str) -> String {
    name.rsplit('/')
        .next()
        .unwrap_or(name)
        .to_ascii_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty() && !matches!(*word, "demo" | "trial" | "shareware"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn executable_version(rsrc: &[u8]) -> Option<u32> {
    let fork = ResourceFork::parse(rsrc)?;
    let resource = fork.resources().get(&(*b"vers", 1))?;
    let bytes: [u8; 4] = resource.data.get(..4)?.try_into().ok()?;

    // Macintosh Toolbox Essentials (1992), Finder Interface pp. 7-69–7-70:
    // a file's 'vers' resource ID 1 begins with its four-byte numeric version.
    Some(u32::from_be_bytes(bytes))
}

fn is_installer_executable(name: &str, creator: [u8; 4]) -> bool {
    if creator == *b"VIS3" {
        return true;
    }
    if name
        .rsplit_once('/')
        .map(|(parent, _)| {
            parent.split('/').any(|component| {
                executable_name_has_role(component, "update")
                    || executable_name_has_role(component, "updater")
            })
        })
        .unwrap_or(false)
    {
        // Updater payloads are commonly deltas that only become runnable
        // after being overlaid onto an existing installation. Do not let a
        // nested application from one outrank a complete installer payload.
        return true;
    }
    [
        "install",
        "installer",
        "setup",
        "update",
        "updater",
        "uninstall",
        "uninstaller",
    ]
    .into_iter()
    .any(|role| executable_name_has_role(name, role))
}

fn is_documentation_executable(name: &str) -> bool {
    let file_name = name.rsplit('/').next().unwrap_or(name).to_ascii_lowercase();
    let words = file_name
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>();
    words.iter().any(|word| {
        matches!(
            *word,
            "documentation" | "docs" | "help" | "manual" | "readme" | "review"
        )
    }) || words
        .windows(2)
        .any(|words| matches!(words, ["read", "me"] | ["order", "form"]))
}

fn is_registration_executable(name: &str) -> bool {
    ["register", "registration"]
        .into_iter()
        .any(|role| executable_name_has_role(name, role))
}

fn executable_name_has_role(name: &str, role: &str) -> bool {
    let file_name = name.rsplit('/').next().unwrap_or(name).to_ascii_lowercase();
    file_name
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .any(|word| word == role)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExecutableKind {
    Classic68k,
    PowerPcPef {
        architecture: [u8; 4],
        fragment_offset: u32,
        fragment_length: u32,
        app_stack_size: u32,
    },
}

#[derive(Clone, Debug)]
pub(super) struct PpcDiagnosticVfs {
    volumes: Vec<PpcVfsVolumeRecord>,
    directories: Vec<PpcVfsDirectory>,
    pub(super) files: Vec<PpcVfsFileRecord>,
    pub(super) resource_files: Vec<PpcVfsResourceFileRecord>,
    resources: Vec<PpcVfsResourceRecord>,
    default_dir_id: u32,
    next_dir_id: u32,
}

#[derive(Debug, Clone)]
struct PpcCfmLibraryCandidate {
    path: String,
    fragment_index: usize,
    name: String,
    bytes: crate::cfm::CfmFragmentBytes,
    offset: u32,
    length: u32,
}

/// Discover native CFM libraries from complete data/resource fork pairs.
///
/// A launch volume can contain shared libraries independently of the selected
/// application. The Code Fragment Manager identifies those libraries by the
/// logical name in their `'cfrg'` resource, not by their filesystem name. Keep
/// this scan independent of any application or archive layout and validate the
/// advertised flat data-fork range before handing bytes to the PEF loader.
#[cfg(test)]
fn discover_ppc_cfm_library_fragments(ppc_vfs: &PpcDiagnosticVfs) -> Vec<PpcCfmLibraryFragment> {
    discover_ppc_cfm_library_fragments_with_locations(ppc_vfs, None).0
}

/// True when `path` lies in the folder that contains `application_path`.
fn vfs_path_shares_parent(path: &str, application_path: Option<&str>) -> bool {
    let parent = |path: &str| {
        crate::trap::dispatch::TrapDispatcher::normalize_vfs_path(path)
            .rsplit_once('/')
            .map_or(String::new(), |(parent, _)| parent.to_ascii_lowercase())
    };
    application_path.is_some_and(|application| parent(path) == parent(application))
}

/// True when a library file supplies a library the runtime provides and lies
/// outside the application's folder, so CFM would bind the installed system
/// copy instead of that fragment. Other fragments in the same file may still
/// supply helper libraries that the runtime does not provide.
pub(super) fn ppc_cfrg_is_runtime_library_installer(
    cfrg: &crate::loader::cfrg::CfrgResource,
    path: &str,
    application_path: Option<&str>,
) -> bool {
    cfrg.fragments.iter().any(|fragment| {
        fragment.usage == USAGE_LIB
            && crate::loader::ppc::ppc_runtime_provides_cfm_library(&fragment.name)
    }) && !vfs_path_shares_parent(path, application_path)
}

/// Discover CFM libraries, given the launching application's VFS path.
///
/// Archives commonly ship libraries meant to be dragged into the Extensions
/// folder next to the application, so libraries anywhere on the volume stay
/// available. A file that supplies a library the runtime itself provides
/// (CarbonLib, InterfaceLib, ...) is a system-component installer instead:
/// CFM finds the installed system copy in the Extensions folder before it,
/// so such a file only shadows the runtime from the application's own folder,
/// which CFM searches first.
pub(super) fn discover_ppc_cfm_library_fragments_with_locations(
    ppc_vfs: &PpcDiagnosticVfs,
    application_path: Option<&str>,
) -> (Vec<PpcCfmLibraryFragment>, Vec<crate::loader::ppc::PpcDiskLibraryFragment>) {
    let mut resource_files: Vec<_> = ppc_vfs.resource_files.iter().collect();
    resource_files.sort_by_key(|file| vfs_path_sort_key(&file.path));

    let mut candidates = Vec::new();
    for resource_file in resource_files {
        let Some(resource_data) = resource_file.raw_data.as_deref() else {
            continue;
        };
        let Some(data_file) = ppc_vfs
            .files
            .iter()
            .filter(|file| file.path.eq_ignore_ascii_case(&resource_file.path))
            .min_by(|left, right| {
                vfs_path_sort_key(&left.path).cmp(&vfs_path_sort_key(&right.path))
            })
        else {
            continue;
        };
        let Some(resource_fork) = ResourceFork::parse(resource_data) else {
            continue;
        };
        let Some(cfrg_resource) = resource_fork.get(*b"cfrg", 0) else {
            continue;
        };
        let Some(cfrg) = parse_cfrg_resource(&cfrg_resource.data) else {
            continue;
        };
        let uses_runtime_library =
            ppc_cfrg_is_runtime_library_installer(&cfrg, &resource_file.path, application_path);

        for (fragment_index, fragment) in cfrg.fragments.into_iter().enumerate() {
            // A multi-fragment system container can also supply helper libraries
            // that HLE does not implement (for example InputSprocketDeferLib).
            if uses_runtime_library
                && crate::loader::ppc::ppc_runtime_provides_cfm_library(&fragment.name)
            {
                continue;
            }
            if fragment.architecture != ARCH_POWERPC
                || fragment.usage != USAGE_LIB
                || fragment.location != LOCATION_ON_DISK_FLAT
                || fragment.name.is_empty()
            {
                continue;
            }
            let Some(range) = fragment.data_fork_range(data_file.data.len()) else {
                continue;
            };
            let Some(offset) = u32::try_from(range.start).ok() else {
                continue;
            };
            let Some(length) = u32::try_from(range.len()).ok() else {
                continue;
            };
            let Some(bytes) = crate::cfm::CfmFragmentBytes::from_fork_range(&data_file.data, range)
            else {
                continue;
            };
            let Some(pef_header) = parse_pef_header(&bytes) else {
                continue;
            };
            if pef_header.architecture != ARCH_POWERPC {
                continue;
            }
            candidates.push(PpcCfmLibraryCandidate {
                path: resource_file.path.clone(),
                fragment_index,
                name: fragment.name,
                bytes,
                offset,
                length,
            });
        }
    }

    candidates.sort_by(|left, right| {
        vfs_path_sort_key(&left.path)
            .cmp(&vfs_path_sort_key(&right.path))
            .then(left.fragment_index.cmp(&right.fragment_index))
            .then(
                left.name
                    .to_ascii_lowercase()
                    .cmp(&right.name.to_ascii_lowercase()),
            )
            .then(left.name.cmp(&right.name))
            .then(left.bytes.cmp(&right.bytes))
    });

    let mut fragments = Vec::new();
    let mut disk_libraries = Vec::new();
    for candidate in candidates {
        if fragments.iter().any(|fragment: &PpcCfmLibraryFragment| {
            fragment.name.eq_ignore_ascii_case(&candidate.name)
        }) {
            continue;
        }
        let (parent, filename) = candidate.path.rsplit_once('/').unwrap_or(("", &candidate.path));
        if let Some(dir_id) = ppc_vfs.directories.iter()
            .find(|directory| directory.path.eq_ignore_ascii_case(parent))
            .map(|directory| directory.dir_id)
        {
            disk_libraries.push(crate::loader::ppc::PpcDiskLibraryFragment {
                name: candidate.name.clone(),
                vref: -1,
                dir_id,
                filename: crate::mac_roman::encode_mac_roman_lossy(filename),
                offset: candidate.offset,
                length: candidate.length,
            });
        }
        fragments.push(PpcCfmLibraryFragment { name: candidate.name, bytes: candidate.bytes });
    }
    (fragments, disk_libraries)
}

pub(super) fn vfs_path_sort_key(path: &str) -> (String, String) {
    (path.to_ascii_lowercase(), path.to_string())
}

impl ExecutableKind {
    fn is_powerpc(self) -> bool {
        matches!(self, Self::PowerPcPef { .. })
    }
}

#[cfg(test)]
fn classify_executable(data: &[u8], rsrc: &[u8], is_appl: bool) -> Option<ExecutableKind> {
    classify_executable_with_preference(data, rsrc, is_appl, prefer_powerpc())
}

fn classify_executable_with_preference(
    data: &[u8],
    rsrc: &[u8],
    is_appl: bool,
    prefer_powerpc: bool,
) -> Option<ExecutableKind> {
    let fork = ResourceFork::parse(rsrc)?;
    if is_appl && prefer_powerpc {
        if let Some(cfrg_resource) = fork.get(*b"cfrg", 0) {
            if let Some(cfrg) = parse_cfrg_resource(&cfrg_resource.data) {
                if let Some((fragment, range)) =
                    select_powerpc_application_fragment(&cfrg, data.len())
                {
                    if let Some(header) = data.get(range.clone()).and_then(parse_pef_header) {
                        return Some(ExecutableKind::PowerPcPef {
                            architecture: header.architecture,
                            fragment_offset: range.start as u32,
                            fragment_length: (range.end - range.start) as u32,
                            app_stack_size: fragment.app_stack_size,
                        });
                    }
                }
            }
        }
    }

    if fork.get_code(0).is_some() {
        return Some(ExecutableKind::Classic68k);
    }

    if is_appl {
        let cfrg = parse_cfrg_resource(&fork.get(*b"cfrg", 0)?.data)?;
        let (fragment, range) = select_powerpc_application_fragment(&cfrg, data.len())?;
        let header = parse_pef_header(data.get(range.clone())?)?;
        return Some(ExecutableKind::PowerPcPef {
            architecture: header.architecture,
            fragment_offset: range.start as u32,
            fragment_length: (range.end - range.start) as u32,
            app_stack_size: fragment.app_stack_size,
        });
    }

    None
}

pub(super) fn ppc_diagnostic_vfs(
    runner: &mut FixtureRunner,
    app_resource_path: Option<&str>,
) -> PpcDiagnosticVfs {
    runner.dispatcher_mut().ensure_vfs_catalog();
    let dispatcher = runner.dispatcher();
    let app_resource_path =
        app_resource_path.map(crate::trap::dispatch::TrapDispatcher::normalize_vfs_path);
    let mut directories = dispatcher
        .vfs_directories
        .iter()
        .cloned()
        .collect::<Vec<_>>();
    directories.sort_by_key(|directory| directory.dir_id);

    let mut volumes = dispatcher
        .vfs_volumes
        .iter()
        .map(|volume| PpcVfsVolumeRecord {
            ref_num: volume.ref_num,
            name: volume.name.clone(),
            root_dir_id: volume.root_dir_id,
            attributes: volume.attributes,
            file_count: volume.file_count,
            allocation_block_count: volume.allocation_block_count,
            allocation_block_size: volume.allocation_block_size,
            clump_size: volume.clump_size,
            free_blocks: volume.free_blocks,
            bitmap_start: volume.bitmap_start,
            allocation_pointer: volume.allocation_pointer,
            allocation_start: volume.allocation_start,
            next_catalog_id: volume.next_catalog_id,
            created_date: volume.created_date,
            modified_date: volume.modified_date,
        })
        .collect::<Vec<_>>();
    volumes.sort_by_key(|volume| std::cmp::Reverse(volume.ref_num));

    let mut file_entries: Vec<_> = dispatcher.vfs.iter().collect();
    file_entries.sort_by_key(|(path, _)| *path);
    let mut files = file_entries
        .into_iter()
        .map(|(path, data)| {
            let metadata = dispatcher.vfs_metadata.get(path);
            PpcVfsFileRecord {
                path: path.clone(),
                data: data.clone().into(),
                creator: metadata.map_or(0, |value| value.creator),
                file_type: metadata.map_or(0, |value| value.file_type),
                finder_flags: metadata.map_or(0, |value| value.finder_flags),
                dirty: false,
            }
        })
        .collect::<Vec<_>>();

    let mut resource_entries: Vec<_> = dispatcher.vfs_rsrc.iter().collect();
    resource_entries.sort_by_key(|(path, _)| *path);
    let mut resource_files = Vec::new();
    let mut resources = Vec::new();
    for (path, rsrc_data) in resource_entries {
        let metadata = dispatcher.vfs_metadata.get(path);
        let creator = metadata.map_or(0, |value| value.creator);
        let file_type = metadata.map_or(0, |value| value.file_type);
        let raw_data = rsrc_data.clone();
        let parsed_fork = ResourceFork::parse_shared(&raw_data.resource_snapshot());
        resource_files.push(PpcVfsResourceFileRecord {
            path: path.clone(),
            creator,
            file_type,
            finder_flags: metadata.map_or(0, |value| value.finder_flags),
            resource_len: u32::try_from(rsrc_data.len()).unwrap_or(u32::MAX),
            raw_data: Some(raw_data),
            map_attrs: parsed_fork.as_ref().map_or(0, ResourceFork::map_attrs),
            dirty: false,
        });
        if !files
            .iter()
            .any(|file| file.path.eq_ignore_ascii_case(path))
        {
            files.push(PpcVfsFileRecord {
                path: path.clone(),
                data: Vec::new().into(),
                creator,
                file_type,
                finder_flags: metadata.map_or(0, |value| value.finder_flags),
                dirty: false,
            });
        }

        // CFM libraries can read tables from their own resource forks while
        // their native fragments run (for example, Storm's PKWARE tables).
        // Keep these records available to the native Resource Manager just
        // like the application's resources.
        let is_app_resource = app_resource_path
            .as_ref()
            .is_some_and(|app_path| app_path.eq_ignore_ascii_case(path));
        let seed_all_resources = file_type == u32::from_be_bytes(*b"shlb") || is_app_resource;
        if let Some(fork) = parsed_fork.as_ref() {
            let mut sorted_resources: Vec<_> = fork.resources().values().collect();
            sorted_resources.sort_by_key(|resource| (resource.res_type, resource.id));
            for resource in sorted_resources {
                if !seed_all_resources && resource.res_type != *b"alis" {
                    continue;
                }
                resources.push(PpcVfsResourceRecord {
                    // Inside Macintosh Volume I, I-103–I-105: only open resource
                    // files participate in GetResource's search chain. The app
                    // fork is open at launch; other forks enter the chain when
                    // OpenResFile assigns their reference numbers.
                    ref_num: if is_app_resource {
                        0
                    } else {
                        crate::loader::ppc::PPC_CLOSED_RESOURCE_REF_NUM
                    },
                    path: path.clone(),
                    res_type: u32::from_be_bytes(resource.res_type),
                    res_id: resource.id,
                    name: resource.name_bytes.clone().unwrap_or_default(),
                    data: resource.data.clone(),
                    raw_data: resource.raw_data.clone(),
                    raw_attrs: resource.raw_attrs.map(u16::from),
                    attrs: u16::from(resource.attrs),
                    handle: 0,
                });
            }
        }
    }

    PpcDiagnosticVfs {
        volumes,
        directories,
        files,
        resource_files,
        resources,
        default_dir_id: *dispatcher.default_dir_id,
        next_dir_id: *dispatcher.next_vfs_dir_id,
    }
}

fn pef_fragment_data(data: &[u8], fragment_offset: u32, fragment_length: u32) -> Option<&[u8]> {
    let start = usize::try_from(fragment_offset).ok()?;
    let length = usize::try_from(fragment_length).ok()?;
    data.get(start..start.checked_add(length)?)
}

fn pef_diagnostic_details(
    data: &[u8],
    fragment_offset: u32,
    fragment_length: u32,
    app_stack_size: u32,
    ppc_vfs: Option<&PpcDiagnosticVfs>,
) -> Option<String> {
    let header = parse_pef_header(data)?;
    let mut details = vec![
        format!("architecture {}", fourcc_lossy(header.architecture)),
        format!("cfrg-offset=0x{fragment_offset:x}"),
        format!(
            "cfrg-length={}",
            if fragment_length == WHOLE_FORK {
                "whole-fork".to_string()
            } else {
                fragment_length.to_string()
            }
        ),
        format!("cfrg-stack={app_stack_size}"),
        format!("sections={}", header.section_count),
        format!("instantiated={}", header.instantiated_section_count),
    ];
    if let Some(loader) = parse_pef_loader_header(data) {
        details.push(format!(
            "imports={} libs / {} symbols",
            loader.imported_library_count, loader.total_imported_symbol_count
        ));
    }
    if let Some(entry) = resolve_pef_main_entry(data) {
        details.push(format!(
            "entry=pc 0x{:08x} rtoc 0x{:08x}",
            entry.entry_pc, entry.rtoc
        ));
    }
    if let Some(vfs) = ppc_vfs {
        details.push(format!(
            "vfs={} files / {} resources",
            vfs.files.len(),
            vfs.resources.len()
        ));
    }
    Some(details.join(", "))
}

fn fourcc_lossy(value: [u8; 4]) -> String {
    value
        .iter()
        .map(|&byte| {
            if byte.is_ascii_graphic() || byte == b' ' {
                char::from(byte)
            } else {
                '.'
            }
        })
        .collect()
}

fn is_system_folder_path(path: &str) -> bool {
    path.split(['/', ':'])
        .any(|component| component.eq_ignore_ascii_case("System Folder"))
}

// Publisher CDs ship unrelated applications in folders such as "Other Goodies".
fn is_bonus_content_path(path: &str) -> bool {
    path.rsplit_once('/').is_some_and(|(parent, _)| {
        parent
            .split('/')
            .any(|component| executable_name_has_role(component, "goodies"))
    })
}

fn is_stuffit_archive(bytes: &[u8]) -> bool {
    // The product name also begins ordinary ReadMe and registration documents.
    // SIT-5's banner has a four-byte ending year between these fixed parts.
    const SIT5_PREFIX: &[u8] = b"StuffIt (c)1997-";
    const SIT5_SUFFIX: &[u8] = b" Aladdin Systems, Inc., http://www.aladdinsys.com/StuffIt/\r\n";
    bytes.len() >= 80
        && (bytes.starts_with(b"SIT!")
            || (bytes.starts_with(SIT5_PREFIX) && bytes.get(SIT5_PREFIX.len() + 4..80) == Some(SIT5_SUFFIX)))
}

fn log_vfs(runner: &FixtureRunner) {
    if !crate::runner::trace_load_enabled() {
        return;
    }
    eprintln!("[VFS] Data fork entries:");
    for key in runner.dispatcher().vfs.keys() {
        let size = runner
            .dispatcher()
            .vfs
            .get(key)
            .map(|v| v.len())
            .unwrap_or(0);
        eprintln!("  \"{}\" ({} bytes)", key, size);
    }
    eprintln!("[VFS] Resource fork entries:");
    for key in runner.dispatcher().vfs_rsrc.keys() {
        let size = runner
            .dispatcher()
            .vfs_rsrc
            .get(key)
            .map(|v| v.len())
            .unwrap_or(0);
        eprintln!("  \"{}\" ({} bytes)", key, size);
    }
}
fn read_exact<'a>(buf: &'a [u8], offset: &mut usize, len: usize) -> Result<&'a [u8], String> {
    let end = offset
        .checked_add(len)
        .ok_or_else(|| "Web pack offset overflow".to_string())?;
    if end > buf.len() {
        return Err("Web pack truncated".to_string());
    }
    let slice = &buf[*offset..end];
    *offset = end;
    Ok(slice)
}

fn read_u16_be(buf: &[u8], offset: &mut usize) -> Result<u16, String> {
    let bytes = read_exact(buf, offset, 2)?;
    Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn read_u32_be(buf: &[u8], offset: &mut usize) -> Result<u32, String> {
    let bytes = read_exact(buf, offset, 4)?;
    Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn stuffit_header_detection_preserves_ordinary_document_forks() {
        let data = b"StuffIt registration document\r".repeat(8);
        let rsrc = empty_resource_fork_bytes();
        let payload = payload_from_forks(
            "Registration",
            data.clone(),
            rsrc.clone(),
            *b"TEXT",
            *b"ttxt",
            0x100,
            2,
        )
        .expect("a document mentioning StuffIt is not a nested archive");
        assert_eq!(payload.files.len(), 1);
        let file = &payload.files[0];
        assert_eq!(file.name, "Registration");
        assert_eq!(file.data, data);
        assert_eq!(file.rsrc, rsrc);
        assert_eq!(file.file_type, *b"TEXT");
        assert_eq!(file.creator, *b"ttxt");
        assert_eq!(file.finder_flags, 0x100);
    }

    #[test]
    fn stuffit_load_keeps_archived_file_dates_for_the_catalog() {
        // Monkey Shines 2's demo refuses to play its world unless the file's
        // catalog modification date still equals the date it shipped with.
        let mut archive = SitArchive::new();
        archive.add_entry(SitEntry {
            name: "World".into(),
            data_fork: b"world data".to_vec(),
            resource_fork: Vec::new(),
            file_type: *b"wRlD",
            creator: *b"bNzD",
            is_folder: false,
            data_method: 0,
            rsrc_method: 0,
            data_ulen: 0,
            rsrc_ulen: 0,
            finder_flags: 0x0100,
            creation_date: 2_977_141_827,
            modification_date: 3_063_903_761,
            is_compressed: false,
            format: stuffit::ArchiveFormat::Sit5,
        });
        let bytes = archive.serialize_compressed().unwrap();
        let mut runner = new_runner();

        // The archive holds no application, but its files are installed first.
        let Err(error) = load_game(&mut runner, &bytes) else {
            panic!("the archive holds no application");
        };

        let dispatcher = runner.dispatcher_mut();
        let metadata = dispatcher
            .vfs_file_metadata("World")
            .unwrap_or_else(|| panic!("archived file is in the catalog: {error}"));
        assert_eq!(metadata.created_date, 2_977_141_827);
        assert_eq!(metadata.modified_date, 3_063_903_761);
        // Files written later must still look newer than shipped ones.
        dispatcher.vfs.insert("Saved".to_string(), b"save".to_vec());
        dispatcher.touch_vfs_entry("Saved");
        let saved = dispatcher.vfs_file_metadata("Saved").unwrap();
        assert!(saved.modified_date > 3_063_903_761);
    }

    #[test]
    fn stuffit_header_detection_expands_archives_and_retains_parse_errors() {
        let mut archive = SitArchive::new();
        archive.add_entry(SitEntry {
            name: "Readme".into(),
            data_fork: b"original document".to_vec(),
            resource_fork: Vec::new(),
            file_type: *b"TEXT",
            creator: *b"ttxt",
            is_folder: false,
            data_method: 0,
            rsrc_method: 0,
            data_ulen: 0,
            rsrc_ulen: 0,
            finder_flags: 0,
            creation_date: 0,
            modification_date: 0,
            is_compressed: false,
            format: stuffit::ArchiveFormat::Sit5,
        });
        let mut bytes = archive.serialize_compressed().unwrap();
        let payload = payload_from_forks(
            "Archive",
            bytes.clone(),
            Vec::new(),
            *b"SIT5",
            *b"SIT!",
            0,
            2,
        )
        .expect("a genuine StuffIt 5 archive should expand");
        assert_eq!(payload.files.len(), 1);
        assert_eq!(payload.files[0].name, "Readme");
        assert_eq!(payload.files[0].data, b"original document");

        bytes[82] = 42;
        let error = payload_from_forks("Archive", bytes, Vec::new(), *b"SIT5", *b"SIT!", 0, 2)
            .expect_err("a recognized archive with an unsupported version must still fail");
        assert!(error.contains("UnsupportedVersion(42)"), "{error}");
    }


    fn external_vise_test_archive() -> Vec<u8> {
        let mut data = vec![0; 44];
        data[..4].copy_from_slice(b"SVCT");
        data[16..20].copy_from_slice(&0x8001_0201u32.to_be_bytes());
        data[36..40].copy_from_slice(&44u32.to_be_bytes());
        let mut catalog = [0; 20];
        catalog[..4].copy_from_slice(b"CVCT");
        catalog[16..18].copy_from_slice(&1u16.to_be_bytes());
        data.extend(catalog);
        data.extend(b"FVCT");
        let mut record = [0; 120];
        record[40..44].copy_from_slice(b"TEXT");
        record[44..48].copy_from_slice(b"ttxt");
        record[64..68].copy_from_slice(&100u32.to_be_bytes());
        record[68..72].copy_from_slice(&5u32.to_be_bytes());
        record[72..76].copy_from_slice(&40u32.to_be_bytes());
        record[76..80].copy_from_slice(&4u32.to_be_bytes());
        // Segment zero + external-copy flag. The remembered packed location
        // deliberately lies outside this distributed archive.
        record[96..100].copy_from_slice(&0x0020_4234u32.to_be_bytes());
        record[112] = 1;
        record[118] = 6;
        data.extend(record);
        data.extend(b"Readme");
        data
    }

    fn external_vise_test_file() -> PayloadFile {
        PayloadFile {
            name: "Disk 1/Readme".into(),
            data: b"hello".to_vec().into(),
            rsrc: b"rsrc".to_vec(),
            file_type: *b"TEXT",
            creator: *b"ttxt",
            finder_flags: 0,
            executable_priority: 0,
            created_date: 0,
            modified_date: 0,
        }
    }

    #[test]
    fn vise_locale_overlay_replaces_the_shared_entries_it_covers() {
        let entry = |path: &str, data_unpacked_len| crate::game::vise::ViseEntry {
            path: path.to_string(),
            file_type: *b"TEXT",
            creator: *b"ttxt",
            external: false,
            data_packed: &[],
            rsrc_packed: &[],
            data_packed_offset: 0,
            rsrc_packed_offset: 0,
            unpacked_offset: 0,
            data_unpacked_offset: 0,
            rsrc_unpacked_offset: 0,
            data_unpacked_len,
            rsrc_unpacked_len: 0,
        };
        let mut entries = vec![
            entry("Universal/App/RSRC/a", 1),
            entry("Universal/App/a", 2),
            entry("US/a", 3),
            entry("US/RSRC/a", 4),
            entry("Universal/App/RSRC/b", 5),
        ];
        apply_vise_locale_overlay(&mut entries);
        let kept = entries
            .iter()
            .map(|entry| (entry.path.as_str(), entry.data_unpacked_len))
            .collect::<Vec<_>>();
        assert_eq!(
            kept,
            [
                ("Universal/App/a", 3),
                ("Universal/App/RSRC/a", 4),
                ("Universal/App/RSRC/b", 5)
            ]
        );
    }

    #[test]
    fn vise_locale_overlay_maps_language_folder_onto_the_application_folder() {
        assert_eq!(
            vise_locale_overlay_path("US/PM7.0 RSRC").as_deref(),
            Some("Universal/App/PM7.0 RSRC")
        );
        assert_eq!(
            vise_locale_overlay_path("US/RSRC/Plugins/ColorPkr.add").as_deref(),
            Some("Universal/App/RSRC/Plugins/ColorPkr.add")
        );
        assert_eq!(vise_locale_overlay_path("Universal/App/RSRC/a"), None);
    }

    #[test]
    fn vise_external_file_copies_both_sibling_forks_without_decoding_stale_ranges() {
        let archive = external_vise_test_archive();
        let files = [external_vise_test_file()];
        let result = expand_vise_payload("Disk 1/Install", &archive, 0, &files)
            .unwrap()
            .unwrap();
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files[0].name, "Disk 1/Install/Readme");
        assert_eq!(result.files[0].data, b"hello");
        assert_eq!(result.files[0].rsrc, b"rsrc");
        assert_eq!(result.files[0].file_type, *b"TEXT");
        assert_eq!(result.files[0].creator, *b"ttxt");
    }

    #[test]
    fn vise_external_file_rejects_missing_mismatched_and_ambiguous_siblings() {
        let archive = external_vise_test_archive();
        assert!(expand_vise_payload("Disk 1/Install", &archive, 0, &[])
            .unwrap_err()
            .contains("missing external"));
        let mut wrong = external_vise_test_file();
        wrong.name = "Disk 2/Readme".into();
        assert!(expand_vise_payload("Disk 1/Install", &archive, 0, &[wrong])
            .unwrap_err()
            .contains("missing external"));
        let mut wrong = external_vise_test_file();
        wrong.data.with_mut(|data| data.push(0));
        assert!(expand_vise_payload("Disk 1/Install", &archive, 0, &[wrong])
            .unwrap_err()
            .contains("metadata"));
        assert!(expand_vise_payload(
            "Disk 1/Install",
            &archive,
            0,
            &[external_vise_test_file(), external_vise_test_file()]
        )
        .unwrap_err()
        .contains("ambiguous"));
    }

    #[test]
    fn vise_embedded_file_with_missing_payload_does_not_use_external_fallback() {
        let mut archive = external_vise_test_archive();
        archive[68 + 112..68 + 114].fill(0);
        assert!(crate::game::vise::parse_vise(&archive).unwrap().is_err());
        archive[68 + 112] = 1;
        archive[68 + 94..68 + 96].copy_from_slice(&1u16.to_be_bytes());
        assert!(crate::game::vise::parse_vise(&archive).unwrap().is_err());
    }

    #[test]
    fn vise_grouped_stream_expands_payload_files_and_forks() {
        let file1_data = b"first file data fork contents";
        let file1_rsrc = b"first file rsrc";
        let file2_data = b"second file data fork contents";
        let mut shared_stream = Vec::new();
        shared_stream.extend_from_slice(file1_data);
        shared_stream.extend_from_slice(file1_rsrc);
        shared_stream.extend_from_slice(file2_data);
        let total_unpacked_len = shared_stream.len();
        let packed = crate::game::vise::tests::encode_vise_fork(&shared_stream);

        let payload_offset = 44;
        let catalog_offset = payload_offset + packed.len();
        let mut archive = vec![0u8; 44];
        archive[0..4].copy_from_slice(b"SVCT");
        archive[16..20].copy_from_slice(&0x8001_0202u32.to_be_bytes());
        archive[36..40].copy_from_slice(&(catalog_offset as u32).to_be_bytes());
        archive.extend_from_slice(&packed);

        let mut catalog = [0u8; 20];
        catalog[0..4].copy_from_slice(b"CVCT");
        catalog[16..18].copy_from_slice(&2u16.to_be_bytes());
        archive.extend_from_slice(&catalog);

        // File 1
        archive.extend_from_slice(b"FVCT");
        let mut file1 = [0u8; 120];
        file1[8] = 0x10; // grouped flag
        file1[40..44].copy_from_slice(b"TEXT");
        file1[44..48].copy_from_slice(b"ttxt");
        file1[64..68].copy_from_slice(&(packed.len() as u32).to_be_bytes());
        file1[68..72].copy_from_slice(&(file1_data.len() as u32).to_be_bytes());
        file1[72..76].copy_from_slice(&(total_unpacked_len as u32).to_be_bytes());
        file1[76..80].copy_from_slice(&(file1_rsrc.len() as u32).to_be_bytes());
        file1[96..100].copy_from_slice(&(payload_offset as u32).to_be_bytes());
        file1[100..104].copy_from_slice(&0u32.to_be_bytes());
        file1[104..108].copy_from_slice(&(file1_data.len() as u32).to_be_bytes());
        file1[118] = 5;
        archive.extend_from_slice(&file1);
        archive.extend_from_slice(b"File1");

        // File 2
        archive.extend_from_slice(b"FVCT");
        let mut file2 = [0u8; 120];
        file2[8] = 0x10; // grouped flag
        file2[40..44].copy_from_slice(b"APPL");
        file2[44..48].copy_from_slice(b"TEST");
        file2[64..68].copy_from_slice(&(packed.len() as u32).to_be_bytes());
        file2[68..72].copy_from_slice(&(file2_data.len() as u32).to_be_bytes());
        file2[72..76].copy_from_slice(&(total_unpacked_len as u32).to_be_bytes());
        file2[76..80].copy_from_slice(&0u32.to_be_bytes());
        file2[96..100].copy_from_slice(&(payload_offset as u32).to_be_bytes());
        let file2_offset = (file1_data.len() + file1_rsrc.len()) as u32;
        file2[100..104].copy_from_slice(&file2_offset.to_be_bytes());
        file2[104..108].copy_from_slice(&0u32.to_be_bytes());
        file2[118] = 5;
        archive.extend_from_slice(&file2);
        archive.extend_from_slice(b"File2");

        let expanded = expand_vise_payload("Installer", &archive, 0, &[])
            .unwrap()
            .unwrap();
        assert_eq!(expanded.files.len(), 2);
        assert_eq!(expanded.files[0].name, "Installer/File1");
        assert_eq!(expanded.files[0].data, file1_data);
        assert_eq!(expanded.files[0].rsrc, file1_rsrc);
        assert_eq!(expanded.files[1].name, "Installer/File2");
        assert_eq!(expanded.files[1].data, file2_data);
        assert!(expanded.files[1].rsrc.is_empty());
    }

    fn installer_on_source_volume() -> Payload {
        let file = |name: &str| PayloadFile {
            name: name.into(),
            data: b"hello".to_vec().into(),
            rsrc: b"rsrc".to_vec(),
            file_type: *b"TEXT",
            creator: *b"ttxt",
            finder_flags: 0,
            executable_priority: 0,
            created_date: 0,
            modified_date: 0,
        };
        // Model the loader's expanded output and its immutable source sibling.
        // Archive decoding is independent of the File Manager policy tested here.
        Payload {
            dirs: vec!["Disk 1".into(), "Disk 1/Install".into()],
            files: vec![file("Disk 1/Readme"), file("Disk 1/Install/Readme")],
            volumes: vec![(
                "Disk 1".into(),
                crate::disk_image::DiskImageVolumeInfo {
                    attributes: 0x0080,
                    ..Default::default()
                },
            )],
            installer_roots: vec!["Disk 1/Install".into()],
            skipped_disk_image_errors: Vec::new(),
            packed_originals: Vec::new(),
        }
    }

    /// A three-floppy set whose 'bbkr' manifest installs PlayRoom beside its
    /// resources. The install disk's PlayRoom was expanded on load; its packed
    /// original has its own bytes and the 'SQUZ'/'BrSq' metadata. With
    /// `ambiguous`, a second Other.rsrc makes the manifest incomplete.
    fn multidisk_install_payload(ambiguous: bool) -> Payload {
        let file = |name: &str, file_type: [u8; 4]| PayloadFile {
            name: name.into(),
            data: name.as_bytes().to_vec().into(),
            rsrc: vec![1, 2, 3],
            file_type,
            creator: *b"TEST",
            finder_flags: 0,
            executable_priority: 1,
            created_date: 0,
            modified_date: 0,
        };
        let mut script = file("Install Disk/Copy Script", *b"bbkr");
        script.rsrc.clear();
        for destination in [
            b":Color Playroom:PlayRoom".as_slice(),
            b":Color Playroom:PR Resources:MainPlayRoom.rsrc",
            b":Color Playroom:PR Resources:Other.rsrc",
        ] {
            script.rsrc.push(destination.len() as u8);
            script.rsrc.extend_from_slice(destination);
        }
        let mut installer = file("Install Disk/Installer", *b"APPL");
        installer.creator = *b"bbkr";
        let mut files = vec![
            file("Install Disk/Color Playroom/PlayRoom", *b"APPL"),
            file("Disk 2/Color Playroom/MainPlayRoom.rsrc", *b"PLR2"),
            file("Disk 1/Color Playroom/Other.rsrc", *b"PLR2"),
            script,
            installer,
        ];
        if ambiguous {
            files.push(file("Disk 2/Color Playroom/Other.rsrc", *b"PLR2"));
        }
        Payload {
            dirs: Vec::new(),
            files,
            volumes: ["Install Disk", "Disk 1", "Disk 2"]
                .into_iter()
                .map(|name| {
                    (
                        name.into(),
                        crate::disk_image::DiskImageVolumeInfo {
                            attributes: 0x0080,
                            ..Default::default()
                        },
                    )
                })
                .collect(),
            installer_roots: Vec::new(),
            skipped_disk_image_errors: Vec::new(),
            packed_originals: vec![packed_playroom()],
        }
    }

    fn packed_playroom() -> PayloadFile {
        PayloadFile {
            name: "Install Disk/Color Playroom/PlayRoom".into(),
            data: b"packed PlayRoom".to_vec().into(),
            rsrc: Vec::new(),
            file_type: *b"SQUZ",
            creator: *b"BrSq",
            finder_flags: 0,
            executable_priority: 1,
            created_date: 0,
            modified_date: 0,
        }
    }

    #[test]
    fn bbkr_manifest_stages_multidisk_resources_beside_installed_application() {
        let mut payload = multidisk_install_payload(false);
        let web_payload = payload.clone();
        let output_directory = installer_output_directory(&payload);
        stage_bbkr_installer_files(&mut payload, &output_directory);
        place_installer_outputs_on_boot_volume(&mut payload, &output_directory);
        keep_media_packed_for_installer(&mut payload, None);
        assert_eq!(payload.files.len(), 8);
        // The staged copies go straight to the boot volume. The install disk's
        // own PlayRoom keeps its catalogue path and goes back to its packed
        // original, although the expanded copy has the same path below
        // "Installed Applications".
        let source = payload
            .files
            .iter()
            .find(|file| file.name == "Install Disk/Color Playroom/PlayRoom")
            .unwrap();
        assert_eq!(&source.data[..], b"packed PlayRoom");
        assert!(source.rsrc.is_empty());
        assert_eq!((source.file_type, source.creator), (*b"SQUZ", *b"BrSq"));
        assert!(payload.files.iter().any(|file| {
            file.name == "Installed Applications/Install Disk/Color Playroom/PlayRoom"
                && file.file_type == *b"APPL"
                && file.rsrc == [1, 2, 3]
                && file.executable_priority == 2
        }));
        assert!(payload
            .dirs
            .iter()
            .any(|dir| dir == "Installed Applications/Install Disk/Color Playroom/PR Resources"));
        assert!(payload.files.iter().any(|file| {
            file.name
                == "Installed Applications/Install Disk/Color Playroom/PR Resources/MainPlayRoom.rsrc"
                && file.rsrc == [1, 2, 3]
        }));
        assert!(payload
            .files
            .iter()
            .any(|file| { file.name == "Disk 2/Color Playroom/MainPlayRoom.rsrc" }));

        // The same holds after web-pack serialization and loading.
        let pack = pack_payload_for_web(web_payload).unwrap();
        let mut runner = new_runner();
        let mut loader = WebPackLoader::new(&mut runner, &pack).unwrap().unwrap();
        while !loader.load_next_chunk(&mut runner, 1024).unwrap() {}
        let source = runner
            .vfs_file_snapshot("Install Disk/Color Playroom/PlayRoom")
            .unwrap();
        assert_eq!(&source.data_fork[..], b"packed PlayRoom");
        assert!(source.resource_fork.is_empty());
        assert_eq!(source.file_type, u32::from_be_bytes(*b"SQUZ"));
        assert_eq!(source.creator, u32::from_be_bytes(*b"BrSq"));
        let installed = runner
            .vfs_file_snapshot(
                "Installed Applications/Install Disk/Color Playroom/PR Resources/MainPlayRoom.rsrc",
            )
            .unwrap();
        assert_eq!(installed.resource_fork, [1, 2, 3]);
        assert!(!runner.dispatcher().vfs_path_is_read_only(&installed.path));
        assert!(runner
            .dispatcher()
            .vfs_path_is_read_only("Disk 2/Color Playroom/MainPlayRoom.rsrc"));
    }

    #[test]
    fn an_incomplete_bbkr_manifest_stages_nothing_and_creates_no_folders() {
        let mut payload = multidisk_install_payload(true);
        let output_directory = installer_output_directory(&payload);
        stage_bbkr_installer_files(&mut payload, &output_directory);
        place_installer_outputs_on_boot_volume(&mut payload, &output_directory);
        assert!(payload
            .files
            .iter()
            .all(|file| !file.name.starts_with(&output_directory)));
        assert!(payload
            .dirs
            .iter()
            .all(|dir| !dir.starts_with(&output_directory)));
        // Nothing was staged, so the expanded PlayRoom stays for a direct
        // launch and its packed original waits for the Installer check.
        assert_eq!(payload.packed_originals.len(), 1);
        keep_media_packed_for_installer(&mut payload, None);
        assert!(payload.files.iter().any(|file| {
            file.name == "Install Disk/Color Playroom/PlayRoom" && file.file_type == *b"APPL"
        }));
    }

    #[test]
    fn launching_the_installer_keeps_unstaged_media_packed() {
        // One floppy of the set: no manifest can be staged. When the Installer
        // is the requested executable, it still reads the packed original.
        for (requested, packed) in [(Some("Install Disk/Installer"), true), (None, false)] {
            let mut payload = multidisk_install_payload(true);
            let output_directory = installer_output_directory(&payload);
            stage_bbkr_installer_files(&mut payload, &output_directory);
            place_installer_outputs_on_boot_volume(&mut payload, &output_directory);
            keep_media_packed_for_installer(&mut payload, requested);
            let source = payload
                .files
                .iter()
                .find(|file| file.name == "Install Disk/Color Playroom/PlayRoom")
                .unwrap();
            assert_eq!(source.file_type == *b"SQUZ", packed, "{requested:?}");
            assert_eq!(&source.data[..] == b"packed PlayRoom", packed);
            assert!(payload.packed_originals.is_empty());
        }
    }

    #[test]
    fn vfs_insertion_keeps_media_packed_only_for_the_selected_installer() {
        // The executable that launches decides, as the selection picks it:
        // the runner's preferred path wins, and an exact request for the game
        // is not an Installer launch because the Installer's name contains it.
        const GAME: &str = "Install Disk/Color Playroom/PlayRoom";
        for (installer_name, preferred, launched, packed) in [
            ("Install Disk/Installer", Some("Install Disk/Installer"), "Install Disk/Installer", true),
            (
                "Install Disk/Color Playroom/PlayRoom Installer",
                Some(GAME),
                GAME,
                false,
            ),
            ("Install Disk/Installer", None, GAME, false),
        ] {
            let mut payload = multidisk_install_payload(true);
            // Both applications carry real CODE so either can be selected.
            let code = make_versioned_code_resource_fork([0x01, 0x00, 0x80, 0x00]);
            for file in &mut payload.files {
                if file.file_type == *b"APPL" {
                    file.rsrc = code.clone();
                    if file.creator == *b"bbkr" {
                        file.name = installer_name.into();
                    }
                }
            }
            let mut runner = new_runner();
            runner.set_preferred_executable_path(preferred);
            let mut selected = None;

            insert_payload_into_vfs(&mut runner, payload, &mut selected);

            let selected = selected.expect("an executable is selected");
            assert_eq!(selected.name, launched, "{preferred:?}");
            let source = runner.vfs_file_snapshot(GAME).expect("the game's source file");
            assert_eq!(
                source.file_type == u32::from_be_bytes(*b"SQUZ"),
                packed,
                "{preferred:?}"
            );
        }
    }

    #[test]
    fn powerpc_launch_presents_versioned_opengl_extensions() {
        let mut runner = new_runner();
        let bundled = "System Folder/Extensions/OpenGLMemory";
        runner
            .dispatcher_mut()
            .vfs_rsrc
            .insert(bundled.to_string(), vec![7]);
        install_native_opengl_extensions(&mut runner);

        let engine = runner
            .vfs_file_snapshot("System Folder/Extensions/OpenGLEngine")
            .expect("OpenGLEngine is present");
        assert_eq!(engine.file_type, u32::from_be_bytes(*b"shlb"));
        let fork = ResourceFork::parse(&engine.resource_fork).expect("valid resource fork");
        let vers = fork.get(*b"vers", 1).expect("vers 1");
        assert_eq!(&vers.data[..4], &[0x01, 0x20, 0x80, 0x00]);
        assert_eq!(
            runner.dispatcher().vfs_rsrc.get(bundled),
            Some(&vec![7][..]),
            "an archive's own copy is kept"
        );
    }

    #[test]
    fn installed_files_use_writable_boot_volume_without_unlocking_source_media() {
        let mut runner = new_runner();
        insert_payload_into_vfs(&mut runner, installer_on_source_volume(), &mut None);
        let installed = "Installed Applications/Disk 1/Install/Readme";
        let dispatcher = runner.dispatcher();
        assert_eq!(dispatcher.vfs_data_fork_bytes(installed).unwrap(), b"hello");
        assert!(!dispatcher.vfs_path_is_read_only(installed));
        assert!(dispatcher.vfs_path_is_read_only("Disk 1/Readme"));
        assert_eq!(
            dispatcher.vfs_data_fork_bytes("Disk 1/Readme").unwrap(),
            b"hello"
        );

        // Match a game's direct PBCreate using its launch working directory;
        // do not rely on a Standard File dialog redirecting to a writable disk.
        runner.dispatcher_mut().set_launched_app_path(installed);
        let wd = *runner.dispatcher().app_wd_refnum;
        let mut cpu = crate::cpu::M68kCpu::new();
        let mut bus = crate::memory::MacMemoryBus::new(4 * 1024 * 1024);
        use crate::memory::MemoryBus;
        let pb = 0x10000;
        bus.write_pstring(0x11000, b"New City");
        bus.write_long(pb + 18, 0x11000);
        bus.write_word(pb + 22, wd as u16);
        cpu.write_reg(crate::cpu::Register::A0, pb);
        runner
            .dispatcher_mut()
            .with_process_state(|dispatcher| {
                dispatcher.current_trap_word = 0xA008;
                dispatcher.dispatch_resource(false, 0x08, &mut cpu, &mut bus)
            })
            .unwrap()
            .unwrap();
        assert_eq!(bus.read_word(pb + 16), 0);
        assert!(runner
            .dispatcher()
            .vfs_data_fork_bytes("Installed Applications/Disk 1/Install/New City")
            .is_some());

        runner
            .dispatcher_mut()
            .set_launched_app_path("Disk 1/Readme");
        bus.write_word(pb + 22, *runner.dispatcher().app_wd_refnum as u16);
        cpu.write_reg(crate::cpu::Register::A0, pb);
        runner
            .dispatcher_mut()
            .with_process_state(|dispatcher| {
                dispatcher.current_trap_word = 0xA008;
                dispatcher.dispatch_resource(false, 0x08, &mut cpu, &mut bus)
            })
            .unwrap()
            .unwrap();
        assert_eq!(
            bus.read_word(pb + 16) as i16,
            -44,
            "source disk stays locked"
        );
    }

    #[test]
    fn installed_web_pack_preserves_forks_and_avoids_destination_name_collisions() {
        let mut payload = installer_on_source_volume();
        payload
            .volumes
            .push(("installed applications".into(), Default::default()));
        let pack = pack_payload_for_web(payload).unwrap();
        let mut runner = new_runner();
        let mut loader = WebPackLoader::new(&mut runner, &pack).unwrap().unwrap();
        while !loader.load_next_chunk(&mut runner, 2).unwrap() {}
        let path = "Installed Applications (2)/Disk 1/Install/Readme";
        let file = runner.vfs_file_snapshot(path).unwrap();
        assert_eq!(file.data_fork, b"hello");
        assert_eq!(file.resource_fork, b"rsrc");
        assert!(!runner.dispatcher().vfs_path_is_read_only(path));
        assert!(runner.dispatcher().vfs_path_is_read_only("Disk 1/Readme"));

        let mut writable = installer_on_source_volume();
        writable.volumes.clear();
        let output_directory = installer_output_directory(&writable);
        place_installer_outputs_on_boot_volume(&mut writable, &output_directory);
        assert_eq!(
            writable.files[1].name, "Disk 1/Install/Readme",
            "an installer already on the boot volume keeps existing save paths"
        );
    }

    #[test]
    fn frontend_runner_constructors_preserve_defaults_and_explicit_depths() {
        let default_runner = new_runner();
        assert_eq!(default_runner.configured_screen_depth(), 8);
        assert_eq!(default_runner.configured_powerpc_screen_depth(), 16);

        let addressed_default = new_runner_with_addressing(false);
        assert_eq!(addressed_default.configured_screen_depth(), 8);
        assert_eq!(addressed_default.configured_powerpc_screen_depth(), 16);
        assert!(!addressed_default.bus().addressing_32_bit());

        for depth in [1, 2, 4, 8] {
            let runner = new_runner_with_screen_depth(depth);
            assert_eq!(runner.configured_screen_depth(), depth);
            assert_eq!(runner.configured_powerpc_screen_depth(), u32::from(depth));
        }
    }

    #[test]
    fn parallel_fork_decode_matches_the_sequential_loop() {
        // Build a real SIT-5 archive whose forks exercise compressed and
        // stored entries of assorted sizes; the parallel decode must return
        // exactly what per-entry sequential decompression returns, in entry
        // order, for every worker count the machine picks.
        let mut archive = SitArchive::new();
        for index in 0..17u32 {
            let data: Vec<u8> = (0..(index * 977))
                .map(|byte| (byte * 31 + index) as u8)
                .collect();
            let rsrc: Vec<u8> = (0..(index * 61)).map(|byte| (byte ^ index) as u8).collect();
            archive.add_entry(SitEntry {
                name: format!("file-{index}"),
                data_fork: data,
                resource_fork: rsrc,
                file_type: *b"TEXT",
                creator: *b"ttxt",
                is_folder: false,
                data_method: 0,
                rsrc_method: 0,
                data_ulen: 0,
                rsrc_ulen: 0,
                finder_flags: 0,
                creation_date: 0,
                modification_date: 0,
                is_compressed: false,
                format: stuffit::ArchiveFormat::Sit5,
            });
        }
        let bytes = archive
            .serialize_compressed()
            .expect("serialize SIT-13 test archive");
        let parsed = SitArchive::parse(&bytes).expect("re-parse test archive");
        let entries: Vec<&SitEntry> = parsed
            .entries
            .iter()
            .filter(|entry| !entry.is_folder)
            .collect();
        assert_eq!(entries.len(), 17);
        assert!(
            entries.iter().any(|entry| entry.is_compressed),
            "test archive must exercise real decompression"
        );

        let parallel = decompress_file_entries(&entries);
        for (entry, decoded) in entries.iter().zip(parallel) {
            let sequential = entry.decompressed_forks().expect("sequential decode");
            assert_eq!(
                decoded.expect("parallel decode"),
                sequential,
                "entry {} must decode identically",
                entry.name
            );
        }
    }

    #[test]
    fn live_insertion_rejects_reused_hfsplus_catalog_ids() {
        for kinds in [[2u16, 2], [1, 2], [2, 1], [1, 1]] {
            let mut builder = hfsplus::testutil::HfsPlusImageBuilder::new();
            builder.add_file("First", b"", 0o100644);
            builder.add_file("Other", b"", 0o100644);
            let mut bytes = builder.build();
            // Turn selected records into folders and give both entries the same ID.
            for (name, kind) in ["First", "Other"].into_iter().zip(kinds) {
                let key: Vec<_> = name.encode_utf16().flat_map(u16::to_be_bytes).collect();
                let start = bytes.windows(key.len()).position(|w| w == key).unwrap() + key.len();
                assert_eq!(&bytes[start..start + 2], &[0, 2]);
                bytes[start..start + 2].copy_from_slice(&kind.to_be_bytes());
                bytes[start + 8..start + 12].copy_from_slice(&42u32.to_be_bytes());
            }
            let mut runner = new_runner();
            let before = runner.event_manager_snapshot().queue_len;
            let error = insert_locked_volume_image(&mut runner, &bytes).unwrap_err();
            assert!(error.contains("repeated HFS+ catalog ID"), "{error}");
            let error = insert_owned_volume_image(&mut runner, bytes).unwrap_err();
            assert!(error.contains("repeated HFS+ catalog ID"), "{error}");
            assert_eq!(runner.event_manager_snapshot().queue_len, before);
            assert!(mounted_volume_summary(&runner).is_empty());
        }
    }

    #[test]
    fn live_insertion_preserves_literal_slashes_until_unmount() {
        use crate::systems::macintosh::file_manager::VFS_HFS_LITERAL_SLASH;

        let mut builder = hfsplus::testutil::HfsPlusImageBuilder::new();
        builder.add_file("Read/Me", b"manual", 0o100644);
        let bytes = builder.build();
        let mut runner = new_runner();
        for owned in [false, true] {
            let volume = if owned {
                insert_owned_volume_image(&mut runner, bytes.clone())
            } else {
                insert_locked_volume_image(&mut runner, &bytes)
            }
            .unwrap();
            let path = format!("{}/Read{VFS_HFS_LITERAL_SLASH}Me", volume.name);
            assert_eq!(runner.vfs_file_snapshot(&path).unwrap().data_fork, b"manual");
            assert!(runner.vfs_file_snapshot(&format!("{}/Read/Me", volume.name)).is_none());
            runner.unmount_removable_volume(volume.ref_num).unwrap();
            assert!(runner.vfs_file_snapshot(&path).is_none());
        }
    }

    #[test]
    fn live_insertion_rejects_case_collisions_in_disk_images() {
        let mut builder = hfsplus::testutil::HfsPlusImageBuilder::new();
        builder.add_file("Intro", b"first", 0o100644);
        builder.add_file("INTRO", b"second", 0o100644);
        let bytes = builder.build();
        let mut runner = new_runner();
        let before = runner.event_manager_snapshot().queue_len;
        for owned in [false, true] {
            let result = if owned {
                insert_owned_volume_image(&mut runner, bytes.clone())
            } else {
                insert_locked_volume_image(&mut runner, &bytes)
            };
            assert!(result.unwrap_err().contains("ambiguous guest path"));
            assert_eq!(runner.event_manager_snapshot().queue_len, before);
        }
        let mut valid = hfsplus::testutil::HfsPlusImageBuilder::new();
        valid.add_file("Intro", b"first", 0o100644);
        let volume = insert_owned_volume_image(&mut runner, valid.build()).unwrap();
        assert_eq!(volume.file_count, 1);
        assert_eq!(runner.event_manager_snapshot().queue_len, before + 1);
    }

    #[test]
    fn disk_image_payload_preserves_source_volume_lock_state() {
        let mut builder = hfsplus::testutil::HfsPlusImageBuilder::new();
        builder.add_file("Data File", b"contents", 0o100644);
        let image_bytes = builder.build();
        let image = crate::disk_image::extract_dc42_or_hfs(&image_bytes)
            .unwrap()
            .expect("HFS+ image");
        assert_eq!(image.volume_info.attributes & 0x0080, 0);
        let volume_name = image.volume_name.clone();
        let mut runner = new_runner();
        let mut executable = None;

        insert_payload_into_vfs(
            &mut runner,
            payload_from_disk_image(image, 1).unwrap(),
            &mut executable,
        );

        let volume = runner
            .dispatcher()
            .vfs_volume_by_name(&volume_name)
            .expect("mounted File Manager volume");
        assert_eq!(volume.ref_num, -2);
        assert_eq!(volume.attributes & 0x0080, 0, "writable source volume");
        assert_eq!(
            volume.attributes & 0x8000,
            0,
            "software lock must retain the source state"
        );
        assert!(!runner
            .dispatcher()
            .vfs_path_is_read_only(&format!("{volume_name}/Data File")));
    }

    #[test]
    fn web_pack_sources_accept_hfs_images_and_filter_by_classic_mac_path() {
        let mut builder = hfsplus::testutil::HfsPlusImageBuilder::new();
        builder.add_file("keep.dat", b"runtime data", 0o100644);
        builder.add_file("drop.dat", b"unrelated demo", 0o100644);
        let image = builder.build();
        let extracted = crate::disk_image::extract_dc42_or_hfs(&image)
            .unwrap()
            .expect("HFS+ image");
        let volume_name = extracted.volume_name;
        let volume_info = extracted.volume_info;

        let packed = pack_game_sources_for_web(&[&image], &["HFS+ Disk Image:keep.dat"])
            .expect("HFS source should pack");

        assert_eq!(&packed[0..4], VOLUME_WEB_PACK_MAGIC);
        let (volumes, total_entries, mut offset) = read_volume_web_pack_header(&packed);
        assert_eq!(volumes.len(), 1);
        assert_eq!(volumes[0].0, volume_name);
        assert_eq!(total_entries, 1);
        let name_len = read_u16_be(&packed, &mut offset).unwrap() as usize;
        let name = read_exact(&packed, &mut offset, name_len).unwrap();
        assert_eq!(name, b"HFS+ Disk Image/keep.dat");

        let mut runner = new_runner();
        let mut loader = WebPackLoader::new(&mut runner, &packed).unwrap().unwrap();
        while !loader.load_next_chunk(&mut runner, 3).unwrap() {}
        let mounted = runner
            .dispatcher()
            .vfs_volume_by_name(&volume_name)
            .expect("packed disk-image root should remain a mounted volume");
        assert_eq!(mounted.file_count, volume_info.file_count);
        assert_eq!(
            mounted.attributes, volume_info.attributes,
            "packed disk images preserve source lock state"
        );
        assert_eq!(
            mounted.allocation_block_count,
            volume_info.allocation_block_count
        );
        assert_eq!(
            mounted.allocation_block_size,
            volume_info.allocation_block_size
        );
        assert_eq!(mounted.clump_size, volume_info.clump_size);
        assert_eq!(mounted.free_blocks, volume_info.free_blocks);
        assert_eq!(mounted.bitmap_start, volume_info.bitmap_start);
        assert_eq!(mounted.allocation_pointer, volume_info.allocation_pointer);
        assert_eq!(mounted.allocation_start, volume_info.allocation_start);
        assert_eq!(mounted.next_catalog_id, volume_info.next_catalog_id);
        assert_eq!(mounted.created_date, volume_info.created_date);
        assert_eq!(mounted.modified_date, volume_info.modified_date);
    }

    #[test]
    fn web_pack_sources_merge_files_from_multiple_images() {
        let mut application_builder = hfsplus::testutil::HfsPlusImageBuilder::new();
        application_builder.add_file("Application", b"application fork", 0o100644);
        let application_image = application_builder.build();
        let mut data_builder = hfsplus::testutil::HfsPlusImageBuilder::new();
        data_builder.add_file("Level001", b"level data", 0o100644);
        let data_image = data_builder.build();

        let packed = pack_game_sources_for_web(&[&application_image, &data_image], &[])
            .expect("multiple HFS sources should merge");

        assert_eq!(&packed[0..4], VOLUME_WEB_PACK_MAGIC);
        let (volumes, total_entries, _) = read_volume_web_pack_header(&packed);
        assert_eq!(
            volumes.len(),
            1,
            "matching volume roots should be deduplicated"
        );
        assert_eq!(total_entries, 2);
        assert!(packed
            .windows(b"HFS+ Disk Image/Application".len())
            .any(|window| window == b"HFS+ Disk Image/Application"));
        assert!(packed
            .windows(b"HFS+ Disk Image/Level001".len())
            .any(|window| window == b"HFS+ Disk Image/Level001"));
    }

    fn make_single_resource_fork_bytes(res_type: [u8; 4], res_id: i16, data: &[u8]) -> Vec<u8> {
        let data_offset = 16u32;
        let data_length = (4 + data.len()) as u32;
        let map_offset = data_offset + data_length;
        let type_list_offset = 30u16;
        let ref_list_offset = 10u16;
        let name_list_offset = 40u16;
        let map_length = 52u32;

        let mut bytes = vec![0u8; (map_offset + map_length) as usize];
        let mut header = [0u8; 16];
        header[0..4].copy_from_slice(&data_offset.to_be_bytes());
        header[4..8].copy_from_slice(&map_offset.to_be_bytes());
        header[8..12].copy_from_slice(&data_length.to_be_bytes());
        header[12..16].copy_from_slice(&map_length.to_be_bytes());
        bytes[0..16].copy_from_slice(&header);

        let data_start = data_offset as usize;
        bytes[data_start..data_start + 4].copy_from_slice(&(data.len() as u32).to_be_bytes());
        bytes[data_start + 4..data_start + 4 + data.len()].copy_from_slice(data);

        let map_start = map_offset as usize;
        bytes[map_start..map_start + 16].copy_from_slice(&header);
        bytes[map_start + 24..map_start + 26].copy_from_slice(&type_list_offset.to_be_bytes());
        bytes[map_start + 26..map_start + 28].copy_from_slice(&name_list_offset.to_be_bytes());

        let type_list_start = map_start + type_list_offset as usize;
        bytes[type_list_start..type_list_start + 2].copy_from_slice(&0u16.to_be_bytes());
        bytes[type_list_start + 2..type_list_start + 6].copy_from_slice(&res_type);
        bytes[type_list_start + 6..type_list_start + 8].copy_from_slice(&0u16.to_be_bytes());
        bytes[type_list_start + 8..type_list_start + 10]
            .copy_from_slice(&ref_list_offset.to_be_bytes());

        let ref_list_start = map_start + type_list_offset as usize + ref_list_offset as usize;
        bytes[ref_list_start..ref_list_start + 2].copy_from_slice(&(res_id as u16).to_be_bytes());
        bytes[ref_list_start + 2..ref_list_start + 4].copy_from_slice(&0xFFFFu16.to_be_bytes());
        bytes[ref_list_start + 5..ref_list_start + 8].copy_from_slice(&0u32.to_be_bytes()[1..4]);

        bytes
    }

    fn make_versioned_code_resource_fork(version: [u8; 4]) -> Vec<u8> {
        crate::managers::resource::serialize_resource_fork(&[
            crate::managers::resource::ResourceForkEntry {
                res_type: *b"CODE",
                id: 0,
                name: Vec::new(),
                data: vec![0; 128],
                attrs: 0,
            },
            crate::managers::resource::ResourceForkEntry {
                res_type: *b"vers",
                id: 1,
                name: Vec::new(),
                data: version.to_vec(),
                attrs: 0,
            },
        ])
        .expect("serialize versioned application resource fork")
    }

    fn make_fat_application_resource_fork(cfrg: Vec<u8>) -> Vec<u8> {
        crate::managers::resource::serialize_resource_fork(&[
            crate::managers::resource::ResourceForkEntry {
                res_type: *b"CODE",
                id: 0,
                name: Vec::new(),
                data: vec![0; 128],
                attrs: 0,
            },
            crate::managers::resource::ResourceForkEntry {
                res_type: *b"cfrg",
                id: 0,
                name: Vec::new(),
                data: cfrg,
                attrs: 0,
            },
        ])
        .expect("serialize fat application resource fork")
    }

    fn make_macbinary_application(name: &str, data: &[u8], rsrc: &[u8]) -> Vec<u8> {
        assert!(name.len() <= 63);
        let data_padded_len = (data.len() + 127) & !127;
        let rsrc_padded_len = (rsrc.len() + 127) & !127;
        let mut bytes = vec![0; 128 + data_padded_len + rsrc_padded_len];
        bytes[1] = name.len() as u8;
        bytes[2..2 + name.len()].copy_from_slice(name.as_bytes());
        bytes[65..69].copy_from_slice(b"APPL");
        bytes[69..73].copy_from_slice(b"TEST");
        bytes[83..87].copy_from_slice(&(data.len() as u32).to_be_bytes());
        bytes[87..91].copy_from_slice(&(rsrc.len() as u32).to_be_bytes());
        bytes[128..128 + data.len()].copy_from_slice(data);
        let rsrc_start = 128 + data_padded_len;
        bytes[rsrc_start..rsrc_start + rsrc.len()].copy_from_slice(rsrc);
        bytes
    }

    fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let cursor = Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(cursor);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in entries {
            writer.start_file(name, options).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    struct TestWebPackEntry<'a> {
        name: &'a str,
        file_type: [u8; 4],
        creator: [u8; 4],
        finder_flags: u16,
        data: &'a [u8],
        rsrc: &'a [u8],
    }

    fn make_web_pack(entries: &[TestWebPackEntry<'_>]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(WEB_PACK_MAGIC);
        bytes.extend_from_slice(&(entries.len() as u32).to_be_bytes());
        for entry in entries {
            bytes.extend_from_slice(&(entry.name.len() as u16).to_be_bytes());
            bytes.extend_from_slice(entry.name.as_bytes());
            bytes.extend_from_slice(&entry.file_type);
            bytes.extend_from_slice(&entry.creator);
            bytes.extend_from_slice(&entry.finder_flags.to_be_bytes());
            bytes.extend_from_slice(&(entry.data.len() as u32).to_be_bytes());
            bytes.extend_from_slice(entry.data);
            bytes.extend_from_slice(&(entry.rsrc.len() as u32).to_be_bytes());
            bytes.extend_from_slice(entry.rsrc);
        }
        bytes
    }

    fn read_volume_web_pack_header(
        bytes: &[u8],
    ) -> (
        Vec<(String, crate::disk_image::DiskImageVolumeInfo)>,
        usize,
        usize,
    ) {
        assert_eq!(&bytes[..4], VOLUME_WEB_PACK_MAGIC);
        let mut offset = 4;
        let count = read_u32_be(bytes, &mut offset).unwrap() as usize;
        let mut volumes = Vec::new();
        for _ in 0..count {
            let name_len = read_u16_be(bytes, &mut offset).unwrap() as usize;
            let name =
                String::from_utf8(read_exact(bytes, &mut offset, name_len).unwrap().to_vec())
                    .unwrap();
            volumes.push((
                name,
                crate::disk_image::DiskImageVolumeInfo {
                    attributes: read_u16_be(bytes, &mut offset).unwrap(),
                    file_count: read_u16_be(bytes, &mut offset).unwrap(),
                    allocation_block_count: read_u16_be(bytes, &mut offset).unwrap(),
                    allocation_block_size: read_u32_be(bytes, &mut offset).unwrap(),
                    clump_size: read_u32_be(bytes, &mut offset).unwrap(),
                    free_blocks: read_u16_be(bytes, &mut offset).unwrap(),
                    bitmap_start: read_u16_be(bytes, &mut offset).unwrap(),
                    allocation_pointer: read_u16_be(bytes, &mut offset).unwrap(),
                    allocation_start: read_u16_be(bytes, &mut offset).unwrap(),
                    next_catalog_id: read_u32_be(bytes, &mut offset).unwrap(),
                    created_date: read_u32_be(bytes, &mut offset).unwrap(),
                    modified_date: read_u32_be(bytes, &mut offset).unwrap(),
                },
            ));
        }
        let total_entries = read_u32_be(bytes, &mut offset).unwrap() as usize;
        (volumes, total_entries, offset)
    }

    fn make_legacy_web_pack(entry: &TestWebPackEntry<'_>) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(LEGACY_WEB_PACK_MAGIC);
        bytes.extend_from_slice(&1u32.to_be_bytes());
        bytes.extend_from_slice(&(entry.name.len() as u16).to_be_bytes());
        bytes.extend_from_slice(entry.name.as_bytes());
        bytes.extend_from_slice(&entry.file_type);
        bytes.extend_from_slice(&(entry.data.len() as u32).to_be_bytes());
        bytes.extend_from_slice(entry.data);
        bytes.extend_from_slice(&(entry.rsrc.len() as u32).to_be_bytes());
        bytes.extend_from_slice(entry.rsrc);
        bytes
    }

    fn minimal_raw_filesystem_image(signature: u16) -> Vec<u8> {
        let mut bytes = vec![0; 2048];
        bytes[1024..1026].copy_from_slice(&signature.to_be_bytes());
        bytes
    }

    #[test]
    fn web_pack_loader_is_opt_in_for_kpk_payloads() {
        let mut runner = new_runner();

        assert!(WebPackLoader::new(&mut runner, b"not a web pack")
            .unwrap()
            .is_none());
    }

    #[test]
    fn web_pack_loader_keeps_legacy_kpk1_compatibility() {
        let entry = TestWebPackEntry {
            name: "Folder/Legacy",
            file_type: *b"TEXT",
            creator: *b"ttxt",
            finder_flags: 0x4000,
            data: b"legacy",
            rsrc: &[],
        };
        let pack = make_legacy_web_pack(&entry);
        let mut runner = new_runner();
        let mut loader = WebPackLoader::new(&mut runner, &pack).unwrap().unwrap();

        while !loader.load_next_chunk(&mut runner, 2).unwrap() {}

        assert_eq!(
            runner.dispatcher().vfs.get("Folder/Legacy"),
            Some(&b"legacy".to_vec()[..])
        );
        let metadata = runner
            .dispatcher_mut()
            .vfs_file_metadata("Folder/Legacy")
            .expect("legacy metadata");
        assert_eq!(metadata.file_type, u32::from_be_bytes(*b"TEXT"));
        assert_eq!(metadata.creator, u32::from_be_bytes(*b"????"));
        assert_eq!(metadata.finder_flags, 0);
    }

    #[test]
    fn web_pack_loader_mounts_unicode_volume_metadata() {
        let info = crate::disk_image::DiskImageVolumeInfo {
            attributes: 0x8000,
            file_count: 7,
            allocation_block_count: 4096,
            allocation_block_size: 2048,
            clump_size: 8192,
            free_blocks: 123,
            bitmap_start: 4,
            allocation_pointer: 9,
            allocation_start: 12,
            next_catalog_id: 42,
            created_date: 0x1234_5678,
            modified_date: 0x8765_4321,
        };
        let pack = pack_payload_for_web(Payload {
            dirs: Vec::new(),
            files: vec![PayloadFile {
                name: "Bolo™ CD/Data".to_string(),
                data: b"disc data".to_vec().into(),
                rsrc: Vec::new(),
                file_type: *b"DATA",
                creator: *b"TEST",
                finder_flags: 0,
                executable_priority: 1,
                created_date: 0,
                modified_date: 0,
            }],
            volumes: vec![("Bolo™ CD".to_string(), info)],
            installer_roots: Vec::new(),
            skipped_disk_image_errors: Vec::new(),
            packed_originals: Vec::new(),
        })
        .unwrap();
        let mut runner = new_runner();
        let mut loader = WebPackLoader::new(&mut runner, &pack).unwrap().unwrap();

        while !loader.load_next_chunk(&mut runner, 2).unwrap() {}

        let volume = runner
            .dispatcher()
            .vfs_volume_by_name("Bolo™ CD")
            .expect("Unicode volume name should survive the web pack");
        assert_eq!(volume.file_count, 7);
        assert_eq!(volume.allocation_block_size, 2048);
        assert_eq!(volume.clump_size, 8192);
        assert_eq!(volume.next_catalog_id, 42);
        assert_eq!(volume.created_date, 0x1234_5678);
        assert_eq!(volume.modified_date, 0x8765_4321);
        assert_eq!(
            runner.dispatcher().vfs.get("Bolo™ CD/Data"),
            Some(&b"disc data".to_vec()[..])
        );
    }

    #[test]
    fn web_pack_loader_rejects_truncated_volume_metadata_before_mounting() {
        let mut pack = Vec::from(VOLUME_WEB_PACK_MAGIC.as_slice());
        pack.extend_from_slice(&1u32.to_be_bytes());
        pack.extend_from_slice(&7u16.to_be_bytes());
        pack.extend_from_slice(b"Partial");
        let mut runner = new_runner();

        let err = match WebPackLoader::new(&mut runner, &pack) {
            Ok(_) => panic!("truncated volume metadata should be rejected"),
            Err(err) => err,
        };

        assert!(err.contains("truncated"), "{err}");
        assert!(runner.dispatcher().vfs_volume_by_name("Partial").is_none());
    }

    #[test]
    fn web_pack_loader_mounts_forks_incrementally() {
        let data = b"abcdefghijkl".to_vec();
        let rsrc = make_single_resource_fork_bytes(*b"DLOG", 4000, b"dialog");
        let pack = make_web_pack(&[
            TestWebPackEntry {
                name: "Folder/Data",
                file_type: *b"TEXT",
                creator: *b"ttxt",
                finder_flags: 0x4000,
                data: &data,
                rsrc: &[],
            },
            TestWebPackEntry {
                name: "Folder/Sidecar.rsrc",
                file_type: *b"rsrc",
                creator: *b"RSED",
                finder_flags: 0,
                data: &rsrc,
                rsrc: &[],
            },
        ]);
        let mut runner = new_runner();
        let mut loader = WebPackLoader::new(&mut runner, &pack).unwrap().unwrap();

        assert_eq!(loader.total_entries(), 2);
        assert_eq!(loader.loaded_entries(), 0);
        assert!(loader.archive_bytes_total() > data.len() + rsrc.len());

        assert!(!loader.load_next_chunk(&mut runner, 4).unwrap());
        assert_eq!(loader.loaded_entries(), 0);
        assert!(runner.dispatcher().vfs.is_empty());
        assert!(loader.archive_bytes_loaded() > WEB_PACK_MAGIC.len());

        let mut calls = 1;
        while !loader.load_next_chunk(&mut runner, 4).unwrap() {
            calls += 1;
            assert!(calls < 64, "incremental web-pack load did not finish");
        }

        assert_eq!(loader.loaded_entries(), 2);
        assert_eq!(runner.dispatcher().vfs.get("Folder/Data"), Some(&data[..]));
        assert_eq!(
            runner.dispatcher().vfs.get("Folder/Sidecar.rsrc"),
            Some(&rsrc[..])
        );
        assert_eq!(
            runner.dispatcher().vfs_rsrc.get("Folder/Sidecar.rsrc"),
            Some(&rsrc[..])
        );
        let data_metadata = runner
            .dispatcher_mut()
            .vfs_file_metadata("Folder/Data")
            .expect("packed data metadata");
        assert_eq!(data_metadata.file_type, u32::from_be_bytes(*b"TEXT"));
        assert_eq!(data_metadata.creator, u32::from_be_bytes(*b"ttxt"));
        assert_eq!(data_metadata.finder_flags, 0x4000);
        match loader.finish(&mut runner) {
            Ok(_) => panic!("non-executable web pack should not finish as a loaded app"),
            Err(err) => assert!(err.contains("No executable found in web pack")),
        }
    }

    #[test]
    fn web_pack_loader_skips_relative_remove_paths_after_executable_parent_known() {
        let app_data = b"app-data".to_vec();
        let app_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, b"code");
        let skipped_rsrc = vec![7; 64];
        let kept_data = b"keep".to_vec();
        let pack = make_web_pack(&[
            TestWebPackEntry {
                name: "Game/Game App",
                file_type: *b"APPL",
                creator: *b"TEST",
                finder_flags: 0,
                data: &app_data,
                rsrc: &app_rsrc,
            },
            TestWebPackEntry {
                name: "Game/Plug-Ins/MAGMA",
                file_type: *b"DATA",
                creator: *b"TEST",
                finder_flags: 0,
                data: &[],
                rsrc: &skipped_rsrc,
            },
            TestWebPackEntry {
                name: "Game/Plug-Ins/Keep",
                file_type: *b"DATA",
                creator: *b"TEST",
                finder_flags: 0,
                data: &kept_data,
                rsrc: &[],
            },
        ]);
        let mut runner = new_runner();
        let mut loader =
            WebPackLoader::new_with_remove_paths(&mut runner, &pack, &["Plug-Ins/MAGMA"])
                .unwrap()
                .unwrap();

        while !loader.load_next_chunk(&mut runner, 4).unwrap() {}

        assert_eq!(loader.loaded_entries(), 3);
        assert_eq!(
            runner.dispatcher().vfs.get("Game/Game App"),
            Some(&app_data[..])
        );
        assert_eq!(
            runner.dispatcher().vfs_rsrc.get("Game/Game App"),
            Some(&app_rsrc[..])
        );
        assert!(!runner.dispatcher().vfs.contains_key("Game/Plug-Ins/MAGMA"));
        assert!(!runner
            .dispatcher()
            .vfs_rsrc
            .contains_key("Game/Plug-Ins/MAGMA"));
        assert_eq!(
            runner.dispatcher().vfs.get("Game/Plug-Ins/Keep"),
            Some(&kept_data[..])
        );
    }

    #[test]
    fn unsupported_nested_disk_image_is_preserved_as_payload_file() {
        let image = minimal_raw_filesystem_image(0x482B);
        let payload = payload_from_forks(
            "Extras/Unsupported.img",
            image.clone(),
            Vec::new(),
            *b"dImg",
            *b"ddsk",
            0,
            1,
        )
        .expect("unsupported nested image should not abort archive payload loading");

        assert!(payload.dirs.is_empty());
        assert_eq!(payload.files.len(), 1);
        assert_eq!(payload.files[0].name, "Extras/Unsupported.img");
        assert_eq!(payload.files[0].data, image);
        assert_eq!(payload.files[0].file_type, *b"dImg");
        assert_eq!(payload.files[0].creator, *b"ddsk");
        assert_eq!(payload.skipped_disk_image_errors.len(), 1);
        assert!(
            payload.skipped_disk_image_errors[0].contains("HFS+"),
            "error should preserve the unsupported filesystem detail"
        );
    }

    #[test]
    fn no_executable_archive_error_mentions_skipped_nested_disk_image() {
        let errors =
            vec!["Disk image Extras/Unsupported.img data fork: Image is HFS+, not HFS".to_string()];

        assert_eq!(
            no_executable_archive_error(&errors),
            "No executable found in archive; skipped nested disk image: Disk image Extras/Unsupported.img data fork: Image is HFS+, not HFS"
        );
    }

    #[test]
    fn filter_suite_does_not_auto_launch_unrelated_companion_app() {
        let mut runner = new_runner();
        let mut payload = Payload {
            dirs: Vec::new(),
            files: Vec::new(),
            volumes: Vec::new(),
            installer_roots: Vec::new(),
            skipped_disk_image_errors: Vec::new(),
            packed_originals: Vec::new(),
        };
        for name in ["Suite/Filter One", "Suite/Filter Two"] {
            payload.files.push(PayloadFile {
                name: name.into(),
                data: ProcessForkBytes::default(),
                rsrc: Vec::new(),
                file_type: *b"8BFM",
                creator: *b"FILT",
                finder_flags: 0,
                executable_priority: 1,
                created_date: 0,
                modified_date: 0,
            });
        }
        payload.files.push(PayloadFile {
            name: "Suite/Art Gallery/Viewer".into(),
            data: ProcessForkBytes::default(),
            rsrc: Vec::new(),
            file_type: *b"APPL",
            creator: *b"VIEW",
            finder_flags: 0,
            executable_priority: 1,
            created_date: 0,
            modified_date: 0,
        });

        assert!(reject_filter_suite_without_host(&payload, &runner)
            .unwrap_err()
            .contains("Photoshop-compatible filters"));
        let packed = pack_payload_for_web(payload.clone()).unwrap();
        let packed_error = match load_game(&mut runner, &packed) {
            Ok(_) => panic!("web pack incorrectly launched a companion application"),
            Err(error) => error,
        };
        assert!(packed_error.contains("Photoshop-compatible filters"));
        payload.files.last_mut().unwrap().creator = *b"FILT";
        assert!(reject_filter_suite_without_host(&payload, &runner).is_ok());
        payload.files.last_mut().unwrap().creator = *b"VIEW";
        payload.files.last_mut().unwrap().name = "Suite/Viewer".into();
        assert!(reject_filter_suite_without_host(&payload, &runner).is_err());
        for file in payload.files.iter_mut().take(2) {
            file.name = file.name.replace("Suite/", "Suite/Plug-ins/");
        }
        assert!(reject_filter_suite_without_host(&payload, &runner).is_ok());
        for file in payload.files.iter_mut().take(2) {
            file.name = file.name.replace("Suite/Plug-ins/", "Suite/");
        }
        payload.files.last_mut().unwrap().name = "Suite/Art Gallery/Viewer".into();
        runner.set_preferred_executable_path(Some("Suite/Art Gallery/Viewer"));
        assert!(reject_filter_suite_without_host(&payload, &runner).is_ok());
    }

    #[test]
    fn web_pack_loader_caps_initial_large_fork_reserve() {
        assert_eq!(initial_web_pack_fork_capacity(128), 128);
        assert_eq!(
            initial_web_pack_fork_capacity(WEB_PACK_INITIAL_FORK_RESERVE_BYTES + 1),
            WEB_PACK_INITIAL_FORK_RESERVE_BYTES
        );
    }

    #[test]
    fn executable_selection_prefers_real_data_fork_app_over_larger_manual() {
        let manual_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 1024]);
        let app_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let mut selected = None;

        maybe_select_executable(
            &mut selected,
            "Sample App/Sample Manual",
            &[],
            &manual_rsrc,
            true,
            0,
            *b"????",
            1,
        );
        maybe_select_executable(
            &mut selected,
            "Sample App/Sample Runtime",
            &[0],
            &app_rsrc,
            true,
            322_352,
            *b"????",
            1,
        );

        let selected = selected.expect("expected an executable candidate");
        assert_eq!(selected.name, "Sample App/Sample Runtime");
    }

    #[test]
    fn executable_selection_prefers_demo_game_over_documentation_app() {
        let game_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let docs_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 256]);

        for docs_first in [false, true] {
            let mut selected = None;
            let mut candidates = [
                ("Game Folder/Game Demo", &game_rsrc, 300_000usize),
                (
                    "Game Folder/Game Demo Documentation",
                    &docs_rsrc,
                    600_000usize,
                ),
            ];
            if docs_first {
                candidates.reverse();
            }
            for (name, rsrc, data_len) in candidates {
                maybe_select_executable(
                    &mut selected,
                    name,
                    &[0],
                    rsrc,
                    true,
                    data_len,
                    *b"GAME",
                    1,
                );
            }

            assert_eq!(
                selected.expect("expected an executable candidate").name,
                "Game Folder/Game Demo"
            );
        }
    }

    #[test]
    fn executable_selection_prefers_demo_game_over_bundled_helper_app() {
        let game_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let helper_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 256]);

        for helper_first in [false, true] {
            let mut selected = None;
            let mut candidates = [
                (
                    "AvP Demo ƒ/Aliens vs Predator Demo",
                    &game_rsrc,
                    300_000usize,
                    *b"AvPd",
                ),
                (
                    "AvP Demo ƒ/GameRanger Folder/GameRanger",
                    &helper_rsrc,
                    200_000usize,
                    *b"GRgr",
                ),
            ];
            if helper_first {
                candidates.reverse();
            }
            for (name, rsrc, data_len, creator) in candidates {
                maybe_select_executable(
                    &mut selected,
                    name,
                    &[0],
                    rsrc,
                    true,
                    data_len,
                    creator,
                    1,
                );
            }

            assert_eq!(
                selected.expect("expected an executable candidate").name,
                "AvP Demo ƒ/Aliens vs Predator Demo"
            );
        }
    }

    #[test]
    fn executable_selection_prefers_demo_game_over_review_and_order_form() {
        let game_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let viewer_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 256]);

        for viewer_name in ["Super Mines Review", "Order Form"] {
            for viewer_first in [false, true] {
                let mut selected = None;
                let mut candidates = [
                    ("Game Folder/Game Demo", &game_rsrc),
                    (viewer_name, &viewer_rsrc),
                ];
                if viewer_first {
                    candidates.reverse();
                }
                for (name, rsrc) in candidates {
                    maybe_select_executable(&mut selected, name, &[], rsrc, true, 0, *b"GAME", 1);
                }

                assert_eq!(
                    selected.expect("expected an executable candidate").name,
                    "Game Folder/Game Demo"
                );
            }
        }
    }

    #[test]
    fn executable_selection_prefers_folder_named_game_over_larger_companion() {
        let game_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let companion_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 512]);

        for companion_first in [false, true] {
            let mut selected = None;
            let mut candidates = [
                ("Puzzle World/Puzzle World", &game_rsrc),
                ("Puzzle World/Prologue & Finale", &companion_rsrc),
            ];
            if companion_first {
                candidates.reverse();
            }
            for (name, rsrc) in candidates {
                maybe_select_executable(&mut selected, name, &[], rsrc, true, 0, *b"GAME", 1);
            }

            assert_eq!(selected.unwrap().name, "Puzzle World/Puzzle World");
        }
    }

    #[test]
    fn executable_selection_prefers_installed_game_over_larger_level_editor() {
        let game_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let editor_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 256]);

        for editor_first in [false, true] {
            let mut selected = None;
            let mut candidates = [
                ("Harry 1.0.0 ƒ/Harry 1.0.0", &game_rsrc, 400_000usize),
                (
                    "Harry 1.0.0 ƒ/Harry Level Editor ƒ/Harry Editor 1.0.0b3",
                    &editor_rsrc,
                    800_000usize,
                ),
            ];
            if editor_first {
                candidates.reverse();
            }
            for (name, rsrc, data_len) in candidates {
                maybe_select_executable(
                    &mut selected,
                    name,
                    &[0],
                    rsrc,
                    true,
                    data_len,
                    *b"Hary",
                    1,
                );
            }

            assert_eq!(selected.unwrap().name, "Harry 1.0.0 ƒ/Harry 1.0.0");
        }

        let mut editor_only = None;
        maybe_select_executable(
            &mut editor_only,
            "Harry Level Editor ƒ/Harry Editor 1.0.0b3",
            &[0],
            &editor_rsrc,
            true,
            800_000,
            *b"Hary",
            1,
        );
        assert!(editor_only.is_some());
    }

    #[test]
    fn installer_handoff_prefers_new_game_over_new_level_editor() {
        let mut runner = new_runner();
        let baseline = runner
            .vfs_file_summaries()
            .into_iter()
            .map(|file| file.path)
            .collect();
        let game_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let editor_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 256]);
        insert_forks_into_vfs(
            &mut runner,
            "Harry 1.0.0 ƒ/Harry 1.0.0",
            vec![0; 400_000],
            game_rsrc,
            *b"APPL",
            *b"Hary",
            0,
        );
        insert_forks_into_vfs(
            &mut runner,
            "Harry 1.0.0 ƒ/Harry Level Editor ƒ/Harry Editor 1.0.0b3",
            vec![0; 800_000],
            editor_rsrc,
            *b"APPL",
            *b"Hary",
            0,
        );

        assert_eq!(
            select_installed_application(&mut runner, &baseline).as_deref(),
            Some("Harry 1.0.0 ƒ/Harry 1.0.0")
        );
    }

    /// An archive holding only an installer, launched with it, and the
    /// archive's file list.
    fn installer_archive_runner() -> (FixtureRunner, std::collections::BTreeSet<String>) {
        let mut runner = new_runner();
        insert_forks_into_vfs(
            &mut runner,
            "Disk/Installer",
            Vec::new(),
            make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]),
            *b"APPL",
            *b"bjbc",
            0,
        );
        runner
            .dispatcher_mut()
            .set_launched_app_path("Disk/Installer");
        let baseline = runner
            .vfs_file_summaries()
            .into_iter()
            .map(|file| file.path)
            .collect();
        insert_forks_into_vfs(
            &mut runner,
            "MacintoshHD/Game ƒ/Game",
            vec![0; 4096],
            make_single_resource_fork_bytes(*b"CODE", 0, &[0; 256]),
            *b"APPL",
            *b"GAME",
            0,
        );
        (runner, baseline)
    }

    #[test]
    fn restored_application_replaces_archive_installer() {
        let (mut runner, baseline) = installer_archive_runner();

        assert_eq!(
            select_restored_application_with_override(&mut runner, &baseline, true, None)
                .as_deref(),
            Some("MacintoshHD/Game ƒ/Game")
        );
    }

    #[test]
    fn restored_application_follows_executable_override() {
        let (mut runner, baseline) = installer_archive_runner();

        assert_eq!(
            select_restored_application_with_override(
                &mut runner,
                &baseline,
                true,
                Some("MacintoshHD/Game ƒ/Game"),
            )
            .as_deref(),
            Some("MacintoshHD/Game ƒ/Game")
        );
        assert_eq!(
            select_restored_application_with_override(
                &mut runner,
                &baseline,
                true,
                Some("Disk/Installer"),
            ),
            None,
            "naming the installer keeps it"
        );
    }

    #[test]
    fn restored_application_replaces_other_archive_application_only_when_named() {
        let (mut runner, baseline) = installer_archive_runner();

        assert_eq!(
            select_restored_application_with_override(&mut runner, &baseline, false, None),
            None
        );
        assert_eq!(
            select_restored_application_with_override(
                &mut runner,
                &baseline,
                false,
                Some("Game ƒ/Game"),
            )
            .as_deref(),
            Some("MacintoshHD/Game ƒ/Game")
        );
    }

    #[test]
    fn restored_files_without_application_keep_archive_installer() {
        let mut runner = new_runner();
        runner
            .dispatcher_mut()
            .set_launched_app_path("Disk/Installer");
        let baseline = runner
            .vfs_file_summaries()
            .into_iter()
            .map(|file| file.path)
            .collect();
        insert_forks_into_vfs(
            &mut runner,
            "MacintoshHD/Game Prefs",
            vec![1, 2, 3],
            Vec::new(),
            *b"pref",
            *b"GAME",
            0,
        );

        assert_eq!(
            select_restored_application_with_override(&mut runner, &baseline, true, None),
            None
        );
    }

    #[test]
    fn executable_selection_prefers_powerpc_demo_over_registration_utility() {
        let game_rsrc = make_single_resource_fork_bytes(*b"cfrg", 0, &make_cfrg(0, 0));
        let game_data = make_minimal_pef(*b"pwpc");
        let utility_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 256]);

        for utility_name in ["Register", "Game Registration"] {
            for utility_first in [false, true] {
                for explicit_utility in [false, true] {
                    let mut selected = None;
                    let mut candidates = [
                        ("Game Folder/Game Demo", game_data.as_slice(), &game_rsrc),
                        (utility_name, &[0][..], &utility_rsrc),
                    ];
                    if utility_first {
                        candidates.reverse();
                    }
                    for (name, data, rsrc) in candidates {
                        maybe_select_executable_with_override_and_preference(
                            &mut selected,
                            name,
                            data,
                            rsrc,
                            true,
                            data.len(),
                            *b"TEST",
                            1,
                            explicit_utility.then_some(utility_name),
                            false,
                        );
                    }
                    assert_eq!(
                        selected.unwrap().name,
                        if explicit_utility {
                            utility_name
                        } else {
                            "Game Folder/Game Demo"
                        }
                    );
                }
            }
        }
    }

    #[test]
    fn executable_selection_prefers_classic_over_os_x_sibling() {
        let rsrc = make_single_resource_fork_bytes(*b"cfrg", 0, &make_cfrg(0, 0));
        let data = make_minimal_pef(*b"pwpc");
        let classic = "Installer/Game/Game for OS 8 or 9 (Demo)";
        let os_x = "Installer/Game/Game for OS X (Demo)";

        for os_x_first in [false, true] {
            let mut selected = None;
            let mut candidates = [(classic, 1_000usize), (os_x, 2_000usize)];
            if os_x_first {
                candidates.reverse();
            }
            for (name, data_len) in candidates {
                maybe_select_executable_with_override_and_preference(
                    &mut selected,
                    name,
                    &data,
                    &rsrc,
                    true,
                    data_len,
                    *b"GAME",
                    1,
                    None,
                    false,
                );
            }
            assert_eq!(selected.unwrap().name, classic);
        }

        let mut selected = None;
        for (name, data_len) in [(classic, 1_000usize), (os_x, 2_000usize)] {
            maybe_select_executable_with_override_and_preference(
                &mut selected,
                name,
                &data,
                &rsrc,
                true,
                data_len,
                *b"GAME",
                1,
                Some(os_x),
                false,
            );
        }
        assert_eq!(selected.unwrap().name, os_x);

        let mut selected = None;
        let classic_editor = "Installer/Game/Game for OS 9 Editor";
        for (name, data_len) in [(os_x, 2_000usize), (classic_editor, 1_000usize)] {
            maybe_select_executable_with_override_and_preference(
                &mut selected,
                name,
                &data,
                &rsrc,
                true,
                data_len,
                *b"GAME",
                1,
                None,
                false,
            );
        }
        assert_eq!(selected.unwrap().name, os_x);
    }

    #[test]
    fn executable_selection_prefers_user_app_over_system_folder_utility() {
        let utility_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 256]);
        let game_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let mut selected = None;

        maybe_select_executable(
            &mut selected,
            "Demo Disk/System Folder/Apple Menu Items/Stickies",
            &[0],
            &utility_rsrc,
            true,
            38,
            *b"notz",
            1,
        );
        maybe_select_executable(
            &mut selected,
            "Demo Disk/Pathways into Darkness",
            &[],
            &game_rsrc,
            true,
            0,
            *b"p.th",
            1,
        );

        let selected = selected.expect("expected an executable candidate");
        assert_eq!(selected.name, "Demo Disk/Pathways into Darkness");
    }

    #[test]
    fn executable_selection_prefers_exact_override_over_larger_substring_match() {
        let app_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let installer_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 256]);
        let mut selected = None;

        maybe_select_executable_with_override(
            &mut selected,
            "DOOM II/DOOM II",
            &[0],
            &app_rsrc,
            true,
            422_288,
            *b"????",
            1,
            Some("DOOM II/DOOM II"),
        );
        maybe_select_executable_with_override(
            &mut selected,
            "DOOM II/DOOM II Installer",
            &[0],
            &installer_rsrc,
            true,
            9_871_672,
            *b"????",
            1,
            Some("DOOM II/DOOM II"),
        );

        let selected = selected.expect("expected an executable candidate");
        assert_eq!(selected.name, "DOOM II/DOOM II");
    }

    #[test]
    fn executable_selection_prefers_newer_version_of_same_application_family() {
        let full_rsrc = make_versioned_code_resource_fork([0x01, 0x00, 0x80, 0x00]);
        let demo_rsrc = make_versioned_code_resource_fork([0x01, 0x20, 0x80, 0x00]);

        for newest_first in [false, true] {
            let mut selected = None;
            let mut candidates = [
                ("Collection/Product", &full_rsrc, 900_000usize),
                ("Collection/Product Demo", &demo_rsrc, 100_000usize),
            ];
            if newest_first {
                candidates.reverse();
            }

            for (name, rsrc, data_len) in candidates {
                maybe_select_executable(
                    &mut selected,
                    name,
                    &[0],
                    rsrc,
                    true,
                    data_len,
                    *b"GAME",
                    1,
                );
            }

            assert_eq!(
                selected.expect("expected an executable candidate").name,
                "Collection/Product Demo"
            );
        }
    }

    #[test]
    fn executable_selection_does_not_launch_a_nested_updater_payload() {
        let version = [0x01, 0x20, 0x80, 0x00];
        let demo_rsrc = make_versioned_code_resource_fork(version);
        let updater_rsrc = make_versioned_code_resource_fork(version);
        let mut selected = None;

        maybe_select_executable(
            &mut selected,
            "Gridz 1.2/Gridz 1.2 Demo Installer/Gridz Demo ƒ/Gridz™ Demo",
            &[0],
            &demo_rsrc,
            true,
            687_530,
            *b"Grdz",
            1,
        );
        maybe_select_executable(
            &mut selected,
            "Gridz 1.2/Gridz 1.2 Updater/Gridz™",
            &[0],
            &updater_rsrc,
            true,
            697_464,
            *b"Grdz",
            1,
        );

        assert_eq!(
            selected.expect("expected an executable candidate").name,
            "Gridz 1.2/Gridz 1.2 Demo Installer/Gridz Demo ƒ/Gridz™ Demo"
        );
    }

    #[test]
    fn preferred_executable_path_selects_smaller_application_in_archive() {
        let rsrc = make_versioned_code_resource_fork([0x01, 0x00, 0x80, 0x00]);
        for game_first in [false, true] {
            let mut selected = None;
            let mut candidates = [
                ("Bundle/Catalog", 1_000_000usize),
                ("Bundle/Game", 100_000usize),
            ];
            if game_first {
                candidates.reverse();
            }
            for (name, data_len) in candidates {
                maybe_select_executable_with_preference(
                    &mut selected,
                    name,
                    &[0],
                    &rsrc,
                    true,
                    data_len,
                    *b"GAME",
                    1,
                    false,
                    Some("Bundle/Game"),
                );
            }
            assert_eq!(selected.unwrap().name, "Bundle/Game");
        }
    }

    #[test]
    fn missing_preferred_executable_path_rejects_fallback() {
        let rsrc = make_versioned_code_resource_fork([0x01, 0x00, 0x80, 0x00]);
        let mut selected = None;
        maybe_select_executable_with_preference(
            &mut selected,
            "Bundle/Catalog",
            &[0],
            &rsrc,
            true,
            1_000_000,
            *b"GAME",
            1,
            false,
            Some("Bundle/Missing"),
        );
        let mut runner = new_runner();
        runner.set_preferred_executable_path(Some("Bundle/Missing"));
        let error = load_selected_executable(&mut runner, &selected.unwrap())
            .err()
            .expect("missing preferred path must fail");
        assert!(error.contains("Preferred executable not found"));
    }

    #[test]
    fn executable_selection_does_not_compare_versions_across_creators() {
        let full_rsrc = make_versioned_code_resource_fork([0x01, 0x00, 0x80, 0x00]);
        let demo_rsrc = make_versioned_code_resource_fork([0x09, 0x00, 0x80, 0x00]);
        let mut selected = None;

        maybe_select_executable(
            &mut selected,
            "Collection/Product",
            &[0],
            &full_rsrc,
            true,
            900_000,
            *b"FULL",
            1,
        );
        maybe_select_executable(
            &mut selected,
            "Collection/Product Demo",
            &[0],
            &demo_rsrc,
            true,
            100_000,
            *b"DEMO",
            1,
        );

        assert_eq!(
            selected.expect("expected an executable candidate").name,
            "Collection/Product"
        );
    }

    #[test]
    fn macbinary_application_mounts_its_forks_under_the_decoded_filename() {
        let data = b"self-readable data fork";
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let macbinary = make_macbinary_application("Self Opening App", data, &rsrc);
        let mut runner = new_runner();

        load_macbinary(&mut runner, &macbinary).expect("MacBinary application should load");

        assert_eq!(
            runner.dispatcher().vfs.get("Self Opening App"),
            Some(&data.to_vec()[..])
        );
        assert_eq!(
            runner.dispatcher().vfs_rsrc.get("Self Opening App"),
            Some(&rsrc[..])
        );
    }

    #[test]
    fn macintosh_session_loads_advances_and_presents_a_headless_application() {
        use crate::api::{AudioFormat, InstructionBudget, PixelFormat};
        use crate::systems::macintosh::session::{MacintoshInput, MacintoshSession};

        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let macbinary = make_macbinary_application("Session App", b"content", &rsrc);
        let mut session = MacintoshSession::new(true, None);
        assert!(!session.status().loaded);
        assert_eq!(session.advance(InstructionBudget(1)).instructions, 0);
        let app = session
            .load_bytes(&macbinary)
            .expect("load application and content");
        assert!(session.status().loaded);
        session.initialize(&app);
        session.deliver_input(MacintoshInput::MouseMove {
            vertical: 12,
            horizontal: 34,
        });
        let advance = session.advance(InstructionBudget(1));
        assert!(advance.instructions <= 1);
        assert_eq!(advance.guest_tick, session.status().guest_tick);
        let frame = session.video_frame().expect("configured Macintosh screen");
        assert_eq!(frame.format, PixelFormat::Rgba8);
        assert_eq!(
            frame.pixels.len(),
            (frame.width * frame.height * 4) as usize
        );
        assert_eq!(
            session.drain_audio().format,
            AudioFormat::Unsigned8BitMono {
                sample_rate_hz: 22_050
            }
        );
    }

    /// Paths of the image from `volume_with_whole_and_split_data_forks`.
    const WHOLE: &str = "Test/Whole";
    const SPLIT: &str = "Test/Split";

    fn write_whole_and_split_image(dir: &std::path::Path) -> (std::path::PathBuf, Vec<u8>) {
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let image = crate::disk_image::volume_with_whole_and_split_data_forks(b"hello", &rsrc);
        let path = dir.join("game.img");
        std::fs::write(&path, &image).unwrap();
        (path, image)
    }

    /// The image-backed state and bytes of the data forks of both files.
    fn whole_and_split_data(runner: &FixtureRunner) -> [(bool, Vec<u8>); 2] {
        [WHOLE, SPLIT].map(|path| {
            let fork = runner.dispatcher().vfs.get_shared(path).expect("data fork");
            (fork.is_image_backed(), fork.to_vec())
        })
    }

    #[test]
    fn launch_images_serve_whole_data_forks_from_the_image_until_written() {
        let dir = tempfile::tempdir().expect("temp dir");
        let (path, image) = write_whole_and_split_image(dir.path());
        let mut runner = new_runner();
        load_game_from_path(&mut runner, &path).expect("game should load");
        assert_eq!(runner.dispatcher().launched_app_path(), Some(WHOLE));

        let split = [b'S'; 512].iter().chain(b"tail").copied().collect::<Vec<_>>();
        assert_eq!(
            whole_and_split_data(&runner),
            [(true, b"hello".to_vec()), (false, split.clone())]
        );
        // Loading the same bytes without the file copies every fork, and the
        // two VFS states compare equal.
        let mut copied = new_runner();
        load_game(&mut copied, &image).expect("game should load from bytes");
        assert_eq!(
            whole_and_split_data(&copied),
            [(false, b"hello".to_vec()), (false, split)]
        );
        assert!(runner.dispatcher().vfs == copied.dispatcher().vfs);

        runner
            .dispatcher_mut()
            .vfs
            .with_entry_mut(WHOLE, |bytes| bytes[0] = b'j');
        assert_eq!(whole_and_split_data(&runner)[0], (false, b"jello".to_vec()));
        assert_eq!(std::fs::read(&path).unwrap(), image);
    }

    #[test]
    fn mounted_volumes_serve_whole_data_forks_from_the_image() {
        let dir = tempfile::tempdir().expect("temp dir");
        let (path, _) = write_whole_and_split_image(dir.path());
        let mut runner = new_runner();
        let mounted = mount_locked_volume_from_path(&mut runner, &path).expect("mount");
        assert_eq!((mounted.name.as_str(), mounted.file_count), ("Test", 2));
        let [whole, split] = whole_and_split_data(&runner);
        assert_eq!(whole, (true, b"hello".to_vec()));
        assert_eq!((split.0, split.1.len()), (false, 516));
    }

    #[test]
    fn host_files_read_through_a_mapping_return_their_bytes() {
        let dir = tempfile::tempdir().expect("temp dir");
        let image = dir.path().join("image.img");
        let bytes = (0..10_000u32).map(|i| i as u8).collect::<Vec<_>>();
        std::fs::write(&image, &bytes).unwrap();
        let read = read_host_file(&image).expect("read image");
        #[cfg(not(target_arch = "wasm32"))]
        assert!(matches!(read, HostFileBytes::Mapped(_)));
        assert_eq!(&*read, &bytes[..]);

        // An empty file cannot be mapped and is read instead.
        let empty = dir.path().join("empty");
        std::fs::write(&empty, []).unwrap();
        assert!(read_host_file(&empty).expect("read empty").is_empty());
        assert!(read_host_file(&dir.path().join("missing")).is_err());
    }

    #[test]
    fn host_directory_mounts_macbinary_and_sidecar_forks() {
        use std::fs;

        let dir = tempfile::tempdir().expect("temp dir");
        let app_data = b"directory application data";
        let app_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        fs::write(
            dir.path().join("Game App.bin"),
            make_macbinary_application("Game App", app_data, &app_rsrc),
        )
        .unwrap();

        let data_rsrc = make_single_resource_fork_bytes(*b"DATA", 128, &[1, 2, 3, 4]);
        fs::create_dir_all(dir.path().join("Nova Files/.rsrc")).unwrap();
        fs::write(dir.path().join("Nova Files/Nova Data 1"), []).unwrap();
        fs::write(dir.path().join("Nova Files/.rsrc/Nova Data 1"), &data_rsrc).unwrap();

        fs::create_dir_all(dir.path().join("Extras/Nested")).unwrap();
        fs::write(
            dir.path().join("Extras/Nested/Companion.bin"),
            make_macbinary_application("Companion", b"nested", &data_rsrc),
        )
        .unwrap();

        let mut runner = new_runner();
        load_game_directory(&mut runner, dir.path()).expect("directory should load");
        assert_eq!(
            runner.dispatcher().vfs.get("Extras/Nested/Companion"),
            Some(&b"nested".to_vec()[..])
        );
        assert_eq!(
            runner.dispatcher().vfs_rsrc.get("Extras/Nested/Companion"),
            Some(&data_rsrc[..])
        );

        assert_eq!(
            runner.dispatcher().vfs.get("Game App"),
            Some(&app_data.to_vec()[..])
        );
        assert_eq!(
            runner.dispatcher().vfs_rsrc.get("Game App"),
            Some(&app_rsrc[..])
        );
        assert_eq!(
            runner
                .dispatcher()
                .vfs
                .get("Nova Files/Nova Data 1")
                .map(<[u8]>::len),
            Some(0)
        );
        assert_eq!(
            runner.dispatcher().vfs_rsrc.get("Nova Files/Nova Data 1"),
            Some(&data_rsrc[..])
        );
        assert_eq!(runner.dispatcher().launched_app_path(), Some("Game App"));
    }

    #[test]
    fn sidecar_application_file_mounts_its_host_tree() {
        use std::fs;

        let dir = tempfile::tempdir().expect("temp dir");
        let app_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        fs::create_dir_all(dir.path().join(".rsrc")).unwrap();
        fs::write(dir.path().join("Game App"), b"sidecar application data").unwrap();
        fs::write(dir.path().join(".rsrc/Game App"), &app_rsrc).unwrap();
        fs::create_dir_all(dir.path().join("Data")).unwrap();
        fs::write(dir.path().join("Data/Level 1"), b"level").unwrap();
        fs::write(dir.path().join(".DS_Store"), b"finder").unwrap();

        let mut runner = new_runner();
        load_game_from_path(&mut runner, &dir.path().join("Game App"))
            .expect("sidecar application should load");

        assert_eq!(
            runner.dispatcher().vfs_rsrc.get("Game App"),
            Some(&app_rsrc[..])
        );
        assert_eq!(
            runner.dispatcher().vfs.get("Data/Level 1"),
            Some(&b"level".to_vec()[..])
        );
        assert!(runner.dispatcher().vfs.get(".DS_Store").is_none());
        assert_eq!(runner.dispatcher().launched_app_path(), Some("Game App"));
    }

    #[test]
    fn macbinary_data_only_file_accepts_omitted_trailing_padding() {
        let data = b"StuffIt archive bytes";
        let padded = make_macbinary_application("Archive.sit", data, &[]);
        let unpadded = &padded[..128 + data.len()];

        let file = parse_macbinary_payload(unpadded, "", 1)
            .expect("data-only MacBinary without trailing padding should parse");
        assert_eq!(file.data, data.to_vec());
        assert!(file.rsrc.is_empty());
        assert!(parse_macbinary_payload(&padded[..128 + data.len() - 1], "", 1).is_err());
    }

    #[test]
    fn macbinary_application_decodes_mac_roman_filename() {
        let data = b"demo data";
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let mut macbinary = make_macbinary_application("Gridz Demo", data, &rsrc);
        macbinary[1] = 11;
        macbinary[2..13].copy_from_slice(b"Gridz\xAA Demo");
        let mut runner = new_runner();

        load_macbinary(&mut runner, &macbinary).expect("MacBinary application should load");

        assert_eq!(
            runner.dispatcher().vfs.get("Gridz™ Demo"),
            Some(&data.to_vec()[..])
        );
    }

    #[test]
    fn macbinary_installer_expands_its_vise_data_fork_before_launch() {
        let app_data = b"installed application data";
        let app_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let installer_data =
            crate::game::vise::make_test_archive("Installed Game", app_data, &app_rsrc);
        let installer_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let macbinary =
            make_macbinary_application("Original Installer", &installer_data, &installer_rsrc);
        let mut runner = new_runner();

        load_macbinary(&mut runner, &macbinary).expect("MacBinary installer should expand");

        assert_eq!(
            runner
                .dispatcher()
                .vfs
                .get("Original Installer/Installed Game"),
            Some(&app_data.to_vec()[..])
        );
        assert!(!runner.dispatcher().vfs.contains_key("Original Installer"));
        assert_eq!(
            runner.dispatcher().launched_app_path(),
            Some("Original Installer/Installed Game")
        );
    }

    // Some older Mac ZIP writers stored UTF-8 names without setting bit 11.
    fn zip_without_utf8_flags(mut bytes: Vec<u8>) -> Vec<u8> {
        for offset in 0..bytes.len().saturating_sub(10) {
            let flag_offset = match &bytes[offset..offset + 4] {
                b"PK\x03\x04" => offset + 6,
                b"PK\x01\x02" => offset + 8,
                _ => continue,
            };
            bytes[flag_offset + 1] &= !8;
        }
        bytes
    }

    #[test]
    fn zip_archive_decodes_unflagged_utf8_names_before_matching_appledouble() {
        let rsrc = make_single_resource_fork_bytes(*b"DATA", 128, b"resource contents");
        let metadata = make_zip_appledouble(&rsrc, b"rsrc", b"TEST");
        let bytes = zip_without_utf8_flags(make_zip(&[
            ("Demo ƒ/Data ƒ/Contents", b"data contents"),
            ("__MACOSX/Demo ƒ/Data ƒ/._Contents", &metadata),
        ]));
        let payload = collect_zip_payload(&bytes).unwrap();
        assert_eq!(payload.files.len(), 1);
        let file = &payload.files[0];
        assert_eq!(file.name, "Demo ƒ/Data ƒ/Contents");
        assert_eq!(file.data, b"data contents");
        assert_eq!(file.rsrc, rsrc);
        assert_eq!(file.file_type, *b"rsrc");
        assert_eq!(file.creator, *b"TEST");
    }

    #[test]
    fn zip_archive_rejects_unsafe_unflagged_utf8_paths() {
        for path in [
            "../Demo ƒ/File",
            "/Demo ƒ/File",
            "Demo ƒ/../File",
            "Demo ƒ\\File",
        ] {
            let bytes = zip_without_utf8_flags(make_zip(&[(path, b"contents")]));
            let error = collect_zip_payload(&bytes).expect_err("unsafe UTF-8 path");
            assert!(error.contains("Unsafe ZIP entry path"), "{path}: {error}");
        }
    }

    #[test]
    fn zip_archive_keeps_non_utf8_cp437_names() {
        let mut bytes = zip_without_utf8_flags(make_zip(&[("Demo ƒ/File", b"contents")]));
        for offset in 0..bytes.len() - 1 {
            if bytes[offset..offset + 2] == [0xc6, 0x92] {
                bytes[offset..offset + 2].copy_from_slice(&[0x82, 0xa0]);
            }
        }
        let payload = collect_zip_payload(&bytes).unwrap();
        assert_eq!(payload.files[0].name, "Demo éá/File");
    }

    #[test]
    fn zip_archive_mounts_macbinary_application_and_companion_files() {
        let app_data = b"self-readable application data";
        let app_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let macbinary = make_macbinary_application("Game App", app_data, &app_rsrc);
        let zip = make_zip(&[
            ("Demo/Game App.bin", &macbinary),
            ("Demo/GAME.000", b"runtime companion"),
        ]);
        let mut runner = new_runner();

        load_zip(&mut runner, &zip).expect("ZIP application should load");

        assert_eq!(
            runner.dispatcher().vfs.get("Demo/Game App"),
            Some(&app_data.to_vec()[..])
        );
        assert_eq!(
            runner.dispatcher().vfs_rsrc.get("Demo/Game App"),
            Some(&app_rsrc[..])
        );
        assert_eq!(
            runner.dispatcher().vfs.get("Demo/GAME.000"),
            Some(&b"runtime companion".to_vec()[..])
        );
        let metadata = runner
            .dispatcher_mut()
            .vfs_file_metadata("Demo/Game App")
            .expect("application metadata");
        assert_eq!(metadata.file_type, u32::from_be_bytes(*b"APPL"));
        assert_eq!(metadata.creator, u32::from_be_bytes(*b"TEST"));
    }

    fn make_zip_appledouble(rsrc: &[u8], file_type: &[u8; 4], creator: &[u8; 4]) -> Vec<u8> {
        let mut bytes = vec![0; 82];
        bytes[..4].copy_from_slice(&0x0005_1607u32.to_be_bytes());
        bytes[4..8].copy_from_slice(&0x0002_0000u32.to_be_bytes());
        bytes[24..26].copy_from_slice(&2u16.to_be_bytes());
        bytes[26..30].copy_from_slice(&9u32.to_be_bytes());
        bytes[30..34].copy_from_slice(&50u32.to_be_bytes());
        bytes[34..38].copy_from_slice(&32u32.to_be_bytes());
        bytes[38..42].copy_from_slice(&2u32.to_be_bytes());
        bytes[42..46].copy_from_slice(&82u32.to_be_bytes());
        bytes[46..50].copy_from_slice(&(rsrc.len() as u32).to_be_bytes());
        bytes[50..54].copy_from_slice(file_type);
        bytes[54..58].copy_from_slice(creator);
        bytes[58..60].copy_from_slice(&0x2100u16.to_be_bytes());
        bytes.extend_from_slice(rsrc);
        bytes
    }

    #[test]
    fn zip_archive_restores_appledouble_forks_and_finder_metadata() {
        let app_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let resource_only = make_single_resource_fork_bytes(*b"TEXT", 128, b"document");
        let app_metadata = make_zip_appledouble(&app_rsrc, b"APPL", b"TEST");
        let doc_metadata = make_zip_appledouble(&resource_only, b"TEXT", b"DOCS");
        let folder_metadata = make_zip_appledouble(&[], b"\0\0\0\0", b"\0\0\0\0");
        for prefix in ["", "__MACOSX/"] {
            for metadata_first in [false, true] {
                let app_path = format!("{prefix}Demo/._Game App");
                let doc_path = format!("{prefix}Demo/._ResourceOnly");
                let folder_path = format!("{prefix}._Demo");
                let mut entries = vec![
                    ("Demo/Game App", b"application data".as_slice()),
                    ("Demo/ResourceOnly", b"".as_slice()),
                    ("Demo/Notes", b"notes".as_slice()),
                    (app_path.as_str(), app_metadata.as_slice()),
                    (doc_path.as_str(), doc_metadata.as_slice()),
                    (folder_path.as_str(), folder_metadata.as_slice()),
                ];
                if metadata_first {
                    entries.reverse();
                }
                let archive = make_zip(&entries);
                let payload = collect_zip_payload(&archive).unwrap();
                assert_eq!(payload.files.len(), 3);
                let app = payload
                    .files
                    .iter()
                    .find(|f| f.name == "Demo/Game App")
                    .unwrap();
                assert_eq!(app.data, b"application data");
                assert_eq!(app.rsrc, app_rsrc);
                assert_eq!(app.file_type, *b"APPL");
                assert_eq!(app.creator, *b"TEST");
                assert_eq!(app.finder_flags, 0x2100);
                let doc = payload
                    .files
                    .iter()
                    .find(|f| f.name == "Demo/ResourceOnly")
                    .unwrap();
                assert!(doc.data.is_empty());
                assert_eq!(doc.rsrc, resource_only);
                assert_eq!(doc.file_type, *b"TEXT");
                let mut runner = new_runner();
                let packed = pack_game_sources_for_web(&[&archive], &[]).unwrap();
                load_web_pack(&mut runner, &packed).unwrap();
                assert_eq!(
                    runner.dispatcher().vfs_rsrc.get("Demo/Game App"),
                    Some(&app_rsrc[..])
                );
                assert_eq!(
                    runner.dispatcher().launched_app_path(),
                    Some("Demo/Game App")
                );
            }
        }
    }

    #[test]
    fn zip_archive_preserves_ordinary_and_orphan_sidecar_names() {
        let orphan = make_zip_appledouble(b"resource", b"TEXT", b"TEST");
        let archive = make_zip(&[
            ("Demo/File", b"content"),
            ("Demo/._File", b"ordinary similarly named file"),
            ("__MACOSX/Demo/._Missing", &orphan),
            ("Demo/._..", &orphan),
        ]);
        let payload = collect_zip_payload(&archive).unwrap();
        assert_eq!(payload.files.len(), 4);
        for (name, expected) in [
            ("Demo/._File", b"ordinary similarly named file".as_slice()),
            ("__MACOSX/Demo/._Missing", orphan.as_slice()),
            ("Demo/._..", orphan.as_slice()),
        ] {
            let file = payload.files.iter().find(|file| file.name == name).unwrap();
            assert_eq!(file.data.as_slice(), expected);
            assert!(file.rsrc.is_empty());
        }
    }

    #[test]
    fn zip_archive_hides_only_consumed_metadata_directories() {
        let metadata = make_zip_appledouble(b"resource", b"TEXT", b"TEST");
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        for directory in ["Demo/", "__MACOSX/", "__MACOSX/Demo/", "__MACOSX/Kept/"] {
            writer.add_directory(directory, options).unwrap();
        }
        for (name, data) in [
            ("Demo/File", b"data".as_slice()),
            ("__MACOSX/Demo/._File", metadata.as_slice()),
            ("__MACOSX/Kept/ordinary", b"keep this".as_slice()),
        ] {
            writer.start_file(name, options).unwrap();
            writer.write_all(data).unwrap();
        }
        let payload = collect_zip_payload(&writer.finish().unwrap().into_inner()).unwrap();
        assert_eq!(payload.files.len(), 2);
        assert!(payload.dirs.iter().any(|name| name == "Demo"));
        assert!(payload.dirs.iter().any(|name| name == "__MACOSX"));
        assert!(payload.dirs.iter().any(|name| name == "__MACOSX/Kept"));
        assert!(!payload.dirs.iter().any(|name| name == "__MACOSX/Demo"));
    }

    #[test]
    fn zip_archive_rejects_malformed_appledouble_metadata() {
        let good = make_zip_appledouble(b"resource", b"TEXT", b"TEST");
        let mut bad_offset = good.clone();
        bad_offset[30..34].copy_from_slice(&u32::MAX.to_be_bytes());
        let mut short_finder = good.clone();
        short_finder[34..38].copy_from_slice(&9u32.to_be_bytes());
        let mut overlap = good.clone();
        overlap[42..46].copy_from_slice(&50u32.to_be_bytes());
        let mut duplicate_resource = good.clone();
        duplicate_resource[26..30].copy_from_slice(&2u32.to_be_bytes());
        let mut embedded_data = good.clone();
        embedded_data[26..30].copy_from_slice(&1u32.to_be_bytes());
        let mut unsupported_version = good.clone();
        unsupported_version[4..8].copy_from_slice(&0x0003_0000u32.to_be_bytes());
        for malformed in [
            good[..25].to_vec(),
            good[..30].to_vec(),
            bad_offset,
            short_finder,
            overlap,
            duplicate_resource,
            embedded_data,
            unsupported_version,
        ] {
            let archive = make_zip(&[("Demo/File", b"data"), ("Demo/._File", &malformed)]);
            let error = collect_zip_payload(&archive).unwrap_err();
            assert!(error.contains("AppleDouble"), "{error}");
        }
        let archive = make_zip(&[
            ("Demo/File", b"data"),
            ("Demo/._File", &good),
            ("__MACOSX/Demo/._File", &good),
        ]);
        let error = collect_zip_payload(&archive).unwrap_err();
        assert!(error.contains("Duplicate AppleDouble metadata"), "{error}");
    }

    #[test]
    fn zip_archive_validates_crc_for_data_and_appledouble_members() {
        let metadata = make_zip_appledouble(b"resource", b"TEXT", b"TEST");
        for name in ["Demo/File", "__MACOSX/Demo/._File"] {
            let mut archive =
                make_zip(&[("Demo/File", b"data"), ("__MACOSX/Demo/._File", &metadata)]);
            let offset = archive
                .windows(4)
                .enumerate()
                .find_map(|(offset, magic)| {
                    (magic == b"PK\x01\x02"
                        && archive.get(offset + 46..offset + 46 + name.len())
                            == Some(name.as_bytes()))
                    .then_some(offset)
                })
                .unwrap();
            archive[offset + 16] ^= 1;
            let error = collect_zip_payload(&archive).unwrap_err();
            assert!(error.to_lowercase().contains("checksum"), "{error}");
        }
    }

    #[test]
    fn zip_archive_rejects_parent_directory_entries() {
        let zip = make_zip(&[("../escape.dat", b"nope")]);
        let err = collect_zip_payload(&zip).expect_err("path traversal should be rejected");
        assert!(err.contains("Unsafe ZIP entry path"), "{err}");
    }

    #[test]
    fn zip_archive_rejects_excessive_entry_counts() {
        let cursor = Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(cursor);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for index in 0..=MAX_ZIP_ENTRIES {
            writer
                .start_file(format!("entry-{index}"), options)
                .unwrap();
        }
        let zip = writer.finish().unwrap().into_inner();

        let err = collect_zip_payload(&zip).expect_err("entry limit should be enforced");
        assert!(err.contains("entry limit"), "{err}");
    }

    #[test]
    fn zip_archive_preserves_nested_disk_image_volume_metadata() {
        let mut builder = hfsplus::testutil::HfsPlusImageBuilder::new();
        builder.add_file("Data File", b"contents", 0o100644);
        let image = builder.build();
        let volume_name = crate::disk_image::extract_dc42_or_hfs(&image)
            .unwrap()
            .expect("HFS+ image")
            .volume_name;
        let zip = make_zip(&[("Demo/Data.img", &image)]);

        let payload = collect_zip_payload(&zip).expect("nested disk image should load");

        assert_eq!(payload.volumes.len(), 1);
        assert_eq!(payload.volumes[0].0, volume_name);

        let pack = pack_game_sources_for_web(&[&zip], &[]).expect("ZIP source should pack");
        let (volumes, total_entries, _) = read_volume_web_pack_header(&pack);
        assert_eq!(volumes.len(), 1);
        assert_eq!(volumes[0].0, volume_name);
        assert_eq!(total_entries, 1);
    }

    #[test]
    fn stuffit_web_pack_preserves_nested_disk_image_volume_metadata() {
        let mut builder = hfsplus::testutil::HfsPlusImageBuilder::new();
        builder.add_file("Data File", b"contents", 0o100644);
        let image = builder.build();
        let volume_name = crate::disk_image::extract_dc42_or_hfs(&image)
            .unwrap()
            .expect("HFS+ image")
            .volume_name;
        let mut archive = SitArchive::new();
        archive.add_entry(SitEntry {
            name: "Data.img".to_string(),
            data_fork: image,
            resource_fork: Vec::new(),
            file_type: *b"dImg",
            creator: *b"ddsk",
            is_folder: false,
            data_method: 0,
            rsrc_method: 0,
            data_ulen: 0,
            rsrc_ulen: 0,
            finder_flags: 0,
            creation_date: 0,
            modification_date: 0,
            is_compressed: false,
            format: stuffit::ArchiveFormat::Sit5,
        });
        let sit = archive.serialize_compressed().unwrap();

        let pack = pack_stuffit_for_web(&sit).expect("StuffIt source should pack");
        let (volumes, total_entries, _) = read_volume_web_pack_header(&pack);

        assert_eq!(volumes.len(), 1);
        assert_eq!(volumes[0].0, volume_name);
        assert_eq!(total_entries, 1);
    }

    #[test]
    fn zip_archive_rejects_malformed_input() {
        let err = collect_zip_payload(b"PK\x03\x04not a zip")
            .expect_err("malformed ZIP should be rejected");
        assert!(err.contains("Failed to parse ZIP archive"), "{err}");
    }

    #[test]
    fn web_pack_sources_preserve_binhex_forks_companions_and_metadata() {
        let data = b"original data fork";
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let original = crate::binhex::make_test_binhex(
            "Original Game", *b"APPL", *b"TEST", 0x20, data, &rsrc,
        );
        let companion = make_zip(&[("README", b"retain original terms")]);
        let packed = pack_game_sources_for_web(&[&original, &companion], &[]).unwrap();
        let mut runner = new_runner();
        load_web_pack(&mut runner, &packed).unwrap();
        assert_eq!(runner.dispatcher().vfs.get("Original Game"), Some(&data.to_vec()[..]));
        assert_eq!(runner.dispatcher().vfs_rsrc.get("Original Game"), Some(&rsrc[..]));
        assert_eq!(runner.dispatcher().vfs.get("README"), Some(&b"retain original terms".to_vec()[..]));
        let metadata = runner.dispatcher_mut().vfs_file_metadata("Original Game").unwrap();
        assert_eq!(metadata.file_type, u32::from_be_bytes(*b"APPL"));
        assert_eq!(metadata.creator, u32::from_be_bytes(*b"TEST"));
        assert_eq!(metadata.finder_flags, 0x20);
    }

    #[test]
    fn web_pack_sti2_retains_component_variants_and_unique_game_paths() {
        let mut installer = vec![0u8; 22];
        installer[..4].copy_from_slice(b"STi2");
        installer[4..6].copy_from_slice(&3u16.to_be_bytes());
        installer[10..14].copy_from_slice(b"rLau");
        for (name, data, rsrc, flags) in [
            ("Component", b"first".as_slice(), b"rs1".as_slice(), 0x20u16),
            (
                "component",
                b"second".as_slice(),
                b"rs2".as_slice(),
                0x40u16,
            ),
            (
                "Game",
                b"game".as_slice(),
                b"original resources".as_slice(),
                0x100u16,
            ),
        ] {
            let mut header = [0u8; 112];
            header[2] = name.len() as u8;
            header[3..3 + name.len()].copy_from_slice(name.as_bytes());
            header[66..70].copy_from_slice(b"APPL");
            header[70..74].copy_from_slice(b"TEST");
            header[74..76].copy_from_slice(&flags.to_be_bytes());
            header[84..88].copy_from_slice(&(rsrc.len() as u32).to_be_bytes());
            header[88..92].copy_from_slice(&(data.len() as u32).to_be_bytes());
            header[92..96].copy_from_slice(&(rsrc.len() as u32).to_be_bytes());
            header[96..100].copy_from_slice(&(data.len() as u32).to_be_bytes());
            header[100..102].copy_from_slice(
                &crate::game::installer_maker::installer_crc16(rsrc).to_be_bytes(),
            );
            header[102..104].copy_from_slice(
                &crate::game::installer_maker::installer_crc16(data).to_be_bytes(),
            );
            let crc = crate::game::installer_maker::installer_crc16(&header[..110]);
            header[110..112].copy_from_slice(&crc.to_be_bytes());
            installer.extend_from_slice(&header);
            installer.extend_from_slice(rsrc);
            installer.extend_from_slice(data);
        }
        let len = installer.len() as u32;
        installer[6..10].copy_from_slice(&len.to_be_bytes());
        let source =
            crate::binhex::make_test_binhex("Installer", *b"APPL", *b"TEST", 0, &installer, &[]);
        let packed = pack_game_sources_for_web(&[&source], &[]).unwrap();
        let mut runner = new_runner();
        let mut loader = WebPackLoader::new(&mut runner, &packed).unwrap().unwrap();
        while !loader.load_next_chunk(&mut runner, usize::MAX).unwrap() {}
        drop(loader);
        let dispatcher = runner.dispatcher_mut();
        assert_eq!(
            dispatcher.vfs.get("Installer/Game"),
            Some(&b"game".to_vec()[..])
        );
        assert_eq!(
            dispatcher.vfs_rsrc.get("Installer/Game"),
            Some(&b"original resources".to_vec()[..])
        );
        for (bytes, rsrc, basename, flags) in [
            (b"first".as_slice(), b"rs1".as_slice(), "Component", 0x20u16),
            (
                b"second".as_slice(),
                b"rs2".as_slice(),
                "component",
                0x40u16,
            ),
        ] {
            let matches: Vec<_> = dispatcher
                .vfs
                .iter()
                .filter(|(_, data)| data.as_slice() == bytes)
                .map(|(path, _)| path.clone())
                .collect();
            assert_eq!(matches.len(), 1);
            let path = &matches[0];
            assert_eq!(path.rsplit('/').next(), Some(basename));
            assert_eq!(dispatcher.vfs_rsrc.get(path), Some(&rsrc.to_vec()[..]));
            assert_eq!(
                dispatcher.vfs_file_metadata(path).unwrap().finder_flags,
                flags
            );
        }
        assert!(!dispatcher.vfs.contains_key("Installer/Component"));
        assert_eq!(dispatcher.vfs.len(), 3);
    }

    #[test]
    fn web_pack_sources_expand_binhex_installer_and_apply_prefixes() {
        let data = b"unchanged installed application";
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let installer = crate::game::vise::make_test_archive("Installed Game", data, &rsrc);
        let original = crate::binhex::make_test_binhex(
            "Original Installer", *b"APPL", *b"TEST", 0, &installer, &rsrc,
        );
        let companion = make_zip(&[("omit.txt", b"outside selected prefix")]);
        let packed = pack_game_sources_for_web(&[&original, &companion], &["Original Installer"]).unwrap();
        let mut runner = new_runner();
        load_web_pack(&mut runner, &packed).unwrap();
        assert_eq!(runner.dispatcher().vfs.get("Original Installer/Installed Game"), Some(&data.to_vec()[..]));
        assert_eq!(runner.dispatcher().vfs_rsrc.get("Original Installer/Installed Game"), Some(&rsrc[..]));
        assert!(!runner.dispatcher().vfs.contains_key("Original Installer"));
        assert!(!runner.dispatcher().vfs.contains_key("omit.txt"));
    }

    #[test]
    fn web_pack_sources_reject_corrupt_binhex_crc_and_truncated_stream() {
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let original = crate::binhex::make_test_binhex("Original Game", *b"APPL", *b"TEST", 0, b"data", &rsrc);
        let mut corrupt = original.clone();
        let start = corrupt.iter().position(|byte| *byte == b':').unwrap() + 1;
        corrupt[start + 2] = if corrupt[start + 2] == b'!' { b'"' } else { b'!' };
        assert!(pack_game_sources_for_web(&[&corrupt], &[]).is_err());
        assert!(pack_game_sources_for_web(&[&original[..original.len() - 4]], &[]).is_err());
    }

    #[test]
    fn load_game_routes_zip_containing_binhex_marker_to_zip_loader() {
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let app = make_macbinary_application("ZipApp", b"app-data", &rsrc);
        let cursor = Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(cursor);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        writer.start_file("README.txt", options).unwrap();
        writer
            .write_all(b"Note: (This file must be converted with BinHex 4.0)\r:not-a-binhex:")
            .unwrap();
        writer.start_file("ZipApp.bin", options).unwrap();
        writer.write_all(&app).unwrap();
        let zip = writer.finish().unwrap().into_inner();
        assert!(is_zip_archive(&zip));
        assert!(
            zip.windows(b"with BinHex".len())
                .any(|w| w == b"with BinHex"),
            "stored ZIP must contain the literal BinHex marker bytes"
        );
        let mut runner = new_runner();
        load_game(&mut runner, &zip).expect("ZIP with embedded BinHex text must load as ZIP");
        assert!(runner.dispatcher().vfs.contains_key("README.txt"));
    }

    #[test]
    fn load_game_routes_binhex_with_hfs_magic_at_offset_1024_to_binhex_loader() {
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let mut hqx = vec![b' '; 1024];
        hqx.extend_from_slice(b"BD\r\n");
        hqx.extend_from_slice(&crate::binhex::make_test_binhex(
            "BinHexApp",
            *b"APPL",
            *b"TEST",
            0,
            b"data",
            &rsrc,
        ));
        assert!(
            crate::disk_image::looks_like_dc42_or_hfs(&hqx),
            "fixture must trigger raw HFS signature at offset 1024"
        );
        let mut runner = new_runner();
        load_game(&mut runner, &hqx)
            .expect("valid BinHex containing BD at offset 1024 must still load as BinHex");
    }

    #[test]
    fn web_pack_sources_preserve_macbinary_forks_and_companions() {
        let data = b"original data fork";
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let original = make_macbinary_application("Original Game", data, &rsrc);
        let companion = make_zip(&[("README", b"retain original terms")]);
        let packed = pack_game_sources_for_web(&[&original, &companion], &[]).unwrap();
        let mut runner = new_runner();
        load_web_pack(&mut runner, &packed).unwrap();
        assert_eq!(
            runner.dispatcher().vfs.get("Original Game"),
            Some(&data.to_vec()[..])
        );
        assert_eq!(
            runner.dispatcher().vfs_rsrc.get("Original Game"),
            Some(&rsrc[..])
        );
        assert_eq!(
            runner.dispatcher().vfs.get("README"),
            Some(&b"retain original terms".to_vec()[..])
        );
        let metadata = runner
            .dispatcher_mut()
            .vfs_file_metadata("Original Game")
            .unwrap();
        assert_eq!(metadata.file_type, u32::from_be_bytes(*b"APPL"));
        assert_eq!(metadata.creator, u32::from_be_bytes(*b"TEST"));
    }

    #[test]
    fn web_pack_sources_expand_macbinary_installer_and_apply_prefixes() {
        let data = b"unchanged installed application";
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let installer_data = crate::game::vise::make_test_archive("Installed Game", data, &rsrc);
        let original = make_macbinary_application("Original Installer", &installer_data, &rsrc);
        let packed = pack_game_sources_for_web(&[&original], &["Original Installer"]).unwrap();
        let mut runner = new_runner();
        load_web_pack(&mut runner, &packed).unwrap();
        assert_eq!(
            runner
                .dispatcher()
                .vfs
                .get("Original Installer/Installed Game"),
            Some(&data.to_vec()[..])
        );
        assert_eq!(
            runner
                .dispatcher()
                .vfs_rsrc
                .get("Original Installer/Installed Game"),
            Some(&rsrc[..])
        );
        assert!(!runner.dispatcher().vfs.contains_key("Original Installer"));
    }

    #[test]
    fn web_pack_sources_reject_invalid_macbinary_headers_and_truncated_forks() {
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let original = make_macbinary_application("Original Game", b"data", &rsrc);
        for (offset, value) in [(0, 1), (1, 0), (1, 64), (74, 1), (82, 1)] {
            let mut invalid = original.clone();
            invalid[offset] = value;
            assert!(pack_game_sources_for_web(&[&invalid], &[]).is_err());
        }
        assert!(pack_game_sources_for_web(&[&original[..original.len() - 129]], &[]).is_err());
        let mut invalid = original;
        invalid[83..87].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(pack_game_sources_for_web(&[&invalid], &[]).is_err());
    }

    #[test]
    fn web_pack_sources_accept_zip_archives() {
        let zip = make_zip(&[("Demo/GAME.000", b"runtime companion")]);
        let packed = pack_game_sources_for_web(&[&zip], &[]).expect("ZIP source should pack");

        assert_eq!(&packed[..4], WEB_PACK_MAGIC);
        assert!(packed
            .windows(b"Demo/GAME.000".len())
            .any(|window| window == b"Demo/GAME.000"));
    }

    #[test]
    fn launch_resource_companion_matches_same_folder_suffix_and_creator() {
        let app_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let companion_rsrc = make_single_resource_fork_bytes(*b"DLOG", 4000, b"dialog");
        let other_rsrc = make_single_resource_fork_bytes(*b"STR ", 128, b"string");
        let mut runner = new_runner();

        insert_forks_into_vfs(
            &mut runner,
            "Folder/Runtime",
            vec![1, 2, 3],
            app_rsrc.clone(),
            *b"APPL",
            *b"ABCD",
            0,
        );
        insert_forks_into_vfs(
            &mut runner,
            "Folder/runtime (r)",
            Vec::new(),
            companion_rsrc,
            *b"HeHe",
            *b"ABCD",
            0,
        );
        insert_forks_into_vfs(
            &mut runner,
            "Folder/runtime (i)",
            Vec::new(),
            other_rsrc.clone(),
            *b"pref",
            *b"ABCD",
            0,
        );
        insert_forks_into_vfs(
            &mut runner,
            "Other/Runtime (r)",
            Vec::new(),
            other_rsrc.clone(),
            *b"HeHe",
            *b"ABCD",
            0,
        );
        insert_forks_into_vfs(
            &mut runner,
            "Folder/Runtime Mismatch (r)",
            Vec::new(),
            other_rsrc,
            *b"HeHe",
            *b"WXYZ",
            0,
        );

        let executable = ExecutableCandidate {
            name: "Folder/Runtime".to_string(),
            vfs_key: "Folder/Runtime".to_string(),
            kind: ExecutableKind::Classic68k,
            is_appl: true,
            has_data_fork: true,
            score: 128,
            priority: 1,
            creator: *b"ABCD",
            is_installer: false,
            is_documentation: false,
            is_demo: false,
            version: None,
        };

        assert_eq!(
            launch_resource_companion_keys(runner.dispatcher(), &executable),
            vec!["Folder/runtime (r)".to_string()]
        );
    }

    #[test]
    fn launch_resource_companion_requires_empty_data_fork() {
        let companion_rsrc = make_single_resource_fork_bytes(*b"DLOG", 4000, b"dialog");
        let mut runner = new_runner();

        insert_forks_into_vfs(
            &mut runner,
            "Folder/Runtime (r)",
            vec![1],
            companion_rsrc,
            *b"HeHe",
            *b"ABCD",
            0,
        );

        let executable = ExecutableCandidate {
            name: "Folder/Runtime".to_string(),
            vfs_key: "Folder/Runtime".to_string(),
            kind: ExecutableKind::Classic68k,
            is_appl: true,
            has_data_fork: true,
            score: 128,
            priority: 1,
            creator: *b"ABCD",
            is_installer: false,
            is_documentation: false,
            is_demo: false,
            version: None,
        };

        assert!(launch_resource_companion_keys(runner.dispatcher(), &executable).is_empty());
    }

    #[test]
    fn launch_resource_companion_rejects_exact_name_creator_mismatch() {
        let companion_rsrc = make_single_resource_fork_bytes(*b"DLOG", 4000, b"dialog");
        let mut runner = new_runner();

        insert_forks_into_vfs(
            &mut runner,
            "Folder/Runtime (r)",
            Vec::new(),
            companion_rsrc,
            *b"HeHe",
            *b"WXYZ",
            0,
        );

        let executable = ExecutableCandidate {
            name: "Folder/Runtime".to_string(),
            vfs_key: "Folder/Runtime".to_string(),
            kind: ExecutableKind::Classic68k,
            is_appl: true,
            has_data_fork: true,
            score: 128,
            priority: 1,
            creator: *b"ABCD",
            is_installer: false,
            is_documentation: false,
            is_demo: false,
            version: None,
        };

        assert!(launch_resource_companion_keys(runner.dispatcher(), &executable).is_empty());
    }

    #[test]
    fn data_backed_rsrc_sidecar_is_mounted_as_resource_fork() {
        let sidecar = make_single_resource_fork_bytes(*b"DLOG", 4000, b"dialog");
        let mut runner = new_runner();

        insert_forks_into_vfs(
            &mut runner,
            "Folder/Runtime.rsrc",
            sidecar.clone(),
            Vec::new(),
            *b"rsrc",
            *b"ABCD",
            0,
        );

        assert_eq!(
            runner.dispatcher().vfs.get("Folder/Runtime.rsrc"),
            Some(&sidecar[..])
        );
        assert_eq!(
            runner.dispatcher().vfs_rsrc.get("Folder/Runtime.rsrc"),
            Some(&sidecar[..])
        );
    }

    #[test]
    fn swapped_non_resource_fork_bytes_remain_available_as_data() {
        let swapped = b"not a resource fork".to_vec();
        let mut runner = new_runner();

        insert_forks_into_vfs(
            &mut runner,
            "Folder/Read Me",
            Vec::new(),
            swapped.clone(),
            *b"TEXT",
            *b"ttxt",
            0,
        );

        assert_eq!(
            runner.dispatcher().vfs.get("Folder/Read Me"),
            Some(&swapped[..])
        );
        assert_eq!(
            runner.dispatcher().vfs_rsrc.get("Folder/Read Me"),
            Some(&swapped[..])
        );
    }

    #[test]
    fn broderbund_squz_0304_decodes_literals_and_backrefs() {
        let stream = [
            0xFF, b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', 0x00, 0xFF, 0xEE,
        ];

        let decoded = decode_broderbund_squz_0304_stream(&stream, 26).unwrap();
        assert_eq!(decoded, b"ABCDEFGHABCDEFGHABCDEFGHAB");
    }

    fn make_minimal_pef(architecture: [u8; 4]) -> Vec<u8> {
        let mut bytes = vec![0u8; 40];
        bytes[0..4].copy_from_slice(b"Joy!");
        bytes[4..8].copy_from_slice(b"peff");
        bytes[8..12].copy_from_slice(&architecture);
        bytes
    }

    fn make_library_cfrg(
        architecture: [u8; 4],
        usage: u8,
        location: u8,
        fragment_offset: u32,
        fragment_length: u32,
        name: &[u8],
    ) -> Vec<u8> {
        assert!(name.len() <= u8::MAX as usize);
        let name_record = [vec![name.len() as u8], name.to_vec()].concat();
        let record_len = 42 + name_record.len();
        let mut bytes = vec![0u8; 32 + record_len];
        bytes[8..12].copy_from_slice(&1u32.to_be_bytes());
        bytes[28..32].copy_from_slice(&1u32.to_be_bytes());

        let record = 32;
        bytes[record..record + 4].copy_from_slice(&architecture);
        bytes[record + 22] = usage;
        bytes[record + 23] = location;
        bytes[record + 24..record + 28].copy_from_slice(&fragment_offset.to_be_bytes());
        bytes[record + 28..record + 32].copy_from_slice(&fragment_length.to_be_bytes());
        bytes[record + 40..record + 42].copy_from_slice(&(record_len as u16).to_be_bytes());
        bytes[record + 42..].copy_from_slice(&name_record);
        bytes
    }

    fn make_ppc_diagnostic_vfs(
        entries: Vec<(&str, Option<Vec<u8>>, Option<Vec<u8>>)>,
    ) -> PpcDiagnosticVfs {
        let mut files = Vec::new();
        let mut resource_files = Vec::new();
        for (path, data, rsrc) in entries {
            if let Some(data) = data {
                files.push(PpcVfsFileRecord {
                    path: path.to_string(),
                    data: data.into(),
                    creator: 0,
                    file_type: 0,
                    finder_flags: 0,
                    dirty: false,
                });
            }
            if let Some(rsrc) = rsrc {
                resource_files.push(PpcVfsResourceFileRecord {
                    path: path.to_string(),
                    creator: 0,
                    file_type: 0,
                    finder_flags: 0,
                    resource_len: rsrc.len() as u32,
                    raw_data: Some(rsrc.into()),
                    map_attrs: 0,
                    dirty: false,
                });
            }
        }
        PpcDiagnosticVfs {
            volumes: Vec::new(),
            directories: Vec::new(),
            files,
            resource_files,
            resources: Vec::new(),
            default_dir_id: 0,
            next_dir_id: 1,
        }
    }

    fn make_cfrg(fragment_offset: u32, fragment_length: u32) -> Vec<u8> {
        make_cfrg_with_stack(fragment_offset, fragment_length, 0)
    }

    fn make_cfrg_with_stack(
        fragment_offset: u32,
        fragment_length: u32,
        app_stack_size: u32,
    ) -> Vec<u8> {
        let name = b"\x09Test App\xAA";
        let record_len = 42 + name.len();
        let mut bytes = vec![0u8; 32 + record_len];
        bytes[8..12].copy_from_slice(&1u32.to_be_bytes());
        bytes[28..32].copy_from_slice(&1u32.to_be_bytes());

        let record = 32;
        bytes[record..record + 4].copy_from_slice(b"pwpc");
        bytes[record + 16..record + 20].copy_from_slice(&app_stack_size.to_be_bytes());
        bytes[record + 20..record + 22].copy_from_slice(&0u16.to_be_bytes());
        bytes[record + 22] = 1; // kIsApp
        bytes[record + 23] = 1; // kOnDiskFlat
        bytes[record + 24..record + 28].copy_from_slice(&fragment_offset.to_be_bytes());
        bytes[record + 28..record + 32].copy_from_slice(&fragment_length.to_be_bytes());
        bytes[record + 40..record + 42].copy_from_slice(&(record_len as u16).to_be_bytes());
        bytes[record + 42..].copy_from_slice(name);
        bytes
    }

    #[test]
    fn ppc_cfm_discovery_pairs_forks_case_insensitively_and_uses_logical_name() {
        let pef = make_minimal_pef(*b"pwpc");
        let cfrg = make_library_cfrg(
            ARCH_POWERPC,
            USAGE_LIB,
            LOCATION_ON_DISK_FLAT,
            0,
            WHOLE_FORK,
            b"SDL",
        );
        let vfs = PpcDiagnosticVfs {
            volumes: Vec::new(),
            directories: Vec::new(),
            files: vec![PpcVfsFileRecord {
                path: "Volume/SDL".to_string(),
                data: pef.clone().into(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                dirty: false,
            }],
            resource_files: vec![PpcVfsResourceFileRecord {
                path: "volume/sdl".to_string(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                resource_len: 0,
                raw_data: Some(make_single_resource_fork_bytes(*b"cfrg", 0, &cfrg).into()),
                map_attrs: 0,
                dirty: false,
            }],
            resources: Vec::new(),
            default_dir_id: 0,
            next_dir_id: 1,
        };

        let fragments = discover_ppc_cfm_library_fragments(&vfs);
        assert_eq!(
            fragments,
            vec![PpcCfmLibraryFragment {
                name: "SDL".to_string(),
                bytes: pef.into(),
            }]
        );
    }

    fn library_vfs(libraries: &[(&str, &[u8])]) -> (PpcDiagnosticVfs, Vec<u8>) {
        let pef = make_minimal_pef(*b"pwpc");
        let mut files = Vec::new();
        let mut resource_files = Vec::new();
        for (path, name) in libraries {
            let cfrg =
                make_library_cfrg(ARCH_POWERPC, USAGE_LIB, LOCATION_ON_DISK_FLAT, 0, WHOLE_FORK, name);
            files.push(PpcVfsFileRecord {
                path: path.to_string(),
                data: pef.clone().into(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                dirty: false,
            });
            resource_files.push(PpcVfsResourceFileRecord {
                path: path.to_string(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                resource_len: 0,
                raw_data: Some(make_single_resource_fork_bytes(*b"cfrg", 0, &cfrg).into()),
                map_attrs: 0,
                dirty: false,
            });
        }
        let vfs = PpcDiagnosticVfs {
            volumes: Vec::new(),
            directories: Vec::new(),
            files,
            resource_files,
            resources: Vec::new(),
            default_dir_id: 0,
            next_dir_id: 1,
        };
        (vfs, pef)
    }

    fn discovered_names(vfs: &PpcDiagnosticVfs, application: Option<&str>) -> Vec<String> {
        discover_ppc_cfm_library_fragments_with_locations(vfs, application)
            .0
            .into_iter()
            .map(|fragment| fragment.name)
            .collect()
    }

    #[test]
    fn ppc_cfm_discovery_keeps_runtime_library_installers_out_of_other_folders() {
        // A CarbonLib copy in an "Items for Extensions folder" directory is an
        // installer for the system copy the runtime already provides, while an
        // ordinary loose library stays available from any folder.
        let (vfs, _) = library_vfs(&[
            ("Disk/Items for Extensions folder/CarbonLib", b"CarbonLib"),
            ("Disk/Items for Extensions folder/Game Engine", b"GameEngineLib"),
        ]);
        assert_eq!(
            discovered_names(&vfs, Some("Disk/Game ƒ/Game")),
            vec!["GameEngineLib".to_string()]
        );
    }

    #[test]
    fn ppc_cfm_discovery_retains_non_replaced_siblings_in_runtime_containers() {
        let path = "Disk/Items for Extensions folder/InputSprocketLib";
        let (mut vfs, pef) = library_vfs(&[(path, b"InputSprocketLib")]);
        let mut cfrg = make_library_cfrg(
            ARCH_POWERPC,
            USAGE_LIB,
            LOCATION_ON_DISK_FLAT,
            0,
            pef.len() as u32,
            b"InputSprocketLib",
        );
        for (index, name) in [
            b"InputSprocketGlobals".as_slice(),
            b"InputSprocketDeferLib".as_slice(),
        ]
        .into_iter()
        .enumerate()
        {
            let helper = make_library_cfrg(
                ARCH_POWERPC,
                USAGE_LIB,
                LOCATION_ON_DISK_FLAT,
                (pef.len() * (index + 1)) as u32,
                pef.len() as u32,
                name,
            );
            cfrg.extend_from_slice(&helper[32..]);
        }
        cfrg[28..32].copy_from_slice(&3u32.to_be_bytes());
        vfs.files[0].data = pef.repeat(3).into();
        vfs.resource_files[0].raw_data =
            Some(make_single_resource_fork_bytes(*b"cfrg", 0, &cfrg).into());
        let (fragments, _) =
            discover_ppc_cfm_library_fragments_with_locations(&vfs, Some("Disk/Game/Game"));
        let mut names: Vec<_> = fragments
            .iter()
            .map(|fragment| fragment.name.as_str())
            .collect();
        names.sort_unstable();
        assert_eq!(names, ["InputSprocketDeferLib", "InputSprocketGlobals"]);
        assert!(fragments
            .iter()
            .all(|fragment| *fragment.bytes == *pef));
        // CFM still permits an application's own sibling container to shadow
        // the installed runtime, without hiding either helper.
        assert_eq!(
            discovered_names(&vfs, Some("Disk/Items for Extensions folder/Game")).len(),
            3
        );
    }

    #[test]
    fn ppc_cfm_discovery_lets_application_folder_libraries_shadow_the_runtime() {
        // CFM searches the application's folder before the Extensions folder.
        let (vfs, _) = library_vfs(&[("Disk/Game ƒ/Display Library", b"DisplayLib")]);
        assert_eq!(
            discovered_names(&vfs, Some("Disk/Game ƒ/Game")),
            vec!["DisplayLib".to_string()]
        );
        assert!(discovered_names(&vfs, Some("Disk/Other/Game")).is_empty());
    }

    #[test]
    fn ppc_launch_resource_chain_excludes_unopened_shared_libraries() {
        let mut runner = new_runner();
        let resource_type = u32::from_be_bytes(*b"STR#");
        insert_forks_into_vfs(
            &mut runner,
            "A Shared Library",
            Vec::new(),
            make_single_resource_fork_bytes(*b"STR#", 129, b"library"),
            *b"shlb",
            *b"TEST",
            0,
        );
        insert_forks_into_vfs(
            &mut runner,
            "Main Application",
            Vec::new(),
            make_single_resource_fork_bytes(*b"STR#", 129, b"application"),
            *b"APPL",
            *b"TEST",
            0,
        );

        let mut vfs = ppc_diagnostic_vfs(&mut runner, Some("Main Application"));
        let index = crate::loader::ppc::ppc_vfs_resource_index(
            &vfs.resources,
            0,
            resource_type,
            129,
            false,
        )
        .expect("application resource in the launch search chain");
        assert_eq!(vfs.resources[index].path, "Main Application");

        let library = vfs
            .resources
            .iter_mut()
            .find(|resource| resource.path == "A Shared Library")
            .expect("shared library resource retained for later opening");
        assert_eq!(
            library.ref_num,
            crate::loader::ppc::PPC_CLOSED_RESOURCE_REF_NUM
        );
        library.ref_num = 135;
        let index = crate::loader::ppc::ppc_vfs_resource_index(
            &vfs.resources,
            135,
            resource_type,
            129,
            false,
        )
        .expect("opened shared library becomes current");
        assert_eq!(vfs.resources[index].path, "A Shared Library");
    }

    #[test]
    fn ppc_cfm_discovery_rejects_incomplete_invalid_and_non_library_pairs() {
        let valid_pef = make_minimal_pef(*b"pwpc");
        let valid_library = |name: &[u8]| {
            make_single_resource_fork_bytes(
                *b"cfrg",
                0,
                &make_library_cfrg(
                    ARCH_POWERPC,
                    USAGE_LIB,
                    LOCATION_ON_DISK_FLAT,
                    0,
                    WHOLE_FORK,
                    name,
                ),
            )
        };
        let invalid_library = |architecture, usage, location, offset, length| {
            make_single_resource_fork_bytes(
                *b"cfrg",
                0,
                &make_library_cfrg(architecture, usage, location, offset, length, b"Rejected"),
            )
        };

        let vfs = make_ppc_diagnostic_vfs(vec![
            (
                "Valid",
                Some(valid_pef.clone()),
                Some(valid_library(b"Accepted")),
            ),
            (
                "BadArchitecture",
                Some(make_minimal_pef(*b"m68k")),
                Some(valid_library(b"Wrong PEF")),
            ),
            (
                "BadRange",
                Some(valid_pef.clone()),
                Some(invalid_library(
                    ARCH_POWERPC,
                    USAGE_LIB,
                    LOCATION_ON_DISK_FLAT,
                    100,
                    40,
                )),
            ),
            (
                "EmptyName",
                Some(valid_pef.clone()),
                Some(valid_library(b"")),
            ),
            (
                "NotLibrary",
                Some(valid_pef.clone()),
                Some(invalid_library(
                    ARCH_POWERPC,
                    1,
                    LOCATION_ON_DISK_FLAT,
                    0,
                    WHOLE_FORK,
                )),
            ),
            (
                "NotFlat",
                Some(valid_pef.clone()),
                Some(invalid_library(ARCH_POWERPC, USAGE_LIB, 2, 0, WHOLE_FORK)),
            ),
            ("NoDataFork", None, Some(valid_library(b"No Data"))),
            ("NoResourceFork", Some(valid_pef), None),
        ]);

        let fragments = discover_ppc_cfm_library_fragments(&vfs);
        assert_eq!(fragments.len(), 1);
        assert_eq!(fragments[0].name, "Accepted");
    }

    #[test]
    fn ppc_cfm_discovery_resolves_duplicate_logical_names_deterministically() {
        let mut first_pef = make_minimal_pef(*b"pwpc");
        first_pef[39] = 0x11;
        let mut second_pef = make_minimal_pef(*b"pwpc");
        second_pef[39] = 0x22;
        let vfs = make_ppc_diagnostic_vfs(vec![
            (
                "z-library",
                Some(second_pef),
                Some(make_single_resource_fork_bytes(
                    *b"cfrg",
                    0,
                    &make_library_cfrg(
                        ARCH_POWERPC,
                        USAGE_LIB,
                        LOCATION_ON_DISK_FLAT,
                        0,
                        WHOLE_FORK,
                        b"sdl",
                    ),
                )),
            ),
            (
                "A-library",
                Some(first_pef.clone()),
                Some(make_single_resource_fork_bytes(
                    *b"cfrg",
                    0,
                    &make_library_cfrg(
                        ARCH_POWERPC,
                        USAGE_LIB,
                        LOCATION_ON_DISK_FLAT,
                        0,
                        WHOLE_FORK,
                        b"SDL",
                    ),
                )),
            ),
        ]);

        let fragments = discover_ppc_cfm_library_fragments(&vfs);
        assert_eq!(fragments.len(), 1);
        assert_eq!(fragments[0].name, "SDL");
        assert_eq!(*fragments[0].bytes, *first_pef);
    }

    #[test]
    fn executable_selection_recognizes_powerpc_pef_apps_with_cfrg() {
        let cfrg_rsrc = make_single_resource_fork_bytes(*b"cfrg", 0, &make_cfrg(0, 0));
        let ppc_data = make_minimal_pef(*b"pwpc");

        assert_eq!(
            classify_executable(&ppc_data, &cfrg_rsrc, true),
            Some(ExecutableKind::PowerPcPef {
                architecture: *b"pwpc",
                fragment_offset: 0,
                fragment_length: ppc_data.len() as u32,
                app_stack_size: 0,
            })
        );
    }

    #[test]
    fn executable_selection_prefers_classic_slice_for_fat_apps() {
        let rsrc = make_fat_application_resource_fork(make_cfrg(0, 0));
        let ppc_data = make_minimal_pef(*b"pwpc");

        assert_eq!(
            classify_executable_with_preference(&ppc_data, &rsrc, true, false),
            Some(ExecutableKind::Classic68k)
        );
    }

    #[test]
    fn classic_fat_application_retains_its_powerpc_execution_companion() {
        let rsrc = make_fat_application_resource_fork(make_cfrg(0, 0));
        let ppc_data = crate::loader::ppc::tests::synthetic_pef();
        let mut runner = new_runner();
        insert_forks_into_vfs(
            &mut runner,
            "Fat Application",
            ppc_data.clone(),
            rsrc,
            *b"APPL",
            *b"TEST",
            0,
        );
        let executable = ExecutableCandidate {
            name: "Fat Application".to_string(),
            vfs_key: "Fat Application".to_string(),
            kind: ExecutableKind::Classic68k,
            is_appl: true,
            has_data_fork: true,
            score: ppc_data.len(),
            priority: 0,
            creator: *b"TEST",
            is_installer: false,
            is_documentation: false,
            is_demo: false,
            version: None,
        };

        let loaded = load_selected_executable(&mut runner, &executable)
            .expect("classic fat application should load");

        assert!(!loaded.is_powerpc());
        assert!(runner.has_ppc_companion());
    }

    #[test]
    fn executable_selection_can_force_powerpc_slice_for_fat_apps() {
        let rsrc = make_fat_application_resource_fork(make_cfrg(0, 0));
        let ppc_data = make_minimal_pef(*b"pwpc");

        assert_eq!(
            classify_executable_with_preference(&ppc_data, &rsrc, true, true),
            Some(ExecutableKind::PowerPcPef {
                architecture: *b"pwpc",
                fragment_offset: 0,
                fragment_length: ppc_data.len() as u32,
                app_stack_size: 0,
            })
        );
    }

    #[test]
    fn unreadable_nested_archive_is_kept_as_an_opaque_file() {
        let mut sit = SitArchive::new();
        sit.add_entry(SitEntry {
            name: "Notes".into(),
            data_fork: (0..4096u32).map(|i| (i * 7 % 251) as u8).collect(),
            resource_fork: Vec::new(),
            file_type: *b"TEXT",
            creator: *b"ttxt",
            is_folder: false,
            data_method: 0,
            rsrc_method: 0,
            data_ulen: 0,
            rsrc_ulen: 0,
            finder_flags: 0,
            creation_date: 0,
            modification_date: 0,
            is_compressed: false,
            format: stuffit::ArchiveFormat::Sit5,
        });
        let mut archive = sit.serialize_compressed().unwrap();
        // An encrypted SIT13 stream starts with an invalid table code, as in
        // the encrypted add-ons on the Ferazel's Wand disc.
        let after_type = archive.windows(8).position(|w| w == b"TEXTttxt").unwrap() + 8;
        let stream = after_type + archive[after_type..].iter().position(|&b| b != 0).unwrap();
        assert_eq!(archive[stream] >> 4, 1);
        archive[stream] = 12 << 4;
        let payload = payload_from_forks(
            "Disc/Extras/Locked.sit",
            archive.clone(),
            Vec::new(),
            *b"SITD",
            *b"SIT!",
            0,
            1,
        )
        .unwrap();
        assert_eq!(payload.files.len(), 1);
        assert_eq!(payload.files[0].data, archive);
        assert!(payload.skipped_disk_image_errors[0].contains("Locked.sit"));
    }

    #[test]
    fn invalid_compact_pro_archive_is_kept_as_an_opaque_file() {
        // A Compact Pro header whose valid directory lists no entries.
        let mut archive = vec![1, 1, 0, 0, 0, 0, 0, 8];
        archive.extend_from_slice(&0x00be_26edu32.to_be_bytes());
        archive.extend_from_slice(&[0, 0, 0]);
        let payload = payload_from_forks(
            "Disc/Extras/Empty.cpt",
            archive.clone(),
            Vec::new(),
            *b"PACT",
            *b"CPCT",
            0,
            1,
        )
        .unwrap();
        assert_eq!(payload.files.len(), 1);
        assert_eq!(payload.files[0].data, archive);
        assert!(payload
            .skipped_disk_image_errors
            .iter()
            .any(|err| err.contains("Compact Pro archive") && err.contains("Empty.cpt")));
    }

    #[test]
    fn executable_selection_prefers_application_over_bonus_content() {
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let names = ["Disc/Other Goodies/Tool", "Disc/Game"];
        for order in [names, [names[1], names[0]]] {
            let mut selected = None;
            for name in order {
                maybe_select_executable_with_preference(
                    &mut selected,
                    name,
                    &[],
                    &rsrc,
                    true,
                    0,
                    *b"TEST",
                    1,
                    false,
                    None,
                );
            }
            assert_eq!(selected.unwrap().name, "Disc/Game");
        }
    }

    #[test]
    fn executable_candidate_selection_honors_powerpc_preference() {
        let rsrc = make_fat_application_resource_fork(make_cfrg(0, 0));
        let ppc_data = make_minimal_pef(*b"pwpc");
        let mut selected = None;

        maybe_select_executable_with_preference(
            &mut selected,
            "Fat Application",
            &ppc_data,
            &rsrc,
            true,
            ppc_data.len(),
            *b"TEST",
            1,
            true,
            None,
        );

        assert!(matches!(
            selected.map(|candidate| candidate.kind),
            Some(ExecutableKind::PowerPcPef { .. })
        ));
    }

    #[test]
    fn executable_selection_matches_requested_architecture_across_separate_apps() {
        let classic_rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let powerpc_rsrc = make_fat_application_resource_fork(make_cfrg(0, 0));
        let powerpc_data = make_minimal_pef(*b"pwpc");

        for prefer_powerpc in [false, true] {
            for powerpc_first in [false, true] {
                let mut selected = None;
                for is_powerpc in [powerpc_first, !powerpc_first] {
                    let (name, data, rsrc) = if is_powerpc {
                        (
                            "Afterlife/Afterlife Demo (PowerPC)",
                            powerpc_data.as_slice(),
                            powerpc_rsrc.as_slice(),
                        )
                    } else {
                        (
                            "Afterlife/Afterlife Demo (68040)",
                            &[][..],
                            classic_rsrc.as_slice(),
                        )
                    };
                    maybe_select_executable_with_preference(
                        &mut selected,
                        name,
                        data,
                        rsrc,
                        true,
                        data.len(),
                        *b"Aftr",
                        1,
                        prefer_powerpc,
                        None,
                    );
                }

                assert_eq!(
                    selected.expect("expected an executable candidate").name,
                    if prefer_powerpc {
                        "Afterlife/Afterlife Demo (PowerPC)"
                    } else {
                        "Afterlife/Afterlife Demo (68040)"
                    }
                );
            }
        }

        let mut selected = None;
        for (name, data, rsrc) in [
            (
                "Afterlife/Afterlife Demo (PowerPC)",
                powerpc_data.as_slice(),
                powerpc_rsrc.as_slice(),
            ),
            (
                "Afterlife/Afterlife Demo (68040)",
                &[][..],
                classic_rsrc.as_slice(),
            ),
        ] {
            maybe_select_executable_with_preference(
                &mut selected,
                name,
                data,
                rsrc,
                true,
                data.len(),
                *b"Aftr",
                1,
                false,
                Some("Afterlife/Afterlife Demo (PowerPC)"),
            );
        }
        assert_eq!(
            selected.expect("expected an executable candidate").name,
            "Afterlife/Afterlife Demo (PowerPC)"
        );
    }



    #[test]
    fn executable_selection_uses_nonzero_cfrg_data_fork_offset() {
        let cfrg_rsrc = make_single_resource_fork_bytes(*b"cfrg", 0, &make_cfrg(8, 40));
        let mut ppc_data = b"metadata".to_vec();
        ppc_data.extend_from_slice(&make_minimal_pef(*b"pwpc"));

        assert_eq!(
            classify_executable(&ppc_data, &cfrg_rsrc, true),
            Some(ExecutableKind::PowerPcPef {
                architecture: *b"pwpc",
                fragment_offset: 8,
                fragment_length: 40,
                app_stack_size: 0,
            })
        );
    }

    #[test]
    fn executable_selection_carries_cfrg_application_stack_size() {
        let cfrg = make_cfrg_with_stack(0, 0, 0x32000);
        let cfrg_rsrc = make_single_resource_fork_bytes(*b"cfrg", 0, &cfrg);
        let ppc_data = make_minimal_pef(*b"pwpc");

        assert_eq!(
            classify_executable(&ppc_data, &cfrg_rsrc, true),
            Some(ExecutableKind::PowerPcPef {
                architecture: *b"pwpc",
                fragment_offset: 0,
                fragment_length: ppc_data.len() as u32,
                app_stack_size: 0x32000,
            })
        );
    }

    #[test]
    fn broderbund_squz_0305_uses_2k_window_and_5_bit_lengths() {
        let stream = [
            0xFF, b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', 0x00, 0x2F, 0xDE, 0x2F, 0xDE,
            0x2F, 0xDE,
        ];

        let decoded = decode_broderbund_squz_0305_stream(&stream, 26).unwrap();
        assert_eq!(decoded, b"ABCDEFGHABCDEFGHABCDEFGHAB");
    }

    #[test]
    fn broderbund_squz_0303_uses_8k_window_and_13_bit_offsets() {
        let stream = [
            0x4E, 0x1F, 0xF5, 0x02, 0x00, 0x01, 0x1F, 0xFA, 0x7F, 0xF3, 0x01,
        ];

        let decoded = decode_broderbund_squz_0303_stream(&stream, 16).unwrap();
        assert_eq!(decoded, [0, 0, 0, 2, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1]);
    }

    #[test]
    fn broderbund_squz_uncompressed_payload_becomes_resource_fork() {
        let rsrc = make_single_resource_fork_bytes(*b"TEST", 128, b"payload");
        let mut file = Vec::new();
        file.extend_from_slice(&(rsrc.len() as u32).to_be_bytes());
        file.extend_from_slice(b"PLR1");
        file.extend_from_slice(b"PLRM");
        file.extend_from_slice(&0x0500u16.to_be_bytes());
        file.extend_from_slice(&[0; 42]);
        file.extend_from_slice(b"KG\0\0");
        file.extend_from_slice(&(rsrc.len() as u32).to_be_bytes());
        file.extend_from_slice(&(rsrc.len() as u32).to_be_bytes());
        file.extend_from_slice(&rsrc);

        let expanded = expand_squz_payload_file("AllSounds1.rsrc", &file, *b"SQUZ", *b"BrSq", 0, 1)
            .unwrap()
            .unwrap();

        assert!(expanded.data.is_empty());
        assert_eq!(expanded.rsrc, rsrc);
        assert_eq!(expanded.file_type, *b"PLR1");
        assert_eq!(expanded.creator, *b"PLRM");
        assert_eq!(expanded.finder_flags, 0x0500);
        assert!(ResourceFork::parse(&expanded.rsrc).is_some());
    }

    #[test]
    fn broderbund_squz_0305_resource_payload_becomes_resource_fork() {
        let rsrc = make_single_resource_fork_bytes(*b"TEST", 128, b"payload");
        let mut stream = Vec::new();
        for chunk in rsrc.chunks(8) {
            stream.push(((1u16 << chunk.len()) - 1) as u8);
            stream.extend_from_slice(chunk);
        }

        let mut file = Vec::new();
        file.extend_from_slice(&(rsrc.len() as u32).to_be_bytes());
        file.extend_from_slice(b"PLR2");
        file.extend_from_slice(b"PLRM");
        file.extend_from_slice(&0x0500u16.to_be_bytes());
        file.extend_from_slice(&[0; 42]);
        file.extend_from_slice(b"KG\x03\x05");
        file.extend_from_slice(&(rsrc.len() as u32).to_be_bytes());
        file.extend_from_slice(&(stream.len() as u32).to_be_bytes());
        file.extend_from_slice(&stream);

        let expanded = expand_squz_payload_file("Activity.rsrc", &file, *b"SQUZ", *b"BrSq", 0, 1)
            .unwrap()
            .unwrap();

        assert!(expanded.data.is_empty());
        assert_eq!(expanded.rsrc, rsrc);
        assert_eq!(expanded.file_type, *b"PLR2");
        assert_eq!(expanded.creator, *b"PLRM");
        assert_eq!(expanded.finder_flags, 0x0500);
        assert!(ResourceFork::parse(&expanded.rsrc).is_some());
    }

    #[test]
    fn broderbund_squz_compressed_non_resource_payload_stays_data_fork() {
        let stream = [0xFF, b'H', b'e', b'l', b'l', b'o'];
        let mut file = Vec::new();
        file.extend_from_slice(&5u32.to_be_bytes());
        file.extend_from_slice(b"TEXT");
        file.extend_from_slice(b"PLRM");
        file.extend_from_slice(&0x0100u16.to_be_bytes());
        file.extend_from_slice(&[0; 42]);
        file.extend_from_slice(b"KG\x03\x03");
        file.extend_from_slice(&5u32.to_be_bytes());
        file.extend_from_slice(&(stream.len() as u32).to_be_bytes());
        file.extend_from_slice(&stream);

        let expanded =
            expand_squz_payload_file("Document Scrapbook", &file, *b"SQUZ", *b"BrSq", 0, 1)
                .unwrap()
                .unwrap();

        assert_eq!(expanded.data, b"Hello");
        assert!(expanded.rsrc.is_empty());
        assert_eq!(expanded.file_type, *b"TEXT");
        assert_eq!(expanded.creator, *b"PLRM");
        assert_eq!(expanded.finder_flags, 0x0100);
    }

    #[test]
    fn empty_resource_fork_is_parseable() {
        assert!(ResourceFork::parse(&empty_resource_fork_bytes()).is_some());
    }

    #[test]
    fn broderbund_squz_unparseable_rsrc_payload_mounts_empty_resource_fork() {
        let stream = [0xFF, b'H', b'e', b'l', b'l', b'o'];
        let mut file = Vec::new();
        file.extend_from_slice(&5u32.to_be_bytes());
        file.extend_from_slice(b"PLR2");
        file.extend_from_slice(b"PLRM");
        file.extend_from_slice(&0x0500u16.to_be_bytes());
        file.extend_from_slice(&[0; 42]);
        file.extend_from_slice(b"KG\x03\x03");
        file.extend_from_slice(&5u32.to_be_bytes());
        file.extend_from_slice(&(stream.len() as u32).to_be_bytes());
        file.extend_from_slice(&stream);

        let expanded = expand_squz_payload_file("Activity.rsrc", &file, *b"SQUZ", *b"BrSq", 0, 1)
            .unwrap()
            .unwrap();

        assert!(expanded.data.is_empty());
        assert!(ResourceFork::parse(&expanded.rsrc).is_some());
    }

    fn write_volume_test_game(dir: &std::path::Path, apps: &[&str]) {
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        for app in apps {
            std::fs::write(
                dir.join(format!("{app}.bin")),
                make_macbinary_application(app, b"application data", &rsrc),
            )
            .unwrap();
        }
    }

    fn write_volume_test_image(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
        let mut builder = hfsplus::testutil::HfsPlusImageBuilder::new();
        builder.add_file("Data File", b"disc contents", 0o100644);
        let path = dir.join(name);
        std::fs::write(&path, builder.build()).unwrap();
        path
    }

    fn mounted_volume_summary(runner: &FixtureRunner) -> Vec<(String, i16, u16)> {
        runner
            .dispatcher()
            .vfs_volumes
            .iter()
            .map(|volume| (volume.name.clone(), volume.ref_num, volume.attributes))
            .collect()
    }

    #[test]
    fn installed_disc_folder_is_writable_and_only_its_application_is_selected() {
        use crate::disk_image::{DiskImageContents, DiskImageFile, DiskImageVolumeInfo};
        let rsrc = make_single_resource_fork_bytes(*b"CODE", 0, &[0; 128]);
        let file = |path: &str| DiskImageFile {
            path: path.to_owned(),
            data: b"data fork".to_vec(),
            rsrc: rsrc.clone(),
            file_type: *b"APPL",
            creator: *b"TEST",
            finder_flags: 0x0400,
            created_date: 2_967_667_200,
            modified_date: 2_967_753_600,
        };
        let image = DiskImageContents {
            volume_name: "Disc".into(),
            volume_info: DiskImageVolumeInfo::default(),
            dirs: [
                "Disc",
                "Disc/Install",
                "Disc/Install/Empty",
                "Disc/Install Extras",
            ]
            .map(String::from)
            .to_vec(),
            files: vec![
                file("Disc/Install/Game"),
                file("Disc/Install Extras/Preview"),
            ],
        };
        let mut runner = new_runner();
        let mapped = SharedImageRange::new(std::rc::Rc::new(b"data fork".to_vec()), 0, 9).unwrap();
        launch_installed_disc_folder(&mut runner, image, vec![Some(mapped), None], "disc/install")
            .unwrap();
        let installed = "Installed Applications/Install/Game";
        assert_eq!(runner.executable_candidates(), [installed]);
        let dispatcher = runner.dispatcher();
        assert_eq!(dispatcher.launched_app_path(), Some(installed));
        assert!(!dispatcher.vfs_path_is_read_only(installed));
        assert!(dispatcher.vfs_path_is_read_only("Disc/Install/Game"));
        assert!(dispatcher.vfs_path_is_read_only("Disc/Install Extras/Preview"));
        for path in [installed, "Disc/Install/Game"] {
            assert_eq!(dispatcher.vfs.get(path), Some(b"data fork".as_slice()));
            assert_eq!(dispatcher.vfs_rsrc.get(path), Some(rsrc.as_slice()));
            let metadata = dispatcher.vfs_metadata.get(path).unwrap();
            assert_eq!(metadata.creator, u32::from_be_bytes(*b"TEST"));
            assert_eq!(metadata.finder_flags, 0x0400);
            // The installed copy keeps the catalog dates of the original.
            assert_eq!(metadata.created_date, 2_967_667_200, "{path}");
            assert_eq!(metadata.modified_date, 2_967_753_600, "{path}");
        }
        assert!(dispatcher
            .vfs_directories
            .iter()
            .any(|dir| dir.path == "Installed Applications/Install/Empty"));
        runner
            .dispatcher_mut()
            .vfs
            .with_entry_mut(installed, |data| data[0] = b'X')
            .unwrap();
        assert_eq!(
            runner.dispatcher().vfs.get("Disc/Install/Game"),
            Some(b"data fork".as_slice())
        );
    }

    #[cfg(unix)]
    #[test]
    fn prefixed_sidecar_lookup_preserves_host_filename_bytes() {
        use std::os::unix::ffi::OsStrExt;
        let media = tempfile::tempdir().unwrap();
        let root = media.path();
        let rel = std::path::Path::new(std::ffi::OsStr::from_bytes(b"Movie\xff"));
        std::fs::write(root.join("__rsrc__Movie\u{fffd}"), b"other").unwrap();
        assert_eq!(read_exported_resource_sidecar_for_rel(root, rel), None);

        let exact = std::ffi::OsStr::from_bytes(b"__rsrc__Movie\xff");
        std::fs::write(root.join(exact), b"correct").unwrap();
        let (_, _, fork) = find_exported_resource_sidecar(&root.join(rel)).unwrap();
        assert_eq!(fork, b"correct");
        assert_eq!(
            read_exported_resource_sidecar_for_rel(root, rel).as_deref(),
            Some(&b"correct"[..])
        );
    }

    #[test]
    fn live_insertion_rejects_entries_outside_the_volume_before_publication() {
        let mut runner = new_runner();
        let image = crate::disk_image::DiskImageContents {
            volume_name: "Disc".into(),
            volume_info: Default::default(),
            dirs: vec!["Disc".into(), "Disc/Movies".into(), "Disc2/Intro".into()],
            files: Vec::new(),
        };
        assert!(mount_locked_volume_contents(&mut runner, image).is_err());
        assert!(runner.dispatcher().vfs_volume_by_name("Disc").is_none());
        assert!(runner.vfs_directory_snapshot("Disc/Movies").is_none());
        assert!(runner.vfs_directory_snapshot("Disc2/Intro").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn live_insertion_skips_linked_resource_sidecars() {
        use std::os::unix::fs::symlink;
        let media = tempfile::tempdir().unwrap();
        let folder = media.path().join("Disc");
        let sibling = media.path().join("Other");
        std::fs::create_dir(&folder).unwrap();
        std::fs::create_dir(&sibling).unwrap();
        for name in ["Intro", "Movie", "Credits"] {
            std::fs::write(folder.join(name), b"data").unwrap();
            std::fs::write(sibling.join(name), b"unrelated").unwrap();
        }
        symlink(sibling.join("Intro"), folder.join("__rsrc__Intro")).unwrap();
        symlink(&sibling, folder.join(".rsrc")).unwrap();
        std::fs::write(folder.join("__rsrc__Credits"), b"credits").unwrap();

        let mut runner = new_runner();
        insert_locked_volume_from_path(&mut runner, &folder).unwrap();
        let forks = &runner.dispatcher().vfs_rsrc;
        assert!(forks.get("Disc/Intro").is_none());
        assert!(forks.get("Disc/Movie").is_none());
        assert_eq!(forks.get("Disc/Credits").unwrap(), b"credits");
    }

    #[cfg(unix)]
    #[test]
    fn live_insertion_rejects_a_file_used_as_a_parent_before_mounting() {
        let media = tempfile::tempdir().unwrap();
        let folder = media.path().join("Disc");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("Movies"), b"file").unwrap();
        std::fs::write(folder.join("movies:Clips:Intro"), b"flat").unwrap();

        let mut runner = new_runner();
        let before = runner.event_manager_snapshot().queue_len;
        assert!(insert_locked_volume_from_path(&mut runner, &folder).is_err());
        assert!(runner.dispatcher().vfs_volume_by_name("Disc").is_none());
        assert!(runner.vfs_directory_snapshot("Disc").is_none());
        assert!(runner.vfs_file_snapshot("Disc/Movies").is_none());
        assert_eq!(runner.event_manager_snapshot().queue_len, before);

        std::fs::remove_file(folder.join("movies:Clips:Intro")).unwrap();
        let volume = insert_locked_volume_from_path(&mut runner, &folder).unwrap();
        assert_eq!(volume.file_count, 1);
        assert_eq!(runner.event_manager_snapshot().queue_len, before + 1);
    }

    #[cfg(unix)]
    #[test]
    fn live_insertion_rejects_colliding_guest_paths_before_mounting() {
        let media = tempfile::tempdir().unwrap();
        let folder = media.path().join("Disc");
        std::fs::create_dir_all(folder.join("Movies")).unwrap();
        std::fs::write(folder.join("Movies/Intro"), b"nested").unwrap();
        std::fs::write(folder.join("Movies:Intro"), b"flat").unwrap();

        let mut runner = new_runner();
        let before = runner.event_manager_snapshot().queue_len;
        assert!(insert_locked_volume_from_path(&mut runner, &folder).is_err());
        assert!(runner.dispatcher().vfs_volume_by_name("Disc").is_none());
        assert!(runner.vfs_directory_snapshot("Disc").is_none());
        assert!(runner.vfs_file_snapshot("Disc/Movies/Intro").is_none());
        assert_eq!(runner.event_manager_snapshot().queue_len, before);

        std::fs::remove_file(folder.join("Movies:Intro")).unwrap();
        let volume = insert_locked_volume_from_path(&mut runner, &folder).unwrap();
        assert_eq!(volume.file_count, 1);
        assert_eq!(runner.event_manager_snapshot().queue_len, before + 1);
    }

    #[test]
    fn disk_image_payload_keeps_catalog_file_dates() {
        use crate::disk_image::{DiskImageContents, DiskImageFile, DiskImageVolumeInfo};
        const CREATED: u32 = 2_967_667_200;
        const MODIFIED: u32 = 2_967_753_600;
        let rsrc = make_single_resource_fork_bytes(*b"TEST", 128, b"payload");
        let mut squz = Vec::new();
        squz.extend_from_slice(&(rsrc.len() as u32).to_be_bytes());
        squz.extend_from_slice(b"PLR1");
        squz.extend_from_slice(b"PLRM");
        squz.extend_from_slice(&0u16.to_be_bytes());
        squz.extend_from_slice(&[0; 42]);
        squz.extend_from_slice(b"KG\0\0");
        squz.extend_from_slice(&(rsrc.len() as u32).to_be_bytes());
        squz.extend_from_slice(&(rsrc.len() as u32).to_be_bytes());
        squz.extend_from_slice(&rsrc);
        let file =
            |path: &str, data: Vec<u8>, file_type: [u8; 4], creator: [u8; 4]| DiskImageFile {
                path: path.into(),
                data,
                rsrc: Vec::new(),
                file_type,
                creator,
                finder_flags: 0,
                created_date: CREATED,
                modified_date: MODIFIED,
            };
        let image = DiskImageContents {
            volume_name: "Disc".into(),
            volume_info: DiskImageVolumeInfo::default(),
            dirs: vec!["Disc".into(), "Disc/Pieces".into()],
            files: vec![
                file("Disc/Pieces/Part", b"part".to_vec(), *b"DATA", *b"TEST"),
                file("Disc/Pieces/Packed", squz, *b"SQUZ", *b"BrSq"),
            ],
        };
        let payload = payload_from_disk_image(image, 0).unwrap();
        // An installer reading the media restores the packed original.
        let original = &payload.packed_originals[0];
        assert_eq!(original.name, "Disc/Pieces/Packed");
        assert_eq!(
            (original.created_date, original.modified_date),
            (CREATED, MODIFIED)
        );
        let mut runner = new_runner();
        insert_payload_into_vfs(&mut runner, payload, &mut None);
        for path in ["Disc/Pieces/Part", "Disc/Pieces/Packed"] {
            let metadata = runner.dispatcher().vfs_metadata.get(path).unwrap();
            assert_eq!(metadata.created_date, CREATED, "{path}");
            assert_eq!(metadata.modified_date, MODIFIED, "{path}");
        }
    }

    #[test]
    fn live_insertion_rejects_resource_backing_names_before_mounting() {
        let media = tempfile::tempdir().unwrap();
        let mut runner = new_runner();
        let before = runner.event_manager_snapshot().queue_len;
        for name in ["__rsrc__Disc", "__RsRc__Disc"] {
            let folder = media.path().join(name);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("Movie"), b"movie bytes").unwrap();
            assert!(insert_locked_volume_from_path(&mut runner, &folder).is_err());
            assert!(runner.dispatcher().vfs_volume_by_name(name).is_none());
            assert!(runner.vfs_directory_snapshot(name).is_none());
            assert!(runner.vfs_file_snapshot(&format!("{name}/Movie")).is_none());
            assert_eq!(runner.event_manager_snapshot().queue_len, before);
        }
    }

    #[test]
    fn live_insertion_preserves_released_references_at_drive_number_limit() {
        let media = tempfile::tempdir().unwrap();
        let image = write_volume_test_image(media.path(), "disc.img");
        let bytes = std::fs::read(image).unwrap();
        let mut runner = new_runner();
        runner.dispatcher_mut().next_vfs_volume_ref_num.with_mut(|next| *next = -i16::MAX);
        let mounted = insert_locked_volume_image(&mut runner, &bytes).unwrap();
        assert_eq!(mounted.ref_num, -i16::MAX);
        runner.unmount_removable_volume(mounted.ref_num).unwrap();
        let before = runner.event_manager_snapshot().queue_len;
        assert!(insert_locked_volume_image(&mut runner, &bytes).is_err());
        assert!(runner.dispatcher().vfs_volume_by_name(&mounted.name).is_none());
        assert_eq!(runner.event_manager_snapshot().queue_len, before);
    }

    #[test]
    fn live_insertion_withdraws_only_the_removed_discs_pending_event() {
        let media = tempfile::tempdir().unwrap();
        let mut runner = new_runner();
        let before = runner.event_manager_snapshot().queue_len;
        let insert = |runner: &mut FixtureRunner, name: &str| {
            let folder = media.path().join(name);
            std::fs::create_dir(&folder).unwrap();
            insert_locked_volume_from_path(runner, &folder).unwrap()
        };
        let first = insert(&mut runner, "First");
        let second = insert(&mut runner, "Second");
        assert_eq!(runner.event_manager_snapshot().queue_len, before + 2);
        assert!(runner.unmount_removable_volume(-1).is_err());
        assert_eq!(runner.event_manager_snapshot().queue_len, before + 2);
        runner.unmount_removable_volume(first.ref_num).unwrap();
        assert_eq!(runner.event_manager_snapshot().queue_len, before + 1);
        let event = runner.dispatcher().event_queue.get(before).unwrap();
        assert_eq!((event.what, event.message), (7, u32::from(second.ref_num.unsigned_abs())));
    }

    #[test]
    fn live_insertion_posts_the_mounted_drives_number_once() {
        use crate::memory::{globals::addr, MemoryBus};

        let media = tempfile::tempdir().unwrap();
        let image = write_volume_test_image(media.path(), "disc.img");
        let bytes = std::fs::read(&image).unwrap();
        let mut runner = new_runner();
        let before = runner.event_manager_snapshot().queue_len;
        let mounted = insert_locked_volume_image(&mut runner, &bytes).unwrap();
        assert_eq!(mounted.name, "TestVolume");
        let event = runner.dispatcher().event_queue.get(before).unwrap();
        assert_eq!((event.what, event.message), (7, u32::from(mounted.ref_num.unsigned_abs())));
        assert!(runner.vfs_file_snapshot(&format!("{}/Data File", mounted.name)).is_some());
        assert!(insert_locked_volume_from_path(&mut runner, &image).is_err());
        assert_eq!(runner.event_manager_snapshot().queue_len, before + 1);

        // SysEvtMask suppresses the notification without preventing mounting.
        runner.bus_mut().write_word(addr::SYS_EVT_MASK, 0);
        let folder = media.path().join("Disc Two");
        std::fs::create_dir(&folder).unwrap();
        let second = insert_locked_volume_from_path(&mut runner, &folder).unwrap();
        assert_ne!(mounted.ref_num, second.ref_num);
        assert_eq!(runner.event_manager_snapshot().queue_len, before + 1);
    }

    #[test]
    fn additional_volumes_mount_locked_beside_the_game_volume() {
        let game = tempfile::tempdir().expect("game dir");
        write_volume_test_game(game.path(), &["Game App"]);
        let media = tempfile::tempdir().expect("media dir");
        let image = write_volume_test_image(media.path(), "disc1.img");
        let folder = media.path().join("Disc Two");
        let movie_rsrc = make_single_resource_fork_bytes(*b"moov", 128, &[7; 16]);
        std::fs::create_dir_all(folder.join("Movies")).unwrap();
        std::fs::write(
            folder.join("Movies/Viewer.bin"),
            make_macbinary_application("Viewer", b"viewer data", &movie_rsrc),
        )
        .unwrap();
        // Containers on a data volume are files, not launch media to expand.
        std::fs::copy(&image, folder.join("Nested.img")).unwrap();

        let mut runner = new_runner();
        let (_, mounted) =
            load_game_from_path_with_volumes(&mut runner, game.path(), &[&image, &folder])
                .expect("game and volumes should load");

        assert_eq!(
            mounted,
            vec![
                MountedVolume {
                    name: "HFS+ Disk Image".into(),
                    ref_num: -2,
                    file_count: 1,
                },
                MountedVolume {
                    name: "Disc Two".into(),
                    ref_num: -3,
                    file_count: 2,
                },
            ]
        );
        let dispatcher = runner.dispatcher();
        for volume in &mounted {
            let record = dispatcher.vfs_volume_by_name(&volume.name).unwrap();
            assert_eq!(record.ref_num, volume.ref_num);
            assert_ne!(
                record.ref_num,
                crate::trap::dispatch::TrapDispatcher::boot_volume_ref_num()
            );
            assert_eq!(
                record.attributes & VOLUME_HARDWARE_LOCK,
                VOLUME_HARDWARE_LOCK,
                "{} must be locked by hardware",
                volume.name
            );
        }
        assert!(dispatcher.vfs_path_is_read_only("HFS+ Disk Image/Data File"));
        assert!(dispatcher.vfs_path_is_read_only("Disc Two/Movies/Viewer"));
        assert!(!dispatcher.vfs_path_is_read_only("Game App"));
        assert_eq!(
            dispatcher.vfs.get("HFS+ Disk Image/Data File"),
            Some(&b"disc contents".to_vec()[..])
        );
        assert_eq!(
            dispatcher.vfs.get("Disc Two/Movies/Viewer"),
            Some(&b"viewer data".to_vec()[..])
        );
        assert_eq!(
            dispatcher.vfs_rsrc.get("Disc Two/Movies/Viewer"),
            Some(&movie_rsrc[..])
        );
        let metadata = dispatcher
            .vfs_metadata
            .get("Disc Two/Movies/Viewer")
            .unwrap();
        assert_eq!(metadata.file_type, u32::from_be_bytes(*b"APPL"));
        assert_eq!(metadata.creator, u32::from_be_bytes(*b"TEST"));
        assert_eq!(
            dispatcher.vfs.get("Disc Two/Nested.img"),
            Some(&std::fs::read(&image).unwrap()[..])
        );
        // The game is the launch volume; data volumes supply no candidates.
        assert_eq!(dispatcher.launched_app_path(), Some("Game App"));
        assert_eq!(runner.executable_candidates(), ["Game App".to_string()]);
        // Volumes mount before the game loads, so a PowerPC launch sees them.
        let ppc_volumes: Vec<_> = ppc_diagnostic_vfs(&mut runner, None)
            .volumes
            .into_iter()
            .map(|volume| (volume.name, volume.ref_num, volume.attributes & 0x0080))
            .collect();
        assert_eq!(
            ppc_volumes,
            [
                ("HFS+ Disk Image".to_string(), -2, 0x0080),
                ("Disc Two".to_string(), -3, 0x0080),
            ]
        );
    }

    #[test]
    fn launch_without_additional_volumes_is_unchanged() {
        let game = tempfile::tempdir().expect("game dir");
        write_volume_test_game(game.path(), &["Game App"]);
        let media = tempfile::tempdir().expect("media dir");
        let image = write_volume_test_image(media.path(), "game.img");
        std::fs::copy(&image, game.path().join("Game Disk.img")).unwrap();

        let mut plain = new_runner();
        load_game_from_path(&mut plain, game.path()).expect("plain load");
        let mut with_none = new_runner();
        let (_, mounted) = load_game_from_path_with_volumes::<std::path::PathBuf>(
            &mut with_none,
            game.path(),
            &[],
        )
        .expect("load without volumes");

        assert!(mounted.is_empty());
        let keys = |runner: &FixtureRunner| {
            let mut keys: Vec<_> = runner.dispatcher().vfs.keys().cloned().collect();
            keys.sort();
            keys
        };
        assert_eq!(keys(&with_none), keys(&plain));
        assert_eq!(
            mounted_volume_summary(&with_none),
            mounted_volume_summary(&plain)
        );
        assert_eq!(
            mounted_volume_summary(&plain),
            vec![("HFS+ Disk Image".to_string(), -2, 0)],
            "nested media keeps its first volume reference and source lock state"
        );
        assert_eq!(
            with_none.dispatcher().launched_app_path(),
            plain.dispatcher().launched_app_path()
        );
    }

    #[test]
    fn additional_volume_names_must_not_collide() {
        let game = tempfile::tempdir().expect("game dir");
        write_volume_test_game(game.path(), &["Game App"]);
        let media = tempfile::tempdir().expect("media dir");
        let first = write_volume_test_image(media.path(), "first.img");
        let second = write_volume_test_image(media.path(), "second.img");

        let mut runner = new_runner();
        let Err(error) =
            load_game_from_path_with_volumes(&mut runner, game.path(), &[&first, &second])
        else {
            panic!("two volumes named alike");
        };
        assert!(error.contains("already in use"), "{error}");

        // A game whose own media uses the name would merge into the locked disc.
        std::fs::create_dir_all(game.path().join("HFS+ Disk Image")).unwrap();
        std::fs::write(game.path().join("HFS+ Disk Image/Saved Game"), b"save").unwrap();
        let mut runner = new_runner();
        let Err(error) = load_game_from_path_with_volumes(&mut runner, game.path(), &[&first])
        else {
            panic!("game media and volume named alike");
        };
        assert!(error.contains("both use the volume name"), "{error}");

        // Overwriting only a path the disc already has leaves the file set
        // unchanged, so the check must compare fork contents as well.
        let game = tempfile::tempdir().expect("game dir");
        write_volume_test_game(game.path(), &["Game App"]);
        std::fs::create_dir_all(game.path().join("HFS+ Disk Image")).unwrap();
        std::fs::write(game.path().join("HFS+ Disk Image/Data File"), b"replaced").unwrap();
        let mut runner = new_runner();
        let Err(error) = load_game_from_path_with_volumes(&mut runner, game.path(), &[&first])
        else {
            panic!("game media replacing a file on a volume named alike");
        };
        assert!(error.contains("both use the volume name"), "{error}");

        let mut runner = new_runner();
        let error = mount_locked_volume_image(&mut runner, b"not a disk image")
            .expect_err("unsupported image");
        assert!(error.contains("not a supported disk image"), "{error}");
    }

    #[test]
    fn the_volume_name_check_keeps_a_classic_hfs_volume_served_from_its_image() {
        let media = tempfile::tempdir().expect("media dir");
        let (image, _) = write_whole_and_split_image(media.path());

        let game = tempfile::tempdir().expect("game dir");
        write_volume_test_game(game.path(), &["Game App"]);
        let mut runner = new_runner();
        let (_, mounted) = load_game_from_path_with_volumes(&mut runner, game.path(), &[&image])
            .expect("load with a classic HFS volume");
        assert_eq!(mounted[0].name, "Test");
        // The check compared the volume's forks before and after the launch;
        // the whole data fork is still served from the image.
        let [whole, _] = whole_and_split_data(&runner);
        assert_eq!(whole, (true, b"hello".to_vec()));
        // The check's comparison of the volume's forks leaves the image
        // unread: views of one image range compare equal without a read.
        let forks = vfs_forks_on_volume(&runner, "Test");
        let reads = crate::systems::macintosh::process_context::IMAGE_RANGE_READS.get();
        assert!(vfs_forks_on_volume(&runner, "Test") == forks);
        assert_eq!(
            crate::systems::macintosh::process_context::IMAGE_RANGE_READS.get(),
            reads,
            "comparing the volume's forks read the image"
        );

        // Game media that replaces that fork under the same volume name is
        // still caught.
        let game = tempfile::tempdir().expect("game dir");
        write_volume_test_game(game.path(), &["Game App"]);
        std::fs::create_dir_all(game.path().join("Test")).unwrap();
        std::fs::write(game.path().join("Test/Whole"), b"jello").unwrap();
        let mut runner = new_runner();
        let Err(error) = load_game_from_path_with_volumes(&mut runner, game.path(), &[&image])
        else {
            panic!("game media replacing a ranged fork on a volume named alike");
        };
        assert!(error.contains("both use the volume name"), "{error}");
    }

    #[test]
    fn executable_candidates_list_every_launchable_application() {
        let game = tempfile::tempdir().expect("game dir");
        write_volume_test_game(game.path(), &["Alpha", "Beta"]);

        let mut runner = new_runner();
        load_game_from_path(&mut runner, game.path()).expect("game should load");

        let mut candidates = runner.executable_candidates().to_vec();
        candidates.sort();
        assert_eq!(candidates, ["Alpha", "Beta"]);
        let launched = runner.dispatcher().launched_app_path().unwrap();
        assert!(candidates.iter().any(|candidate| candidate == launched));
    }
}
