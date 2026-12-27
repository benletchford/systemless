//! Installer VISE 3.x archive parsing and decompression.
//!
//! Classic Macintosh Installer VISE 3.5/3.6 Lite applications keep the
//! complete install tree in an `SVCT` data fork. Each catalog entry carries
//! the destination hierarchy, Finder type/creator, and compressed data and
//! resource fork locations.

use std::borrow::Cow;
use std::io::Read;

use flate2::read::DeflateDecoder;
use flate2::{Decompress, FlushDecompress, Status};

use crate::trap::types::decode_mac_roman;

const VISE_MAGIC: &[u8; 4] = b"SVCT";
const VISE_CATALOG_MAGIC: &[u8; 4] = b"CVCT";
const VISE_HEADER_LEN: usize = 44;
const VISE_CATALOG_HEADER_LEN: usize = 20;
const VISE_VERSION_35: u32 = 0x8001_0201;
const VISE_VERSION_35_LITE: u32 = 0x8001_0202;
const VISE_VERSION_36_LITE: u32 = 0x8001_0300;
const VISE_VERSION_36_FULL: u32 = 0x8001_0304;
const VISE_VERSION_EARLY_EXTENDED_CATALOG: u32 = 0x8001_0306;
const VISE_VERSION_EXTENDED_CATALOG: u32 = 0x8001_0307;
const VISE_VERSION_PACKED_CATALOG: u32 = 0x8001_0308;
const VISE_VERSION_MID_PACKED_CATALOG: u32 = 0x8001_030A;
const VISE_VERSION_LATE_PACKED_CATALOG: u32 = 0x8001_030B;
const VISE_VERSION_EXPANDED_PACKED_CATALOG: u32 = 0x8001_030D;
const VISE_DIRECTORY_RECORD_LEN: usize = 78;
const VISE_FILE_RECORD_LEN: usize = 120;
const VISE_EXTENDED_CATALOG_PREFIX_LEN: usize = 80;
const VISE_EXTENDED_DIRECTORY_SUFFIX_LEN: usize = 66;
const VISE_EXTENDED_FILE_SUFFIX_LEN: usize = 62;
const VISE_PACKED_DIRECTORY_SUFFIX_LEN: usize = 70;
const VISE_PACKED_FILE_SUFFIX_LEN: usize = 66;
// The uncompressed 0x80010304 CVCT catalog adds these suffixes after each
// fixed record. Observed in the public Macintosh Myth demo installer:
// https://www.vintageapplemac.com/files/games/Myth%20Demo%20Installer.sit
const VISE_36_FULL_DIRECTORY_SUFFIX_LEN: usize = 22;
const VISE_36_FULL_FILE_SUFFIX_LEN: usize = 16;

// These catalogs encode parent nesting depth rather than a global directory
// index. Sibling directories therefore reuse the same depth.
fn depth_catalog(version: u32) -> bool {
    matches!(
        version,
        VISE_VERSION_35
            | VISE_VERSION_35_LITE
            | VISE_VERSION_36_FULL
            | VISE_VERSION_36_LITE
            | VISE_VERSION_EXTENDED_CATALOG
            | VISE_VERSION_PACKED_CATALOG
            | VISE_VERSION_MID_PACKED_CATALOG
            | VISE_VERSION_LATE_PACKED_CATALOG
            | VISE_VERSION_EXPANDED_PACKED_CATALOG
    )
}

fn uncompressed_extended_catalog(version: u32) -> bool {
    matches!(
        version,
        VISE_VERSION_EARLY_EXTENDED_CATALOG | VISE_VERSION_EXTENDED_CATALOG
    )
}

fn packed_catalog(version: u32) -> bool {
    matches!(
        version,
        VISE_VERSION_PACKED_CATALOG
            | VISE_VERSION_MID_PACKED_CATALOG
            | VISE_VERSION_LATE_PACKED_CATALOG
            | VISE_VERSION_EXPANDED_PACKED_CATALOG
    )
}

// The 0x8001030D generation retains the packed catalog and fixed record
// fields, but adds eight extension bytes before both kinds of Pascal name.
fn packed_catalog_directory_suffix_len(version: u32) -> usize {
    VISE_PACKED_DIRECTORY_SUFFIX_LEN
        + if version == VISE_VERSION_EXPANDED_PACKED_CATALOG {
            8
        } else {
            0
        }
}

fn packed_catalog_file_suffix_len(version: u32) -> usize {
    VISE_PACKED_FILE_SUFFIX_LEN
        + if version == VISE_VERSION_EXPANDED_PACKED_CATALOG {
            8
        } else {
            0
        }
}

// Installer VISE 3 archive layout and transform reference:
// ScummVM `common/compression/vise.cpp`, GPL-3.0-or-later, as of
// https://github.com/scummvm/scummvm/blob/209976fdaa3d3081ed22d82bfbae606177f21534/common/compression/vise.cpp
// The table is the inverse byte substitution used by VISE before its raw
// DEFLATE stream is decoded.
const VISE_DEOBFUSCATION_TABLE: [u8; 256] = [
    0x6a, 0xb7, 0x36, 0xec, 0x15, 0xd9, 0xc8, 0x73, 0xe8, 0x38, 0x9a, 0xdf, 0x21, 0x25, 0xd0, 0xcc,
    0xfd, 0xdc, 0x16, 0xd7, 0xe3, 0x43, 0x05, 0xc5, 0x8f, 0x48, 0xda, 0xf2, 0x3f, 0x10, 0x23, 0x6c,
    0x77, 0x7c, 0xf9, 0xa0, 0xa3, 0xe9, 0xed, 0x46, 0x8b, 0xd8, 0xac, 0x54, 0xce, 0x2d, 0x19, 0x5e,
    0x6d, 0x7d, 0x87, 0x5d, 0xfa, 0x5b, 0x9b, 0xe0, 0xc7, 0xee, 0x9f, 0x52, 0xa9, 0xb9, 0x0a, 0xd1,
    0xfe, 0x78, 0x76, 0x4a, 0x3d, 0x44, 0x5a, 0x96, 0x90, 0x1f, 0x26, 0x9d, 0x58, 0x1b, 0x8e, 0x57,
    0x59, 0xc3, 0x0b, 0x6b, 0xfc, 0x1d, 0xe6, 0xa2, 0x7f, 0x92, 0x4f, 0x40, 0xb4, 0x06, 0x72, 0x4d,
    0xf4, 0x34, 0xaa, 0xd2, 0x49, 0xad, 0xef, 0x22, 0x1a, 0xb5, 0xba, 0xbf, 0x29, 0x68, 0x89, 0x93,
    0x3e, 0x32, 0x04, 0xf5, 0xde, 0xe1, 0x6f, 0xfb, 0x67, 0xe4, 0x7e, 0x08, 0xaf, 0xf0, 0xab, 0x41,
    0x82, 0xea, 0x50, 0x0f, 0x2a, 0xc6, 0x35, 0xb3, 0xa8, 0xca, 0xe5, 0x4c, 0x45, 0x8a, 0x97, 0xae,
    0xd6, 0x66, 0x27, 0x53, 0xc9, 0x1c, 0x3c, 0x03, 0x99, 0xc1, 0x09, 0x2e, 0x69, 0x37, 0x8d, 0x2f,
    0x60, 0xc2, 0xa6, 0x18, 0x4e, 0x7a, 0xb8, 0xcf, 0xa7, 0x3a, 0x17, 0xd5, 0x9e, 0xf1, 0x84, 0x51,
    0x0d, 0xa4, 0x64, 0xc4, 0x1e, 0xb1, 0x30, 0x98, 0xbb, 0x79, 0x01, 0xf6, 0x62, 0x0e, 0xb2, 0x63,
    0x91, 0xcb, 0xff, 0x80, 0x71, 0xe7, 0xd4, 0x00, 0xdb, 0x75, 0x2c, 0xbd, 0x39, 0x33, 0x94, 0xbc,
    0x8c, 0x3b, 0xb6, 0x20, 0x85, 0x24, 0x88, 0x2b, 0x70, 0x83, 0x6e, 0x7b, 0x9c, 0xbe, 0x14, 0x47,
    0x65, 0x4b, 0x56, 0x81, 0xf8, 0x12, 0x11, 0x28, 0xeb, 0x55, 0x74, 0xa1, 0x31, 0xf7, 0xb0, 0x13,
    0x86, 0xdd, 0x5f, 0x42, 0xd3, 0x02, 0x61, 0x95, 0x0c, 0x5c, 0xa5, 0xcd, 0xc0, 0x07, 0xe2, 0xf3,
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViseArchive<'a> {
    pub dirs: Vec<String>,
    pub entries: Vec<ViseEntry<'a>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViseEntry<'a> {
    pub path: String,
    pub file_type: [u8; 4],
    pub creator: [u8; 4],
    pub external: bool,
    pub data_packed: &'a [u8],
    pub rsrc_packed: &'a [u8],
    pub data_packed_offset: usize,
    pub rsrc_packed_offset: usize,
    pub unpacked_offset: usize,
    pub data_unpacked_offset: usize,
    pub rsrc_unpacked_offset: usize,
    pub data_unpacked_len: usize,
    pub rsrc_unpacked_len: usize,
}

#[derive(Clone, Debug)]
struct ViseDirectory {
    path: String,
}

pub fn parse_vise(data: &[u8]) -> Option<Result<ViseArchive<'_>, String>> {
    data.starts_with(VISE_MAGIC)
        .then(|| parse_vise_result(data))
}

pub(crate) fn continuation_bytes(data: &[u8]) -> Option<&[u8]> {
    let header = data.get(..VISE_HEADER_LEN)?;
    (header.starts_with(VISE_MAGIC) && read_u32(header, 36, "catalog offset").ok()? == 0)
        .then(|| &data[VISE_HEADER_LEN..])
}

pub(crate) fn join_segments(primary: &[u8], continuations: &[&[u8]]) -> Result<Vec<u8>, String> {
    let header = range(primary, 0, VISE_HEADER_LEN, "primary header")?;
    if !header.starts_with(VISE_MAGIC) {
        return Err("primary segment is missing the SVCT signature".to_string());
    }
    let version = read_u32(header, 16, "archive version")?;
    let catalog_offset = read_u32(header, 36, "catalog offset")? as usize;
    let mut continuation_payloads = Vec::with_capacity(continuations.len());
    for (index, continuation) in continuations.iter().enumerate() {
        let payload = continuation_bytes(continuation)
            .ok_or_else(|| format!("VISE continuation segment {} has a catalog", index + 2))?;
        continuation_payloads.push(payload);
    }

    let mut patched = primary.to_vec();
    let catalog = range(
        &patched,
        catalog_offset,
        VISE_CATALOG_HEADER_LEN,
        "catalog header",
    )?;
    if !catalog.starts_with(VISE_CATALOG_MAGIC) {
        return Err(format!(
            "missing CVCT catalog signature at 0x{catalog_offset:X}"
        ));
    }
    let entry_count = read_u16(catalog, 16, "catalog entry count")? as usize;
    let mut cursor = catalog_offset + VISE_CATALOG_HEADER_LEN;
    if uncompressed_extended_catalog(version) {
        range(
            &patched,
            cursor,
            VISE_EXTENDED_CATALOG_PREFIX_LEN,
            "extended catalog prefix",
        )?;
        cursor += VISE_EXTENDED_CATALOG_PREFIX_LEN;
    }
    for index in 0..entry_count {
        let magic = range(&patched, cursor, 4, &format!("catalog entry {index} magic"))?;
        let kind = magic[0];
        if &magic[1..] != b"VCT" {
            return Err(format!("catalog entry {index} has invalid magic"));
        }
        cursor += 4;
        match kind {
            b'D' => {
                let record = range(
                    &patched,
                    cursor,
                    VISE_DIRECTORY_RECORD_LEN,
                    &format!("directory {index} record"),
                )?;
                let name_len = record[76] as usize;
                cursor += VISE_DIRECTORY_RECORD_LEN;
                if version == VISE_VERSION_36_LITE {
                    cursor += 6;
                } else if uncompressed_extended_catalog(version) {
                    cursor += VISE_EXTENDED_DIRECTORY_SUFFIX_LEN;
                }
                range(&patched, cursor, name_len, "directory name")?;
                cursor += name_len;
            }
            b'F' => {
                let record_offset = cursor;
                let record = range(
                    &patched,
                    record_offset,
                    VISE_FILE_RECORD_LEN,
                    &format!("file {index} record"),
                )?;
                let name_len = record[118] as usize;
                let segment_number = read_u16(record, 94, "file segment number")? as usize;
                if segment_number > 1 {
                    let segment_index = segment_number - 2;
                    let segment = continuation_payloads.get(segment_index).ok_or_else(|| {
                        format!("file {index} requires missing VISE segment {segment_number}")
                    })?;
                    let original_offset = read_u32(record, 96, "file payload offset")? as usize;
                    let segment_end = segment
                        .len()
                        .checked_add(VISE_HEADER_LEN)
                        .ok_or_else(|| "VISE segment length overflow".to_string())?;
                    if original_offset < VISE_HEADER_LEN || original_offset > segment_end {
                        return Err(format!(
                            "file {index} has invalid segment {segment_number} offset 0x{original_offset:X}"
                        ));
                    }
                    let prior_payload_len = continuation_payloads[..segment_index]
                        .iter()
                        .try_fold(0usize, |total, payload| total.checked_add(payload.len()))
                        .ok_or_else(|| "VISE segment offset overflow".to_string())?;
                    let normalized_offset = catalog_offset
                        .checked_add(prior_payload_len)
                        .and_then(|offset| offset.checked_add(original_offset - VISE_HEADER_LEN))
                        .ok_or_else(|| "VISE normalized file offset overflow".to_string())?;
                    let normalized_offset = u32::try_from(normalized_offset)
                        .map_err(|_| "VISE normalized file offset exceeds 32 bits".to_string())?;
                    patched[record_offset + 94..record_offset + 96]
                        .copy_from_slice(&1u16.to_be_bytes());
                    patched[record_offset + 96..record_offset + 100]
                        .copy_from_slice(&normalized_offset.to_be_bytes());
                }
                cursor += VISE_FILE_RECORD_LEN;
                if uncompressed_extended_catalog(version) {
                    cursor += VISE_EXTENDED_FILE_SUFFIX_LEN;
                }
                range(&patched, cursor, name_len, "file name")?;
                cursor += name_len;
            }
            other => {
                return Err(format!(
                    "catalog entry {index} has unsupported kind 0x{other:02X}"
                ));
            }
        }
    }

    let continuation_len = continuation_payloads
        .iter()
        .try_fold(0usize, |total, payload| total.checked_add(payload.len()))
        .ok_or_else(|| "VISE continuation length overflow".to_string())?;
    let normalized_catalog_offset = catalog_offset
        .checked_add(continuation_len)
        .ok_or_else(|| "VISE normalized catalog offset overflow".to_string())?;
    let mut joined = Vec::with_capacity(
        primary
            .len()
            .checked_add(continuation_len)
            .ok_or_else(|| "VISE joined length overflow".to_string())?,
    );
    joined.extend_from_slice(&patched[..catalog_offset]);
    for payload in continuation_payloads {
        joined.extend_from_slice(payload);
    }
    joined.extend_from_slice(&patched[catalog_offset..]);
    let normalized_catalog_offset = u32::try_from(normalized_catalog_offset)
        .map_err(|_| "VISE normalized catalog offset exceeds 32 bits".to_string())?;
    joined[36..40].copy_from_slice(&normalized_catalog_offset.to_be_bytes());
    Ok(joined)
}

fn parse_vise_result(data: &[u8]) -> Result<ViseArchive<'_>, String> {
    let header = range(data, 0, VISE_HEADER_LEN, "header")?;
    let version = read_u32(header, 16, "archive version")?;
    if !matches!(
        version,
        VISE_VERSION_35
            | VISE_VERSION_35_LITE
            | VISE_VERSION_36_LITE
            | VISE_VERSION_36_FULL
            | VISE_VERSION_EARLY_EXTENDED_CATALOG
            | VISE_VERSION_EXTENDED_CATALOG
            | VISE_VERSION_PACKED_CATALOG
            | VISE_VERSION_MID_PACKED_CATALOG
            | VISE_VERSION_LATE_PACKED_CATALOG
            | VISE_VERSION_EXPANDED_PACKED_CATALOG
    ) {
        return Err(format!("unsupported archive version 0x{version:08X}"));
    }

    let catalog_offset = read_u32(header, 36, "catalog offset")? as usize;
    let catalog = range(
        data,
        catalog_offset,
        VISE_CATALOG_HEADER_LEN,
        "catalog header",
    )?;
    if !catalog.starts_with(VISE_CATALOG_MAGIC) {
        return Err(format!(
            "missing CVCT catalog signature at 0x{catalog_offset:X}"
        ));
    }
    let entry_count = read_u16(catalog, 16, "catalog entry count")? as usize;
    let extended_catalog = uncompressed_extended_catalog(version) || packed_catalog(version);
    let mut cursor = catalog_offset + VISE_CATALOG_HEADER_LEN;
    if extended_catalog {
        let prefix = range(
            data,
            cursor,
            VISE_EXTENDED_CATALOG_PREFIX_LEN,
            "extended catalog prefix",
        )?;
        if !prefix.starts_with(b"PACK") {
            return Err("extended catalog is missing PACK prefix".to_string());
        }
        cursor += VISE_EXTENDED_CATALOG_PREFIX_LEN;
    }
    let catalog_records: Cow<'_, [u8]> = if packed_catalog(version) {
        let packed_len = read_u32(catalog, 4, "packed catalog length")? as usize;
        let packed = range(data, cursor, packed_len, "packed catalog records")?;
        let mut swapped = packed.to_vec();
        for pair in swapped.chunks_exact_mut(2) {
            pair.swap(0, 1);
        }
        // The 0x80010308 catalog stores the same DVCT/FVCT records as the
        // extended layout in a word-swapped, raw DEFLATE stream. Bound output
        // by the largest possible record and Pascal name for each entry.
        let max_len = entry_count
            .checked_mul(4 + VISE_FILE_RECORD_LEN + packed_catalog_file_suffix_len(version) + 255)
            .ok_or_else(|| "packed catalog size overflow".to_string())?;
        let mut decoded = vec![0; max_len + 1];
        let mut decompressor = Decompress::new(false);
        let status = decompressor
            .decompress(&swapped, &mut decoded, FlushDecompress::Finish)
            .map_err(|error| format!("packed catalog decompression failed: {error}"))?;
        if decompressor.total_out() as usize > max_len {
            return Err("packed catalog exceeds its entry limit".to_string());
        }
        if status != Status::StreamEnd {
            return Err("packed catalog has an incomplete DEFLATE stream".to_string());
        }
        if swapped[decompressor.total_in() as usize..]
            .iter()
            .any(|byte| *byte != 0)
        {
            return Err("packed catalog has nonzero trailing data".to_string());
        }
        decoded.truncate(decompressor.total_out() as usize);
        cursor = 0;
        Cow::Owned(decoded)
    } else {
        Cow::Borrowed(data)
    };
    let catalog_data = catalog_records.as_ref();
    let mut dirs = Vec::<ViseDirectory>::new();
    let mut directory_stack = Vec::<usize>::new();
    let mut entries = Vec::<ViseEntry<'_>>::new();

    for index in 0..entry_count {
        let magic = range(
            catalog_data,
            cursor,
            4,
            &format!("catalog entry {index} magic"),
        )?;
        cursor += 4;
        if &magic[1..4] != b"VCT" {
            return Err(format!(
                "catalog entry {index} has invalid magic {:?}",
                magic
            ));
        }

        match magic[0] {
            b'D' => {
                let record = range(
                    catalog_data,
                    cursor,
                    VISE_DIRECTORY_RECORD_LEN,
                    &format!("directory {index} record"),
                )?;
                cursor += VISE_DIRECTORY_RECORD_LEN;
                let parent = read_u16(record, 68, "directory parent")? as usize;
                let name_len = record[76] as usize;
                if matches!(version, VISE_VERSION_36_LITE | VISE_VERSION_36_FULL) {
                    let suffix_len = if version == VISE_VERSION_36_FULL {
                        VISE_36_FULL_DIRECTORY_SUFFIX_LEN
                    } else {
                        6
                    };
                    range(
                        catalog_data,
                        cursor,
                        suffix_len,
                        "VISE 3.6 directory extension",
                    )?;
                    cursor += suffix_len;
                } else if extended_catalog {
                    let suffix_len = if packed_catalog(version) {
                        packed_catalog_directory_suffix_len(version)
                    } else {
                        VISE_EXTENDED_DIRECTORY_SUFFIX_LEN
                    };
                    range(
                        catalog_data,
                        cursor,
                        suffix_len,
                        "extended directory suffix",
                    )?;
                    cursor += suffix_len;
                }
                let name =
                    decode_catalog_name(catalog_data, &mut cursor, name_len, "directory name")?;
                let parent_index = if depth_catalog(version) {
                    depth_catalog_parent(&directory_stack, parent)?
                } else {
                    parent
                };
                let path = child_path(&dirs, parent_index, &name, "directory")?;
                dirs.push(ViseDirectory { path });
                if depth_catalog(version) {
                    directory_stack.truncate(parent);
                    directory_stack.push(dirs.len());
                }
            }
            b'F' => {
                let record = range(
                    catalog_data,
                    cursor,
                    VISE_FILE_RECORD_LEN,
                    &format!("file {index} record"),
                )?;
                cursor += VISE_FILE_RECORD_LEN;
                let parent = read_u16(record, 92, "file parent")? as usize;
                // Full VISE 3.5 can distribute a file beside the installer
                // instead of embedding it. Such records have segment zero and
                // the external-copy flag at +112; their old packed offsets and
                // sizes are not ranges in the distributed archive.
                let external = version == VISE_VERSION_35
                    && read_u16(record, 94, "file segment number")? == 0
                    && record[112] == 1;
                let packed_offset = read_u32(record, 96, "file payload offset")? as usize;
                let declared_data_packed_len = read_u32(record, 64, "packed data length")? as usize;
                let data_unpacked_len = read_u32(record, 68, "data length")? as usize;
                let declared_rsrc_packed_len =
                    read_u32(record, 72, "packed resource length")? as usize;
                let rsrc_unpacked_len = read_u32(record, 76, "resource length")? as usize;
                let name_len = record[118] as usize;
                let mut file_type = [0; 4];
                file_type.copy_from_slice(&record[40..44]);
                let mut creator = [0; 4];
                creator.copy_from_slice(&record[44..48]);
                if version == VISE_VERSION_36_FULL {
                    range(
                        catalog_data,
                        cursor,
                        VISE_36_FULL_FILE_SUFFIX_LEN,
                        "VISE 3.6 full file suffix",
                    )?;
                    cursor += VISE_36_FULL_FILE_SUFFIX_LEN;
                } else if extended_catalog {
                    let suffix_len = if packed_catalog(version) {
                        packed_catalog_file_suffix_len(version)
                    } else {
                        VISE_EXTENDED_FILE_SUFFIX_LEN
                    };
                    range(catalog_data, cursor, suffix_len, "extended file suffix")?;
                    cursor += suffix_len;
                }
                let name = decode_catalog_name(catalog_data, &mut cursor, name_len, "file name")?;
                if version == VISE_VERSION_MID_PACKED_CATALOG {
                    // A display string of no recorded length can follow the
                    // name, and segment zero holds installer actions.
                    if index + 1 < entry_count {
                        let window = &catalog_data[cursor..catalog_data.len().min(cursor + 259)];
                        cursor += window
                            .windows(4)
                            .position(|magic| magic == b"FVCT" || magic == b"DVCT")
                            .ok_or_else(|| format!("{name} has invalid display string"))?;
                    } else {
                        cursor = catalog_data.len();
                    }
                    if read_u16(record, 94, "file segment number")? == 0 {
                        continue;
                    }
                }
                let parent_index = if depth_catalog(version) {
                    depth_catalog_parent(&directory_stack, parent)?
                } else {
                    parent
                };
                let path = child_path(&dirs, parent_index, &name, "file")?;
                // In VISE 3.6 full catalogs, segment zero contains installer
                // auxiliaries and generated files outside the install tree.
                // Only numbered segments contribute installed payload files.
                if version == VISE_VERSION_36_FULL
                    && read_u16(record, 94, "file segment number")? == 0
                {
                    // A generated file can carry a second Pascal name before
                    // the next FVCT/DVCT record.
                    let next = catalog_data.get(cursor..cursor + 4);
                    if index + 1 < entry_count
                        && next != Some(b"FVCT".as_slice())
                        && next != Some(b"DVCT".as_slice())
                    {
                        let alias_len = *catalog_data
                            .get(cursor)
                            .ok_or_else(|| format!("{path} missing alias length"))?
                            as usize;
                        range(catalog_data, cursor + 1, alias_len, "placeholder alias")?;
                        let next_record = cursor + 1 + alias_len;
                        let magic = catalog_data.get(next_record..next_record + 4);
                        if magic != Some(b"FVCT".as_slice())
                            && magic != Some(b"DVCT".as_slice())
                        {
                            return Err(format!("{path} has invalid alias trailer"));
                        }
                        cursor = next_record;
                    }
                    continue;
                }
                // Grouped records share one compressed stream. Flag 0x10 also
                // appears in extended catalogs, where fork offsets still refer
                // to positions within that stream.
                let is_grouped = (record[8] & 0x10) != 0
                    || (!extended_catalog
                        && data_unpacked_len == 0
                        && rsrc_unpacked_len != 0
                        && declared_data_packed_len != 0);
                let (
                    data_packed_offset,
                    data_packed_len,
                    data_unpacked_offset,
                    rsrc_packed_offset,
                    rsrc_packed_len,
                    rsrc_unpacked_offset,
                ) = if is_grouped {
                    let d_off = if data_unpacked_len > 0 {
                        read_u32(record, 100, "data unpacked offset")? as usize
                    } else {
                        0
                    };
                    let r_off = if rsrc_unpacked_len > 0 {
                        if data_unpacked_len > 0 {
                            d_off + data_unpacked_len
                        } else {
                            read_u32(record, 104, "grouped resource offset")? as usize
                        }
                    } else {
                        0
                    };
                    (
                        packed_offset,
                        if data_unpacked_len > 0 {
                            declared_data_packed_len
                        } else {
                            0
                        },
                        d_off,
                        packed_offset,
                        if rsrc_unpacked_len > 0 {
                            declared_data_packed_len
                        } else {
                            0
                        },
                        r_off,
                    )
                } else {
                    let rsrc_offset = packed_offset
                        .checked_add(declared_data_packed_len)
                        .ok_or_else(|| format!("{path} resource offset overflow"))?;
                    (
                        packed_offset,
                        declared_data_packed_len,
                        0,
                        rsrc_offset,
                        declared_rsrc_packed_len,
                        0,
                    )
                };

                let data_packed = if external || data_packed_len == 0 {
                    &[][..]
                } else {
                    range(
                        data,
                        data_packed_offset,
                        data_packed_len,
                        &format!("{path} data stream"),
                    )?
                };
                let rsrc_packed = if external || rsrc_packed_len == 0 {
                    &[][..]
                } else {
                    range(
                        data,
                        rsrc_packed_offset,
                        rsrc_packed_len,
                        &format!("{path} resource stream"),
                    )?
                };
                let unpacked_offset = if data_unpacked_len > 0 {
                    data_unpacked_offset
                } else {
                    rsrc_unpacked_offset
                };

                entries.push(ViseEntry {
                    path,
                    file_type,
                    creator,
                    external,
                    data_packed,
                    rsrc_packed,
                    data_packed_offset,
                    rsrc_packed_offset,
                    unpacked_offset,
                    data_unpacked_offset,
                    rsrc_unpacked_offset,
                    data_unpacked_len,
                    rsrc_unpacked_len,
                });
            }
            kind => {
                return Err(format!(
                    "catalog entry {index} has unsupported kind 0x{kind:02X}"
                ));
            }
        }
    }

    if packed_catalog(version)
        && cursor != catalog_data.len()
        && !catalog_data[cursor..].starts_with(b"PACK")
    {
        return Err("packed catalog has an unexpected trailer".to_string());
    }

    Ok(ViseArchive {
        dirs: dirs.into_iter().map(|dir| dir.path).collect(),
        entries,
    })
}

pub fn decode_vise_fork(packed: &[u8], expected_len: usize) -> Result<Vec<u8>, String> {
    if expected_len == 0 {
        return Ok(Vec::new());
    }
    if packed.is_empty() {
        return Err(format!(
            "compressed stream is empty but declares {expected_len} output bytes"
        ));
    }

    let mut transformed = packed.to_vec();
    for pair in transformed.chunks_exact_mut(2) {
        pair.swap(0, 1);
    }
    for byte in &mut transformed {
        *byte = VISE_DEOBFUSCATION_TABLE[*byte as usize];
    }

    // VISE's `Dcmp` resource emits a headerless DEFLATE stream. ScummVM notes
    // that stored blocks are word-aligned by VISE; compressible application
    // payloads use ordinary blocks accepted by the standard decoder.
    let mut decoder = DeflateDecoder::new(transformed.as_slice());
    let mut output = Vec::with_capacity(expected_len);
    // VISE catalog sizes are authoritative. Its original decompressor, and
    // ScummVM's compatible implementation, stop after filling exactly this
    // output buffer even if the encoded bitstream can yield more bytes.
    let standard_result = decoder.read_to_end(&mut output);
    if standard_result.is_ok() && output.len() >= expected_len {
        output.truncate(expected_len);
        return Ok(output);
    }

    let concatenated_error = if standard_result.is_ok() {
        let concatenated_result = decode_concatenated_deflate(&transformed, expected_len);
        if let Ok(mut concatenated) = concatenated_result {
            concatenated.truncate(expected_len);
            return Ok(concatenated);
        }
        concatenated_result.unwrap_err()
    } else {
        format!(
            "member at 0x0: {}",
            standard_result.as_ref().unwrap_err()
        )
    };

    // Installer VISE's decompressor consumes 16-bit words. Unlike RFC 1951,
    // its stored blocks skip to the next word boundary rather than merely the
    // next byte boundary. Standard DEFLATE handles virtually every fork; this
    // fallback covers grouped streams that contain those word-aligned blocks.
    decode_vise_word_aligned_deflate(&transformed, expected_len).map_err(|error| {
        let standard = standard_result.map_or_else(
            |decode_error| format!("standard DEFLATE failed: {decode_error}"),
            |_| format!("standard DEFLATE produced only {} bytes", output.len()),
        );
        format!(
            "{standard}; concatenated DEFLATE failed: {concatenated_error}; VISE DEFLATE failed: {error}"
        )
    })
}

#[cfg(test)]
pub(crate) fn make_test_archive(name: &str, data_fork: &[u8], resource_fork: &[u8]) -> Vec<u8> {
    use flate2::{write::DeflateEncoder, Compression};
    use std::io::Write;

    fn encode(bytes: &[u8]) -> Vec<u8> {
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(bytes).unwrap();
        let mut encoded = encoder.finish().unwrap();
        let mut inverse = [0u8; 256];
        for (index, decoded) in VISE_DEOBFUSCATION_TABLE.iter().copied().enumerate() {
            inverse[decoded as usize] = index as u8;
        }
        for byte in &mut encoded {
            *byte = inverse[*byte as usize];
        }
        for pair in encoded.chunks_exact_mut(2) {
            pair.swap(0, 1);
        }
        encoded
    }

    assert!(name.len() <= u8::MAX as usize);
    let packed_data = encode(data_fork);
    let packed_rsrc = encode(resource_fork);
    let payload_offset = VISE_HEADER_LEN;
    let catalog_offset = payload_offset + packed_data.len() + packed_rsrc.len();
    let mut archive = vec![0u8; VISE_HEADER_LEN];
    archive[..4].copy_from_slice(VISE_MAGIC);
    archive[16..20].copy_from_slice(&VISE_VERSION_35_LITE.to_be_bytes());
    archive[36..40].copy_from_slice(&(catalog_offset as u32).to_be_bytes());
    archive.extend_from_slice(&packed_data);
    archive.extend_from_slice(&packed_rsrc);
    let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
    catalog[..4].copy_from_slice(VISE_CATALOG_MAGIC);
    catalog[16..18].copy_from_slice(&1u16.to_be_bytes());
    archive.extend_from_slice(&catalog);
    archive.extend_from_slice(b"FVCT");
    let mut file = [0u8; VISE_FILE_RECORD_LEN];
    file[40..44].copy_from_slice(b"APPL");
    file[44..48].copy_from_slice(b"TEST");
    file[64..68].copy_from_slice(&(packed_data.len() as u32).to_be_bytes());
    file[68..72].copy_from_slice(&(data_fork.len() as u32).to_be_bytes());
    file[72..76].copy_from_slice(&(packed_rsrc.len() as u32).to_be_bytes());
    file[76..80].copy_from_slice(&(resource_fork.len() as u32).to_be_bytes());
    file[96..100].copy_from_slice(&(payload_offset as u32).to_be_bytes());
    file[118] = name.len() as u8;
    archive.extend_from_slice(&file);
    archive.extend_from_slice(name.as_bytes());
    archive
}

fn decode_concatenated_deflate(data: &[u8], required_len: usize) -> Result<Vec<u8>, String> {
    let mut output = Vec::with_capacity(required_len);
    let mut offset = 0usize;
    while offset < data.len() && output.len() < required_len {
        let mut decoder = DeflateDecoder::new(&data[offset..]);
        let before = output.len();
        decoder
            .read_to_end(&mut output)
            .map_err(|error| format!("member at 0x{offset:X}: {error}"))?;
        let consumed = decoder.total_in() as usize;
        if consumed == 0 {
            return Err(format!("member at 0x{offset:X} consumed no input"));
        }
        offset = offset
            .checked_add(consumed)
            .ok_or_else(|| "concatenated DEFLATE offset overflow".to_string())?;
        // Each independently-finalized stream starts on the next 16-bit word,
        // matching the VISE decompressor's word-at-a-time input contract.
        offset = offset
            .checked_add(1)
            .ok_or_else(|| "concatenated DEFLATE alignment overflow".to_string())?
            & !1;
        if output.len() == before && output.len() < required_len {
            return Err(format!("member at 0x{offset:X} produced no output"));
        }
    }
    if output.len() < required_len {
        return Err(format!(
            "concatenated streams produced {} bytes, expected at least {required_len}",
            output.len()
        ));
    }
    Ok(output)
}

fn decode_vise_word_aligned_deflate(data: &[u8], required_len: usize) -> Result<Vec<u8>, String> {
    let mut bits = DeflateBitReader::new(data);
    let mut output = Vec::with_capacity(required_len);

    loop {
        let is_final = bits.read_bits(1)? != 0;
        let block_type = bits.read_bits(2)?;
        match block_type {
            0 => {
                bits.align_to_word()?;
                let header = bits.read_aligned_slice(4)?;
                let len = u16::from_le_bytes([header[0], header[1]]);
                let inverse_len = u16::from_le_bytes([header[2], header[3]]);
                if len != !inverse_len {
                    return Err(format!(
                        "stored block length check failed ({len} != !{inverse_len})"
                    ));
                }
                let take = usize::from(len).min(required_len.saturating_sub(output.len()));
                let raw = bits.read_aligned_slice(take)?;
                output.extend_from_slice(raw);
                if output.len() == required_len {
                    return Ok(output);
                }
                // The next block also starts on a word boundary when LEN is odd.
                bits.align_to_word()?;
            }
            1 => {
                let (literal_tree, distance_tree) = fixed_huffman_trees();
                decode_huffman_block(
                    &mut bits,
                    &mut output,
                    required_len,
                    literal_tree,
                    distance_tree,
                )?;
            }
            2 => {
                let (literal_lengths, distance_lengths) = dynamic_huffman_lengths(&mut bits)?;
                decode_huffman_block(
                    &mut bits,
                    &mut output,
                    required_len,
                    &HuffmanTree::new(&literal_lengths)?,
                    &HuffmanTree::new(&distance_lengths)?,
                )?;
            }
            _ => return Err("reserved DEFLATE block type".to_string()),
        }
        if output.len() >= required_len {
            output.truncate(required_len);
            return Ok(output);
        }
        if is_final {
            return Err(format!(
                "stream ended after {} bytes, expected at least {required_len}",
                output.len()
            ));
        }
    }
}

const HUFFMAN_FAST_BITS: u8 = 10;
const HUFFMAN_FAST_SIZE: usize = 1 << HUFFMAN_FAST_BITS;
const HUFFMAN_FAST_MASK: u64 = (HUFFMAN_FAST_SIZE - 1) as u64;

struct DeflateBitReader<'a> {
    data: &'a [u8],
    byte_pos: usize,
    bit_buf: u64,
    bits_in_buf: u32,
}

impl<'a> DeflateBitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            byte_pos: 0,
            bit_buf: 0,
            bits_in_buf: 0,
        }
    }

    #[inline(always)]
    fn refill(&mut self) {
        if self.bits_in_buf <= 32 {
            if let Some(chunk) = self.data.get(self.byte_pos..self.byte_pos + 4) {
                let word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                self.bit_buf |= u64::from(word) << self.bits_in_buf;
                self.byte_pos += 4;
                self.bits_in_buf += 32;
                return;
            }
            while self.bits_in_buf <= 56 && self.byte_pos < self.data.len() {
                self.bit_buf |= u64::from(self.data[self.byte_pos]) << self.bits_in_buf;
                self.byte_pos += 1;
                self.bits_in_buf += 8;
            }
        }
    }

    #[inline(always)]
    fn read_bits(&mut self, count: u8) -> Result<u32, String> {
        let count_u32 = u32::from(count);
        if count_u32 == 0 {
            return Ok(0);
        }
        if self.bits_in_buf < count_u32 {
            self.refill();
            if self.bits_in_buf < count_u32 {
                return Err("DEFLATE input truncated".to_string());
            }
        }
        let value = (self.bit_buf & ((1u64 << count_u32) - 1)) as u32;
        self.bit_buf >>= count_u32;
        self.bits_in_buf -= count_u32;
        Ok(value)
    }

    fn align_to_word(&mut self) -> Result<(), String> {
        let bit_pos = self
            .byte_pos
            .checked_mul(8)
            .ok_or_else(|| "DEFLATE word alignment overflow".to_string())?
            - self.bits_in_buf as usize;
        let aligned = bit_pos
            .checked_add(15)
            .ok_or_else(|| "DEFLATE word alignment overflow".to_string())?
            & !15;
        let aligned_byte = aligned / 8;
        if aligned_byte > self.data.len() {
            return Err("DEFLATE input truncated at word boundary".to_string());
        }
        self.byte_pos = aligned_byte;
        self.bit_buf = 0;
        self.bits_in_buf = 0;
        Ok(())
    }

    fn read_aligned_slice(&mut self, len: usize) -> Result<&'a [u8], String> {
        debug_assert_eq!(self.bits_in_buf % 8, 0);
        let start = self.byte_pos - (self.bits_in_buf as usize / 8);
        let end = start
            .checked_add(len)
            .ok_or_else(|| "DEFLATE bit offset overflow".to_string())?;
        if end > self.data.len() {
            return Err("DEFLATE input truncated".to_string());
        }
        self.byte_pos = end;
        self.bit_buf = 0;
        self.bits_in_buf = 0;
        Ok(&self.data[start..end])
    }
}

struct HuffmanTree {
    fast_table: Box<[u16; HUFFMAN_FAST_SIZE]>,
    first_code: [u32; 16],
    max_code: [u32; 16],
    first_symbol: [u16; 16],
    symbols: Vec<u16>,
    max_len: u8,
}

impl HuffmanTree {
    fn new(lengths: &[u8]) -> Result<Self, String> {
        let max_len = lengths.iter().copied().max().unwrap_or(0);
        if max_len == 0 || max_len > 15 {
            return Err(format!("invalid Huffman maximum code length {max_len}"));
        }
        let mut counts = [0u16; 16];
        let mut total_symbols = 0usize;
        for &len in lengths {
            if len != 0 {
                counts[len as usize] += 1;
                total_symbols += 1;
            }
        }
        let mut first_code = [0u32; 16];
        let mut max_code = [0u32; 16];
        let mut first_symbol = [0u16; 16];
        let mut next_code = [0u32; 16];
        let mut next_symbol = [0usize; 16];
        let mut code = 0u32;
        let mut sym_offset = 0usize;
        for len in 1..=max_len as usize {
            code = (code + u32::from(counts[len - 1])) << 1;
            let count = u32::from(counts[len]);
            if code + count > (1u32 << len) {
                return Err(format!("oversubscribed Huffman code length {len}"));
            }
            first_code[len] = code;
            max_code[len] = code + count;
            first_symbol[len] = sym_offset as u16;
            next_code[len] = code;
            next_symbol[len] = sym_offset;
            sym_offset += counts[len] as usize;
        }
        let mut fast_table = Box::new([0u16; HUFFMAN_FAST_SIZE]);
        let mut symbols = vec![0u16; total_symbols];
        for (symbol, &len) in lengths.iter().enumerate() {
            if len == 0 {
                continue;
            }
            let len_usize = len as usize;
            let canonical = next_code[len_usize];
            next_code[len_usize] += 1;
            let slot = next_symbol[len_usize];
            next_symbol[len_usize] += 1;
            symbols[slot] = symbol as u16;

            if len <= HUFFMAN_FAST_BITS {
                let reversed = reverse_low_bits(canonical as u16, len) as usize;
                let entry = (u16::from(len) << 12) | (symbol as u16);
                let step = 1usize << len;
                let mut idx = reversed;
                while idx < HUFFMAN_FAST_SIZE {
                    fast_table[idx] = entry;
                    idx += step;
                }
            }
        }
        Ok(Self {
            fast_table,
            first_code,
            max_code,
            first_symbol,
            symbols,
            max_len,
        })
    }

    #[inline(always)]
    fn decode(&self, bits: &mut DeflateBitReader<'_>) -> Result<u16, String> {
        if bits.bits_in_buf < u32::from(HUFFMAN_FAST_BITS) {
            bits.refill();
        }
        let entry = self.fast_table[(bits.bit_buf & HUFFMAN_FAST_MASK) as usize];
        if entry != 0 {
            let len = u32::from(entry >> 12);
            if len <= bits.bits_in_buf {
                bits.bit_buf >>= len;
                bits.bits_in_buf -= len;
                return Ok(entry & 0x0FFF);
            }
            return Err("DEFLATE input truncated".to_string());
        }
        self.decode_slow(bits)
    }

    #[cold]
    fn decode_slow(&self, bits: &mut DeflateBitReader<'_>) -> Result<u16, String> {
        let mut code = 0u32;
        for len in 1..=self.max_len as usize {
            code = (code << 1) | bits.read_bits(1)?;
            if code < self.max_code[len] {
                let idx =
                    usize::from(self.first_symbol[len]) + (code - self.first_code[len]) as usize;
                return Ok(self.symbols[idx]);
            }
        }
        Err("invalid Huffman code".to_string())
    }
}

fn fixed_huffman_trees() -> &'static (HuffmanTree, HuffmanTree) {
    static FIXED: std::sync::OnceLock<(HuffmanTree, HuffmanTree)> = std::sync::OnceLock::new();
    FIXED.get_or_init(|| {
        let (literal_lengths, distance_lengths) = fixed_huffman_lengths();
        (
            HuffmanTree::new(&literal_lengths).expect("valid RFC 1951 fixed literal tree"),
            HuffmanTree::new(&distance_lengths).expect("valid RFC 1951 fixed distance tree"),
        )
    })
}

fn reverse_low_bits(mut code: u16, len: u8) -> u16 {
    let mut reversed = 0u16;
    for _ in 0..len {
        reversed = (reversed << 1) | (code & 1);
        code >>= 1;
    }
    reversed
}

fn fixed_huffman_lengths() -> (Vec<u8>, Vec<u8>) {
    let mut literal_lengths = vec![0u8; 288];
    literal_lengths[0..144].fill(8);
    literal_lengths[144..256].fill(9);
    literal_lengths[256..280].fill(7);
    literal_lengths[280..288].fill(8);
    (literal_lengths, vec![5; 32])
}

fn dynamic_huffman_lengths(bits: &mut DeflateBitReader<'_>) -> Result<(Vec<u8>, Vec<u8>), String> {
    const CODE_LENGTH_ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    let literal_count = bits.read_bits(5)? as usize + 257;
    let distance_count = bits.read_bits(5)? as usize + 1;
    let code_length_count = bits.read_bits(4)? as usize + 4;
    let mut code_lengths = vec![0u8; 19];
    for &index in &CODE_LENGTH_ORDER[..code_length_count] {
        code_lengths[index] = bits.read_bits(3)? as u8;
    }
    let code_length_tree = HuffmanTree::new(&code_lengths)?;
    let total = literal_count + distance_count;
    let mut lengths = Vec::with_capacity(total);
    while lengths.len() < total {
        match code_length_tree.decode(bits)? {
            symbol @ 0..=15 => lengths.push(symbol as u8),
            16 => {
                let previous = *lengths
                    .last()
                    .ok_or_else(|| "repeat code 16 has no previous length".to_string())?;
                let repeat = bits.read_bits(2)? as usize + 3;
                lengths.extend(std::iter::repeat_n(previous, repeat));
            }
            17 => {
                let repeat = bits.read_bits(3)? as usize + 3;
                lengths.extend(std::iter::repeat_n(0, repeat));
            }
            18 => {
                let repeat = bits.read_bits(7)? as usize + 11;
                lengths.extend(std::iter::repeat_n(0, repeat));
            }
            symbol => return Err(format!("invalid code-length symbol {symbol}")),
        }
        if lengths.len() > total {
            return Err("dynamic Huffman lengths exceed declared count".to_string());
        }
    }
    Ok((
        lengths[..literal_count].to_vec(),
        lengths[literal_count..].to_vec(),
    ))
}

fn decode_huffman_block(
    bits: &mut DeflateBitReader<'_>,
    output: &mut Vec<u8>,
    required_len: usize,
    literal_tree: &HuffmanTree,
    distance_tree: &HuffmanTree,
) -> Result<(), String> {
    const LENGTH_BASE: [usize; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LENGTH_EXTRA: [u8; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DISTANCE_BASE: [usize; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DISTANCE_EXTRA: [u8; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];

    loop {
        match literal_tree.decode(bits)? {
            literal @ 0..=255 => {
                output.push(literal as u8);
                if output.len() == required_len {
                    return Ok(());
                }
            }
            256 => return Ok(()),
            length_symbol @ 257..=285 => {
                let length_index = (length_symbol - 257) as usize;
                let length = LENGTH_BASE[length_index]
                    + bits.read_bits(LENGTH_EXTRA[length_index])? as usize;
                let distance_symbol = distance_tree.decode(bits)? as usize;
                if distance_symbol >= DISTANCE_BASE.len() {
                    return Err(format!("invalid distance symbol {distance_symbol}"));
                }
                let distance = DISTANCE_BASE[distance_symbol]
                    + bits.read_bits(DISTANCE_EXTRA[distance_symbol])? as usize;
                if distance == 0 || distance > output.len() {
                    return Err(format!(
                        "invalid back-reference distance {distance} at output {}",
                        output.len()
                    ));
                }
                let copy_len = length.min(required_len.saturating_sub(output.len()));
                if distance == 1 {
                    let byte = output[output.len() - 1];
                    output.resize(output.len() + copy_len, byte);
                } else {
                    let start = output.len() - distance;
                    if distance >= copy_len {
                        output.extend_from_within(start..start + copy_len);
                    } else {
                        let mut remaining = copy_len;
                        while remaining > 0 {
                            let avail = output.len() - start;
                            let chunk = remaining.min(avail);
                            output.extend_from_within(start..start + chunk);
                            remaining -= chunk;
                        }
                    }
                }
                if output.len() == required_len {
                    return Ok(());
                }
            }
            symbol => return Err(format!("invalid literal/length symbol {symbol}")),
        }
    }
}

// VISE 3.5 and 3.6 Full and Lite catalogs are depth-first: the parent
// field is a nesting depth. Sibling subdirectories can
// therefore use the same parent value for their files.
fn depth_catalog_parent(stack: &[usize], depth: usize) -> Result<usize, String> {
    if depth == 0 {
        return Ok(0);
    }
    stack
        .get(depth - 1)
        .copied()
        .ok_or_else(|| format!("invalid VISE parent depth {depth}"))
}

fn child_path(
    dirs: &[ViseDirectory],
    parent: usize,
    name: &str,
    kind: &str,
) -> Result<String, String> {
    validate_component(name, kind)?;
    if parent == 0 {
        return Ok(name.to_string());
    }
    let parent_dir = dirs
        .get(parent - 1)
        .ok_or_else(|| format!("{kind} {name:?} has invalid parent directory {parent}"))?;
    Ok(format!("{}/{}", parent_dir.path, name))
}

fn validate_component(name: &str, kind: &str) -> Result<(), String> {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains(':')
        || name.contains('\0')
    {
        return Err(format!("unsafe VISE {kind} component {name:?}"));
    }
    Ok(())
}

fn decode_catalog_name(
    data: &[u8],
    cursor: &mut usize,
    len: usize,
    label: &str,
) -> Result<String, String> {
    let bytes = range(data, *cursor, len, label)?;
    *cursor = cursor
        .checked_add(len)
        .ok_or_else(|| format!("{label} offset overflow"))?;
    let name = decode_mac_roman(bytes);
    Ok(crate::trap::dispatch::TrapDispatcher::encode_hfs_component_for_vfs(&name))
}

fn range<'a>(data: &'a [u8], offset: usize, len: usize, label: &str) -> Result<&'a [u8], String> {
    let end = offset
        .checked_add(len)
        .ok_or_else(|| format!("{label} range overflow"))?;
    data.get(offset..end).ok_or_else(|| {
        format!(
            "{label} range 0x{offset:X}..0x{end:X} exceeds len {}",
            data.len()
        )
    })
}

fn read_u16(data: &[u8], offset: usize, label: &str) -> Result<u16, String> {
    Ok(u16::from_be_bytes(
        range(data, offset, 2, label)?.try_into().unwrap(),
    ))
}

fn read_u32(data: &[u8], offset: usize, label: &str) -> Result<u32, String> {
    Ok(u32::from_be_bytes(
        range(data, offset, 4, label)?.try_into().unwrap(),
    ))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use flate2::{write::DeflateEncoder, Compression};
    use std::io::Write;

    pub(crate) fn encode_vise_fork(bytes: &[u8]) -> Vec<u8> {
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(bytes).unwrap();
        let mut encoded = encoder.finish().unwrap();
        let mut inverse = [0u8; 256];
        for (index, decoded) in VISE_DEOBFUSCATION_TABLE.iter().copied().enumerate() {
            inverse[decoded as usize] = index as u8;
        }
        for byte in &mut encoded {
            *byte = inverse[*byte as usize];
        }
        for pair in encoded.chunks_exact_mut(2) {
            pair.swap(0, 1);
        }
        encoded
    }

    #[test]
    fn parses_catalog_paths_and_decodes_both_forks() {
        let data_fork = b"installed application data";
        let resource_fork = b"installed application resources";
        let packed_data = encode_vise_fork(data_fork);
        let packed_rsrc = encode_vise_fork(resource_fork);
        let payload_offset = VISE_HEADER_LEN;
        let catalog_offset = payload_offset + packed_data.len() + packed_rsrc.len();
        let mut archive = vec![0u8; VISE_HEADER_LEN];
        archive[0..4].copy_from_slice(VISE_MAGIC);
        archive[16..20].copy_from_slice(&VISE_VERSION_35_LITE.to_be_bytes());
        archive[36..40].copy_from_slice(&(catalog_offset as u32).to_be_bytes());
        archive.extend_from_slice(&packed_data);
        archive.extend_from_slice(&packed_rsrc);
        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[0..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[16..18].copy_from_slice(&2u16.to_be_bytes());
        archive.extend_from_slice(&catalog);
        archive.extend_from_slice(b"DVCT");
        let mut directory = [0u8; VISE_DIRECTORY_RECORD_LEN];
        directory[76] = 4;
        archive.extend_from_slice(&directory);
        archive.extend_from_slice(b"Game");
        archive.extend_from_slice(b"FVCT");
        let mut file = [0u8; VISE_FILE_RECORD_LEN];
        file[40..44].copy_from_slice(b"APPL");
        file[44..48].copy_from_slice(b"TEST");
        file[64..68].copy_from_slice(&(packed_data.len() as u32).to_be_bytes());
        file[68..72].copy_from_slice(&(data_fork.len() as u32).to_be_bytes());
        file[72..76].copy_from_slice(&(packed_rsrc.len() as u32).to_be_bytes());
        file[76..80].copy_from_slice(&(resource_fork.len() as u32).to_be_bytes());
        file[92..94].copy_from_slice(&1u16.to_be_bytes());
        file[96..100].copy_from_slice(&(payload_offset as u32).to_be_bytes());
        file[100..104].copy_from_slice(&346u32.to_be_bytes());
        file[118] = 7;
        archive.extend_from_slice(&file);
        archive.extend_from_slice(b"Runtime");

        let parsed = parse_vise(&archive).unwrap().unwrap();
        assert_eq!(parsed.dirs, ["Game"]);
        assert_eq!(parsed.entries.len(), 1);
        let entry = &parsed.entries[0];
        assert_eq!(entry.path, "Game/Runtime");
        assert_eq!(entry.file_type, *b"APPL");
        assert_eq!(entry.creator, *b"TEST");
        assert_eq!(entry.unpacked_offset, 0);
        assert_eq!(
            decode_vise_fork(entry.data_packed, entry.data_unpacked_len).unwrap(),
            data_fork
        );
        assert_eq!(
            decode_vise_fork(entry.rsrc_packed, entry.rsrc_unpacked_len).unwrap(),
            resource_fork
        );
    }

    #[test]
    fn parses_full_vise_35_catalog_layout() {
        let payload = b"VISE 3.5 installed file";
        let packed = encode_vise_fork(payload);
        let payload_offset = VISE_HEADER_LEN;
        let catalog_offset = payload_offset + packed.len();
        let mut archive = vec![0u8; VISE_HEADER_LEN];
        archive[0..4].copy_from_slice(VISE_MAGIC);
        archive[16..20].copy_from_slice(&VISE_VERSION_35.to_be_bytes());
        archive[36..40].copy_from_slice(&(catalog_offset as u32).to_be_bytes());
        archive.extend_from_slice(&packed);

        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[0..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[16..18].copy_from_slice(&1u16.to_be_bytes());
        archive.extend_from_slice(&catalog);
        archive.extend_from_slice(b"FVCT");
        let mut file = [0u8; VISE_FILE_RECORD_LEN];
        file[40..44].copy_from_slice(b"APPL");
        file[44..48].copy_from_slice(b"TEST");
        file[64..68].copy_from_slice(&(packed.len() as u32).to_be_bytes());
        file[68..72].copy_from_slice(&(payload.len() as u32).to_be_bytes());
        file[94..96].copy_from_slice(&1u16.to_be_bytes());
        file[96..100].copy_from_slice(&(payload_offset as u32).to_be_bytes());
        file[118] = 7;
        archive.extend_from_slice(&file);
        archive.extend_from_slice(b"Runtime");

        let parsed = parse_vise(&archive).unwrap().unwrap();
        assert_eq!(parsed.entries[0].path, "Runtime");
        assert_eq!(
            decode_vise_fork(
                parsed.entries[0].data_packed,
                parsed.entries[0].data_unpacked_len,
            )
            .unwrap(),
            payload
        );
    }

    #[test]
    fn joins_crossing_and_later_segment_file_streams() {
        let crossing_data = b"a compressed stream split across installer disks";
        let later_data = b"a file stored wholly on the second disk";
        let crossing_packed = encode_vise_fork(crossing_data);
        let later_packed = encode_vise_fork(later_data);
        let split = crossing_packed.len() / 2;
        let payload_offset = VISE_HEADER_LEN;
        let catalog_offset = payload_offset + split;

        let mut primary = vec![0u8; VISE_HEADER_LEN];
        primary[0..4].copy_from_slice(VISE_MAGIC);
        primary[16..20].copy_from_slice(&VISE_VERSION_35.to_be_bytes());
        primary[36..40].copy_from_slice(&(catalog_offset as u32).to_be_bytes());
        primary.extend_from_slice(&crossing_packed[..split]);
        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[0..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[16..18].copy_from_slice(&2u16.to_be_bytes());
        primary.extend_from_slice(&catalog);

        primary.extend_from_slice(b"FVCT");
        let mut crossing_file = [0u8; VISE_FILE_RECORD_LEN];
        crossing_file[40..44].copy_from_slice(b"TEXT");
        crossing_file[44..48].copy_from_slice(b"TEST");
        crossing_file[64..68].copy_from_slice(&(crossing_packed.len() as u32).to_be_bytes());
        crossing_file[68..72].copy_from_slice(&(crossing_data.len() as u32).to_be_bytes());
        crossing_file[94..96].copy_from_slice(&1u16.to_be_bytes());
        crossing_file[96..100].copy_from_slice(&(payload_offset as u32).to_be_bytes());
        crossing_file[118] = 8;
        primary.extend_from_slice(&crossing_file);
        primary.extend_from_slice(b"Crossing");

        primary.extend_from_slice(b"FVCT");
        let mut later_file = [0u8; VISE_FILE_RECORD_LEN];
        later_file[40..44].copy_from_slice(b"TEXT");
        later_file[44..48].copy_from_slice(b"TEST");
        later_file[64..68].copy_from_slice(&(later_packed.len() as u32).to_be_bytes());
        later_file[68..72].copy_from_slice(&(later_data.len() as u32).to_be_bytes());
        later_file[94..96].copy_from_slice(&2u16.to_be_bytes());
        let later_segment_offset = VISE_HEADER_LEN + crossing_packed.len().saturating_sub(split);
        later_file[96..100].copy_from_slice(&(later_segment_offset as u32).to_be_bytes());
        later_file[118] = 5;
        primary.extend_from_slice(&later_file);
        primary.extend_from_slice(b"Later");

        let mut continuation = vec![0u8; VISE_HEADER_LEN];
        continuation[0..4].copy_from_slice(VISE_MAGIC);
        continuation[16..20].copy_from_slice(&VISE_VERSION_35.to_be_bytes());
        continuation.extend_from_slice(&crossing_packed[split..]);
        continuation.extend_from_slice(&later_packed);

        let joined = join_segments(&primary, &[&continuation]).unwrap();
        let parsed = parse_vise(&joined).unwrap().unwrap();
        assert_eq!(parsed.entries.len(), 2);
        assert_eq!(
            decode_vise_fork(
                parsed.entries[0].data_packed,
                parsed.entries[0].data_unpacked_len,
            )
            .unwrap(),
            crossing_data
        );
        assert_eq!(
            decode_vise_fork(
                parsed.entries[1].data_packed,
                parsed.entries[1].data_unpacked_len,
            )
            .unwrap(),
            later_data
        );
    }

    #[test]
    fn parses_classic_resource_only_stream_at_the_file_payload_offset() {
        let prefix = b"earlier grouped resource";
        let resource_fork = b"resource-only VISE payload";
        let grouped_resources = [prefix.as_slice(), resource_fork.as_slice()].concat();
        let packed_rsrc = encode_vise_fork(&grouped_resources);
        let payload_offset = VISE_HEADER_LEN;
        let catalog_offset = payload_offset + packed_rsrc.len();
        let mut archive = vec![0u8; VISE_HEADER_LEN];
        archive[0..4].copy_from_slice(VISE_MAGIC);
        archive[16..20].copy_from_slice(&VISE_VERSION_35_LITE.to_be_bytes());
        archive[36..40].copy_from_slice(&(catalog_offset as u32).to_be_bytes());
        archive.extend_from_slice(&packed_rsrc);

        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[0..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[16..18].copy_from_slice(&1u16.to_be_bytes());
        archive.extend_from_slice(&catalog);
        archive.extend_from_slice(b"FVCT");
        let mut file = [0u8; VISE_FILE_RECORD_LEN];
        file[40..44].copy_from_slice(b"RSRC");
        file[44..48].copy_from_slice(b"TEST");
        file[64..68].copy_from_slice(&(packed_rsrc.len() as u32).to_be_bytes());
        file[72..76].copy_from_slice(&(grouped_resources.len() as u32).to_be_bytes());
        file[76..80].copy_from_slice(&(resource_fork.len() as u32).to_be_bytes());
        file[96..100].copy_from_slice(&(payload_offset as u32).to_be_bytes());
        file[104..108].copy_from_slice(&(prefix.len() as u32).to_be_bytes());
        file[118] = 7;
        archive.extend_from_slice(&file);
        archive.extend_from_slice(b"Control");

        let parsed = parse_vise(&archive).unwrap().unwrap();
        let entry = &parsed.entries[0];
        assert!(entry.data_packed.is_empty());
        assert_eq!(entry.rsrc_packed, packed_rsrc);
        assert_eq!(entry.unpacked_offset, prefix.len());
        let decoded = decode_vise_fork(
            entry.rsrc_packed,
            entry.unpacked_offset + entry.rsrc_unpacked_len,
        )
        .unwrap();
        assert_eq!(
            &decoded[entry.unpacked_offset..entry.unpacked_offset + entry.rsrc_unpacked_len],
            resource_fork
        );
    }

    #[test]
    fn parses_extended_catalog_records() {
        let data_fork = b"extended catalog payload";
        let packed_data = encode_vise_fork(data_fork);
        let payload_offset = VISE_HEADER_LEN;
        let catalog_offset = payload_offset + packed_data.len();
        let mut archive = vec![0u8; VISE_HEADER_LEN];
        archive[0..4].copy_from_slice(VISE_MAGIC);
        archive[16..20].copy_from_slice(&VISE_VERSION_EXTENDED_CATALOG.to_be_bytes());
        archive[36..40].copy_from_slice(&(catalog_offset as u32).to_be_bytes());
        archive.extend_from_slice(&packed_data);

        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[0..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[16..18].copy_from_slice(&2u16.to_be_bytes());
        archive.extend_from_slice(&catalog);
        let mut prefix = [0u8; VISE_EXTENDED_CATALOG_PREFIX_LEN];
        prefix[0..4].copy_from_slice(b"PACK");
        archive.extend_from_slice(&prefix);

        archive.extend_from_slice(b"DVCT");
        let mut directory = [0u8; VISE_DIRECTORY_RECORD_LEN];
        directory[76] = 4;
        archive.extend_from_slice(&directory);
        archive.extend_from_slice(&[0u8; VISE_EXTENDED_DIRECTORY_SUFFIX_LEN]);
        archive.extend_from_slice(b"Game");

        archive.extend_from_slice(b"FVCT");
        let mut file = [0u8; VISE_FILE_RECORD_LEN];
        file[40..44].copy_from_slice(b"APPL");
        file[44..48].copy_from_slice(b"TEST");
        file[64..68].copy_from_slice(&(packed_data.len() as u32).to_be_bytes());
        file[68..72].copy_from_slice(&(data_fork.len() as u32).to_be_bytes());
        file[92..94].copy_from_slice(&1u16.to_be_bytes());
        file[96..100].copy_from_slice(&(payload_offset as u32).to_be_bytes());
        // Ungrouped records decode from byte zero even when this catalog
        // metadata field is smaller than the decompressed data length.
        file[100..104].copy_from_slice(&3u32.to_be_bytes());
        file[118] = 7;
        archive.extend_from_slice(&file);
        archive.extend_from_slice(&[0u8; VISE_EXTENDED_FILE_SUFFIX_LEN]);
        archive.extend_from_slice(b"Runtime");

        for version in [
            VISE_VERSION_EARLY_EXTENDED_CATALOG,
            VISE_VERSION_EXTENDED_CATALOG,
        ] {
            archive[16..20].copy_from_slice(&version.to_be_bytes());
            let parsed = parse_vise(&archive).unwrap().unwrap();
            assert_eq!(parsed.dirs, ["Game"]);
            assert_eq!(parsed.entries.len(), 1);
            let entry = &parsed.entries[0];
            assert_eq!(entry.path, "Game/Runtime");
            assert_eq!(entry.unpacked_offset, 0);
            assert_eq!(
                decode_vise_fork(entry.data_packed, entry.data_unpacked_len).unwrap(),
                data_fork
            );
        }
    }

    #[test]
    fn parses_grouped_extended_catalog_record() {
        let data_fork = b"extended grouped data";
        let resource_fork = b"extended grouped resources";
        let shared = [data_fork.as_slice(), resource_fork.as_slice()].concat();
        let packed = encode_vise_fork(&shared);
        let catalog_offset = VISE_HEADER_LEN + packed.len();
        let mut archive = vec![0u8; VISE_HEADER_LEN];
        archive[..4].copy_from_slice(VISE_MAGIC);
        archive[16..20].copy_from_slice(&VISE_VERSION_EXTENDED_CATALOG.to_be_bytes());
        archive[36..40].copy_from_slice(&(catalog_offset as u32).to_be_bytes());
        archive.extend_from_slice(&packed);

        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[16..18].copy_from_slice(&1u16.to_be_bytes());
        archive.extend_from_slice(&catalog);
        let mut prefix = [0u8; VISE_EXTENDED_CATALOG_PREFIX_LEN];
        prefix[..4].copy_from_slice(b"PACK");
        archive.extend_from_slice(&prefix);
        archive.extend_from_slice(b"FVCT");
        let mut file = [0u8; VISE_FILE_RECORD_LEN];
        file[8] = 0x10;
        file[40..44].copy_from_slice(b"TEXT");
        file[44..48].copy_from_slice(b"ttxt");
        file[64..68].copy_from_slice(&(packed.len() as u32).to_be_bytes());
        file[68..72].copy_from_slice(&(data_fork.len() as u32).to_be_bytes());
        file[72..76].copy_from_slice(&(shared.len() as u32).to_be_bytes());
        file[76..80].copy_from_slice(&(resource_fork.len() as u32).to_be_bytes());
        file[96..100].copy_from_slice(&(VISE_HEADER_LEN as u32).to_be_bytes());
        file[104..108].copy_from_slice(&(data_fork.len() as u32).to_be_bytes());
        file[118] = 6;
        archive.extend_from_slice(&file);
        archive.extend_from_slice(&[0u8; VISE_EXTENDED_FILE_SUFFIX_LEN]);
        archive.extend_from_slice(b"ReadMe");

        let parsed = parse_vise(&archive).unwrap().unwrap();
        let entry = &parsed.entries[0];
        assert_eq!(entry.path, "ReadMe");
        assert_eq!(entry.data_packed, packed);
        assert_eq!(entry.rsrc_packed, packed);
        assert_eq!(entry.rsrc_unpacked_offset, data_fork.len());
        let decoded = decode_vise_fork(entry.data_packed, shared.len()).unwrap();
        assert_eq!(&decoded[..data_fork.len()], data_fork);
        assert_eq!(&decoded[entry.rsrc_unpacked_offset..], resource_fork);
    }

    #[test]
    fn parses_grouped_classic_records_with_shared_stream() {
        let file1_data = b"first file data fork contents";
        let file1_rsrc = b"first file rsrc";
        let file2_data = b"second file data fork contents";
        let mut shared_stream = Vec::new();
        shared_stream.extend_from_slice(file1_data);
        shared_stream.extend_from_slice(file1_rsrc);
        shared_stream.extend_from_slice(file2_data);
        let total_unpacked_len = shared_stream.len();
        let packed = encode_vise_fork(&shared_stream);

        let payload_offset = VISE_HEADER_LEN;
        let catalog_offset = payload_offset + packed.len();
        let mut archive = vec![0u8; VISE_HEADER_LEN];
        archive[0..4].copy_from_slice(VISE_MAGIC);
        archive[16..20].copy_from_slice(&VISE_VERSION_35_LITE.to_be_bytes());
        archive[36..40].copy_from_slice(&(catalog_offset as u32).to_be_bytes());
        archive.extend_from_slice(&packed);

        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[0..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[16..18].copy_from_slice(&2u16.to_be_bytes());
        archive.extend_from_slice(&catalog);

        // File 1
        archive.extend_from_slice(b"FVCT");
        let mut file1 = [0u8; VISE_FILE_RECORD_LEN];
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
        let mut file2 = [0u8; VISE_FILE_RECORD_LEN];
        file2[8] = 0x10; // grouped flag
        file2[40..44].copy_from_slice(b"TEXT");
        file2[44..48].copy_from_slice(b"ttxt");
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

        let parsed = parse_vise(&archive).unwrap().unwrap();
        assert_eq!(parsed.entries.len(), 2);

        let e1 = &parsed.entries[0];
        assert_eq!(e1.path, "File1");
        assert_eq!(e1.data_packed, packed.as_slice());
        assert_eq!(e1.rsrc_packed, packed.as_slice());
        assert_eq!(e1.data_unpacked_offset, 0);
        assert_eq!(e1.rsrc_unpacked_offset, file1_data.len());
        assert_eq!(e1.data_unpacked_len, file1_data.len());
        assert_eq!(e1.rsrc_unpacked_len, file1_rsrc.len());

        let decoded = decode_vise_fork(e1.data_packed, total_unpacked_len).unwrap();
        assert_eq!(
            &decoded[e1.data_unpacked_offset..e1.data_unpacked_offset + e1.data_unpacked_len],
            file1_data
        );
        assert_eq!(
            &decoded[e1.rsrc_unpacked_offset..e1.rsrc_unpacked_offset + e1.rsrc_unpacked_len],
            file1_rsrc
        );

        let e2 = &parsed.entries[1];
        assert_eq!(e2.path, "File2");
        assert_eq!(e2.data_packed, packed.as_slice());
        assert!(e2.rsrc_packed.is_empty());
        assert_eq!(
            e2.data_unpacked_offset,
            (file1_data.len() + file1_rsrc.len())
        );
        assert_eq!(e2.data_unpacked_len, file2_data.len());
        assert_eq!(e2.rsrc_unpacked_len, 0);
        assert_eq!(
            &decoded[e2.data_unpacked_offset..e2.data_unpacked_offset + e2.data_unpacked_len],
            file2_data
        );
    }

    #[test]
    fn decodes_catalog_names_with_literal_slashes() {
        let mut archive = vec![0u8; VISE_HEADER_LEN];
        archive[0..4].copy_from_slice(VISE_MAGIC);
        archive[16..20].copy_from_slice(&VISE_VERSION_35_LITE.to_be_bytes());
        archive[36..40].copy_from_slice(&(VISE_HEADER_LEN as u32).to_be_bytes());

        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[0..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[16..18].copy_from_slice(&2u16.to_be_bytes());
        archive.extend_from_slice(&catalog);

        archive.extend_from_slice(b"DVCT");
        let mut dir = [0u8; VISE_DIRECTORY_RECORD_LEN];
        dir[76] = 11;
        archive.extend_from_slice(&dir);
        archive.extend_from_slice(b"MS Word/RTF");

        archive.extend_from_slice(b"FVCT");
        let mut file = [0u8; VISE_FILE_RECORD_LEN];
        file[40..44].copy_from_slice(b"TEXT");
        file[44..48].copy_from_slice(b"ttxt");
        file[92..94].copy_from_slice(&1u16.to_be_bytes()); // parent is dir 1
        file[118] = 10;
        archive.extend_from_slice(&file);
        archive.extend_from_slice(b"Manual 1/2");

        let parsed = parse_vise(&archive).unwrap().unwrap();
        assert_eq!(parsed.dirs.len(), 1);
        assert_eq!(parsed.dirs[0], "MS Word\u{F02F}RTF");
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(
            parsed.entries[0].path,
            "MS Word\u{F02F}RTF/Manual 1\u{F02F}2"
        );
    }

    #[test]
    fn rejects_traversal_in_catalog_components() {
        assert_eq!(
            validate_component("..", "file").unwrap_err(),
            "unsafe VISE file component \"..\""
        );
        assert!(validate_component("Volume:Game", "file").is_err());
    }

    #[test]
    fn parses_packed_extended_catalog_and_bounds_decompression() {
        let game_data = b"PowerPC application payload";
        let packed_game = encode_vise_fork(game_data);
        let payload_offset = VISE_HEADER_LEN;
        let catalog_offset = payload_offset + packed_game.len();
        let mut archive = vec![0u8; VISE_HEADER_LEN];
        archive[0..4].copy_from_slice(VISE_MAGIC);
        archive[16..20].copy_from_slice(&VISE_VERSION_PACKED_CATALOG.to_be_bytes());
        archive[36..40].copy_from_slice(&(catalog_offset as u32).to_be_bytes());
        archive.extend_from_slice(&packed_game);

        let mut records = Vec::new();
        records.extend_from_slice(b"DVCT");
        let mut directory = [0u8; VISE_DIRECTORY_RECORD_LEN];
        directory[76] = 4;
        records.extend_from_slice(&directory);
        records.extend_from_slice(&[0u8; VISE_PACKED_DIRECTORY_SUFFIX_LEN]);
        records.extend_from_slice(b"Game");

        records.extend_from_slice(b"FVCT");
        let mut file = [0u8; VISE_FILE_RECORD_LEN];
        file[40..44].copy_from_slice(b"APPL");
        file[44..48].copy_from_slice(b"TEST");
        file[64..68].copy_from_slice(&(packed_game.len() as u32).to_be_bytes());
        file[68..72].copy_from_slice(&(game_data.len() as u32).to_be_bytes());
        file[92..94].copy_from_slice(&1u16.to_be_bytes());
        file[96..100].copy_from_slice(&(payload_offset as u32).to_be_bytes());
        file[118] = 7;
        records.extend_from_slice(&file);
        records.extend_from_slice(&[0u8; VISE_PACKED_FILE_SUFFIX_LEN]);
        records.extend_from_slice(b"Runtime");
        records.extend_from_slice(b"PACK");

        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&records).unwrap();
        let mut packed_records = encoder.finish().unwrap();
        for pair in packed_records.chunks_exact_mut(2) {
            pair.swap(0, 1);
        }
        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[0..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[4..8].copy_from_slice(&(packed_records.len() as u32).to_be_bytes());
        catalog[16..18].copy_from_slice(&2u16.to_be_bytes());
        archive.extend_from_slice(&catalog);
        let mut prefix = [0u8; VISE_EXTENDED_CATALOG_PREFIX_LEN];
        prefix[0..4].copy_from_slice(b"PACK");
        archive.extend_from_slice(&prefix);
        archive.extend_from_slice(&packed_records);

        let parsed = parse_vise(&archive).unwrap().unwrap();
        assert_eq!(parsed.dirs, ["Game"]);
        assert_eq!(parsed.entries.len(), 1);
        let entry = &parsed.entries[0];
        assert_eq!(entry.path, "Game/Runtime");
        assert_eq!(entry.file_type, *b"APPL");
        assert_eq!(
            decode_vise_fork(entry.data_packed, game_data.len()).unwrap(),
            game_data
        );

        let mut late_archive = archive.clone();
        late_archive[16..20].copy_from_slice(&VISE_VERSION_LATE_PACKED_CATALOG.to_be_bytes());
        let late = parse_vise(&late_archive).unwrap().unwrap();
        assert_eq!(late.dirs, parsed.dirs);
        assert_eq!(late.entries, parsed.entries);

        let mut excessive = archive.clone();
        excessive[catalog_offset + 16..catalog_offset + 18].copy_from_slice(&0u16.to_be_bytes());
        assert!(parse_vise(&excessive).unwrap().is_err());

        let mut truncated = archive;
        truncated[catalog_offset + 4..catalog_offset + 8]
            .copy_from_slice(&((packed_records.len() - 2) as u32).to_be_bytes());
        assert!(parse_vise(&truncated).unwrap().is_err());
    }

    fn padded_packed_fixture(records: &[u8], count: u16, payload: &[u8]) -> Vec<u8> {
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(records).unwrap();
        let mut packed = encoder.finish().unwrap();
        for pair in packed.chunks_exact_mut(2) {
            pair.swap(0, 1);
        }
        let mut archive = vec![0; 44];
        archive[..4].copy_from_slice(b"SVCT");
        archive[16..20].copy_from_slice(&0x8001_030Du32.to_be_bytes());
        archive[36..40].copy_from_slice(&((44 + payload.len()) as u32).to_be_bytes());
        archive.extend_from_slice(payload);
        let mut catalog = [0; 100];
        catalog[..4].copy_from_slice(b"CVCT");
        catalog[4..8].copy_from_slice(&(packed.len() as u32).to_be_bytes());
        catalog[16..18].copy_from_slice(&count.to_be_bytes());
        catalog[20..24].copy_from_slice(b"PACK");
        archive.extend_from_slice(&catalog);
        archive.extend_from_slice(&packed);
        archive
    }

    fn padded_packed_records(packed_len: usize) -> Vec<u8> {
        let mut records = Vec::new();
        for (directory, depth, name) in [
            (true, 0u16, "Root"),
            (true, 1, "Data"),
            (false, 2, "Runtime"),
            (true, 1, "Docs"),
            (false, 2, "Notice"),
        ] {
            records.extend_from_slice(if directory { b"DVCT" } else { b"FVCT" });
            if directory {
                let mut record = [0; 78];
                record[68..70].copy_from_slice(&depth.to_be_bytes());
                record[76] = name.len() as u8;
                records.extend_from_slice(&record);
                records.extend_from_slice(&[0xAB; 78]);
            } else {
                let mut record = [0; 120];
                record[8] = 0x10;
                record[40..44].copy_from_slice(b"APPL");
                record[44..48].copy_from_slice(b"TEST");
                record[64..68].copy_from_slice(&(packed_len as u32).to_be_bytes());
                record[68..72].copy_from_slice(&4u32.to_be_bytes());
                record[76..80].copy_from_slice(&8u32.to_be_bytes());
                record[92..94].copy_from_slice(&depth.to_be_bytes());
                record[96..100].copy_from_slice(&44u32.to_be_bytes());
                record[100..104].copy_from_slice(&6u32.to_be_bytes());
                record[118] = name.len() as u8;
                records.extend_from_slice(&record);
                records.extend_from_slice(&[0xCD; 74]);
            }
            records.extend_from_slice(name.as_bytes());
        }
        records.extend_from_slice(b"PACK");
        records
    }

    #[test]
    fn padded_packed_catalog_retains_grouped_forks_and_sibling_paths() {
        let packed = encode_vise_fork(b"prefixDATARESOURCE");
        let records = padded_packed_records(packed.len());
        let archive = padded_packed_fixture(&records, 5, &packed);
        let parsed = parse_vise(&archive).unwrap().unwrap();
        assert_eq!(parsed.dirs, ["Root", "Root/Data", "Root/Docs"]);
        assert_eq!(parsed.entries.len(), 2);
        assert_eq!(parsed.entries[0].path, "Root/Data/Runtime");
        assert_eq!(parsed.entries[1].path, "Root/Docs/Notice");
        for entry in parsed.entries {
            assert_eq!(entry.file_type, *b"APPL");
            assert_eq!(entry.creator, *b"TEST");
            assert_eq!(entry.data_unpacked_offset, 6);
            assert_eq!(entry.rsrc_unpacked_offset, 10);
            let decoded = decode_vise_fork(entry.data_packed, 18).unwrap();
            assert_eq!(&decoded[6..10], b"DATA");
            assert_eq!(&decoded[10..18], b"RESOURCE");
            assert_eq!(entry.data_packed, entry.rsrc_packed);
        }
    }

    #[test]
    fn padded_packed_catalog_bounds_records_and_depth() {
        let packed = encode_vise_fork(b"prefixDATARESOURCE");
        let records = padded_packed_records(packed.len());
        let mut invalid_depth = records.clone();
        let file = invalid_depth.windows(4).position(|v| v == b"FVCT").unwrap();
        invalid_depth[file + 4 + 92..file + 4 + 94].copy_from_slice(&3u16.to_be_bytes());
        assert!(
            parse_vise(&padded_packed_fixture(&invalid_depth, 5, &packed))
                .unwrap()
                .is_err()
        );
        let mut short_suffix = records.clone();
        short_suffix.remove(4 + 78 + 77);
        assert!(
            parse_vise(&padded_packed_fixture(&short_suffix, 5, &packed))
                .unwrap()
                .is_err()
        );
        let mut old_version = padded_packed_fixture(&records, 5, &packed);
        old_version[16..20].copy_from_slice(&0x8001_030Bu32.to_be_bytes());
        assert!(parse_vise(&old_version).unwrap().is_err());
        assert!(parse_vise(&padded_packed_fixture(&records, 0, &packed))
            .unwrap()
            .is_err());
        let mut truncated = padded_packed_fixture(&records, 5, &packed);
        truncated.truncate(truncated.len() - 4);
        assert!(parse_vise(&truncated).unwrap().is_err());

        let mut longest = b"FVCT".to_vec();
        let mut record = [0; 120];
        record[118] = 255;
        longest.extend_from_slice(&record);
        longest.extend_from_slice(&[0; 74]);
        longest.extend_from_slice(&[b'A'; 255]);
        let archive = padded_packed_fixture(&longest, 1, &[]);
        let parsed = parse_vise(&archive).unwrap().unwrap();
        assert_eq!(parsed.entries[0].path.len(), 255);
    }

    #[test]
    fn mid_packed_catalog_skips_display_strings_and_installer_actions() {
        let mut records = Vec::new();
        records.extend_from_slice(b"DVCT");
        let mut directory = [0u8; VISE_DIRECTORY_RECORD_LEN];
        directory[76] = 4;
        records.extend_from_slice(&directory);
        records.extend_from_slice(&[0; VISE_PACKED_DIRECTORY_SUFFIX_LEN]);
        records.extend_from_slice(b"Root");
        for (segment, depth, name, display) in [
            (0u16, 0u16, "", "Move \"Root\" somewhere"),
            (1, 1, "Profile", "Friendly name"),
            (1, 1, "Last", "Final display string"),
        ] {
            records.extend_from_slice(b"FVCT");
            let mut record = [0u8; VISE_FILE_RECORD_LEN];
            record[92..94].copy_from_slice(&depth.to_be_bytes());
            record[94..96].copy_from_slice(&segment.to_be_bytes());
            record[118] = name.len() as u8;
            records.extend_from_slice(&record);
            records.extend_from_slice(&[0; VISE_PACKED_FILE_SUFFIX_LEN]);
            records.extend_from_slice(name.as_bytes());
            records.extend_from_slice(display.as_bytes());
        }
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&records).unwrap();
        let mut packed = encoder.finish().unwrap();
        for pair in packed.chunks_exact_mut(2) {
            pair.swap(0, 1);
        }
        let mut archive = vec![0u8; VISE_HEADER_LEN];
        archive[..4].copy_from_slice(VISE_MAGIC);
        archive[16..20].copy_from_slice(&VISE_VERSION_MID_PACKED_CATALOG.to_be_bytes());
        archive[36..40].copy_from_slice(&(VISE_HEADER_LEN as u32).to_be_bytes());
        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[4..8].copy_from_slice(&(packed.len() as u32).to_be_bytes());
        catalog[16..18].copy_from_slice(&4u16.to_be_bytes());
        archive.extend_from_slice(&catalog);
        let mut prefix = [0u8; VISE_EXTENDED_CATALOG_PREFIX_LEN];
        prefix[..4].copy_from_slice(b"PACK");
        archive.extend_from_slice(&prefix);
        archive.extend_from_slice(&packed);

        let parsed = parse_vise(&archive).unwrap().unwrap();
        let paths: Vec<_> = parsed
            .entries
            .iter()
            .map(|entry| entry.path.as_str())
            .collect();
        assert_eq!(paths, ["Root/Profile", "Root/Last"]);
    }

    #[test]
    fn late_packed_catalog_uses_directory_depth_for_siblings() {
        let mut records = Vec::new();
        for (directory, depth, name) in [
            (true, 0u16, "Root"),
            (true, 1, "Data"),
            (false, 2, "Sprites"),
            (true, 1, "Documentation"),
            (false, 2, "License"),
            (true, 1, "GameRanger"),
            (false, 2, "Application"),
        ] {
            if directory {
                records.extend_from_slice(b"DVCT");
                let mut record = [0u8; VISE_DIRECTORY_RECORD_LEN];
                record[68..70].copy_from_slice(&depth.to_be_bytes());
                record[76] = name.len() as u8;
                records.extend_from_slice(&record);
                records.extend_from_slice(&[0; VISE_PACKED_DIRECTORY_SUFFIX_LEN]);
            } else {
                records.extend_from_slice(b"FVCT");
                let mut record = [0u8; VISE_FILE_RECORD_LEN];
                record[92..94].copy_from_slice(&depth.to_be_bytes());
                record[118] = name.len() as u8;
                records.extend_from_slice(&record);
                records.extend_from_slice(&[0; VISE_PACKED_FILE_SUFFIX_LEN]);
            }
            records.extend_from_slice(name.as_bytes());
        }
        records.extend_from_slice(b"PACK");
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&records).unwrap();
        let mut packed = encoder.finish().unwrap();
        for pair in packed.chunks_exact_mut(2) {
            pair.swap(0, 1);
        }
        let mut archive = vec![0u8; VISE_HEADER_LEN];
        archive[..4].copy_from_slice(VISE_MAGIC);
        archive[16..20].copy_from_slice(&VISE_VERSION_LATE_PACKED_CATALOG.to_be_bytes());
        archive[36..40].copy_from_slice(&(VISE_HEADER_LEN as u32).to_be_bytes());
        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[4..8].copy_from_slice(&(packed.len() as u32).to_be_bytes());
        catalog[16..18].copy_from_slice(&7u16.to_be_bytes());
        archive.extend_from_slice(&catalog);
        let mut prefix = [0u8; VISE_EXTENDED_CATALOG_PREFIX_LEN];
        prefix[..4].copy_from_slice(b"PACK");
        archive.extend_from_slice(&prefix);
        archive.extend_from_slice(&packed);

        let parsed = parse_vise(&archive).unwrap().unwrap();
        let paths: Vec<_> = parsed
            .entries
            .iter()
            .map(|entry| entry.path.as_str())
            .collect();
        assert_eq!(
            paths,
            [
                "Root/Data/Sprites",
                "Root/Documentation/License",
                "Root/GameRanger/Application",
            ]
        );

        let last_file = records
            .windows(4)
            .rposition(|bytes| bytes == b"FVCT")
            .unwrap();
        records[last_file + 4 + 92..last_file + 4 + 94]
            .copy_from_slice(&4u16.to_be_bytes());
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&records).unwrap();
        let mut invalid_packed = encoder.finish().unwrap();
        for pair in invalid_packed.chunks_exact_mut(2) {
            pair.swap(0, 1);
        }
        let mut invalid = archive[..VISE_HEADER_LEN + VISE_CATALOG_HEADER_LEN
            + VISE_EXTENDED_CATALOG_PREFIX_LEN]
            .to_vec();
        invalid[VISE_HEADER_LEN + 4..VISE_HEADER_LEN + 8]
            .copy_from_slice(&(invalid_packed.len() as u32).to_be_bytes());
        invalid.extend_from_slice(&invalid_packed);
        assert!(parse_vise(&invalid)
            .unwrap()
            .unwrap_err()
            .contains("parent depth 4"));

        // The earlier packed variant also uses parent depth.
        archive[16..20].copy_from_slice(&VISE_VERSION_PACKED_CATALOG.to_be_bytes());
        let earlier = parse_vise(&archive).unwrap().unwrap();
        let earlier_paths: Vec<_> = earlier
            .entries
            .iter()
            .map(|entry| entry.path.as_str())
            .collect();
        assert_eq!(
            earlier_paths,
            [
                "Root/Data/Sprites",
                "Root/Documentation/License",
                "Root/GameRanger/Application",
            ]
        );
    }

    #[test]
    fn decodes_word_aligned_stored_blocks_with_odd_payload() {
        // VISE pads both the stored header and its odd-length payload to a
        // 16-bit boundary before reading the next block.
        let stream = [
            0x00, 0x00, // nonfinal stored block, word-aligned LEN
            0x03, 0x00, 0xFC, 0xFF, b'a', b'b', b'c', 0x00, // odd-length pad
            0x01, 0x00, // final stored block, word-aligned LEN
            0x02, 0x00, 0xFD, 0xFF, b'd', b'e',
        ];
        let mut inverse = [0u8; 256];
        for (encoded, decoded) in VISE_DEOBFUSCATION_TABLE.iter().copied().enumerate() {
            inverse[decoded as usize] = encoded as u8;
        }
        let mut packed: Vec<u8> = stream.iter().map(|byte| inverse[*byte as usize]).collect();
        for pair in packed.chunks_exact_mut(2) {
            pair.swap(0, 1);
        }
        assert_eq!(decode_vise_fork(&packed, 5).unwrap(), b"abcde");
    }

    #[test]
    fn parses_vise_0304_directory_and_file_suffixes() {
        let original = make_test_archive("Game", b"powerpc payload", b"resource fork");
        let catalog_offset = read_u32(&original, 36, "catalog offset").unwrap() as usize;
        let file_record_start = catalog_offset + VISE_CATALOG_HEADER_LEN + 4;
        let mut file =
            original[file_record_start..file_record_start + VISE_FILE_RECORD_LEN].to_vec();
        file[92..94].copy_from_slice(&1u16.to_be_bytes());
        file[94..96].copy_from_slice(&1u16.to_be_bytes());

        let mut archive = original[..catalog_offset].to_vec();
        archive[16..20].copy_from_slice(&VISE_VERSION_36_FULL.to_be_bytes());
        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[16..18].copy_from_slice(&2u16.to_be_bytes());
        archive.extend_from_slice(&catalog);
        archive.extend_from_slice(b"DVCT");
        let mut directory = [0u8; VISE_DIRECTORY_RECORD_LEN];
        directory[76] = 6;
        archive.extend_from_slice(&directory);
        archive.extend_from_slice(&[0u8; VISE_36_FULL_DIRECTORY_SUFFIX_LEN]);
        archive.extend_from_slice(b"Folder");
        archive.extend_from_slice(b"FVCT");
        archive.extend_from_slice(&file);
        archive.extend_from_slice(&[0u8; VISE_36_FULL_FILE_SUFFIX_LEN]);
        archive.extend_from_slice(b"Game");

        let parsed = parse_vise(&archive).unwrap().unwrap();
        assert_eq!(parsed.dirs, ["Folder"]);
        assert_eq!(parsed.entries.len(), 1);
        let game = &parsed.entries[0];
        assert_eq!(game.path, "Folder/Game");
        assert_eq!(
            decode_vise_fork(game.data_packed, game.data_unpacked_len).unwrap(),
            b"powerpc payload"
        );
        assert_eq!(
            decode_vise_fork(game.rsrc_packed, game.rsrc_unpacked_len).unwrap(),
            b"resource fork"
        );
    }

    #[test]
    fn catalog_preserves_nested_and_sibling_directory_depths() {
        for version in [
            VISE_VERSION_35,
            VISE_VERSION_35_LITE,
            VISE_VERSION_36_FULL,
            VISE_VERSION_36_LITE,
            VISE_VERSION_EXTENDED_CATALOG,
        ] {
            let original = make_test_archive("Empty", b"", b"");
            let catalog_offset = read_u32(&original, 36, "catalog offset").unwrap() as usize;
            let mut archive = original[..catalog_offset].to_vec();
            archive[16..20].copy_from_slice(&version.to_be_bytes());
            let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
            catalog[..4].copy_from_slice(VISE_CATALOG_MAGIC);
            catalog[16..18].copy_from_slice(&9u16.to_be_bytes());
            archive.extend_from_slice(&catalog);
            if version == VISE_VERSION_EXTENDED_CATALOG {
                let mut prefix = [0u8; VISE_EXTENDED_CATALOG_PREFIX_LEN];
                prefix[..4].copy_from_slice(b"PACK");
                archive.extend_from_slice(&prefix);
            }
            for (is_directory, depth, name) in [
                (true, 0u16, "Root"),
                (true, 1, " "),
                (true, 2, "Nested"),
                (false, 3, "DeepData"),
                (true, 1, "  "),
                (false, 2, "SiblingData"),
                (false, 1, "RootData"),
                (true, 0, "OtherRoot"),
                (false, 1, "OtherData"),
            ] {
                if is_directory {
                    archive.extend_from_slice(b"DVCT");
                    let mut record = [0u8; VISE_DIRECTORY_RECORD_LEN];
                    record[68..70].copy_from_slice(&depth.to_be_bytes());
                    record[76] = name.len() as u8;
                    archive.extend_from_slice(&record);
                    archive.extend_from_slice(&vec![
                        0;
                        if version == VISE_VERSION_36_FULL {
                            VISE_36_FULL_DIRECTORY_SUFFIX_LEN
                        } else if version == VISE_VERSION_EXTENDED_CATALOG {
                            VISE_EXTENDED_DIRECTORY_SUFFIX_LEN
                        } else if matches!(version, VISE_VERSION_35 | VISE_VERSION_35_LITE) {
                            // 3.5 directory records have no extension.
                            0
                        } else {
                            6
                        }
                    ]);
                } else {
                    archive.extend_from_slice(b"FVCT");
                    let mut record = [0u8; VISE_FILE_RECORD_LEN];
                    record[92..94].copy_from_slice(&depth.to_be_bytes());
                    record[94..96].copy_from_slice(&1u16.to_be_bytes());
                    record[118] = name.len() as u8;
                    archive.extend_from_slice(&record);
                    if version == VISE_VERSION_36_FULL {
                        archive.extend_from_slice(&[0; VISE_36_FULL_FILE_SUFFIX_LEN]);
                    } else if version == VISE_VERSION_EXTENDED_CATALOG {
                        archive.extend_from_slice(&[0; VISE_EXTENDED_FILE_SUFFIX_LEN]);
                    }
                }
                archive.extend_from_slice(name.as_bytes());
            }
            let parsed = parse_vise(&archive).unwrap().unwrap();
            let paths: Vec<_> = parsed
                .entries
                .iter()
                .map(|entry| entry.path.as_str())
                .collect();
            assert_eq!(
                paths,
                [
                    "Root/ /Nested/DeepData",
                    "Root/  /SiblingData",
                    "Root/RootData",
                    "OtherRoot/OtherData",
                ]
            );
            let last_file = archive
                .windows(4)
                .rposition(|bytes| bytes == b"FVCT")
                .unwrap();
            archive[last_file + 4 + 92..last_file + 4 + 94].copy_from_slice(&2u16.to_be_bytes());
            assert!(parse_vise(&archive)
                .unwrap()
                .unwrap_err()
                .contains("parent depth 2"));
            assert!(depth_catalog_parent(&[], 1).is_err());
            assert!(depth_catalog_parent(&[1], 2).is_err());
        }
    }

    #[test]
    fn skips_vise_0304_installer_placeholder_with_alias() {
        let original = make_test_archive("Game", b"payload", b"");
        let catalog_offset = read_u32(&original, 36, "catalog offset").unwrap() as usize;
        let mut archive = original[..catalog_offset].to_vec();
        archive[16..20].copy_from_slice(&VISE_VERSION_36_FULL.to_be_bytes());
        let mut catalog = [0u8; VISE_CATALOG_HEADER_LEN];
        catalog[..4].copy_from_slice(VISE_CATALOG_MAGIC);
        catalog[16..18].copy_from_slice(&3u16.to_be_bytes());
        archive.extend_from_slice(&catalog);

        archive.extend_from_slice(b"FVCT");
        let mut placeholder = [0u8; VISE_FILE_RECORD_LEN];
        placeholder[8] = 0x08;
        placeholder[64..68].copy_from_slice(&0x40001u32.to_be_bytes());
        placeholder[96..100].copy_from_slice(&((archive.len() + 1024) as u32).to_be_bytes());
        placeholder[118] = 3;
        archive.extend_from_slice(&placeholder);
        archive.extend_from_slice(&[0u8; VISE_36_FULL_FILE_SUFFIX_LEN]);
        archive.extend_from_slice(b"Log");
        archive.extend_from_slice(b"\x05Alias");

        archive.extend_from_slice(b"FVCT");
        let mut auxiliary = [0u8; VISE_FILE_RECORD_LEN];
        auxiliary[64..68].copy_from_slice(&0x100u32.to_be_bytes());
        auxiliary[96..100].copy_from_slice(&((archive.len() + 1024) as u32).to_be_bytes());
        auxiliary[118] = 3;
        archive.extend_from_slice(&auxiliary);
        archive.extend_from_slice(&[0u8; VISE_36_FULL_FILE_SUFFIX_LEN]);
        archive.extend_from_slice(b"Aux");

        archive.extend_from_slice(b"FVCT");
        let start = catalog_offset + VISE_CATALOG_HEADER_LEN + 4;
        let mut installed = original[start..start + VISE_FILE_RECORD_LEN].to_vec();
        installed[94..96].copy_from_slice(&1u16.to_be_bytes());
        archive.extend_from_slice(&installed);
        archive.extend_from_slice(&[0u8; VISE_36_FULL_FILE_SUFFIX_LEN]);
        archive.extend_from_slice(b"Game");

        let parsed = parse_vise(&archive).unwrap().unwrap();
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.entries[0].path, "Game");
    }

    #[test]
    fn word_aligned_deflate_matches_flate2_on_dynamic_and_overlapping_lz77() {
        let mut payload = Vec::new();
        // Exercise distance=1, distance=2, distance=3, distance=5 overlapping LZ77 matches.
        payload.extend(std::iter::repeat_n(b'A', 512));
        for _ in 0..200 {
            payload.extend_from_slice(b"XY");
        }
        for _ in 0..200 {
            payload.extend_from_slice(b"123");
        }
        for _ in 0..150 {
            payload.extend_from_slice(b"ABCDE");
        }
        // Skewed byte distribution so flate2 emits dynamic Huffman codes > 10 bits.
        let mut lcg = 0x1234_5678u32;
        for i in 0..32_768usize {
            lcg = lcg.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let b = if i % 64 == 0 {
                (lcg >> 24) as u8
            } else {
                (lcg >> 28) as u8 & 0x0F
            };
            payload.push(b);
        }

        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
        encoder.write_all(&payload).unwrap();
        let compressed = encoder.finish().unwrap();

        let decoded = decode_vise_word_aligned_deflate(&compressed, payload.len()).unwrap();
        assert_eq!(decoded, payload);
    }

    #[test]
    fn word_aligned_deflate_handles_odd_stored_block_and_early_required_len() {
        // Non-final stored block (3 header bits = 0b000), padded to 16-bit word (2 bytes),
        // LEN=3, NLEN=!3, 3 payload bytes + 1 padding byte to word boundary,
        // followed by a final fixed-Huffman block encoding "DE" + EOB (256).
        let mut stream = Vec::new();
        stream.extend_from_slice(&[0x00, 0x00]); // BFINAL=0, BTYPE=00, word-aligned
        stream.extend_from_slice(&3u16.to_le_bytes());
        stream.extend_from_slice(&(!3u16).to_le_bytes());
        stream.extend_from_slice(b"ABC");
        stream.push(0xFF); // odd LEN word-alignment pad byte

        // Encode "DE" as a final fixed-Huffman block using flate2.
        let mut fixed_block = DeflateEncoder::new(Vec::new(), Compression::fast());
        fixed_block.write_all(b"DE").unwrap();
        let tail = fixed_block.finish().unwrap();
        stream.extend_from_slice(&tail);

        assert_eq!(
            decode_vise_word_aligned_deflate(&stream, 5).unwrap(),
            b"ABCDE"
        );
        // Stopping early inside the stored block must not require subsequent bytes.
        assert_eq!(
            decode_vise_word_aligned_deflate(&stream[..8], 2).unwrap(),
            b"AB"
        );
    }

    #[test]
    fn huffman_tree_decodes_15_bit_codes_and_detects_eof_truncation() {
        // Construct a valid canonical tree with code lengths 1..=15 (16 symbols:
        // lengths 1,2,3,...,14,15,15 form a complete prefix tree).
        let mut lengths = vec![0u8; 16];
        for (sym, len) in (1u8..=14).enumerate() {
            lengths[sym] = len;
        }
        lengths[14] = 15;
        lengths[15] = 15;
        let tree = HuffmanTree::new(&lengths).unwrap();

        // Symbol 14 has canonical code 0b1111_1111_1111_110 (15 bits),
        // reversed = 0b0111_1111_1111_111 = 0x3FFF; followed by symbol 0 (code 0, 1 bit).
        // Total = 16 bits = [0xFF, 0x3F].
        let bytes = [0xFFu8, 0x3Fu8];
        let mut reader = DeflateBitReader::new(&bytes);
        assert_eq!(tree.decode(&mut reader).unwrap(), 14);
        assert_eq!(tree.decode(&mut reader).unwrap(), 0);
        assert!(tree.decode(&mut reader).is_err());

        // Symbol 15 has 15 ones; only 14 bits available -> must fail as truncated.
        let short_tree = HuffmanTree::new(&[0, 3]).unwrap();
        let mut short_reader = DeflateBitReader::new(&[0u8]);
        assert_eq!(short_tree.decode(&mut short_reader).unwrap(), 1);
        assert_eq!(short_tree.decode(&mut short_reader).unwrap(), 1);
        // Only 2 bits left for a 3-bit symbol -> must report truncation.
        assert!(short_tree.decode(&mut short_reader).is_err());
    }
}
