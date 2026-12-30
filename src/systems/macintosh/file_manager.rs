//! Architecture-neutral evaluation helpers for classic Macintosh File Manager
//! parameter-block reads, shared by the 68K `_Read` trap and the PowerPC
//! `PBRead` import.
//!
//! Inside Macintosh: Files (1992), pp. 2-84, 2-121--2-122, 2-238.

/// `ioPosMode` bit requesting a newline-mode read; the newline character is
/// held in the high byte of `ioPosMode`.
pub(crate) const NEWLINE_MODE: u16 = 0x0080;

/// The name a partial or full pathname ends in: the text after its last
/// colon, ignoring one trailing colon that marks a directory.
pub(crate) fn pathname_leaf(pathname: &str) -> &str {
    let pathname = pathname.strip_suffix(':').unwrap_or(pathname);
    pathname.rsplit(':').next().unwrap_or(pathname)
}

/// How many bytes a `PBRead` transfers and whether it completes with `eofErr`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ReadExtent {
    pub(crate) len: usize,
    pub(crate) eof: bool,
}

/// Evaluate a read of `requested` bytes from `remaining`, the file's bytes
/// from the starting mark to its logical end of file.
///
/// In newline mode the read ends after the first newline character within
/// the transfer and completes without error; otherwise it transfers up to
/// `requested` bytes and reports `eofErr` when the file ends first.
pub(crate) fn read_extent(remaining: &[u8], requested: usize, pos_mode: u16) -> ReadExtent {
    let available = requested.min(remaining.len());
    if pos_mode & NEWLINE_MODE != 0 {
        let newline = (pos_mode >> 8) as u8;
        if let Some(offset) = remaining[..available]
            .iter()
            .position(|&byte| byte == newline)
        {
            return ReadExtent {
                len: offset + 1,
                eof: false,
            };
        }
    }
    ReadExtent {
        len: available,
        eof: available < requested,
    }
}

/// Whether PBGetCatInfo writes the item's name to ioNamePtr. With a zero
/// ioFDirIndex the buffer names the target, possibly as a full pathname the
/// caller keeps using, so only indexed and directory-ID lookups return a
/// name (Inside Macintosh: Files (1992), PBGetCatInfo).
pub(crate) fn catalog_lookup_returns_name(fdir_index: i16) -> bool {
    fdir_index != 0
}

/// The bytes PBOpenRF opens for a file. "Every file has a resource fork and
/// a data fork (either of which may be empty)" (Inside Macintosh Volume I,
/// p. I-105), so an existing file's resource fork opens, empty, even when
/// none is stored. `None` means the file doesn't exist.
pub(crate) fn resource_fork_to_open(stored: Option<&[u8]>, file_exists: bool) -> Option<&[u8]> {
    stored.or(file_exists.then_some(&[][..]))
}

/// The size of a file control block (Inside Macintosh: Files (1992),
/// pp. 2-81--2-82).
pub(crate) const FCB_SIZE: u16 = 94;
/// fcbFlags bit 8: data can be written to the file.
const FCB_FLAG_WRITABLE: u16 = 1 << 8;
/// fcbFlags bit 9: the FCB describes a resource fork.
const FCB_FLAG_RESOURCE_FORK: u16 = 1 << 9;

/// The fields Systemless fills in a file control block. The FCB buffer
/// begins with its length word, and a file's reference number is the
/// offset of its FCB in that buffer (Files, pp. 2-81--2-82).
pub(crate) struct FileControlBlock<'a> {
    /// fcbFlNum, the file ID. A free FCB has 0 here.
    pub(crate) file_id: u32,
    pub(crate) resource_fork: bool,
    pub(crate) writable: bool,
    /// fcbEOF and fcbPLen.
    pub(crate) eof: u32,
    /// fcbVPtr, the volume control block.
    pub(crate) vcb: u32,
    /// fcbFType.
    pub(crate) file_type: u32,
    /// fcbDirID, the parent directory.
    pub(crate) dir_id: u32,
    /// fcbCName, at most 31 characters.
    pub(crate) name: &'a str,
}

impl FileControlBlock<'_> {
    pub(crate) fn to_bytes(&self) -> [u8; FCB_SIZE as usize] {
        let mut fcb = [0u8; FCB_SIZE as usize];
        fcb[0..4].copy_from_slice(&self.file_id.to_be_bytes());
        let mut flags = 0u16;
        if self.resource_fork {
            flags |= FCB_FLAG_RESOURCE_FORK;
        }
        if self.writable {
            flags |= FCB_FLAG_WRITABLE;
        }
        fcb[4..6].copy_from_slice(&flags.to_be_bytes());
        fcb[8..12].copy_from_slice(&self.eof.to_be_bytes());
        fcb[12..16].copy_from_slice(&self.eof.to_be_bytes());
        fcb[20..24].copy_from_slice(&self.vcb.to_be_bytes());
        fcb[50..54].copy_from_slice(&self.file_type.to_be_bytes());
        fcb[58..62].copy_from_slice(&self.dir_id.to_be_bytes());
        let name = crate::systems::macintosh::mac_roman::encode_mac_roman_lossy(
            &self.name.chars().take(31).collect::<String>(),
        );
        fcb[62] = name.len() as u8;
        fcb[63..63 + name.len()].copy_from_slice(&name);
        fcb
    }
}

/// The file reference numbers an FCB buffer of `buffer_len` bytes holds:
/// 2, 96, 190, 284, ... (Files, p. 2-82).
pub(crate) fn fcb_ref_nums(buffer_len: u16) -> impl Iterator<Item = u16> {
    (0..)
        .map(|index: u16| 2 + FCB_SIZE * index)
        .take_while(move |refnum| u32::from(*refnum) + u32::from(FCB_SIZE) <= u32::from(buffer_len))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RETURN_NEWLINE_MODE: u16 = 0x0D80;

    #[test]
    fn only_indexed_and_directory_id_catalog_lookups_return_a_name() {
        assert!(!catalog_lookup_returns_name(0));
        assert!(catalog_lookup_returns_name(3));
        assert!(catalog_lookup_returns_name(-1));
    }

    #[test]
    fn vol_parms_buffer_is_version_two_and_advertises_no_optional_services() {
        // Inside Macintosh: Files (1992), pp. 2-147 and following: vMVersion,
        // vMAttrib, vMLocalHand, vMServerAdr, vMVolumeGrade, vMForeignPrivID.
        let info = vol_parms_info();
        assert_eq!(info.len(), 20);
        assert_eq!(&info[0..2], &[0, 2]);
        assert_eq!(u32::from_be_bytes(info[2..6].try_into().unwrap()), 1 << 29);
        assert!(info[6..].iter().all(|&byte| byte == 0));
        assert_eq!(vol_parms_reply(6), info[..6].to_vec());
        assert_eq!(vol_parms_reply(64), info.to_vec());
        assert!(vol_parms_reply(0).is_empty());
    }

    #[test]
    fn newline_mode_ends_after_the_first_newline() {
        assert_eq!(
            read_extent(b"[Section]\rKEY=VALUE\r\r", 500, RETURN_NEWLINE_MODE),
            ReadExtent {
                len: 10,
                eof: false
            }
        );
    }

    #[test]
    fn an_existing_file_without_resource_data_opens_an_empty_resource_fork() {
        assert_eq!(
            resource_fork_to_open(Some(&[1, 2]), true),
            Some(&[1, 2][..])
        );
        assert_eq!(resource_fork_to_open(None, true), Some(&[][..]));
        assert_eq!(resource_fork_to_open(None, false), None);
    }

    #[test]
    fn newline_as_the_last_byte_of_the_file_is_not_end_of_file() {
        assert_eq!(
            read_extent(b"last\r", 500, RETURN_NEWLINE_MODE),
            ReadExtent { len: 5, eof: false }
        );
    }

    #[test]
    fn a_pathname_ends_in_its_last_component() {
        assert_eq!(pathname_leaf("PlayRoom"), "PlayRoom");
        assert_eq!(pathname_leaf(":Color Playroom:PlayRoom"), "PlayRoom");
        assert_eq!(
            pathname_leaf("MacintoshHD:Color Playroom:PlayRoom"),
            "PlayRoom"
        );
        assert_eq!(
            pathname_leaf("MacintoshHD:Color Playroom:"),
            "Color Playroom"
        );
    }

    #[test]
    fn newline_mode_without_a_newline_reads_to_end_of_file() {
        assert_eq!(
            read_extent(b"tail", 16, RETURN_NEWLINE_MODE),
            ReadExtent { len: 4, eof: true }
        );
    }

    #[test]
    fn newline_beyond_the_request_is_not_reached() {
        assert_eq!(
            read_extent(b"abcdef\r", 3, RETURN_NEWLINE_MODE),
            ReadExtent { len: 3, eof: false }
        );
    }

    #[test]
    fn newline_character_is_taken_from_the_high_byte() {
        assert_eq!(
            read_extent(b"a\rb\nc", 16, 0x0A80),
            ReadExtent { len: 4, eof: false }
        );
    }

    #[test]
    fn without_newline_mode_a_newline_does_not_end_the_read() {
        assert_eq!(
            read_extent(b"a\rb", 3, 0x0D00),
            ReadExtent { len: 3, eof: false }
        );
        assert_eq!(
            read_extent(b"a\rb", 8, 0x0D00),
            ReadExtent { len: 3, eof: true }
        );
    }
}

/// fsCurPerm: whatever permission is allowed.
pub(crate) const FS_CUR_PERM: u8 = 0;

/// Whether an open's `ioPermssn` explicitly asks to write: fsWrPerm (2),
/// fsRdWrPerm (3) or fsRdWrShPerm (4). The File Manager has no write-only
/// access, so fsWrPerm is read/write too. Such a request on a locked volume
/// fails rather than falling back to read-only. Inside Macintosh: Files
/// (1992), pp. 2-7--2-8.
pub(crate) fn permission_requests_write(permission: i16) -> bool {
    matches!(permission, 2..=4)
}

/// Whether an access path opened with `permission` can write, given whether
/// the file can be written at all. fsCurPerm requests "whatever permission is
/// currently allowed": read/write when available, otherwise read-only
/// (Files, p. 2-8).
pub(crate) fn permission_grants_write(permission: i16, file_writable: bool) -> bool {
    file_writable && (permission == i16::from(FS_CUR_PERM) || permission_requests_write(permission))
}

/// vcbAtrb bit 7: the volume is locked by hardware (Inside Macintosh
/// Volume II (1985), p. II-126).
pub(crate) const VOLUME_HARDWARE_LOCK: u16 = 0x0080;

/// vcbAtrb bit 15: the volume is locked by software (p. II-126).
pub(crate) const VOLUME_SOFTWARE_LOCK: u16 = 0x8000;

/// wPrErr: "Hardware volume lock".
pub(crate) const W_PR_ERR: i16 = -44;

/// vLckdErr: "Software volume lock".
pub(crate) const V_LCKD_ERR: i16 = -46;

pub(crate) fn volume_is_locked(attributes: u16) -> bool {
    volume_lock_error(attributes).is_some()
}

/// The error a write, SetEOF or Allocate on a locked volume returns: wPrErr
/// for a hardware lock, vLckdErr for a software lock (Volume II,
/// pp. II-110--II-113).
pub(crate) fn volume_lock_error(attributes: u16) -> Option<i16> {
    if attributes & VOLUME_HARDWARE_LOCK != 0 {
        Some(W_PR_ERR)
    } else if attributes & VOLUME_SOFTWARE_LOCK != 0 {
        Some(V_LCKD_ERR)
    } else {
        None
    }
}

/// Whether an access path opened with `permission` can write. A path can be
/// opened for writing on a locked volume; the error waits for the first
/// PBWrite, PBSetEOF or PBAllocate (Volume II, p. II-108). fsCurPerm asks
/// only for what is allowed: read/write when no other access path to the
/// file is open, read-only otherwise (Inside Macintosh: Files (1992),
/// pp. 1-10--1-11), and read-only on a locked volume.
pub(crate) fn open_grants_write(permission: i16, volume_locked: bool, other_path_open: bool) -> bool {
    permission_requests_write(permission)
        || (permission == i16::from(FS_CUR_PERM) && !volume_locked && !other_path_open)
}

#[cfg(test)]
mod permission_tests {
    use super::*;

    #[test]
    fn locked_volumes_open_for_writing_and_fail_the_mutation() {
        // Explicit write permissions open writable whatever the lock.
        for permission in 2..=4 {
            assert!(open_grants_write(permission, true, false));
            assert!(open_grants_write(permission, false, true));
        }
        assert!(!open_grants_write(i16::from(FS_CUR_PERM), true, false));
        assert!(open_grants_write(i16::from(FS_CUR_PERM), false, false));
        // fsCurPerm settles for read-only when another path is open.
        assert!(!open_grants_write(i16::from(FS_CUR_PERM), false, true));
        assert!(!open_grants_write(1, false, false));
        assert_eq!(volume_lock_error(0x0080), Some(W_PR_ERR));
        assert_eq!(volume_lock_error(0x8000), Some(V_LCKD_ERR));
        assert_eq!(volume_lock_error(0x8080), Some(W_PR_ERR));
        assert_eq!(volume_lock_error(0x0040), None);
    }

    #[test]
    fn current_permission_writes_when_it_can_and_read_permission_never_does() {
        for permission in 0..=4i16 {
            assert_eq!(permission_requests_write(permission), permission >= 2);
            assert!(!permission_grants_write(permission, false));
        }
        assert!(permission_grants_write(i16::from(FS_CUR_PERM), true));
        assert!(!permission_grants_write(1, true)); // fsRdPerm
        assert!(permission_grants_write(4, true)); // fsRdWrShPerm

        // A byte that isn't a permission, such as a vRefNum's low byte.
        assert!(!permission_grants_write(0xFF, true));
        assert!(!permission_grants_write(-1, true));
    }
}

/// The GetVolParmsInfoBuffer version PBHGetVolParms returns: vMVersion,
/// vMAttrib, vMLocalHand, vMServerAdr, vMVolumeGrade and vMForeignPrivID
/// (Inside Macintosh: Files (1992), pp. 2-147 and following).
pub(crate) const VOL_PARMS_VERSION: u16 = 2;
pub(crate) const VOL_PARMS_BUFFER_LEN: usize = 20;
/// bNoMiniFndr, documented as reserved and always set.
const VOL_ATTRIB_NO_MINI_FNDR: u32 = 1 << 29;

/// The volume attributes buffer PBHGetVolParms returns for a Systemless
/// volume. vMAttrib advertises none of the optional File Manager services
/// (file IDs, PBCatSearch, shared access modes, the Desktop Manager), so
/// callers use their fallbacks; the grade, server address and foreign
/// privilege model are 0, as for a local HFS volume.
pub(crate) fn vol_parms_info() -> [u8; VOL_PARMS_BUFFER_LEN] {
    let mut buffer = [0; VOL_PARMS_BUFFER_LEN];
    buffer[0..2].copy_from_slice(&VOL_PARMS_VERSION.to_be_bytes());
    buffer[2..6].copy_from_slice(&VOL_ATTRIB_NO_MINI_FNDR.to_be_bytes());
    buffer
}

/// The bytes PBHGetVolParms copies into a caller's buffer of `req_count`
/// bytes; ioActCount is their length.
pub(crate) fn vol_parms_reply(req_count: u32) -> Vec<u8> {
    let info = vol_parms_info();
    let len = usize::try_from(req_count).map_or(info.len(), |count| count.min(info.len()));
    info[..len].to_vec()
}

// ---------------------------------------------------------------------------
// Pathnames: how guest names map to VFS keys. One implementation for both
// CPU sides.
// ---------------------------------------------------------------------------

/// The boot volume's name. The VFS keeps that volume's contents at its root.
pub(crate) const BOOT_VOLUME_NAME: &str = "MacintoshHD";

/// Stands in for a literal slash inside an HFS name in VFS keys, where `/`
/// separates components. Slash is a legal HFS filename character
/// ("F/A-18 Data"); only colon separates HFS pathname components
/// (Inside Macintosh: Files (1992), pp. 2-27--2-29).
pub(crate) const VFS_HFS_LITERAL_SLASH: char = '\u{F02F}';

/// Whether `name` is under the host's `/tmp`, which MPW fixtures address
/// through the synthetic "Unix:" mount.
pub(crate) fn is_unix_tmp_path(name: &str) -> bool {
    let path = name.strip_prefix("Unix:").unwrap_or(name);
    path == "/tmp" || path.starts_with("/tmp/")
}

fn normalize_vfs_path_components(path: &str) -> String {
    path.split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect::<Vec<_>>()
        .join("/")
}

/// A VFS key from a path whose components are separated by colons or
/// slashes, with empty and "." components dropped. The host's `/tmp` maps to
/// "Temporary Items".
pub(crate) fn normalize_vfs_path(name: &str) -> String {
    let path = name.strip_prefix("Unix:").unwrap_or(name);
    if is_unix_tmp_path(path) {
        let tail = path.strip_prefix("/tmp").unwrap_or("");
        let tail = normalize_vfs_path_components(&tail.replace(':', "/"));
        return if tail.is_empty() {
            "Temporary Items".to_string()
        } else {
            format!("Temporary Items/{tail}")
        };
    }
    normalize_vfs_path_components(&path.replace(':', "/"))
}

/// One HFS name as a VFS key component: a literal slash becomes
/// [`VFS_HFS_LITERAL_SLASH`].
pub(crate) fn encode_hfs_component_for_vfs(component: &str) -> String {
    component
        .chars()
        .map(|character| {
            if character == '/' {
                VFS_HFS_LITERAL_SLASH
            } else {
                character
            }
        })
        .collect()
}

/// The HFS name a VFS key component stands for.
pub(crate) fn hfs_name_from_vfs_component(component: &str) -> String {
    component
        .chars()
        .map(|character| {
            if character == VFS_HFS_LITERAL_SLASH {
                '/'
            } else {
                character
            }
        })
        .collect()
}

/// A VFS key from an HFS pathname, where only colons separate components.
pub(crate) fn normalize_hfs_path(name: &str) -> String {
    // MPW fixtures address the synthetic host mount as "Unix:", while
    // the VFS stores that volume's contents directly at its root.
    let path = name.strip_prefix("Unix:").unwrap_or(name);
    if is_unix_tmp_path(path) {
        return normalize_vfs_path(path);
    }
    path.split(':')
        .filter(|component| !component.is_empty() && *component != ".")
        .map(encode_hfs_component_for_vfs)
        .collect::<Vec<_>>()
        .join("/")
}

/// [`normalize_hfs_path`], with a full pathname on the boot volume made
/// relative to the VFS root, where that volume's contents live.
pub(crate) fn normalize_hfs_lookup_path(name: &str) -> String {
    let normalized = normalize_hfs_path(name);
    if name.starts_with(':') || !name.contains(':') {
        return normalized;
    }
    let Some((volume_name, remainder)) = normalized.split_once('/') else {
        return normalized;
    };
    if volume_name.eq_ignore_ascii_case(BOOT_VOLUME_NAME) {
        remainder.to_string()
    } else {
        normalized
    }
}

/// The first key, in sorted order, ending with `target`'s whole normalized
/// path on a component boundary. Only multi-component targets match: a
/// partial pathname's directory components stay significant (Files,
/// pp. 2-27--2-30).
pub(crate) fn find_case_insensitive_relative_key<'a, I>(keys: I, target: &str) -> Option<String>
where
    I: IntoIterator<Item = &'a String>,
{
    let normalized_target = normalize_vfs_path(target);
    if !normalized_target.contains('/') {
        return None;
    }
    let suffix = format!("/{normalized_target}").to_ascii_lowercase();
    let mut sorted: Vec<&String> = keys.into_iter().collect();
    sorted.sort_unstable();
    sorted
        .into_iter()
        .find(|key| {
            normalize_vfs_path(key)
                .to_ascii_lowercase()
                .ends_with(&suffix)
        })
        .cloned()
}

// ---------------------------------------------------------------------------
// Resolving a file by name: one resolver for every by-name data-fork open on
// both CPU sides (FSOpen, PBOpen, HOpen, PBHOpen, PBHOpenDF, ...).
// ---------------------------------------------------------------------------

use crate::process_context::{
    ProcessVfsDirectory, ProcessVfsVolumeRecord, ProcessWorkingDirectory,
};
use std::collections::HashMap;

/// The boot volume's reference number.
pub(crate) const BOOT_VOLUME_REF_NUM: i16 = -1;
/// fsRtDirID: a volume's root directory.
pub(crate) const ROOT_DIR_ID: u32 = 2;

/// nsvErr: no such volume.
pub(crate) const NSV_ERR: i16 = -35;
/// bdNamErr: bad file name.
pub(crate) const BD_NAM_ERR: i16 = -37;
/// fnfErr: file not found.
pub(crate) const FNF_ERR: i16 = -43;

/// fsRtParID: the parent ID of every volume's root directory (Files.h).
pub(crate) const RT_PAR_ID: u32 = 1;
/// dirNFErr: directory not found or incomplete pathname.
pub(crate) const DIR_NF_ERR: i16 = -120;
/// The boot volume's System Folder.
pub(crate) const SYSTEM_FOLDER_PATH: &str = "System Folder";
/// dupFNErr: duplicate filename.
pub(crate) const DUP_FN_ERR: i16 = -48;

/// FindFolder root-level folders are independent of the System Folder.
/// Programming for System 7, pp. 58–59. Only new folders are hidden.
pub(crate) fn find_root_folder(
    volumes: &[ProcessVfsVolumeRecord],
    directories: &mut Vec<ProcessVfsDirectory>,
    next_id: &mut u32,
    requested: i16,
    name: &str,
    create: bool,
    file_exists: impl FnOnce(&str) -> bool,
) -> Result<(i16, u32), i16> {
    let vref = match requested {
        i16::MIN | 0 => BOOT_VOLUME_REF_NUM,
        other => other,
    };
    let volume = volumes.iter().find(|v| v.ref_num == vref);
    let (parent_dir_id, path) = if vref == BOOT_VOLUME_REF_NUM {
        (ROOT_DIR_ID, name.to_owned())
    } else {
        let root = volume.ok_or(NSV_ERR)?.root_dir_id;
        let dir = directories.iter().find(|d| d.dir_id == root).ok_or(NSV_ERR)?;
        (root, format!("{}/{name}", dir.path))
    };
    if file_exists(&path) {
        return Err(DUP_FN_ERR);
    }
    if let Some(dir) = directories.iter().find(|d| d.path.eq_ignore_ascii_case(&path)) {
        // Never expose a mounted root, even for a volume named Trash.
        if volumes.iter().any(|v| v.root_dir_id == dir.dir_id) {
            return Err(if create { DUP_FN_ERR } else { FNF_ERR });
        }
        return Ok((vref, dir.dir_id));
    }
    if !create {
        return Err(FNF_ERR);
    }
    if let Some(err) = volume.and_then(|v| volume_lock_error(v.attributes)) {
        return Err(err);
    }
    let dir_id = *next_id;
    *next_id = dir_id.checked_add(1).ok_or(-50i16)?;
    directories.push(ProcessVfsDirectory {
        dir_id,
        parent_dir_id,
        path,
        creator: u32::from_be_bytes(*b"MACS"),
        file_type: u32::from_be_bytes(*b"fold"),
        finder_flags: 0x4000, // kIsInvisible
        dirty: true,
    });
    Ok((vref, dir_id))
}

/// The catalogue a by-name lookup reads, borrowed from the process's shared
/// file system.
pub(crate) struct Catalog<'a> {
    /// Every file's data-fork VFS key.
    pub(crate) files: Vec<&'a str>,
    /// Every file's resource-fork VFS key.
    pub(crate) resource_files: Vec<&'a str>,
    pub(crate) directories: &'a [ProcessVfsDirectory],
    pub(crate) volumes: &'a [ProcessVfsVolumeRecord],
    pub(crate) working_directories: &'a HashMap<i16, ProcessWorkingDirectory>,
    /// The default directory, used for vRefNum 0 with dirID 0.
    pub(crate) default_dir_id: u32,
}

/// A by-name request: `vref` is a volume or working-directory reference
/// number, or 0 for the default; `dir_id` is 0 when the caller names no
/// directory (FSOpen and PBOpen always pass 0).
pub(crate) struct NameRequest<'n> {
    pub(crate) vref: i16,
    pub(crate) dir_id: u32,
    /// The guest's name, decoded from Mac Roman.
    pub(crate) name: &'n str,
}

impl<'a> Catalog<'a> {
    fn file(&self, path: &str) -> Option<&'a str> {
        Self::find(&self.files, path)
    }

    fn resource_file(&self, path: &str) -> Option<&'a str> {
        Self::find(&self.resource_files, path)
    }

    /// Case-insensitive, as HFS names are; the sorted first match keeps the
    /// result stable if two keys differ only in case.
    fn find(keys: &[&'a str], path: &str) -> Option<&'a str> {
        let mut matches: Vec<&'a str> = keys
            .iter()
            .copied()
            .filter(|key| key.eq_ignore_ascii_case(path))
            .collect();
        matches.sort_unstable();
        matches.first().copied()
    }

    fn is_directory(&self, path: &str) -> bool {
        path.is_empty()
            || self
                .directories
                .iter()
                .any(|directory| directory.path.eq_ignore_ascii_case(path))
    }

    fn directory_path(&self, dir_id: u32) -> Option<&'a str> {
        if dir_id == ROOT_DIR_ID {
            return Some("");
        }
        self.directories
            .iter()
            .find(|directory| directory.dir_id == dir_id)
            .map(|directory| directory.path.as_str())
    }

    fn volume_root_path(&self, volume: &ProcessVfsVolumeRecord) -> Option<&'a str> {
        self.directories
            .iter()
            .find(|directory| directory.dir_id == volume.root_dir_id)
            .map(|directory| directory.path.as_str())
    }

    /// The directory a request names (Files, pp. 2-28 and 2-151--2-153).
    /// A working directory supplies its volume, and its directory when the
    /// caller gives dirID 0; vRefNum 0 is the default volume and directory;
    /// on a mounted volume, dirID 0 or fsRtDirID is that volume's root.
    fn requested_directory(&self, vref: i16, dir_id: u32) -> Result<u32, i16> {
        // "If ioVRefNum is negative, it's a volume reference number; if
        // positive, it's a drive number" (Inside Macintosh Volume II (1985),
        // p. II-99). Each volume's drive is |vRefNum|, as PBHGetVInfo reports
        // in ioVDrvInfo. Systemless numbers working directories from 32
        // upward, so a positive working-directory reference comes first.
        if vref > 0 && !self.working_directories.contains_key(&vref) {
            return self.requested_directory(-vref, dir_id);
        }
        if vref == 0 {
            return Ok(if dir_id == 0 {
                self.default_dir_id
            } else {
                dir_id
            });
        }
        if vref == BOOT_VOLUME_REF_NUM {
            return Ok(if dir_id == 0 { ROOT_DIR_ID } else { dir_id });
        }
        if let Some(volume) = self.volumes.iter().find(|volume| volume.ref_num == vref) {
            return Ok(if matches!(dir_id, 0 | ROOT_DIR_ID) {
                volume.root_dir_id
            } else {
                dir_id
            });
        }
        if let Some(working) = self.working_directories.get(&vref) {
            if dir_id != 0 {
                return self.requested_directory(working.volume_ref_num, dir_id);
            }
            return Ok(working.dir_id);
        }
        Err(NSV_ERR)
    }

    /// The directory a stale dirID falls back to: the default directory for
    /// vRefNum 0, a working directory's own directory for its refnum.
    fn fallback_directory(&self, vref: i16) -> Option<u32> {
        if vref == 0 {
            Some(self.default_dir_id)
        } else {
            self.working_directories
                .get(&vref)
                .map(|working| working.dir_id)
        }
    }
}

/// Walk a partial HFS pathname from its starting directory. A parent
/// component may climb to the volume root, including from a working directory.
fn walk_hfs_path(catalog: &Catalog<'_>, directory: &str, root: &str, name: &str) -> Result<String, i16> {
    let mut path = directory.to_string();
    let mut parts = name.strip_prefix(':').unwrap_or(name).split(':').peekable();
    while let Some(part) = parts.next() {
        if part.is_empty() {
            if parts.peek().is_none() {
                break;
            }
            if path.eq_ignore_ascii_case(root) || !catalog.is_directory(&path) {
                return Err(DIR_NF_ERR);
            }
            path.truncate(path.rfind('/').unwrap_or(0));
        } else {
            if !path.is_empty() {
                path.push('/');
            }
            path.push_str(&encode_hfs_component_for_vfs(part));
        }
    }
    Ok(path)
}

fn join(parent: &str, components: &[String]) -> String {
    let tail = components.join("/");
    match (parent.is_empty(), tail.is_empty()) {
        (true, _) => tail,
        (false, true) => parent.to_string(),
        (false, false) => format!("{parent}/{tail}"),
    }
}

/// The data-fork VFS key a by-name open reaches, or the File Manager error
/// for it. The order follows Inside Macintosh: Files (1992), pp. 2-27--2-30:
/// a full pathname names its volume and nothing else; otherwise the name is
/// relative to the requested volume and directory.
pub(crate) fn resolve_data_fork(
    catalog: &Catalog<'_>,
    request: &NameRequest<'_>,
) -> Result<String, i16> {
    resolve(catalog, request, Lookup::DataFork)
}

/// What a by-name request must find at the location it names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Lookup {
    /// A file's data fork. A folder there is not a file (fnfErr).
    DataFork,
    /// A file's resource fork. A folder there is not a file (fnfErr).
    ResourceFork,
    /// A file or a folder, as the catalog routines accept.
    Item,
    /// A file with either fork, as the calls that name a file rather than
    /// a fork accept (GetFInfo, SetFLock, Delete). A folder is not a file
    /// (fnfErr).
    File,
}

/// The VFS key of the item a by-name request finds, or the File Manager
/// error for it. See [`resolve_location`] for how the name is placed.
pub(crate) fn resolve(
    catalog: &Catalog<'_>,
    request: &NameRequest<'_>,
    lookup: Lookup,
) -> Result<String, i16> {
    lookup_location(catalog, resolve_location(catalog, request)?, lookup)
}

pub(crate) fn lookup_location(catalog: &Catalog<'_>, path: String, lookup: Lookup) -> Result<String, i16> {
    if catalog.is_directory(&path) {
        return match lookup {
            Lookup::Item => Ok(path),
            Lookup::DataFork | Lookup::ResourceFork | Lookup::File => Err(FNF_ERR),
        };
    }
    let found = match lookup {
        Lookup::DataFork => catalog.file(&path),
        Lookup::ResourceFork => catalog.resource_file(&path),
        Lookup::Item | Lookup::File => catalog.file(&path).or_else(|| catalog.resource_file(&path)),
    };
    found.map(str::to_string).ok_or(FNF_ERR)
}

/// The VFS key a by-name Create (PBCreate, PBHCreate, Create, HCreate) makes
/// a new file at, or the error it returns: the parent directory must exist
/// (dirNFErr), the volume must not be locked (wPrErr, vLckdErr), and nothing
/// may already have the name (dupFNErr). Inside Macintosh: Files (1992),
/// pp. 2-186--2-187. A stale dirID is not retried elsewhere, so the file is
/// never made in a directory the caller didn't name.
pub(crate) fn create_target(
    catalog: &Catalog<'_>,
    request: &NameRequest<'_>,
) -> Result<String, i16> {
    let path = resolve_location_in(catalog, request, false)?;
    let parent = path.rsplit_once('/').map_or("", |(parent, _)| parent);
    if path.is_empty() || !catalog.is_directory(parent) {
        return Err(DIR_NF_ERR);
    }
    if let Some(error) = crate::process_context::process_volume_for_vfs_path(
        catalog.volumes,
        catalog.directories,
        &path,
    )
    .and_then(|volume| volume_lock_error(volume.attributes))
    {
        return Err(error);
    }
    if catalog.is_directory(&path)
        || catalog.file(&path).is_some()
        || catalog.resource_file(&path).is_some()
    {
        return Err(DUP_FN_ERR);
    }
    Ok(path)
}

/// What a by-name rename changes: the item at `old` becomes `new`, in the
/// same directory. `old == new` (ignoring case) is a no-op that succeeds.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RenameTarget {
    pub(crate) old: String,
    pub(crate) new: String,
    pub(crate) is_directory: bool,
}

/// The rename PBRename, PBHRename, Rename and HRename perform, or its error.
/// `request.name` is the old name; `new_name` the new one. A rename can't
/// move the item to another directory (Inside Macintosh: Files (1992),
/// pp. 2-198--2-199), so a new name with colons must resolve into the old
/// item's directory, and only its last component is used (bdNamErr
/// otherwise). The basic calls (PBRename, Rename) rename files only and
/// take a pathname for both names or neither. The volume must not be
/// locked (wPrErr, vLckdErr), and the new name must be free (dupFNErr).
pub(crate) fn rename_target(
    catalog: &Catalog<'_>,
    request: &NameRequest<'_>,
    new_name: &str,
    basic: bool,
) -> Result<RenameTarget, i16> {
    let old_name = request.name;
    if basic {
        if old_name.ends_with(':') || new_name.ends_with(':') {
            return Err(BD_NAM_ERR);
        }
        if old_name.contains(':') != new_name.contains(':') {
            return Err(BD_NAM_ERR);
        }
    }
    let location = resolve_location_in(catalog, request, false)?;
    let old = lookup_location(catalog, location.clone(), if basic { Lookup::DataFork } else { Lookup::Item })
        .or_else(|error| {
            if basic && error == FNF_ERR {
                lookup_location(catalog, location, Lookup::ResourceFork)
            } else {
                Err(error)
            }
        })?;
    if old.is_empty() {
        return Err(BD_NAM_ERR);
    }
    let parent = old.rsplit_once('/').map_or("", |(parent, _)| parent);
    let leaf = if new_name.contains(':') {
        let resolved = resolve_location_in(
            catalog,
            &NameRequest {
                vref: request.vref,
                dir_id: request.dir_id,
                name: new_name,
            },
            false,
        )
        .map_err(|_| BD_NAM_ERR)?;
        let (new_parent, leaf) = resolved.rsplit_once('/').unwrap_or(("", resolved.as_str()));
        if !new_parent.eq_ignore_ascii_case(parent) {
            return Err(BD_NAM_ERR);
        }
        leaf.to_string()
    } else {
        encode_hfs_component_for_vfs(new_name)
    };
    if leaf.is_empty() || leaf == "." || leaf == ".." {
        return Err(BD_NAM_ERR);
    }
    let new = join(parent, &[leaf]);
    if let Some(error) = crate::process_context::process_volume_for_vfs_path(
        catalog.volumes,
        catalog.directories,
        &old,
    )
    .and_then(|volume| volume_lock_error(volume.attributes))
    {
        return Err(error);
    }
    let is_directory = catalog.is_directory(&old);
    if !old.eq_ignore_ascii_case(&new)
        && (catalog.is_directory(&new)
            || catalog.file(&new).is_some()
            || catalog.resource_file(&new).is_some())
    {
        return Err(DUP_FN_ERR);
    }
    Ok(RenameTarget {
        old,
        new,
        is_directory,
    })
}

/// The VFS key CreateResFile or HCreateResFile works on: an existing file it
/// finds, or the place a new file goes. HCreateResFile looks only where its
/// vRefNum, dirID and name point. CreateResFile creates in the default
/// directory, but first looks for an existing file the way PBOpenRF does: in
/// the default directory, then the root directory of the boot volume (when
/// the default directory is on it), then the System Folder (Inside
/// Macintosh: More Macintosh Toolbox (1993), p. 1-57).
pub(crate) fn create_res_file_target(
    catalog: &Catalog<'_>,
    request: &NameRequest<'_>,
    search_path: bool,
) -> Result<String, i16> {
    let location = resolve_location_in(catalog, request, false)?;
    let existing = |path: &str| {
        catalog
            .resource_file(path)
            .or_else(|| catalog.file(path))
            .map(str::to_string)
    };
    if let Some(found) = existing(&location) {
        return Ok(found);
    }
    if search_path && !request.name.contains(':') {
        let on_boot_volume = crate::process_context::process_volume_for_vfs_path(
            catalog.volumes,
            catalog.directories,
            &location,
        )
        .is_none();
        if on_boot_volume {
            let components = [encode_hfs_component_for_vfs(request.name)];
            for folder in ["", SYSTEM_FOLDER_PATH] {
                if let Some(found) = existing(&join(folder, &components)) {
                    return Ok(found);
                }
            }
        }
    }
    create_target(catalog, request)
}

/// The VFS key a by-name request names, whether or not anything is there.
/// The order follows Inside Macintosh: Files (1992), pp. 2-27--2-30: a full
/// pathname names its volume and nothing else; otherwise the name is
/// relative to the requested volume and directory.
pub(crate) fn resolve_location(
    catalog: &Catalog<'_>,
    request: &NameRequest<'_>,
) -> Result<String, i16> {
    resolve_location_in(catalog, request, true)
}

/// [`resolve_location`]; `retry_stale_dir_id` allows its stale-dirID retry.
pub(crate) fn resolve_location_in(
    catalog: &Catalog<'_>,
    request: &NameRequest<'_>,
    retry_stale_dir_id: bool,
) -> Result<String, i16> {
    let name = request.name;
    if name.is_empty() {
        return Err(BD_NAM_ERR);
    }
    // MPW fixtures address the host's /tmp through the synthetic "Unix:"
    // mount, kept on the VFS root.
    if is_unix_tmp_path(name.strip_prefix("Unix:").unwrap_or(name)) {
        return Ok(normalize_vfs_path(name));
    }

    // fsRtParID, the parent of every volume's root directory (Files.h): the
    // name is a volume's, and names that volume's root.
    if request.dir_id == RT_PAR_ID && !name.contains(':') {
        if name.eq_ignore_ascii_case(BOOT_VOLUME_NAME) {
            return Ok(String::new());
        }
        let volume = catalog
            .volumes
            .iter()
            .find(|volume| volume.name.eq_ignore_ascii_case(name))
            .ok_or(NSV_ERR)?;
        return catalog
            .volume_root_path(volume)
            .map(str::to_string)
            .ok_or(DIR_NF_ERR);
    }

    // A full pathname: its first component names the volume.
    if !name.starts_with(':') && name.contains(':') {
        let (volume_name, rest) = name.split_once(':').unwrap_or((name, ""));
        let root = if volume_name.eq_ignore_ascii_case(BOOT_VOLUME_NAME)
            || volume_name.eq_ignore_ascii_case("Unix")
        {
            ""
        } else {
            let volume = catalog
                .volumes
                .iter()
                .find(|volume| volume.name.eq_ignore_ascii_case(volume_name))
                .ok_or(NSV_ERR)?;
            catalog.volume_root_path(volume).ok_or(DIR_NF_ERR)?
        };
        return walk_hfs_path(catalog, root, root, &format!(":{rest}"));
    }

    let mut dir_id = catalog.requested_directory(request.vref, request.dir_id)?;
    let directory = match catalog.directory_path(dir_id) {
        Some(path) => path,
        // A stale dirID with the default volume or a working directory:
        // look in that directory instead, as Executor does. A dirID that
        // exists but lacks the file is never retried elsewhere.
        None if retry_stale_dir_id => {
            dir_id = catalog
                .fallback_directory(request.vref)
                .filter(|fallback| *fallback != dir_id)
                .ok_or(DIR_NF_ERR)?;
            catalog.directory_path(dir_id).ok_or(DIR_NF_ERR)?
        }
        None => return Err(DIR_NF_ERR),
    };
    let root = crate::process_context::process_volume_for_vfs_path(
        catalog.volumes, catalog.directories, directory,
    )
    .and_then(|volume| catalog.volume_root_path(volume))
    .unwrap_or("");
    walk_hfs_path(catalog, directory, root, name)
}

#[cfg(test)]
mod resolver_tests {
    use super::*;

    fn directory(dir_id: u32, path: &str) -> ProcessVfsDirectory {
        ProcessVfsDirectory {
            dir_id,
            parent_dir_id: 0,
            path: path.to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        }
    }

    struct Fixture {
        files: Vec<String>,
        directories: Vec<ProcessVfsDirectory>,
        volumes: Vec<ProcessVfsVolumeRecord>,
        working: HashMap<i16, ProcessWorkingDirectory>,
        default_dir_id: u32,
    }

    impl Fixture {
        fn new(files: &[&str], directories: &[(u32, &str)]) -> Self {
            Self {
                files: files.iter().map(|file| file.to_string()).collect(),
                directories: directories
                    .iter()
                    .map(|(id, path)| directory(*id, path))
                    .collect(),
                volumes: Vec::new(),
                working: HashMap::new(),
                default_dir_id: ROOT_DIR_ID,
            }
        }

        fn resolve(&self, vref: i16, dir_id: u32, name: &str) -> Result<String, i16> {
            let catalog = Catalog {
                files: self.files.iter().map(String::as_str).collect(),
                resource_files: Vec::new(),
                directories: &self.directories,
                volumes: &self.volumes,
                working_directories: &self.working,
                default_dir_id: self.default_dir_id,
            };
            resolve_data_fork(&catalog, &NameRequest { vref, dir_id, name })
        }
    }

    #[test]
    fn names_resolve_in_the_requested_directory_not_from_the_root() {
        let mut fixture = Fixture::new(&["Game/Prefs", "Prefs"], &[(20, "Game")]);
        fixture.default_dir_id = 20;
        assert_eq!(fixture.resolve(0, 0, "Prefs"), Ok("Game/Prefs".to_string()));
        assert_eq!(fixture.resolve(0, 2, "Prefs"), Ok("Prefs".to_string()));
        assert_eq!(fixture.resolve(-1, 0, "Prefs"), Ok("Prefs".to_string()));
    }

    #[test]
    fn a_missing_file_is_not_answered_with_another_file_of_the_same_name() {
        // Two candidates elsewhere: a probe for a missing preferences file
        // must not get either of them.
        let mut fixture = Fixture::new(
            &["Game/Data/Prefs", "Other/Prefs"],
            &[(20, "Game"), (21, "Game/Data"), (22, "Other")],
        );
        fixture.default_dir_id = 20;
        assert_eq!(fixture.resolve(0, 0, "Prefs"), Err(FNF_ERR));
        // With an explicit directory, never search elsewhere at all.
        let fixture = Fixture::new(
            &["Elsewhere/Data CD"],
            &[(20, "Data Files"), (21, "Elsewhere")],
        );
        assert_eq!(fixture.resolve(0, 20, "Data CD"), Err(FNF_ERR));
        // Realmz: a partial pathname keeps its directory components.
        let fixture = Fixture::new(
            &["Character Files/Data CD"],
            &[(20, "Character Files"), (21, "Data Files")],
        );
        assert_eq!(fixture.resolve(0, 0, ":Data Files:Data CD"), Err(FNF_ERR));
    }

    #[test]
    fn files_are_found_only_where_they_are() {
        let mut fixture = Fixture::new(
            &["App Folder/Data/Levels"],
            &[(20, "App Folder"), (21, "App Folder/Data")],
        );
        // Nothing searches the volume for a file elsewhere of the same name.
        assert_eq!(fixture.resolve(0, 0, ":Data:Levels"), Err(FNF_ERR));
        assert_eq!(fixture.resolve(0, 0, "Levels"), Err(FNF_ERR));
        assert_eq!(fixture.resolve(0, 2, "Levels"), Err(FNF_ERR));
        // From the application's folder, the default directory, it is found.
        fixture.default_dir_id = 20;
        assert_eq!(
            fixture.resolve(0, 0, ":Data:Levels"),
            Ok("App Folder/Data/Levels".to_string())
        );
    }

    #[test]
    fn trash_lookup_rejects_collisions_and_locked_creation_without_allocating() {
        let mut fixture = Fixture::new(&[], &[(30, "CD")]);
        fixture.volumes.push(ProcessVfsVolumeRecord {
            ref_num: -2,
            name: "Game CD".to_string(),
            root_dir_id: 30,
            attributes: 0x0080,
            file_count: 0,
            allocation_block_count: 0,
            allocation_block_size: 0,
            clump_size: 0,
            free_blocks: 0,
            bitmap_start: 0,
            allocation_pointer: 0,
            allocation_start: 0,
            next_catalog_id: 0,
            created_date: 0,
            modified_date: 0,
        });
        let mut next = 40;
        let mut find = |vref, file| {
            find_root_folder(
                &fixture.volumes,
                &mut fixture.directories,
                &mut next,
                vref,
                "Trash",
                true,
                |path| file && path == "Trash",
            )
        };
        assert_eq!(find(-1, true), Err(DUP_FN_ERR));
        assert_eq!(find(-2, false), Err(W_PR_ERR));
        assert_eq!(find(-3, false), Err(NSV_ERR));
        assert_eq!(next, 40);
        assert_eq!(fixture.directories.len(), 1);
        fixture.directories.push(directory(31, "CD/tRaSh"));
        assert_eq!(
            find_root_folder(
                &fixture.volumes,
                &mut fixture.directories,
                &mut next,
                -2,
                "Trash",
                true,
                |_| false,
            ),
            Ok((-2, 31))
        );
    }

    #[test]
    fn full_pathnames_name_their_volume_and_nothing_else() {
        let mut fixture = Fixture::new(
            &["A/BOOT", "B/BOOT", "CD/Movie"],
            &[(20, "A"), (21, "B"), (30, "CD")],
        );
        fixture.volumes.push(ProcessVfsVolumeRecord {
            ref_num: -2,
            name: "Game CD".to_string(),
            root_dir_id: 30,
            attributes: 0,
            file_count: 0,
            allocation_block_count: 0,
            allocation_block_size: 0,
            clump_size: 0,
            free_blocks: 0,
            bitmap_start: 0,
            allocation_pointer: 0,
            allocation_start: 0,
            next_catalog_id: 0,
            created_date: 0,
            modified_date: 0,
        });
        assert_eq!(
            fixture.resolve(0, 21, "MacintoshHD:B:BOOT"),
            Ok("B/BOOT".to_string())
        );
        assert_eq!(
            fixture.resolve(0, 0, "Game CD:Movie"),
            Ok("CD/Movie".to_string())
        );
        assert_eq!(fixture.resolve(0, 0, "No Such Disk:BOOT"), Err(NSV_ERR));
        assert_eq!(fixture.resolve(0, 0, "MacintoshHD:C:BOOT"), Err(FNF_ERR));
        assert_eq!(
            fixture.resolve(0, 0, "MacintoshHD:A::B:BOOT"),
            Ok("B/BOOT".to_string())
        );
    }

    #[test]
    fn drive_numbers_and_the_parent_of_volume_roots() {
        let mut fixture = Fixture::new(&["CD/Movie", "Readme"], &[(30, "CD")]);
        fixture.volumes.push(ProcessVfsVolumeRecord {
            ref_num: -2,
            name: "Game CD".to_string(),
            root_dir_id: 30,
            attributes: 0,
            file_count: 0,
            allocation_block_count: 0,
            allocation_block_size: 0,
            clump_size: 0,
            free_blocks: 0,
            bitmap_start: 0,
            allocation_pointer: 0,
            allocation_start: 0,
            next_catalog_id: 0,
            created_date: 0,
            modified_date: 0,
        });
        assert_eq!(fixture.resolve(-2, 0, "::Readme"), Err(DIR_NF_ERR));
        assert_eq!(fixture.resolve(0, 0, "Game CD::Readme"), Err(DIR_NF_ERR));
        // A positive vRefNum is a drive number: drive 2 holds volume -2,
        // drive 1 the boot volume.
        assert_eq!(fixture.resolve(2, 0, "Movie"), Ok("CD/Movie".to_string()));
        assert_eq!(fixture.resolve(1, 0, "Readme"), Ok("Readme".to_string()));
        // Under fsRtParID the name is a volume's, naming its root.
        let request = |name| NameRequest {
            vref: 0,
            dir_id: RT_PAR_ID,
            name,
        };
        let catalog = Catalog {
            files: fixture.files.iter().map(String::as_str).collect(),
            resource_files: Vec::new(),
            directories: &fixture.directories,
            volumes: &fixture.volumes,
            working_directories: &fixture.working,
            default_dir_id: fixture.default_dir_id,
        };
        assert_eq!(
            resolve(&catalog, &request("Game CD"), Lookup::Item),
            Ok("CD".to_string())
        );
        assert_eq!(
            resolve(&catalog, &request(BOOT_VOLUME_NAME), Lookup::Item),
            Ok(String::new())
        );
        assert_eq!(
            resolve(&catalog, &request("No Such Disk"), Lookup::Item),
            Err(NSV_ERR)
        );
        assert_eq!(
            resolve(&catalog, &request("Game CD"), Lookup::DataFork),
            Err(FNF_ERR)
        );
    }

    #[test]
    fn volumes_working_directories_and_stale_directory_ids() {
        let mut fixture =
            Fixture::new(&["Game/Map", "Prefs/Saved"], &[(20, "Game"), (21, "Prefs")]);
        fixture.working.insert(
            -32000,
            ProcessWorkingDirectory {
                ref_num: -32000,
                volume_ref_num: -1,
                dir_id: 20,
                proc_id: 0,
            },
        );
        fixture.default_dir_id = 20;
        assert_eq!(
            fixture.resolve(-32000, 0, "Map"),
            Ok("Game/Map".to_string())
        );
        assert_eq!(fixture.resolve(5, 0, "Map"), Err(NSV_ERR));
        // Marathon passes a stale dirID: it falls back to the default
        // directory only because that dirID doesn't exist.
        assert_eq!(
            fixture.resolve(0, 0x01FF_01FF, "Map"),
            Ok("Game/Map".to_string())
        );
        assert_eq!(fixture.resolve(-1, 0x01FF_01FF, "Map"), Err(DIR_NF_ERR));
        let catalog = Catalog {
            files: fixture.files.iter().map(String::as_str).collect(),
            resource_files: Vec::new(),
            directories: &fixture.directories,
            volumes: &fixture.volumes,
            working_directories: &fixture.working,
            default_dir_id: fixture.default_dir_id,
        };
        for vref in [0, -32000] {
            let stale = NameRequest { vref, dir_id: 0x01FF_01FF, name: "Map" };
            assert_eq!(rename_target(&catalog, &stale, "Renamed", false), Err(DIR_NF_ERR));
        }
        // An existing directory without the file is never retried elsewhere.
        assert_eq!(fixture.resolve(0, 21, "Map"), Err(FNF_ERR));
    }

    #[test]
    fn folders_missing_folders_and_literal_slashes() {
        let fixture = Fixture::new(
            &[
                "Game/PR Settings",
                "Game/Saved Game/One",
                &format!("Game/F{VFS_HFS_LITERAL_SLASH}A-18 Data"),
            ],
            &[(20, "Game"), (21, "Game/Saved Game")],
        );
        assert_eq!(fixture.resolve(0, 21, "::PR Settings"), Ok("Game/PR Settings".into()));
        assert_eq!(fixture.resolve(0, 20, ":Absent::PR Settings"), Err(DIR_NF_ERR));
        // Opening a folder by name finds no file (Files, p. 2-171).
        assert_eq!(fixture.resolve(0, 20, "Saved Game"), Err(FNF_ERR));
        // A partial pathname through a folder that doesn't exist finds no
        // file, even when the leaf sits in the requested directory.
        assert_eq!(
            fixture.resolve(0, 20, ":PR Resources:PR Settings"),
            Err(FNF_ERR)
        );
        assert_eq!(
            fixture.resolve(0, 20, "F/A-18 Data"),
            Ok(format!("Game/F{VFS_HFS_LITERAL_SLASH}A-18 Data"))
        );
        assert_eq!(fixture.resolve(0, 20, ""), Err(BD_NAM_ERR));
    }
}
