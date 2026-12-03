//! Typed Standard I/O dispatch for PowerPC imports.

use super::*;
use std::collections::{HashMap, HashSet};

pub const PPC_STDIO_IOB_ADDR: u32 = PPC_IMPORT_DATA_BASE + 0xa00;
pub const PPC_STDIO_FILE_SIZE: u32 = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PpcStdIoOperation {
    ClearErr,
    FileBuffer,
    FilePutChar,
    FileUngetChar,
    FileClose,
    FileEof,
    FileError,
    FileFlush,
    FileOpen,
    FilePrintf,
    FileScanf,
    Printf,
    FileRead,
    FileSeek,
    FileRewind,
    FileTell,
    FileWrite,
    IoBuffer,
}

pub(crate) fn ppc_initial_stdio_streams() -> HashMap<u32, PpcStdioStreamRecord> {
    (0..3u32)
        .map(|index| {
            (
                PPC_STDIO_IOB_ADDR + index * PPC_STDIO_FILE_SIZE,
                PpcStdioStreamRecord {
                    pushback: None,
                    ref_num: None,
                    path: None,
                    position: 0,
                    standard: true,
                    readable: index == 0,
                    writable: index != 0,
                    append: false,
                    closed: false,
                    eof: false,
                    error: false,
                },
            )
        })
        .collect()
}

fn ppc_stdio_stream_info<'a>(
    stream: u32,
    stdio_streams: &'a HashMap<u32, PpcStdioStreamRecord>,
    vfs_files: &[PpcVfsFileRecord],
) -> Option<(bool, Option<i16>, u32, Option<&'a str>, usize)> {
    let record = stdio_streams.get(&stream)?;
    if record.closed {
        return None;
    }
    if record.standard {
        return Some((true, record.ref_num, record.position, None, 0));
    }
    let path = record.path.as_ref()?;
    let data_len = vfs_files
        .iter()
        .find(|record| record.path.eq_ignore_ascii_case(path))?
        .data
        .len();
    Some((
        false,
        record.ref_num,
        record.position,
        Some(path.as_str()),
        data_len,
    ))
}

fn ppc_stdio_set_position(
    stream: u32,
    position: u32,
    stdio_streams: &mut HashMap<u32, PpcStdioStreamRecord>,
    files: &mut [PpcFileRecord],
) {
    let ref_num = stdio_streams.get_mut(&stream).and_then(|record| {
        record.position = position;
        record.ref_num
    });
    if let Some(ref_num) = ref_num {
        if let Some(file) = files.iter_mut().find(|file| file.ref_num == ref_num) {
            file.position = position;
        }
    }
}

fn ppc_stdio_set_error(stream: u32, stdio_streams: &mut HashMap<u32, PpcStdioStreamRecord>) {
    if let Some(record) = stdio_streams.get_mut(&stream) {
        record.error = true;
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg(test)]
pub(crate) fn ppc_dispatch_stdio_compatibility(
    operation: PpcStdIoOperation,
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    files: &mut Vec<PpcFileRecord>,
    vfs_files: &mut ProcessVfsFileRecords,
    next_file_ref_num: &mut i16,
    stdio_streams: &mut HashMap<u32, PpcStdioStreamRecord>,
) -> PpcImportAction {
    let mut writable_refnums = HashSet::new();
    // Without a process's directories, a name is a key from the root.
    let open_path = (operation == PpcStdIoOperation::FileOpen)
        .then(|| ppc_normalize_vfs_path(&decode_mac_roman(&ppc_std_c_string(memory, cpu.gpr[3], 1024))))
        .filter(|path| !path.is_empty())
        .map(|path| (path, false));
    ppc_dispatch_stdio_compatibility_with_manager(
        operation,
        cpu,
        None,
        memory,
        heap_cursor,
        heap_limit,
        files,
        &mut writable_refnums,
        &[],
        &[],
        vfs_files,
        next_file_ref_num,
        stdio_streams,
        open_path,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_dispatch_process_stdio_compatibility(
    operation: PpcStdIoOperation,
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    files: &mut Vec<PpcFileRecord>,
    writable_refnums: &mut HashSet<u16>,
    vfs_directories: &[PpcVfsDirectory],
    vfs_volumes: &[PpcVfsVolumeRecord],
    vfs_files: &mut ProcessVfsFileRecords,
    next_file_ref_num: &mut i16,
    stdio_streams: &mut HashMap<u32, PpcStdioStreamRecord>,
    open_path: Option<(String, bool)>,
) -> PpcImportAction {
    ppc_dispatch_stdio_compatibility_with_manager(
        operation,
        cpu,
        Some(process_memory_manager),
        memory,
        heap_cursor,
        heap_limit,
        files,
        writable_refnums,
        vfs_directories,
        vfs_volumes,
        vfs_files,
        next_file_ref_num,
        stdio_streams,
        open_path,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_dispatch_stdio_compatibility_with_manager(
    operation: PpcStdIoOperation,
    cpu: &mut PpcCpu,
    mut process_memory_manager: Option<&mut ProcessNativeMemoryManager>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    files: &mut Vec<PpcFileRecord>,
    writable_refnums: &mut HashSet<u16>,
    vfs_directories: &[PpcVfsDirectory],
    vfs_volumes: &[PpcVfsVolumeRecord],
    vfs_files: &mut ProcessVfsFileRecords,
    next_file_ref_num: &mut i16,
    stdio_streams: &mut HashMap<u32, PpcStdioStreamRecord>,
    open_path: Option<(String, bool)>,
) -> PpcImportAction {
    let stream = if operation == PpcStdIoOperation::Printf {
        PPC_STDIO_IOB_ADDR + PPC_STDIO_FILE_SIZE
    } else {
        cpu.gpr[3]
    };
    match operation {
        PpcStdIoOperation::FileScanf => {
            let stream = cpu.gpr[3];
            let Some(record) = stdio_streams.get(&stream).filter(|record| !record.closed) else {
                return PpcImportAction::Return(u32::MAX);
            };
            if !record.readable {
                ppc_stdio_set_error(stream, stdio_streams);
                return PpcImportAction::Return(u32::MAX);
            }
            let position = record.position;
            let pushback = record.pushback;
            let data = if record.standard {
                &[][..]
            } else if let Some(file) = record.path.as_ref().and_then(|path| {
                vfs_files
                    .iter()
                    .find(|file| file.path.eq_ignore_ascii_case(path))
            }) {
                file.data.as_slice()
            } else {
                ppc_stdio_set_error(stream, stdio_streams);
                return PpcImportAction::Return(u32::MAX);
            };
            let data = &data[(position as usize).min(data.len())..];
            let input = if let Some(byte) = pushback {
                let mut input = Vec::with_capacity(data.len() + 1);
                input.push(byte);
                input.extend_from_slice(data);
                std::borrow::Cow::Owned(input)
            } else {
                std::borrow::Cow::Borrowed(data)
            };
            let format = ppc_std_c_string(memory, cpu.gpr[4], 4096);
            let result = dispatch_stdc::ppc_scan_formatted(cpu, memory, &input, &format);
            let prefix = usize::from(pushback.is_some() && result.consumed > 0);
            if let Some(record) = stdio_streams.get_mut(&stream) {
                if prefix != 0 {
                    record.pushback = None;
                }
                record.eof |= result.eof;
            }
            ppc_stdio_set_position(
                stream,
                position.saturating_add((result.consumed - prefix) as u32),
                stdio_streams,
                files,
            );
            PpcImportAction::Return(result.value)
        }
        PpcStdIoOperation::FileUngetChar => {
            let character = cpu.gpr[3];
            let Some(record) = stdio_streams
                .get_mut(&cpu.gpr[4])
                .filter(|record| !record.closed && record.readable)
            else {
                return PpcImportAction::Return(u32::MAX);
            };
            if character == u32::MAX || record.pushback.is_some() {
                return PpcImportAction::Return(u32::MAX);
            }
            record.pushback = Some(character as u8);
            record.eof = false;
            PpcImportAction::Return(u32::from(character as u8))
        }
        PpcStdIoOperation::FilePutChar => {
            let character = cpu.gpr[3] as u8;
            let stream = cpu.gpr[4];
            let Some(record) = stdio_streams.get(&stream).filter(|record| !record.closed) else {
                return PpcImportAction::Return(u32::MAX);
            };
            if !record.writable {
                ppc_stdio_set_error(stream, stdio_streams);
                return PpcImportAction::Return(u32::MAX);
            }
            if record.standard {
                if !ppc_stdio_write_standard(stream, &[character]) {
                    ppc_stdio_set_error(stream, stdio_streams);
                    return PpcImportAction::Return(u32::MAX);
                }
                return PpcImportAction::Return(u32::from(character));
            }
            let Some(file) = record
                .path
                .as_ref()
                .and_then(|path| ppc_vfs_file_mut(vfs_files, path))
            else {
                ppc_stdio_set_error(stream, stdio_streams);
                return PpcImportAction::Return(u32::MAX);
            };
            let position = if record.append {
                file.data.len()
            } else {
                record.position as usize
            };
            let Some(end) = position
                .checked_add(1)
                .filter(|end| *end <= u32::MAX as usize)
            else {
                ppc_stdio_set_error(stream, stdio_streams);
                return PpcImportAction::Return(u32::MAX);
            };
            file.data.with_mut(|data| {
                if end > data.len() {
                    data.resize(end, 0);
                }
                data[position] = character;
            });
            file.dirty = true;
            ppc_stdio_set_position(stream, end as u32, stdio_streams, files);
            PpcImportAction::Return(u32::from(character))
        }
        PpcStdIoOperation::FileOpen => {
            let mode = ppc_std_c_string(memory, cpu.gpr[4], 16);
            let Some(&mode_kind @ (b'r' | b'w' | b'a')) = mode.first() else {
                return PpcImportAction::Return(0);
            };
            let mode_flags = &mode[1..];
            if !mode_flags.iter().all(|byte| matches!(byte, b'+' | b'b')) {
                return PpcImportAction::Return(0);
            }
            let plus_mode = mode_flags.contains(&b'+');
            let readable = mode_kind == b'r' || plus_mode;
            let writable = mode_kind != b'r' || plus_mode;
            let creates_if_missing = matches!(mode_kind, b'w' | b'a');
            let append_mode = mode_kind == b'a';
            // The name was resolved as `open` resolves it: relative to the
            // default directory, never a search of the volume.
            let Some((requested_path, locked)) = open_path else {
                return PpcImportAction::Return(0);
            };
            if writable && locked {
                return PpcImportAction::Return(0);
            }
            let existing_path = ppc_vfs_file_or_resource_path(vfs_files, &[], &requested_path);
            let path = existing_path.or_else(|| creates_if_missing.then(|| requested_path.clone()));
            let Some(path) = path else {
                return PpcImportAction::Return(0);
            };
            let file = vfs_files
                .iter()
                .find(|file| file.path.eq_ignore_ascii_case(&path));
            let old_len = file.map_or(0, |file| file.data.len());
            let eof = if mode_kind == b'w' { 0 } else { old_len };
            let position = if append_mode {
                u32::try_from(eof).unwrap_or(u32::MAX)
            } else {
                0
            };
            let file_type = file.map_or(0, |file| file.file_type);
            let fcb = PpcFcbOpen::new(&path, false, writable, eof, file_type, vfs_directories, vfs_volumes);
            let previous_next_ref = *next_file_ref_num;
            let Ok(ref_num) = ppc_allocate_file_ref_num(
                memory,
                next_file_ref_num,
                |ref_num| files.iter().any(|file| file.ref_num == ref_num),
                &fcb,
            ) else {
                return PpcImportAction::Return(0);
            };
            let stream_ptr = if let Some(memory_manager) = process_memory_manager.as_deref_mut() {
                ppc_process_heap_alloc(
                    memory_manager,
                    memory,
                    heap_cursor,
                    PPC_STDIO_FILE_SIZE,
                    true,
                )
            } else {
                ppc_heap_alloc(memory, heap_cursor, heap_limit, PPC_STDIO_FILE_SIZE, true)
            };
            if stream_ptr == 0 {
                ppc_release_file_ref_num(memory, ref_num);
                *next_file_ref_num = previous_next_ref;
                return PpcImportAction::Return(0);
            }
            if vfs_files
                .iter()
                .all(|file| !file.path.eq_ignore_ascii_case(&path))
            {
                vfs_files.push(PpcVfsFileRecord {
                    path: path.clone(),
                    data: Vec::new().into(),
                    creator: 0,
                    file_type: 0,
                    finder_flags: 0,
                    dirty: true,
                });
            }
            if mode_kind == b'w' {
                if let Some(file) = ppc_vfs_file_mut(vfs_files, &path) {
                    file.data.with_mut(Vec::clear);
                    file.dirty = true;
                }
            }
            files.push(PpcFileRecord {
                ref_num,
                path: path.clone(),
                position,
            });
            if writable {
                writable_refnums.insert(ref_num as u16);
            }
            stdio_streams.insert(
                stream_ptr,
                PpcStdioStreamRecord {
                    pushback: None,
                    ref_num: Some(ref_num),
                    path: Some(path),
                    position,
                    standard: false,
                    readable,
                    writable,
                    append: append_mode,
                    closed: false,
                    eof: false,
                    error: false,
                },
            );
            PpcImportAction::Return(stream_ptr)
        }
        PpcStdIoOperation::FileClose => {
            let Some(record) = stdio_streams.get_mut(&stream) else {
                return PpcImportAction::Return(u32::MAX);
            };
            if record.closed {
                return PpcImportAction::Return(u32::MAX);
            }
            record.closed = true;
            if !record.standard {
                if let Some(ref_num) = record.ref_num {
                    ppc_close_access_path(memory, files, ref_num);
                    writable_refnums.remove(&(ref_num as u16));
                }
            }
            PpcImportAction::Return(0)
        }
        PpcStdIoOperation::FileRead | PpcStdIoOperation::FileWrite => {
            let destination = cpu.gpr[3];
            let element_size = cpu.gpr[4];
            let element_count = cpu.gpr[5];
            let stream = cpu.gpr[6];
            if element_size == 0 || element_count == 0 {
                return PpcImportAction::Return(0);
            }
            let Some(total) = element_size.checked_mul(element_count) else {
                return PpcImportAction::Return(0);
            };
            let Some(record) = stdio_streams.get(&stream).filter(|record| !record.closed) else {
                return PpcImportAction::Return(0);
            };
            let permitted = if operation == PpcStdIoOperation::FileRead {
                record.readable
            } else {
                record.writable
            };
            if !permitted {
                ppc_stdio_set_error(stream, stdio_streams);
                return PpcImportAction::Return(0);
            }
            let Some((standard, _ref_num, position, path, data_len)) =
                ppc_stdio_stream_info(stream, stdio_streams, vfs_files)
            else {
                return PpcImportAction::Return(0);
            };
            if standard && operation == PpcStdIoOperation::FileWrite {
                if !ppc_memory_can_read_bytes(memory, destination, total) {
                    ppc_stdio_set_error(stream, stdio_streams);
                    return PpcImportAction::Return(0);
                }
                let bytes = ppc_memory_read_bytes(memory, destination, total).unwrap_or_default();
                if !ppc_stdio_write_standard(stream, &bytes) {
                    ppc_stdio_set_error(stream, stdio_streams);
                    return PpcImportAction::Return(0);
                }
                return PpcImportAction::Return(element_count);
            }
            if operation == PpcStdIoOperation::FileRead {
                let start = usize::try_from(position)
                    .unwrap_or(usize::MAX)
                    .min(data_len);
                let requested = usize::try_from(total).unwrap_or(usize::MAX);
                let pushback = stdio_streams
                    .get(&stream)
                    .and_then(|record| record.pushback);
                let prefix = usize::from(pushback.is_some());
                let source_len = (requested - prefix).min(data_len.saturating_sub(start));
                let read_len = prefix + source_len;
                if read_len > 0
                    && !ppc_memory_can_write_bytes(
                        memory,
                        destination,
                        u32::try_from(read_len).unwrap_or(u32::MAX),
                    )
                {
                    return PpcImportAction::Return(0);
                }
                let data = path
                    .and_then(|path| {
                        vfs_files
                            .iter()
                            .find(|record| record.path.eq_ignore_ascii_case(path))
                            .map(|record| record.data.as_slice())
                    })
                    .unwrap_or(&[]);
                if let Some(byte) = pushback {
                    let _ = memory.write_u8(destination, byte);
                }
                if source_len > 0 {
                    let _ = memory.write_bytes(
                        destination + prefix as u32,
                        &data[start..start + source_len],
                    );
                }
                if let Some(record) = stdio_streams.get_mut(&stream) {
                    record.pushback = None;
                }
                let new_position = position.saturating_add(source_len as u32);
                ppc_stdio_set_position(stream, new_position, stdio_streams, files);
                if read_len < requested {
                    if let Some(record) = stdio_streams.get_mut(&stream) {
                        record.eof = true;
                    }
                }
                PpcImportAction::Return(
                    u32::try_from(read_len / element_size as usize).unwrap_or(0),
                )
            } else {
                if !ppc_memory_can_read_bytes(memory, destination, total) {
                    return PpcImportAction::Return(0);
                }
                let bytes = ppc_memory_read_bytes(memory, destination, total).unwrap_or_default();
                let Some(path) = stdio_streams
                    .get(&stream)
                    .and_then(|record| record.path.clone())
                else {
                    return PpcImportAction::Return(0);
                };
                let Some(file) = ppc_vfs_file_mut(vfs_files, &path) else {
                    return PpcImportAction::Return(0);
                };
                let position = if stdio_streams
                    .get(&stream)
                    .is_some_and(|record| record.append)
                {
                    u32::try_from(file.data.len()).unwrap_or(u32::MAX)
                } else {
                    position
                };
                let start = usize::try_from(position).unwrap_or(usize::MAX);
                let end = start.saturating_add(bytes.len());
                file.data.with_mut(|data| {
                    if start > data.len() {
                        data.resize(start, 0);
                    }
                    if end > data.len() {
                        data.resize(end, 0);
                    }
                    data[start..end].copy_from_slice(&bytes);
                });
                file.dirty = true;
                let new_position = u32::try_from(end).unwrap_or(u32::MAX);
                ppc_stdio_set_position(stream, new_position, stdio_streams, files);
                PpcImportAction::Return(element_count)
            }
        }
        PpcStdIoOperation::FileRewind => {
            if let Some(record) = stdio_streams
                .get_mut(&stream)
                .filter(|record| !record.closed)
            {
                record.error = false;
                if !record.standard {
                    record.eof = false;
                    record.pushback = None;
                    ppc_stdio_set_position(stream, 0, stdio_streams, files);
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcStdIoOperation::FileSeek => {
            let offset = cpu.gpr[4] as i32 as i64;
            let whence = cpu.gpr[5];
            let Some((standard, _ref_num, position, _path, data_len)) =
                ppc_stdio_stream_info(stream, stdio_streams, vfs_files)
            else {
                return PpcImportAction::Return(u32::MAX);
            };
            if standard {
                return PpcImportAction::Return(u32::MAX);
            }
            let base = match whence {
                0 => 0,
                1 => {
                    i64::from(position)
                        - i64::from(
                            stdio_streams
                                .get(&stream)
                                .is_some_and(|record| record.pushback.is_some()),
                        )
                }
                2 => i64::try_from(data_len).unwrap_or(i64::MAX),
                _ => return PpcImportAction::Return(u32::MAX),
            };
            let Some(new_position) = base.checked_add(offset).filter(|p| *p >= 0) else {
                return PpcImportAction::Return(u32::MAX);
            };
            let Ok(new_position) = u32::try_from(new_position) else {
                return PpcImportAction::Return(u32::MAX);
            };
            ppc_stdio_set_position(stream, new_position, stdio_streams, files);
            if let Some(record) = stdio_streams.get_mut(&stream) {
                record.eof = false;
                record.pushback = None;
            }
            PpcImportAction::Return(0)
        }
        PpcStdIoOperation::FileTell => {
            let Some(record) = stdio_streams.get(&stream).filter(|record| !record.closed) else {
                return PpcImportAction::Return(u32::MAX);
            };
            PpcImportAction::Return(
                record
                    .position
                    .saturating_sub(u32::from(record.pushback.is_some())),
            )
        }
        PpcStdIoOperation::FileBuffer => {
            let Some(record) = stdio_streams.get(&stream).filter(|record| !record.closed) else {
                return PpcImportAction::Return(u32::MAX);
            };
            if !record.readable {
                ppc_stdio_set_error(stream, stdio_streams);
                return PpcImportAction::Return(u32::MAX);
            }
            if let Some(byte) = stdio_streams
                .get_mut(&stream)
                .and_then(|record| record.pushback.take())
            {
                return PpcImportAction::Return(u32::from(byte));
            }
            let Some((_standard, _ref_num, position, path, _data_len)) =
                ppc_stdio_stream_info(stream, stdio_streams, vfs_files)
            else {
                return PpcImportAction::Return(u32::MAX);
            };
            let byte = path
                .and_then(|path| {
                    vfs_files
                        .iter()
                        .find(|record| record.path.eq_ignore_ascii_case(path))
                })
                .and_then(|record| record.data.get(usize::try_from(position).ok()?))
                .copied();
            let Some(byte) = byte else {
                if let Some(record) = stdio_streams.get_mut(&stream) {
                    record.eof = true;
                }
                return PpcImportAction::Return(u32::MAX);
            };
            let new_position = position.saturating_add(1);
            ppc_stdio_set_position(stream, new_position, stdio_streams, files);
            PpcImportAction::Return(u32::from(byte))
        }
        PpcStdIoOperation::FilePrintf | PpcStdIoOperation::Printf => {
            let Some(record) = stdio_streams.get(&stream).filter(|record| !record.closed) else {
                return PpcImportAction::Return(u32::MAX);
            };
            if !record.writable {
                ppc_stdio_set_error(stream, stdio_streams);
                return PpcImportAction::Return(u32::MAX);
            }
            let printf = operation == PpcStdIoOperation::Printf;
            // Classic PPC uses eight argument words in r3-r10; subsequent
            // words follow the 24-byte linkage area and 32-byte save area.
            let named_words = if printf { 1usize } else { 2usize };
            let bytes = ppc_std_format_bytes(
                memory,
                cpu.gpr[if printf { 3 } else { 4 }],
                |memory, index| {
                    let slot = named_words + index;
                    if slot < 8 {
                        cpu.gpr[3 + slot]
                    } else {
                        cpu.gpr[1]
                            .checked_add(24 + slot as u32 * 4)
                            .and_then(|address| memory.read_u32_be(address))
                            .unwrap_or(0)
                    }
                },
            );
            let length = bytes.len() as u32;
            let Some((standard, _ref_num, position, _path, _data_len)) =
                ppc_stdio_stream_info(stream, stdio_streams, vfs_files)
            else {
                return PpcImportAction::Return(u32::MAX);
            };
            if standard {
                if !ppc_stdio_write_standard(stream, &bytes) {
                    ppc_stdio_set_error(stream, stdio_streams);
                    return PpcImportAction::Return(u32::MAX);
                }
                return PpcImportAction::Return(length);
            }
            let Some(path) = stdio_streams
                .get(&stream)
                .and_then(|record| record.path.clone())
            else {
                return PpcImportAction::Return(u32::MAX);
            };
            let Some(file) = ppc_vfs_file_mut(vfs_files, &path) else {
                ppc_stdio_set_error(stream, stdio_streams);
                return PpcImportAction::Return(u32::MAX);
            };
            let position = if stdio_streams
                .get(&stream)
                .is_some_and(|record| record.append)
            {
                u32::try_from(file.data.len()).unwrap_or(u32::MAX)
            } else {
                position
            };
            let start = usize::try_from(position).unwrap_or(usize::MAX);
            let end = start.saturating_add(bytes.len());
            file.data.with_mut(|data| {
                if start > data.len() {
                    data.resize(start, 0);
                }
                if end > data.len() {
                    data.resize(end, 0);
                }
                data[start..end].copy_from_slice(&bytes);
            });
            file.dirty = true;
            let new_position = u32::try_from(end).unwrap_or(u32::MAX);
            ppc_stdio_set_position(stream, new_position, stdio_streams, files);
            PpcImportAction::Return(length)
        }
        PpcStdIoOperation::FileFlush => {
            if stdio_streams
                .get(&stream)
                .filter(|record| !record.closed)
                .is_none()
            {
                return PpcImportAction::Return(u32::MAX);
            }
            PpcImportAction::Return(0)
        }
        PpcStdIoOperation::FileEof => {
            let Some(record) = stdio_streams.get(&stream).filter(|record| !record.closed) else {
                return PpcImportAction::Return(u32::MAX);
            };
            PpcImportAction::Return(u32::from(record.eof))
        }
        PpcStdIoOperation::FileError => {
            let Some(record) = stdio_streams.get(&stream).filter(|record| !record.closed) else {
                return PpcImportAction::Return(u32::MAX);
            };
            PpcImportAction::Return(u32::from(record.error))
        }
        PpcStdIoOperation::ClearErr => {
            let Some(record) = stdio_streams
                .get_mut(&stream)
                .filter(|record| !record.closed)
            else {
                return PpcImportAction::Return(u32::MAX);
            };
            record.eof = false;
            record.error = false;
            PpcImportAction::ReturnPreserve
        }
        PpcStdIoOperation::IoBuffer => PpcImportAction::Return(PPC_STDIO_IOB_ADDR),
    }
}

fn ppc_stdio_write_standard(stream: u32, bytes: &[u8]) -> bool {
    use std::io::Write;
    if stream == PPC_STDIO_IOB_ADDR + PPC_STDIO_FILE_SIZE {
        std::io::stdout().lock().write_all(bytes).is_ok()
    } else if stream == PPC_STDIO_IOB_ADDR + 2 * PPC_STDIO_FILE_SIZE {
        std::io::stderr().lock().write_all(bytes).is_ok()
    } else {
        false
    }
}
