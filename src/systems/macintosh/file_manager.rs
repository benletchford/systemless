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
