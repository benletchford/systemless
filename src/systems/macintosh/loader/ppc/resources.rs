//! PowerPC Resource Manager support, resource loading, typed lookups, attributes,
//! modification, and resource fork serialization.

use super::*;
use crate::managers::resource::{serialize_resource_fork_with_attrs, ResourceForkEntry};
use std::collections::{BTreeSet, HashSet};

pub(crate) const PPC_ICON_SUITE_MAGIC: u32 = u32::from_be_bytes(*b"ISUT");

#[cfg(test)]
pub(crate) fn ppc_icon_suite_entries(
    memory: &mut PpcSectionMem,
    icon_suite: u32,
) -> Option<Vec<(u32, u32)>> {
    let suite = memory.read_u32_be(icon_suite).filter(|ptr| *ptr != 0)?;
    if memory.read_u32_be(suite)? != PPC_ICON_SUITE_MAGIC {
        return None;
    }
    let count = usize::from(memory.read_u16_be(suite + 8)?).min(64);
    let mut entries = Vec::with_capacity(count);
    for index in 0..count {
        let entry = suite.checked_add(10 + u32::try_from(index).ok()?.checked_mul(8)?)?;
        entries.push((memory.read_u32_be(entry)?, memory.read_u32_be(entry + 4)?));
    }
    Some(entries)
}

/// The member handles of an icon suite built by GetIconSuite, or None when
/// `suite` is not such a suite.
pub(crate) fn ppc_icon_suite_member_handles(
    memory: &mut PpcSectionMem,
    suite: u32,
) -> Option<Vec<u32>> {
    let suite_ptr = memory.read_u32_be(suite).filter(|ptr| *ptr != 0)?;
    if memory.read_u32_be(suite_ptr)? != PPC_ICON_SUITE_MAGIC {
        return None;
    }
    let count = u32::from(memory.read_u16_be(suite_ptr + 8)?).min(64);
    (0..count)
        .map(|index| memory.read_u32_be(suite_ptr + 10 + index * 8 + 4))
        .collect()
}

pub(crate) fn ppc_guest_resource_refnum(memory: &mut PpcSectionMem, refnum: i16) -> i16 {
    if refnum == 0 {
        memory
            .read_u16_be(crate::memory::globals::addr::CUR_APREF_NUM)
            .unwrap_or(0) as i16
    } else {
        refnum
    }
}

pub(crate) fn ppc_internal_resource_refnum(memory: &mut PpcSectionMem, refnum: i16) -> i16 {
    if refnum == 0 {
        return memory.read_u16_be(crate::memory::globals::addr::SYS_MAP).unwrap_or(0) as i16;
    }
    let app_ref = memory
        .read_u16_be(crate::memory::globals::addr::CUR_APREF_NUM)
        .unwrap_or(0) as i16;
    if app_ref != 0 && refnum == app_ref {
        0
    } else {
        refnum
    }
}

pub(crate) fn ppc_set_current_resource_refnum(
    memory: &mut PpcSectionMem,
    current_resource_refnum: &mut i16,
    refnum: i16,
) {
    *current_resource_refnum = refnum;
    let guest_refnum = ppc_guest_resource_refnum(memory, refnum);
    let _ = memory.write_u16_be(PPC_CUR_RES_FILE_ADDR, guest_refnum as u16);
}

pub(crate) fn ppc_serialized_resource_fork(
    file: &PpcVfsResourceFileRecord,
    vfs_resources: &[PpcVfsResourceRecord],
) -> Option<Vec<u8>> {
    if let Some(raw_data) = file.raw_data.as_ref() {
        return Some(raw_data.to_vec());
    }
    let entries = vfs_resources
        .iter()
        .filter(|resource| resource.path.eq_ignore_ascii_case(&file.path))
        .map(|resource| {
            let (data, attrs) = match (&resource.raw_data, resource.raw_attrs) {
                (Some(raw_data), Some(raw_attrs)) => (raw_data.to_vec(), raw_attrs),
                _ => (resource.data.to_vec(), resource.attrs),
            };
            ResourceForkEntry {
                res_type: resource.res_type.to_be_bytes(),
                id: resource.res_id,
                name: resource.name.clone(),
                data,
                attrs: (attrs & 0x00ff) as u8,
            }
        })
        .collect::<Vec<_>>();
    serialize_resource_fork_with_attrs(&entries, file.map_attrs)
}

pub(crate) fn ppc_publish_resource_fork_bytes(
    vfs_resource_files: &mut ProcessVfsResourceFileRecords,
    vfs_resources: &[PpcVfsResourceRecord],
    dirty_only: bool,
) {
    let indices = vfs_resource_files
        .iter()
        .enumerate()
        .filter_map(|(index, file)| {
            (!file.path.is_empty() && (!dirty_only || file.dirty)).then_some(index)
        })
        .collect::<Vec<_>>();
    for index in indices {
        let Some(data) = ppc_serialized_resource_fork(&vfs_resource_files[index], vfs_resources)
        else {
            continue;
        };
        let path = vfs_resource_files[index].path.clone();
        vfs_resource_files[index].resource_len = u32::try_from(data.len()).unwrap_or(u32::MAX);
        vfs_resource_files.update_fork(&path, &data);
    }
}

fn ppc_resource_name_eq(left: &[u8], right: &[u8]) -> bool {
    left.len() == right.len()
        && left.iter().zip(right).all(|(left, right)| {
            if left.is_ascii() && right.is_ascii() {
                left.eq_ignore_ascii_case(right)
            } else {
                left == right
            }
        })
}

const SYSTEM_WCTB_PATH: &str = "__system__/wctb";
const SYSTEM_FOND_PATH: &str = "__system__/FOND";
const FOND_RESOURCE_TYPE: u32 = u32::from_be_bytes(*b"FOND");

pub(crate) fn ppc_system_resource_refnum(memory: &mut PpcSectionMem) -> i16 {
    memory
        .read_u16_be(crate::memory::globals::addr::SYS_MAP)
        .unwrap_or(0) as i16
}

/// One entry of a by-index resource listing.
enum PpcListedResource {
    Record(usize),
    /// A built-in font family, which has no record until it is first fetched.
    SystemFontFamily(i16, &'static str),
}

/// Whether a listing reaches the System file: always when it covers every
/// open file, and for the one-file routines only when that file is current.
fn ppc_listing_reaches_system_file(
    current_resource_refnum: i16,
    current_only: bool,
    system_refnum: i16,
) -> bool {
    !current_only || (system_refnum != 0 && current_resource_refnum == system_refnum)
}

/// The resources of one type that CountResources counts and GetIndResource
/// indexes, or their one-file forms. Built-in font families follow the
/// resources of open files, as the System file is the last one searched, and
/// a family whose ID an open file already supplies is left out.
fn ppc_listed_resources(
    vfs_resources: &[PpcVfsResourceRecord],
    res_type: u32,
    current_resource_refnum: i16,
    current_only: bool,
    system_refnum: i16,
) -> Vec<PpcListedResource> {
    let mut supplied_fond_ids = HashSet::new();
    let mut listed = Vec::new();
    for (index, record) in vfs_resources.iter().enumerate() {
        if record.res_type != res_type
            || record.path == SYSTEM_FOND_PATH
            || record.ref_num == PPC_CLOSED_RESOURCE_REF_NUM
            || (current_only && record.ref_num != current_resource_refnum)
        {
            continue;
        }
        supplied_fond_ids.insert(record.res_id);
        listed.push(PpcListedResource::Record(index));
    }
    if res_type == FOND_RESOURCE_TYPE
        && ppc_listing_reaches_system_file(current_resource_refnum, current_only, system_refnum)
    {
        listed.extend(
            crate::quickdraw::fonts::system_font_families()
                .filter(|(id, _)| !supplied_fond_ids.contains(id))
                .map(|(id, name)| PpcListedResource::SystemFontFamily(id, name)),
        );
    }
    listed
}

fn ppc_system_fond_record(font_id: i16, font_name: &str) -> PpcVfsResourceRecord {
    PpcVfsResourceRecord {
        ref_num: 0,
        path: SYSTEM_FOND_PATH.to_string(),
        res_type: FOND_RESOURCE_TYPE,
        res_id: font_id,
        name: crate::mac_roman::encode_mac_roman_lossy(font_name),
        data: super::dispatch_resources::ppc_synthetic_fond_bytes(font_id).into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    }
}

/// Whether a record stands for a resource of the System file, which is
/// searched last and never belongs to the application's file.
fn ppc_is_system_file_record(record: &PpcVfsResourceRecord) -> bool {
    matches!(record.path.as_str(), SYSTEM_WCTB_PATH | SYSTEM_FOND_PATH)
}

/// The record of a built-in font family, created when it is first fetched.
fn ppc_system_fond_index(
    vfs_resources: &mut ProcessVfsResourceRecords,
    font_id: i16,
    font_name: &str,
) -> usize {
    let existing = vfs_resources.iter().position(|record| {
        record.path == SYSTEM_FOND_PATH
            && record.res_type == FOND_RESOURCE_TYPE
            && record.res_id == font_id
    });
    existing.unwrap_or_else(|| {
        vfs_resources.push(ppc_system_fond_record(font_id, font_name));
        vfs_resources.len() - 1
    })
}

pub(crate) fn ppc_get_resource(
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &mut ProcessVfsResourceRecords,
    current_resource_refnum: i16,
    current_only: bool,
    load_data: bool,
    last_resource_error: &mut i16,
) -> u32 {
    let res_type = cpu.gpr[3];
    let res_id = cpu.gpr[4] as u16 as i16;
    let mut found = ppc_vfs_resource_index_cached(
        vfs_resources,
        current_resource_refnum,
        res_type,
        res_id,
        current_only,
    );
    if found.is_none()
        && current_only
        && res_type == FOND_RESOURCE_TYPE
        && ppc_listing_reaches_system_file(
            current_resource_refnum,
            current_only,
            ppc_system_resource_refnum(memory),
        )
    {
        found = crate::quickdraw::fonts::system_font_families()
            .find(|(id, _)| *id == res_id)
            .map(|(id, font_name)| ppc_system_fond_index(vfs_resources, id, font_name));
    }
    let index = match found {
        Some(index) => index,
        None => {
            let mut name = Vec::new();
            let system_resource = if current_only {
                None
            } else {
                match (res_type.to_be_bytes(), res_id) {
                    ([b'S', b'T', b'R', b' '], _) => TrapDispatcher::system_str_default_body(res_id)
                        .map(|body| ("__system__/STR ", body.to_vec())),
                    ([b'i', b't', b'l', b'0'], 0) => {
                        // Roman numeric format, Inside Macintosh: Text (1993), B-22–B-24.
                        Some(("__system__/itl0", vec![
                            b'.', b',', b';', b'$', 0, 0, 0xF0, 0, 0, b'/', 0xFF,
                            0x60, b' ', b'A', b'M', 0, b' ', b'P', b'M', 0, b':',
                            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                        ]))
                    }
                    ([b'w', b'c', b't', b'b'], 0) => {
                        Some((SYSTEM_WCTB_PATH, TrapDispatcher::system_wctb_default_body()))
                    }
                    ([b'K', b'C', b'H', b'R'], 0) => {
                        // The System file's U.S. keyboard layout. Games load it
                        // with GetResource and pass it to KeyTranslate
                        // (Inside Macintosh: Text (1993), pp. C-18--C-20); the
                        // same table backs smKCHRCache and the 68k KCHR.
                        Some(("__system__/KCHR", crate::trap::dispatch::standard_us_kchr_bytes()))
                    }
                    ([b'F', b'O', b'N', b'D'], _) => {
                        // Built-in fonts have no resource file, but the real System's fonts have FONDs.
                        // applFont (1) is an alias for a real family and has no FOND of its own.
                        crate::quickdraw::fonts::system_font_families()
                            .find(|(id, _)| *id == res_id)
                            .map(|(_, font_name)| {
                                name = crate::mac_roman::encode_mac_roman_lossy(font_name);
                                (
                                    SYSTEM_FOND_PATH,
                                    super::dispatch_resources::ppc_synthetic_fond_bytes(res_id),
                                )
                            })
                    }
                    _ => None,
                }
            };
            if let Some((path, data)) = system_resource {
                vfs_resources.push(PpcVfsResourceRecord {
                    ref_num: 0,
                    path: path.to_string(),
                    res_type,
                    res_id,
                    name,
                    data: data.into(),
                    raw_data: None,
                    raw_attrs: None,
                    attrs: 0,
                    handle: 0,
                });
                vfs_resources.len() - 1
            } else {
                // Classic Resource Manager lookups can return NIL without reporting
                // an error. Mac OS 8 does so for missing IDs with both GetResource
                // and Get1Resource; callers must test the returned handle.
                *last_resource_error = PPC_NO_ERR;
                if ppc_hle_trace_enabled() {
                    eprintln!(
                        "[PPC-TRACE] {}Resource('{}', {}) current_ref={} -> NULL err={}",
                        if current_only { "Get1" } else { "Get" },
                        ppc_res_type_text(res_type),
                        res_id,
                        current_resource_refnum,
                        PPC_NO_ERR
                    );
                }
                return 0;
            }
        }
    };
    let handle = ppc_materialize_vfs_resource_handle_cached(
        process_memory_manager,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        vfs_resources,
        index,
        load_data,
        last_resource_error,
    );
    if ppc_hle_trace_enabled() {
        let record = &vfs_resources[index];
        eprintln!(
            "[PPC-TRACE] {}Resource('{}', {}) current_ref={} -> handle=${:08X} home_ref={} path=\"{}\" size={}",
            if current_only { "Get1" } else { "Get" },
            ppc_res_type_text(res_type),
            res_id,
            current_resource_refnum,
            record.handle,
            record.ref_num,
            record.path,
            record.data.len()
        );
    }
    handle
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_get_named_resource(
    cpu: &PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &mut ProcessVfsResourceRecords,
    current_resource_refnum: i16,
    current_only: bool,
    c_string: bool,
    load_data: bool,
    last_resource_error: &mut i16,
) -> u32 {
    let res_type = cpu.gpr[3];
    // Resources.h declares lowercase named-resource glue with const char*;
    // the uppercase entry points retain their Pascal-string contract.
    let name = if c_string {
        ppc_read_bounded_c_string(memory, cpu.gpr[4])
    } else {
        ppc_read_pstring_bytes(memory, cpu.gpr[4])
    };
    let Some(name) = name else {
        *last_resource_error = PPC_PARAM_ERR;
        return 0;
    };
    let current_match = vfs_resources.iter().position(|record| {
        record.ref_num == current_resource_refnum
            && record.path != SYSTEM_FOND_PATH
            && record.res_type == res_type
            && ppc_resource_name_eq(&record.name, &name)
    });
    let mut index = if current_only || current_match.is_some() {
        current_match
    } else {
        ppc_resource_chain_position(vfs_resources, current_resource_refnum, |record| {
            record.path != SYSTEM_FOND_PATH
                && record.res_type == res_type
                && ppc_resource_name_eq(&record.name, &name)
        })
    };
    if index.is_none()
        && res_type == FOND_RESOURCE_TYPE
        && ppc_listing_reaches_system_file(
            current_resource_refnum,
            current_only,
            ppc_system_resource_refnum(memory),
        )
    {
        index = crate::quickdraw::fonts::system_font_families()
            .find(|(_, font_name)| {
                ppc_resource_name_eq(&crate::mac_roman::encode_mac_roman_lossy(font_name), &name)
            })
            .map(|(id, font_name)| ppc_system_fond_index(vfs_resources, id, font_name));
    }
    let Some(index) = index else {
        let type_exists = res_type == FOND_RESOURCE_TYPE
            || vfs_resources.iter().any(|record| {
                record.res_type == res_type
                    && if current_only {
                        record.ref_num == current_resource_refnum
                    } else {
                        record.ref_num != PPC_CLOSED_RESOURCE_REF_NUM
                    }
            });
        // More Macintosh Toolbox (1993), pp. 1-77--1-78 documents noErr
        // for an absent type. A Mac OS 8.1 Get1NamedResource fixture
        // instead reports resNotFound even when the current map contains
        // another resource type.
        *last_resource_error = if current_only || type_exists {
            PPC_RES_NOT_FOUND_ERR
        } else {
            PPC_NO_ERR
        };
        return 0;
    };
    let handle = ppc_materialize_vfs_resource_handle_cached(
        process_memory_manager,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        vfs_resources,
        index,
        load_data,
        last_resource_error,
    );
    handle
}

pub(crate) fn ppc_get_ind_resource(
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &mut ProcessVfsResourceRecords,
    current_resource_refnum: i16,
    current_only: bool,
    load_data: bool,
    last_resource_error: &mut i16,
) -> u32 {
    let res_type = cpu.gpr[3];
    let requested_index = cpu.gpr[4] as u16 as usize;
    if requested_index == 0 {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    }
    let system_refnum = ppc_system_resource_refnum(memory);
    let listed = ppc_listed_resources(
        vfs_resources,
        res_type,
        current_resource_refnum,
        current_only,
        system_refnum,
    )
    .into_iter()
    .nth(requested_index - 1);
    let index = listed.map(|listed| match listed {
        PpcListedResource::Record(index) => index,
        PpcListedResource::SystemFontFamily(font_id, font_name) => {
            ppc_system_fond_index(vfs_resources, font_id, font_name)
        }
    });
    let Some(index) = index else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        if ppc_hle_trace_enabled() {
            eprintln!(
                "[PPC-TRACE] Get{}IndResource('{}', {}) current_ref={} -> NULL err={}",
                if current_only { "1" } else { "" },
                ppc_res_type_text(res_type),
                requested_index,
                current_resource_refnum,
                PPC_RES_NOT_FOUND_ERR
            );
        }
        return 0;
    };
    let handle = ppc_materialize_vfs_resource_handle_cached(
        process_memory_manager,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        vfs_resources,
        index,
        load_data,
        last_resource_error,
    );
    if ppc_hle_trace_enabled() {
        let record = &vfs_resources[index];
        eprintln!(
            "[PPC-TRACE] Get{}IndResource('{}', {}) lr=${:08X} current_ref={} -> handle=${:08X} id={} home_ref={} path=\"{}\" size={}",
            if current_only { "1" } else { "" },
            ppc_res_type_text(res_type),
            requested_index,
            cpu.lr,
            current_resource_refnum,
            handle,
            record.res_id,
            record.ref_num,
            record.path,
            record.data.len()
        );
    }
    handle
}

pub(crate) fn ppc_get_ind_string(
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &mut ProcessVfsResourceRecords,
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
) -> bool {
    let string_ptr = cpu.gpr[3];
    let str_list_id = cpu.gpr[4] as u16 as i16;
    let index = cpu.gpr[5] as u16 as usize;
    let res_type = u32::from_be_bytes(*b"STR#");
    let Some(resource_index) = ppc_vfs_resource_index_cached(
        vfs_resources,
        current_resource_refnum,
        res_type,
        str_list_id,
        false,
    ) else {
        return ppc_write_empty_pstring(memory, string_ptr);
    };
    let handle = ppc_materialize_vfs_resource_handle_cached(
        process_memory_manager,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        vfs_resources,
        resource_index,
        true,
        last_resource_error,
    );
    if handle == 0 {
        return ppc_write_empty_pstring(memory, string_ptr);
    }
    let string = ppc_str_list_item(&vfs_resources[resource_index].data, index).unwrap_or_default();
    if !ppc_optional_pstring_output_can_write(memory, string_ptr, &string) {
        *last_resource_error = PPC_PARAM_ERR;
        return false;
    }
    ppc_write_pstring_bytes(memory, string_ptr, &string)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_materialize_vfs_resource_handle_cached(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &mut ProcessVfsResourceRecords,
    index: usize,
    load_data: bool,
    last_resource_error: &mut i16,
) -> u32 {
    let mut new_handle = None;
    let handle = ppc_materialize_vfs_resource_record(
        process_memory_manager,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        &vfs_resources[index],
        &mut new_handle,
        load_data,
        last_resource_error,
    );
    if let Some(handle) = new_handle {
        vfs_resources.set_handle(index, handle);
    }
    handle
}

pub(crate) fn ppc_materialize_vfs_resource_handle(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &mut [PpcVfsResourceRecord],
    index: usize,
    load_data: bool,
    last_resource_error: &mut i16,
) -> u32 {
    let mut new_handle = None;
    let handle = ppc_materialize_vfs_resource_record(
        process_memory_manager,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        &vfs_resources[index],
        &mut new_handle,
        load_data,
        last_resource_error,
    );
    if let Some(handle) = new_handle {
        vfs_resources[index].handle = handle;
    }
    handle
}

#[allow(clippy::too_many_arguments)]
fn ppc_materialize_vfs_resource_record(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    _heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    record: &PpcVfsResourceRecord,
    new_handle: &mut Option<u32>,
    load_data: bool,
    last_resource_error: &mut i16,
) -> u32 {
    let existing = record.handle;
    let materialized = existing == 0 || (load_data && memory.read_u32_be(existing) == Some(0));
    let handle = if existing == 0 {
        // Inside Macintosh Volume I (1985), I-118 through I-120:
        // SetResLoad(FALSE) still returns a resource Handle, but its master
        // pointer remains NIL until LoadResource (or a later loading lookup).
        let data = load_data.then(|| record.data.clone());
        let handle = process_memory_manager.new_native_resource_handle(memory, data.as_deref());
        ppc_apply_process_native_resource_handle(
            process_memory_manager,
            memory,
            heap_cursor,
            last_mem_error,
            handles,
            handle,
        );
        if handle == 0 {
            *last_mem_error = PPC_MEM_FULL_ERR;
            *last_resource_error = PPC_RES_NOT_FOUND_ERR;
            return 0;
        }
        *new_handle = Some(handle);
        handle
    } else if load_data && memory.read_u32_be(existing) == Some(0) {
        let data = record.data.clone();
        let handle = existing;
        if process_memory_manager.native_allocation(handle).is_some() {
            let result = process_memory_manager.load_native_resource_handle(memory, handle, &data);
            ppc_apply_process_native_resource_handle(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                handle,
            );
            if result != PPC_NO_ERR {
                *last_resource_error = PPC_RES_NOT_FOUND_ERR;
                return 0;
            }
        } else {
            // Some callers publish a stable master pointer in an ordinary PEF
            // mapping. Keep that mapping authoritative while allocating its
            // resource data from the shared process heap.
            let size = u32::try_from(data.len()).unwrap_or(u32::MAX);
            let ptr =
                ppc_process_heap_alloc(process_memory_manager, memory, heap_cursor, size, false);
            if ptr == 0
                || data
                    .iter()
                    .copied()
                    .enumerate()
                    .any(|(offset, byte)| memory.write_u8(ptr + offset as u32, byte).is_none())
                || memory.write_u32_be(handle, ptr).is_none()
            {
                *last_mem_error = PPC_MEM_FULL_ERR;
                *last_resource_error = PPC_RES_NOT_FOUND_ERR;
                return 0;
            }
            process_memory_manager.publish_external_native_resource_handle(
                handle,
                ptr,
                *heap_cursor,
            );
        }
        handle
    } else {
        existing
    };
    if materialized {
        // Resource-map attributes initialize a newly loaded block. A lookup
        // of an already resident block must preserve HLock/HNoPurge changes;
        // SetResAttrs changes take effect on the next load, not each lookup.
        let attrs = record.attrs;
        process_memory_manager.set_process_handle_purgeable(handle, attrs & 0x20 != 0);
        if attrs & 0x10 != 0 {
            process_memory_manager.lock_process_handle(handle, false);
        } else {
            process_memory_manager.unlock_process_handle(handle);
        }
        process_memory_manager.set_process_handle_resource(handle, true);
    }
    *last_mem_error = PPC_NO_ERR;
    *last_resource_error = PPC_NO_ERR;
    handle
}

pub(crate) fn ppc_get_res_attrs(
    cpu: &mut PpcCpu,
    vfs_resources: &[PpcVfsResourceRecord],
    last_resource_error: &mut i16,
) -> i16 {
    let handle = cpu.gpr[3];
    let Some(record) = vfs_resources.iter().find(|record| record.handle == handle) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return PPC_RES_CHANGED_ATTR as i16;
    };
    *last_resource_error = PPC_NO_ERR;
    record.attrs as i16
}

pub(crate) fn ppc_set_res_attrs(
    cpu: &mut PpcCpu,
    vfs_resource_files: &mut [PpcVfsResourceFileRecord],
    vfs_resources: &mut [PpcVfsResourceRecord],
    last_resource_error: &mut i16,
) {
    let handle = cpu.gpr[3];
    let attrs = cpu.gpr[4] as u16;
    let Some(record) = vfs_resources
        .iter_mut()
        .find(|record| record.handle == handle)
    else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    record.attrs = attrs;
    ppc_drop_raw_resource_data(record);
    let path = record.path.clone();
    ppc_mark_resource_file_contents_dirty(vfs_resource_files, &path);
    *last_resource_error = PPC_NO_ERR;
}

pub(crate) fn ppc_get_res_info(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    vfs_resources: &[PpcVfsResourceRecord],
    last_resource_error: &mut i16,
    c_string: bool,
) {
    let handle = cpu.gpr[3];
    let id_ptr = cpu.gpr[4];
    let type_ptr = cpu.gpr[5];
    let name_ptr = cpu.gpr[6];
    let Some(record) = vfs_resources.iter().find(|record| record.handle == handle) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    if !ppc_optional_output_can_write(memory, id_ptr, 2)
        || !ppc_optional_output_can_write(memory, type_ptr, 4)
        || !ppc_optional_pstring_output_can_write(memory, name_ptr, &record.name)
    {
        *last_resource_error = PPC_PARAM_ERR;
        return;
    }
    if id_ptr != 0 {
        let _ = memory.write_u16_be(id_ptr, record.res_id as u16);
    }
    if type_ptr != 0 {
        let _ = memory.write_u32_be(type_ptr, record.res_type);
    }
    if name_ptr != 0 {
        if c_string {
            // C and Pascal outputs both need name.len().min(255) + 1 bytes.
            // All outputs have been validated before the first write above.
            let name = &record.name[..record.name.len().min(255)];
            let _ = memory.write_bytes(name_ptr, name);
            let _ = memory.write_u8(name_ptr + name.len() as u32, 0);
        } else {
            let _ = ppc_write_pstring_bytes(memory, name_ptr, &record.name);
        }
    }
    *last_resource_error = PPC_NO_ERR;
}

pub(crate) fn ppc_set_res_info(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    vfs_resource_files: &mut [PpcVfsResourceFileRecord],
    vfs_resources: &mut [PpcVfsResourceRecord],
    last_resource_error: &mut i16,
) {
    let handle = cpu.gpr[3];
    let new_id = cpu.gpr[4] as u16 as i16;
    let name_ptr = cpu.gpr[5];
    let Some(record) = vfs_resources
        .iter_mut()
        .find(|record| record.handle == handle)
    else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    if (record.attrs & PPC_RES_PROTECTED_ATTR) != 0 {
        *last_resource_error = PPC_RES_ATTR_ERR;
        return;
    }
    let Some(name) = ppc_resource_name(memory, name_ptr) else {
        *last_resource_error = PPC_PARAM_ERR;
        return;
    };
    record.res_id = new_id;
    if name_ptr != 0 {
        record.name = name;
    }
    ppc_drop_raw_resource_data(record);
    let path = record.path.clone();
    ppc_mark_resource_file_contents_dirty(vfs_resource_files, &path);
    *last_resource_error = PPC_NO_ERR;
}

pub(crate) fn ppc_home_res_file(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    vfs_resources: &[PpcVfsResourceRecord],
    last_resource_error: &mut i16,
) -> i16 {
    let handle = cpu.gpr[3];
    let Some(record) = vfs_resources.iter().find(|record| record.handle == handle) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return -1;
    };
    *last_resource_error = PPC_NO_ERR;
    if record.path == SYSTEM_FOND_PATH {
        ppc_system_resource_refnum(memory)
    } else {
        ppc_guest_resource_refnum(memory, record.ref_num)
    }
}

pub(crate) fn ppc_count_resources(
    cpu: &mut PpcCpu,
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    current_only: bool,
    system_refnum: i16,
    last_resource_error: &mut i16,
) -> i16 {
    let res_type = cpu.gpr[3];
    let count = ppc_listed_resources(
        vfs_resources,
        res_type,
        current_resource_refnum,
        current_only,
        system_refnum,
    )
    .len();
    *last_resource_error = PPC_NO_ERR;
    if ppc_hle_trace_enabled() {
        eprintln!(
            "[PPC-TRACE] Count{}Resources('{}') current_ref={} -> {}",
            if current_only { "1" } else { "" },
            ppc_res_type_text(res_type),
            current_resource_refnum,
            count
        );
    }
    i16::try_from(count).unwrap_or(i16::MAX)
}

/// The distinct types CountTypes counts and GetIndType indexes, or their
/// one-file forms, in ascending order. The built-in font families make 'FOND'
/// a type of the System file whether or not one has been fetched.
fn ppc_listed_resource_types(
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    current_only: bool,
    system_refnum: i16,
) -> BTreeSet<u32> {
    let mut types: BTreeSet<_> = vfs_resources
        .iter()
        .filter(|record| {
            record.path != SYSTEM_FOND_PATH
                && record.ref_num != PPC_CLOSED_RESOURCE_REF_NUM
                && (!current_only || record.ref_num == current_resource_refnum)
        })
        .map(|record| record.res_type)
        .collect();
    if ppc_listing_reaches_system_file(current_resource_refnum, current_only, system_refnum) {
        types.insert(FOND_RESOURCE_TYPE);
    }
    types
}

pub(crate) fn ppc_count_resource_types(
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    current_only: bool,
    system_refnum: i16,
    last_resource_error: &mut i16,
) -> i16 {
    // CountTypes / Count1Types count distinct types across the search chain
    // or in the current resource file, respectively.
    // Inside Macintosh: More Macintosh Toolbox 1993, 1-102
    let count = ppc_listed_resource_types(
        vfs_resources,
        current_resource_refnum,
        current_only,
        system_refnum,
    )
    .len();
    *last_resource_error = PPC_NO_ERR;
    i16::try_from(count).unwrap_or(i16::MAX)
}

pub(crate) fn ppc_get_ind_resource_type(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    current_only: bool,
    last_resource_error: &mut i16,
) {
    // GetIndType / Get1IndType return the indexed type through a ResType
    // pointer, or four NUL bytes when the 1-based index is out of range.
    // Inside Macintosh: More Macintosh Toolbox 1993, 1-103–1-104
    let output = cpu.gpr[3];
    let index = cpu.gpr[4] as u16 as usize;
    let system_refnum = ppc_system_resource_refnum(memory);
    let types = ppc_listed_resource_types(
        vfs_resources,
        current_resource_refnum,
        current_only,
        system_refnum,
    );
    let res_type = index
        .checked_sub(1)
        .and_then(|index| types.into_iter().nth(index))
        .unwrap_or(0);
    *last_resource_error = if memory.write_u32_be(output, res_type).is_some() {
        PPC_NO_ERR
    } else {
        PPC_PARAM_ERR
    };
}

pub(crate) fn ppc_unique_id(
    cpu: &mut PpcCpu,
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    current_only: bool,
    last_resource_error: &mut i16,
) -> i16 {
    let res_type = cpu.gpr[3];
    *last_resource_error = PPC_NO_ERR;
    for candidate in 128..=i16::MAX {
        if !vfs_resources.iter().any(|record| {
            record.res_type == res_type
                && record.res_id == candidate
                && (!current_only || record.ref_num == current_resource_refnum)
        }) {
            return candidate;
        }
    }
    i16::MAX
}

pub(crate) fn ppc_update_res_file(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    resource_files: &[PpcResourceFileRecord],
    vfs_resource_files: &mut [PpcVfsResourceFileRecord],
    vfs_resources: &mut [PpcVfsResourceRecord],
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
) {
    let ref_num = ppc_internal_resource_refnum(memory, cpu.gpr[3] as u16 as i16);
    let app_ref = memory
        .read_u16_be(crate::memory::globals::addr::CUR_APREF_NUM)
        .unwrap_or(0);
    let file_exists = if ref_num == 0 && app_ref != 0 {
        resource_files.iter().any(|file| file.ref_num == 0)
            || vfs_resources.iter().any(|record| record.ref_num == 0)
    } else {
        ref_num == 0
            || ref_num == current_resource_refnum
            || resource_files.iter().any(|file| file.ref_num == ref_num)
            || vfs_resources.iter().any(|record| record.ref_num == ref_num)
    };
    if !file_exists {
        *last_resource_error = PPC_RES_F_NOT_FOUND_ERR;
        return;
    }
    if resource_files
        .iter()
        .any(|file| file.ref_num == ref_num && file.writable == Some(false))
    {
        *last_resource_error = PPC_RES_ATTR_ERR;
        return;
    }
    for record in vfs_resources
        .iter_mut()
        .filter(|record| record.ref_num == ref_num)
    {
        if (record.attrs & PPC_RES_CHANGED_ATTR) != 0 {
            if let Some(data) = ppc_handle_bytes(memory, handles, record.handle) {
                record.data = data.into();
            }
            ppc_drop_raw_resource_data(record);
        }
        record.attrs &= !PPC_RES_CHANGED_ATTR;
    }
    if ref_num != 0 {
        if let Some(path) = resource_files
            .iter()
            .find(|file| file.ref_num == ref_num)
            .map(|file| file.path.clone())
            .or_else(|| {
                vfs_resources
                    .iter()
                    .find(|record| record.ref_num == ref_num)
                    .map(|record| record.path.clone())
            })
        {
            ppc_mark_resource_file_contents_dirty(vfs_resource_files, &path);
        }
    }
    *last_resource_error = PPC_NO_ERR;
}

/// Template bytes a routine that builds an object from a resource reads.
///
/// GetNewWindow, GetNewControl, GetNewDialog and Alert load their template as
/// a resource (Inside Macintosh Volume I, p. I-283), and GetResource returns
/// the existing handle for a resource that is already in memory (p. I-119). A
/// template the application loaded and edited in place, typically to centre
/// its rectangle on the screen, is therefore used as edited. An unloaded or
/// purged resource is read from its file.
pub(crate) fn ppc_vfs_resource_current_bytes(
    memory: &mut PpcSectionMem,
    resource: &PpcVfsResourceRecord,
) -> crate::managers::resource::ResourceBytes {
    (resource.handle != 0)
        .then(|| memory.read_u32_be(resource.handle))
        .flatten()
        .filter(|ptr| *ptr != 0)
        .and_then(|ptr| ppc_memory_read_bytes(memory, ptr, resource.data.len() as u32))
        .map(Into::into)
        .unwrap_or_else(|| resource.data.clone())
}

pub(crate) fn ppc_vfs_resource_index(
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    res_type: u32,
    res_id: i16,
    current_only: bool,
) -> Option<usize> {
    let matches_id = |record: &PpcVfsResourceRecord| {
        record.res_type == res_type && record.res_id == res_id
    };
    let current_match = vfs_resources.iter().position(|record| {
        record.ref_num == current_resource_refnum
            && !ppc_is_system_file_record(record)
            && matches_id(record)
    });
    if current_only || current_match.is_some() {
        return current_match;
    }
    ppc_resource_chain_position(vfs_resources, current_resource_refnum, |record| {
        !ppc_is_system_file_record(record) && matches_id(record)
    })
    .or_else(|| {
        // A cached System fallback cannot shadow an actual open resource or
        // become visible to Get1Resource through the application refnum alias.
        vfs_resources
            .iter()
            .position(|record| ppc_is_system_file_record(record) && matches_id(record))
    })
}

pub(crate) fn ppc_vfs_resource_index_cached(
    vfs_resources: &ProcessVfsResourceRecords,
    current_resource_refnum: i16,
    res_type: u32,
    res_id: i16,
    current_only: bool,
) -> Option<usize> {
    vfs_resources.with_type_id_candidates(res_type, res_id, |records, candidates| {
        let current_match = candidates.iter().copied().find(|&index| {
            let record = &records[index];
            record.ref_num == current_resource_refnum && !ppc_is_system_file_record(record)
        });
        if current_only || current_match.is_some() {
            return current_match;
        }
        let mut chain_match: Option<(usize, i16)> = None;
        let mut fallback_open: Option<usize> = None;
        let mut system_record: Option<usize> = None;
        for &index in candidates {
            let record = &records[index];
            if ppc_is_system_file_record(record) {
                system_record.get_or_insert(index);
                continue;
            }
            if record.ref_num == PPC_CLOSED_RESOURCE_REF_NUM {
                continue;
            }
            fallback_open.get_or_insert(index);
            if record.ref_num < current_resource_refnum
                && chain_match.is_none_or(|(_, ref_num)| record.ref_num > ref_num)
            {
                chain_match = Some((index, record.ref_num));
            }
        }
        chain_match
            .map(|(index, _)| index)
            .or(fallback_open)
            .or(system_record)
    })
}

fn ppc_resource_chain_position(
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    matches: impl Fn(&PpcVfsResourceRecord) -> bool,
) -> Option<usize> {
    // Refnums rise with open order, so the highest one below the current file is
    // the next file down the chain.
    let is_match = |record: &PpcVfsResourceRecord| {
        record.ref_num != PPC_CLOSED_RESOURCE_REF_NUM && matches(record)
    };
    let mut chain_match: Option<(usize, i16)> = None;
    for (index, record) in vfs_resources.iter().enumerate() {
        if is_match(record)
            && record.ref_num < current_resource_refnum
            && chain_match.is_none_or(|(_, ref_num)| record.ref_num > ref_num)
        {
            chain_match = Some((index, record.ref_num));
        }
    }
    // Unlike the real chain, files opened after the current one remain visible
    // as a fallback.
    chain_match
        .map(|(index, _)| index)
        .or_else(|| vfs_resources.iter().position(is_match))
}

fn ppc_write_empty_pstring(memory: &mut PpcSectionMem, addr: u32) -> bool {
    addr == 0 || memory.write_u8(addr, 0).is_some()
}

fn ppc_str_list_item(data: &[u8], index: usize) -> Option<Vec<u8>> {
    if index == 0 || data.len() < 2 {
        return None;
    }
    let count = u16::from_be_bytes([data[0], data[1]]) as usize;
    if index > count {
        return None;
    }
    let mut offset = 2usize;
    for item in 1..=count {
        let len = *data.get(offset)? as usize;
        offset += 1;
        let end = offset.checked_add(len)?;
        let bytes = data.get(offset..end)?;
        if item == index {
            return Some(bytes.to_vec());
        }
        offset = end;
    }
    None
}

pub(crate) fn ppc_add_resource(
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    resource_files: &[PpcResourceFileRecord],
    vfs_resource_files: &mut [PpcVfsResourceFileRecord],
    vfs_resources: &mut Vec<PpcVfsResourceRecord>,
    current_resource_refnum: i16,
) -> i16 {
    let handle = cpu.gpr[3];
    let res_type = cpu.gpr[4];
    let res_id = cpu.gpr[5] as u16 as i16;
    let name_ptr = cpu.gpr[6];
    if handle == 0 || vfs_resources.iter().any(|record| record.handle == handle) {
        return PPC_ADD_RES_FAILED;
    }
    let Some(data) = ppc_handle_bytes(memory, handles, handle) else {
        return PPC_ADD_RES_FAILED;
    };
    let Some(name) = ppc_resource_name(memory, name_ptr) else {
        return PPC_ADD_RES_FAILED;
    };
    let path = ppc_resource_file_path(resource_files, current_resource_refnum);
    let mut replaced_handles = Vec::new();
    vfs_resources.retain(|record| {
        let replaced = record.ref_num == current_resource_refnum
            && record.path != SYSTEM_FOND_PATH
            && record.res_type == res_type
            && record.res_id == res_id;
        if replaced {
            replaced_handles.push(record.handle);
        }
        !replaced
    });
    for replaced_handle in replaced_handles {
        process_memory_manager.set_process_handle_resource(replaced_handle, false);
    }
    vfs_resources.push(PpcVfsResourceRecord {
        ref_num: current_resource_refnum,
        path: path.clone(),
        res_type,
        res_id,
        name,
        data: data.into(),
        raw_data: None,
        raw_attrs: None,
        attrs: PPC_RES_CHANGED_ATTR,
        handle,
    });
    process_memory_manager.set_process_handle_resource(handle, true);
    ppc_mark_resource_file_contents_dirty(vfs_resource_files, &path);
    PPC_NO_ERR
}

pub(crate) fn ppc_changed_resource(
    cpu: &mut PpcCpu,
    vfs_resource_files: &mut [PpcVfsResourceFileRecord],
    vfs_resources: &mut [PpcVfsResourceRecord],
    last_resource_error: &mut i16,
) {
    let handle = cpu.gpr[3];
    let Some(record) = vfs_resources
        .iter_mut()
        .find(|record| record.handle == handle)
    else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    if (record.attrs & PPC_RES_PROTECTED_ATTR) != 0 {
        *last_resource_error = PPC_RES_ATTR_ERR;
        return;
    }
    record.attrs |= PPC_RES_CHANGED_ATTR;
    ppc_drop_raw_resource_data(record);
    let path = record.path.clone();
    ppc_mark_resource_file_contents_dirty(vfs_resource_files, &path);
    *last_resource_error = PPC_NO_ERR;
}

pub(crate) fn ppc_write_resource(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    vfs_resource_files: &mut [PpcVfsResourceFileRecord],
    vfs_resources: &mut [PpcVfsResourceRecord],
    last_resource_error: &mut i16,
) {
    let handle = cpu.gpr[3];
    let Some(index) = vfs_resources
        .iter()
        .position(|record| record.handle == handle)
    else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    let attrs = vfs_resources[index].attrs;
    if (attrs & PPC_RES_PROTECTED_ATTR) != 0 || (attrs & PPC_RES_CHANGED_ATTR) == 0 {
        *last_resource_error = PPC_NO_ERR;
        return;
    }
    let Some(data) = ppc_handle_bytes(memory, handles, handle) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    vfs_resources[index].data = data.into();
    vfs_resources[index].attrs &= !PPC_RES_CHANGED_ATTR;
    vfs_resources[index].raw_data = None;
    vfs_resources[index].raw_attrs = None;
    let path = vfs_resources[index].path.clone();
    ppc_mark_resource_file_contents_dirty(vfs_resource_files, &path);
    *last_resource_error = PPC_NO_ERR;
}

fn ppc_drop_raw_resource_data(record: &mut PpcVfsResourceRecord) {
    record.raw_data = None;
    record.raw_attrs = None;
}

pub(crate) fn ppc_remove_resource(
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    vfs_resource_files: &mut [PpcVfsResourceFileRecord],
    vfs_resources: &mut Vec<PpcVfsResourceRecord>,
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
) {
    let handle = cpu.gpr[3];
    let Some(index) = vfs_resources
        .iter()
        .position(|record| record.handle == handle)
    else {
        *last_resource_error = PPC_RMV_RES_FAILED;
        return;
    };
    let record = &vfs_resources[index];
    if record.ref_num != current_resource_refnum || (record.attrs & PPC_RES_PROTECTED_ATTR) != 0 {
        *last_resource_error = PPC_RMV_RES_FAILED;
        return;
    }
    let path = record.path.clone();
    vfs_resources.remove(index);
    process_memory_manager.set_process_handle_resource(handle, false);
    ppc_mark_resource_file_contents_dirty(vfs_resource_files, &path);
    *last_resource_error = PPC_NO_ERR;
}

pub(crate) fn ppc_release_resource(
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &mut ProcessVfsResourceRecords,
    last_resource_error: &mut i16,
) {
    let handle = cpu.gpr[3];
    let Some(index) = vfs_resources
        .iter()
        .position(|record| record.handle == handle)
    else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    if (vfs_resources[index].attrs & PPC_RES_CHANGED_ATTR) != 0 {
        *last_resource_error = PPC_NO_ERR;
        return;
    }
    // More Macintosh Toolbox Essentials (1993), pp. 1-22 and 1-107:
    // ReleaseResource frees the resource data and invalidates its handle so
    // the application heap can satisfy later allocations from that storage.
    if ppc_dispose_process_native_handle(
        process_memory_manager,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        handle,
    ) {
        vfs_resources.set_handle(index, 0);
        *last_resource_error = PPC_NO_ERR;
    } else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
    }
}

pub(crate) fn ppc_detach_resource(
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    vfs_resources: &mut ProcessVfsResourceRecords,
    last_resource_error: &mut i16,
) {
    let handle = cpu.gpr[3];
    let Some(index) = vfs_resources
        .iter()
        .position(|record| record.handle == handle)
    else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    if (vfs_resources[index].attrs & PPC_RES_CHANGED_ATTR) != 0 {
        *last_resource_error = PPC_NO_ERR;
        return;
    }
    vfs_resources.set_handle(index, 0);
    process_memory_manager.set_process_handle_resource(handle, false);
    *last_resource_error = PPC_NO_ERR;
}

pub(crate) fn ppc_mutate_partial_resource(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    vfs_resource_files: &mut [PpcVfsResourceFileRecord],
    vfs_resources: &mut [PpcVfsResourceRecord],
    last_resource_error: &mut i16,
    write: bool,
) {
    let handle = cpu.gpr[3];
    let Some(record) = vfs_resources.iter_mut().find(|record| {
        handle != 0 && record.handle == handle && record.ref_num != PPC_CLOSED_RESOURCE_REF_NUM
    }) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    if record.attrs & PPC_RES_PROTECTED_ATTR != 0 {
        *last_resource_error = PPC_RES_ATTR_ERR;
        return;
    }
    let offset = cpu.gpr[4] as i32;
    let count = if write { cpu.gpr[6] as i32 } else { 0 };
    let Some(end) = offset
        .checked_add(count)
        .filter(|_| offset >= 0 && count >= 0)
    else {
        *last_resource_error = PPC_INPUT_OUT_OF_BOUNDS_ERR;
        return;
    };
    if write && count == 0 {
        *last_resource_error = PPC_NO_ERR;
        return;
    }
    if write && count != 0 && !ppc_memory_can_read_bytes(memory, cpu.gpr[5], count as u32) {
        *last_resource_error = PPC_PARAM_ERR;
        return;
    }
    let Some(source) = (if write && count != 0 {
        ppc_memory_read_bytes(memory, cpu.gpr[5], count as u32)
    } else {
        Some(Vec::new())
    }) else {
        *last_resource_error = PPC_PARAM_ERR;
        return;
    };
    let size = end as usize;
    let old_size = record.data.len();
    let new_size = if write { old_size.max(size) } else { size };
    let mut data = Vec::new();
    if data.try_reserve_exact(new_size).is_err() {
        *last_resource_error = PPC_MEM_FULL_ERR;
        return;
    }
    data.extend_from_slice(&record.data[..old_size.min(new_size)]);
    data.resize(new_size, 0);
    if write {
        data[offset as usize..size].copy_from_slice(&source);
    }
    record.data = data.into();
    ppc_drop_raw_resource_data(record);
    ppc_mark_resource_file_contents_dirty(vfs_resource_files, &record.path);
    *last_resource_error = if write && size > old_size {
        PPC_WRITING_PAST_END_ERR
    } else if memory.read_u32_be(handle).unwrap_or(0) != 0 {
        PPC_RESOURCE_IN_MEMORY_ERR
    } else {
        PPC_NO_ERR
    };
}

pub(crate) fn ppc_read_partial_resource(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    vfs_resources: &[PpcVfsResourceRecord],
    last_resource_error: &mut i16,
) {
    let handle = cpu.gpr[3];
    let offset = cpu.gpr[4] as i32;
    let buffer = cpu.gpr[5];
    let count = cpu.gpr[6] as i32;
    let Some(record) = vfs_resources
        .iter()
        .find(|record| record.handle == handle && record.ref_num != PPC_CLOSED_RESOURCE_REF_NUM)
    else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    if offset < 0 || count < 0 {
        *last_resource_error = PPC_INPUT_OUT_OF_BOUNDS_ERR;
        return;
    }
    let Ok(start) = usize::try_from(offset) else {
        *last_resource_error = PPC_INPUT_OUT_OF_BOUNDS_ERR;
        return;
    };
    let Ok(count) = usize::try_from(count) else {
        *last_resource_error = PPC_INPUT_OUT_OF_BOUNDS_ERR;
        return;
    };
    let Some(end) = start.checked_add(count) else {
        *last_resource_error = PPC_INPUT_OUT_OF_BOUNDS_ERR;
        return;
    };
    let Some(bytes) = record.data.get(start..end) else {
        *last_resource_error = PPC_INPUT_OUT_OF_BOUNDS_ERR;
        return;
    };
    if !bytes.is_empty() && memory.write_bytes(buffer, bytes).is_none() {
        *last_resource_error = PPC_PARAM_ERR;
        return;
    }
    // More Macintosh Toolbox (1993), pp. 1-69--1-70: partial reads use
    // resource-fork backing even for an empty SetResLoad(FALSE) handle, and
    // still copy bytes while reporting resourceInMemory for a loaded handle.
    *last_resource_error = if memory.read_u32_be(handle).unwrap_or(0) == 0 {
        PPC_NO_ERR
    } else {
        PPC_RESOURCE_IN_MEMORY_ERR
    };
}

fn ppc_resource_name(memory: &mut PpcSectionMem, name_ptr: u32) -> Option<Vec<u8>> {
    if name_ptr == 0 {
        return Some(Vec::new());
    }
    let len = usize::from(memory.read_u8(name_ptr)?);
    let mut name = Vec::with_capacity(len);
    for offset in 0..u32::try_from(len).ok()? {
        name.push(memory.read_u8(name_ptr.checked_add(1 + offset)?)?);
    }
    Some(name)
}
