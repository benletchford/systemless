use super::*;

pub(super) struct PpcResourceDispatchContext<'a> {
    pub(super) binding: &'a PpcImportBinding,
    pub(super) cpu: &'a mut PpcCpu,
    pub(super) memory: &'a mut PpcSectionMem,
    pub(super) process_memory_manager: &'a mut ProcessNativeMemoryManager,
    pub(super) heap_cursor: &'a mut u32,
    pub(super) heap_limit: u32,
    pub(super) last_mem_error: &'a mut i16,
    pub(super) handles: &'a mut Vec<PpcHandleRecord>,
    pub(super) files: &'a mut Vec<PpcFileRecord>,
    pub(super) writable_refnums: &'a mut HashSet<u16>,
    pub(super) vfs_files: &'a mut ProcessVfsFileRecords,
    pub(super) resource_files: &'a mut Vec<PpcResourceFileRecord>,
    pub(super) vfs_resource_files: &'a mut ProcessVfsResourceFileRecords,
    pub(super) vfs_resources: &'a mut ProcessVfsResourceRecords,
    pub(super) current_resource_refnum: &'a mut i16,
    pub(super) resource_policy: &'a SharedProcessResourcePolicy,
    pub(super) last_resource_error: &'a mut i16,
}

pub(super) fn dispatch_resource_import(
    context: PpcResourceDispatchContext<'_>,
) -> Option<PpcImportAction> {
    let PpcResourceDispatchContext {
        binding,
        cpu,
        memory,
        process_memory_manager,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        files,
        writable_refnums,
        vfs_files,
        resource_files,
        vfs_resource_files,
        vfs_resources,
        current_resource_refnum,
        resource_policy,
        last_resource_error,
    } = context;

    // Read-only resource access may load and inspect resources, but cannot
    // mutate their map/data. Resolve handle-based calls to their owning file.
    let mutation_ref = match binding.dispatcher_target {
        PpcImportDispatcherTarget::AddResource => Some(*current_resource_refnum),
        PpcImportDispatcherTarget::ChangedResource
        | PpcImportDispatcherTarget::WriteResource
        | PpcImportDispatcherTarget::RemoveResource
        | PpcImportDispatcherTarget::SetResInfo => vfs_resources
            .iter()
            .find(|resource| resource.handle == cpu.gpr[3])
            .map(|resource| resource.ref_num),
        PpcImportDispatcherTarget::WritePartialResource
        | PpcImportDispatcherTarget::SetResourceSize => vfs_resources
            .iter()
            .find(|resource| {
                cpu.gpr[3] != 0
                    && resource.handle == cpu.gpr[3]
                    && resource.ref_num != PPC_CLOSED_RESOURCE_REF_NUM
            })
            .map(|resource| resource.ref_num),
        _ => None,
    };
    if mutation_ref.is_some_and(|reference| {
        resource_files
            .iter()
            .any(|file| file.ref_num == reference && file.writable == Some(false))
    }) {
        *last_resource_error = if matches!(
            binding.dispatcher_target,
            PpcImportDispatcherTarget::WritePartialResource
                | PpcImportDispatcherTarget::SetResourceSize
        ) {
            PPC_WR_PERM_ERR
        } else {
            PPC_RES_ATTR_ERR
        };
        return Some(PpcImportAction::ReturnPreserve);
    }

    match binding.dispatcher_target {
        PpcImportDispatcherTarget::SetResLoad => {
            // Inside Macintosh Volume I (1985), I-118: SetResLoad controls
            // whether subsequent Resource Manager lookups load resource data.
            let load = cpu.gpr[3] != 0;
            resource_policy.set_res_load(load);
            let _ =
                memory.write_u16_be(crate::memory::globals::addr::RES_LOAD, u16::from(load) << 8);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LMGetResLoad => {
            Some(PpcImportAction::Return(u32::from(resource_policy.res_load())))
        }
        PpcImportDispatcherTarget::LoadResource => {
            // Inside Macintosh Volume I (1985), I-120: LoadResource fills an
            // empty resource handle and reports resNotFound for other handles.
            let handle = cpu.gpr[3];
            if let Some(index) = vfs_resources
                .iter()
                .position(|resource| resource.handle == handle)
            {
                let _ = ppc_materialize_vfs_resource_handle_cached(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    vfs_resources,
                    index,
                    true,
                    last_resource_error,
                );
            } else {
                *last_resource_error = PPC_RES_NOT_FOUND_ERR;
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetResource => {
            if ppc_hle_trace_enabled() {
                eprintln!(
                    "[PPC-TRACE] GetResource type='{}' id={} current_refnum={}",
                    format_ppc_fourcc(cpu.gpr[3]),
                    cpu.gpr[4] as i16,
                    *current_resource_refnum
                );
            }
            let handle = ppc_get_resource(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                *current_resource_refnum,
                false,
                resource_policy.res_load(),
                last_resource_error,
            );
            Some(PpcImportAction::Return(handle))
        }
        PpcImportDispatcherTarget::Get1Resource => {
            if ppc_hle_trace_enabled() {
                eprintln!(
                    "[PPC-TRACE] Get1Resource type='{}' id={} current_refnum={}",
                    format_ppc_fourcc(cpu.gpr[3]),
                    cpu.gpr[4] as i16,
                    *current_resource_refnum
                );
            }
            Some(PpcImportAction::Return(ppc_get_resource(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                *current_resource_refnum,
                true,
                resource_policy.res_load(),
                last_resource_error,
            )))
        }
        PpcImportDispatcherTarget::GetNamedResource
        | PpcImportDispatcherTarget::Get1NamedResource
        | PpcImportDispatcherTarget::GetNamedResourceCString
        | PpcImportDispatcherTarget::Get1NamedResourceCString => {
            let current_only = matches!(
                binding.dispatcher_target,
                PpcImportDispatcherTarget::Get1NamedResource
                    | PpcImportDispatcherTarget::Get1NamedResourceCString
            );
            let c_string = matches!(
                binding.dispatcher_target,
                PpcImportDispatcherTarget::GetNamedResourceCString
                    | PpcImportDispatcherTarget::Get1NamedResourceCString
            );
            Some(PpcImportAction::Return(ppc_get_named_resource(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                *current_resource_refnum,
                current_only,
                c_string,
                resource_policy.res_load(),
                last_resource_error,
            )))
        }
        PpcImportDispatcherTarget::GetIndResource | PpcImportDispatcherTarget::Get1IndResource => {
            let current_only = matches!(
                binding.dispatcher_target,
                PpcImportDispatcherTarget::Get1IndResource
            );
            Some(PpcImportAction::Return(ppc_get_ind_resource(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                *current_resource_refnum,
                current_only,
                resource_policy.res_load(),
                last_resource_error,
            )))
        }
        PpcImportDispatcherTarget::CountResources | PpcImportDispatcherTarget::Count1Resources => {
            let current_only = matches!(
                binding.dispatcher_target,
                PpcImportDispatcherTarget::Count1Resources
            );
            let system_refnum = ppc_system_resource_refnum(memory);
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_count_resources(
                    cpu,
                    vfs_resources,
                    *current_resource_refnum,
                    current_only,
                    system_refnum,
                    last_resource_error,
                ),
            )))
        }
        PpcImportDispatcherTarget::CountTypes | PpcImportDispatcherTarget::Count1Types => {
            let current_only = matches!(
                binding.dispatcher_target,
                PpcImportDispatcherTarget::Count1Types
            );
            let system_refnum = ppc_system_resource_refnum(memory);
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_count_resource_types(
                    vfs_resources,
                    *current_resource_refnum,
                    current_only,
                    system_refnum,
                    last_resource_error,
                ),
            )))
        }
        PpcImportDispatcherTarget::GetIndType | PpcImportDispatcherTarget::Get1IndType => {
            let current_only = matches!(
                binding.dispatcher_target,
                PpcImportDispatcherTarget::Get1IndType
            );
            ppc_get_ind_resource_type(
                cpu,
                memory,
                vfs_resources,
                *current_resource_refnum,
                current_only,
                last_resource_error,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::UniqueID => {
            Some(PpcImportAction::Return(ppc_i16_result(ppc_unique_id(
                cpu,
                vfs_resources,
                *current_resource_refnum,
                false,
                last_resource_error,
            ))))
        }
        PpcImportDispatcherTarget::Unique1ID => {
            Some(PpcImportAction::Return(ppc_i16_result(ppc_unique_id(
                cpu,
                vfs_resources,
                *current_resource_refnum,
                true,
                last_resource_error,
            ))))
        }
        PpcImportDispatcherTarget::ReleaseResource => {
            ppc_release_resource(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                last_resource_error,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::DetachResource => {
            ppc_detach_resource(
                cpu,
                process_memory_manager,
                vfs_resources,
                last_resource_error,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetIndString | PpcImportDispatcherTarget::GetIndCString => {
            let string_ptr = cpu.gpr[3];
            let written = ppc_get_ind_string(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                *current_resource_refnum,
                last_resource_error,
            );
            // getindstring is the C glue for GetIndString: it converts the
            // returned string to C form in place.
            if written
                && string_ptr != 0
                && binding.dispatcher_target == PpcImportDispatcherTarget::GetIndCString
            {
                let _ = ppc_p2cstr_at(memory, string_ptr);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        // FUNCTION GetString (stringID: Integer): StringHandle;
        // Inside Macintosh: Text (1993), 5-49 (lines 15621-15642).
        // GetString is the Text Utilities wrapper around
        // GetResource('STR ', stringID), including its NIL-on-miss behavior.
        PpcImportDispatcherTarget::GetString => {
            let string_id = cpu.gpr[3];
            cpu.gpr[3] = u32::from_be_bytes(*b"STR ");
            cpu.gpr[4] = string_id;
            Some(PpcImportAction::Return(ppc_get_resource(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                *current_resource_refnum,
                false,
                resource_policy.res_load(),
                last_resource_error,
            )))
        }
        PpcImportDispatcherTarget::GetResAttrs => Some(PpcImportAction::Return(ppc_i16_result(
            ppc_get_res_attrs(cpu, vfs_resources, last_resource_error),
        ))),
        PpcImportDispatcherTarget::SetResAttrs => {
            ppc_set_res_attrs(cpu, vfs_resource_files, vfs_resources, last_resource_error);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetResInfo | PpcImportDispatcherTarget::GetResInfoCString => {
            let c_string = matches!(
                binding.dispatcher_target,
                PpcImportDispatcherTarget::GetResInfoCString
            );
            ppc_get_res_info(cpu, memory, vfs_resources, last_resource_error, c_string);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetResourceSizeOnDisk => {
            // More Macintosh Toolbox (1993), 1-105: this reports the exact
            // on-disk resource size even when SetResLoad left its handle empty.
            let size = vfs_resources
                .iter()
                .find(|resource| resource.handle == cpu.gpr[3])
                .and_then(|resource| i32::try_from(resource.data.len()).ok());
            if let Some(size) = size {
                *last_resource_error = PPC_NO_ERR;
                Some(PpcImportAction::Return(size as u32))
            } else {
                *last_resource_error = PPC_RES_NOT_FOUND_ERR;
                Some(PpcImportAction::Return(u32::MAX))
            }
        }
        PpcImportDispatcherTarget::SetResInfo => {
            ppc_set_res_info(
                cpu,
                memory,
                vfs_resource_files,
                vfs_resources,
                last_resource_error,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::HomeResFile => {
            let refnum = ppc_home_res_file(cpu, memory, vfs_resources, last_resource_error);
            Some(PpcImportAction::Return(ppc_i16_result(refnum)))
        }
        PpcImportDispatcherTarget::UpdateResFile => {
            ppc_update_res_file(
                cpu,
                memory,
                handles,
                resource_files,
                vfs_resource_files,
                vfs_resources,
                *current_resource_refnum,
                last_resource_error,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::AddResource => {
            *last_resource_error = ppc_add_resource(
                cpu,
                process_memory_manager,
                memory,
                handles,
                resource_files,
                vfs_resource_files,
                vfs_resources,
                *current_resource_refnum,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::ChangedResource => {
            ppc_changed_resource(cpu, vfs_resource_files, vfs_resources, last_resource_error);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::WriteResource => {
            ppc_write_resource(
                cpu,
                memory,
                handles,
                vfs_resource_files,
                vfs_resources,
                last_resource_error,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::RemoveResource => {
            ppc_remove_resource(
                cpu,
                process_memory_manager,
                vfs_resource_files,
                vfs_resources,
                *current_resource_refnum,
                last_resource_error,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::ReadPartialResource => {
            ppc_read_partial_resource(cpu, memory, vfs_resources, last_resource_error);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::WritePartialResource
        | PpcImportDispatcherTarget::SetResourceSize => {
            ppc_mutate_partial_resource(
                cpu,
                memory,
                vfs_resource_files,
                vfs_resources,
                last_resource_error,
                binding.dispatcher_target == PpcImportDispatcherTarget::WritePartialResource,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::CloseResFile => {
            let guest_refnum = cpu.gpr[3] as u16 as i16;
            let system_ref = memory.read_u16_be(crate::memory::globals::addr::SYS_MAP).unwrap_or(0) as i16;
            if system_ref != 0 && (guest_refnum == 0 || guest_refnum == system_ref) {
                *last_resource_error = PPC_NO_ERR;
                return Some(PpcImportAction::ReturnPreserve);
            }
            ppc_close_res_file(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                resource_files,
                vfs_resource_files,
                vfs_resources,
                current_resource_refnum,
                last_resource_error,
            );
            if *last_resource_error == PPC_NO_ERR
                && files.iter().any(|file| file.ref_num == guest_refnum)
            {
                let _ = ppc_fs_close(
                    cpu,
                    memory,
                    files,
                    writable_refnums,
                    vfs_files,
                    vfs_resource_files,
                    vfs_resources,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetPicture => {
            let picture = ppc_get_picture(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                last_resource_error,
                handles,
                vfs_resources,
                *current_resource_refnum,
            );
            Some(PpcImportAction::Return(picture))
        }
        PpcImportDispatcherTarget::GetIconSuite => {
            let result = ppc_get_icon_suite(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                *current_resource_refnum,
                resource_policy.res_load(),
                last_resource_error,
            );
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcImportDispatcherTarget::DisposeIconSuite => {
            // Inside Macintosh: More Macintosh Toolbox (DisposeIconSuite):
            // releases the suite. With disposeData set, member handles that
            // are not resources are disposed too; resource handles stay with
            // the Resource Manager, which owns them.
            let suite = cpu.gpr[3];
            let dispose_data = cpu.gpr[4] & 0xff != 0;
            let Some(entries) = ppc_icon_suite_member_handles(memory, suite) else {
                return Some(PpcImportAction::Return(ppc_i16_result(PPC_PARAM_ERR)));
            };
            let mut doomed = vec![suite];
            if dispose_data {
                doomed.extend(entries.into_iter().filter(|handle| {
                    *handle != 0
                        && !vfs_resources
                            .iter()
                            .any(|resource| resource.handle == *handle)
                }));
            }
            for handle in doomed {
                if process_memory_manager.dispose_process_handle_from_native_import(memory, handle)
                {
                    handles.retain(|record| record.handle != handle);
                }
                ppc_apply_process_native_allocator(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    last_mem_error,
                );
            }
            *last_mem_error = PPC_NO_ERR;
            Some(PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR)))
        }
        PpcImportDispatcherTarget::GetIcon | PpcImportDispatcherTarget::GetPattern => {
            let resource_id = cpu.gpr[3];
            cpu.gpr[3] = if matches!(
                binding.dispatcher_target,
                PpcImportDispatcherTarget::GetIcon
            ) {
                u32::from_be_bytes(*b"ICON")
            } else {
                u32::from_be_bytes(*b"PAT ")
            };
            cpu.gpr[4] = resource_id;
            Some(PpcImportAction::Return(ppc_get_resource(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                *current_resource_refnum,
                false,
                resource_policy.res_load(),
                last_resource_error,
            )))
        }
        PpcImportDispatcherTarget::GetIndPattern => {
            ppc_get_ind_pattern(
                cpu,
                memory,
                vfs_resources,
                *current_resource_refnum,
                last_resource_error,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetPixPat => Some(PpcImportAction::Return(ppc_get_pix_pat(
            cpu,
            process_memory_manager,
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            vfs_resources,
            *current_resource_refnum,
            last_resource_error,
        ))),
        PpcImportDispatcherTarget::GetIntlResource => {
            // Inside Macintosh: Text (1993), 6-90 through 6-91: selectors
            // 0, 1, 2, 4, and 5 select the current script's itl resources.
            let Some(last_byte) = (cpu.gpr[3] as u16 as i16)
                .try_into()
                .ok()
                .filter(|selector: &u8| matches!(*selector, 0 | 1 | 2 | 4 | 5))
            else {
                *last_resource_error = PPC_RES_NOT_FOUND_ERR;
                return Some(PpcImportAction::Return(0));
            };
            cpu.gpr[3] = u32::from_be_bytes([b'i', b't', b'l', b'0' + last_byte]);
            cpu.gpr[4] = 0;
            Some(PpcImportAction::Return(ppc_get_resource(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                *current_resource_refnum,
                false,
                resource_policy.res_load(),
                last_resource_error,
            )))
        }
        _ => None,
    }
}

fn ppc_get_picture(
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    _heap_limit: u32,
    last_mem_error: &mut i16,
    last_resource_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &mut ProcessVfsResourceRecords,
    current_resource_refnum: i16,
) -> u32 {
    let picture_id = cpu.gpr[3] as u16 as i16;
    let pict_type = u32::from_be_bytes(*b"PICT");
    if let Some(index) = ppc_vfs_resource_index_cached(
        vfs_resources,
        current_resource_refnum,
        pict_type,
        picture_id,
        false,
    ) {
        if vfs_resources[index].handle == 0 {
            let data = vfs_resources[index].data.clone();
            let handle = ppc_process_alloc_handle_with_bytes(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                &data,
            );
            if handle == 0 {
                *last_mem_error = PPC_MEM_FULL_ERR;
                *last_resource_error = PPC_RES_NOT_FOUND_ERR;
                return 0;
            }
            vfs_resources.set_handle(index, handle);
        }
        *last_mem_error = PPC_NO_ERR;
        *last_resource_error = PPC_NO_ERR;
        if ppc_hle_trace_enabled() {
            let record = &vfs_resources[index];
            eprintln!(
                "[PPC-TRACE] GetPicture({}) current_ref={} -> handle=${:08X} home_ref={} path=\"{}\" size={}",
                picture_id,
                current_resource_refnum,
                record.handle,
                record.ref_num,
                record.path,
                record.data.len()
            );
        }
        return vfs_resources[index].handle;
    }
    // GetPicture is GetResource('PICT', picID): a missing picture yields NIL
    // with ResError resNotFound. Inside Macintosh Volume I, I-475. EV Nova
    // relies on the NIL to reuse an earlier ship class's target PICT.
    *last_resource_error = PPC_RES_NOT_FOUND_ERR;
    if ppc_hle_trace_enabled() {
        eprintln!(
            "[PPC-TRACE] GetPicture({}) current_ref={} -> NIL err={}",
            picture_id, current_resource_refnum, PPC_RES_NOT_FOUND_ERR
        );
    }
    0
}

fn ppc_get_ind_pattern(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    vfs_resources: &ProcessVfsResourceRecords,
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
) {
    let destination = cpu.gpr[3];
    let pattern_list_id = cpu.gpr[4] as u16 as i16;
    let pattern_index = cpu.gpr[5] as u16 as usize;
    if destination == 0 || pattern_index == 0 || !ppc_memory_can_write_bytes(memory, destination, 8)
    {
        *last_resource_error = PPC_PARAM_ERR;
        return;
    }
    let Some(resource_index) = ppc_vfs_resource_index_cached(
        vfs_resources,
        current_resource_refnum,
        u32::from_be_bytes(*b"PAT#"),
        pattern_list_id,
        false,
    ) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    let bytes = &vfs_resources[resource_index].data;
    let count = bytes
        .get(..2)
        .and_then(|bytes| bytes.try_into().ok())
        .map(u16::from_be_bytes)
        .unwrap_or(0) as usize;
    let pattern_offset = pattern_index
        .checked_sub(1)
        .and_then(|index| index.checked_mul(8))
        .and_then(|offset| offset.checked_add(2));
    let Some(pattern) = pattern_offset
        .filter(|_| pattern_index <= count)
        .and_then(|offset| bytes.get(offset..offset.saturating_add(8)))
    else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return;
    };
    // Imaging With QuickDraw (1994), pp. 3-127--3-128 and 3-141: PAT#
    // begins with a big-endian count followed by packed eight-byte Pattern
    // records, addressed with one-based indices by GetIndPattern.
    *last_resource_error = if memory.write_bytes(destination, pattern).is_some() {
        PPC_NO_ERR
    } else {
        PPC_PARAM_ERR
    };
}

#[allow(clippy::too_many_arguments)]
fn ppc_get_pix_pat(
    cpu: &PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &ProcessVfsResourceRecords,
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
) -> u32 {
    let pattern_id = cpu.gpr[3] as u16 as i16;
    let pattern_type = u32::from_be_bytes(*b"ppat");
    let Some(index) = ppc_vfs_resource_index_cached(
        vfs_resources,
        current_resource_refnum,
        pattern_type,
        pattern_id,
        false,
    ) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        if ppc_hle_trace_enabled() {
            eprintln!(
                "[PPC-TRACE] GetPixPat({}) current_ref={} -> NULL err={}",
                pattern_id, current_resource_refnum, PPC_RES_NOT_FOUND_ERR
            );
        }
        return 0;
    };

    // Imaging With QuickDraw (1994), pp. 4-58, 4-88, and 4-103--4-104:
    // A 'ppat' resource stores patMap, patData, and pmTable as byte offsets
    // from the start of the resource. GetPixPat creates a new live PixPat
    // record whose patMap, patData, patXData, patXMap, and pmTable fields are
    // separate relocatable handles, so CopyPixPat, DisposePixPat, and guest
    // dereferences all see live handles rather than resource offsets.
    let data = &vfs_resources[index].data;
    let handle = ppc_expand_ppat_resource_to_live_pix_pat(
        process_memory_manager,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        data,
    );
    if handle == 0 {
        *last_mem_error = PPC_MEM_FULL_ERR;
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    }
    *last_mem_error = PPC_NO_ERR;
    *last_resource_error = PPC_NO_ERR;
    if ppc_hle_trace_enabled() {
        let record = &vfs_resources[index];
        eprintln!(
            "[PPC-TRACE] GetPixPat({}) current_ref={} -> handle=${:08X} home_ref={} path=\"{}\" size={}",
            pattern_id,
            current_resource_refnum,
            handle,
            record.ref_num,
            record.path,
            record.data.len()
        );
    }
    handle
}

#[allow(clippy::too_many_arguments)]
fn ppc_expand_ppat_resource_to_live_pix_pat(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    data: &[u8],
) -> u32 {
    let parsed_compiled = (|| -> Option<(u16, [u8; 50], Vec<u8>, Option<&[u8]>, [u8; 8])> {
        if data.len() < 28 {
            return None;
        }
        let pat_type = u16::from_be_bytes([data[0], data[1]]);
        let pat_map_off = u32::from_be_bytes([data[2], data[3], data[4], data[5]]) as usize;
        let pat_data_off = u32::from_be_bytes([data[6], data[7], data[8], data[9]]) as usize;
        let pat_map_end = pat_map_off.checked_add(50)?;
        if pat_map_end > data.len() || pat_data_off > data.len() {
            return None;
        }
        let mut pixmap = [0u8; 50];
        pixmap.copy_from_slice(&data[pat_map_off..pat_map_end]);
        let row_bytes = usize::from(u16::from_be_bytes([pixmap[4], pixmap[5]]) & 0x3FFF);
        let top = i16::from_be_bytes([pixmap[6], pixmap[7]]);
        let left = i16::from_be_bytes([pixmap[8], pixmap[9]]);
        let bottom = i16::from_be_bytes([pixmap[10], pixmap[11]]);
        let right = i16::from_be_bytes([pixmap[12], pixmap[13]]);
        let width = i32::from(right) - i32::from(left);
        let height = i32::from(bottom) - i32::from(top);
        if row_bytes == 0 || width <= 0 || height <= 0 {
            return None;
        }
        let pixel_len = (height as usize).checked_mul(row_bytes)?;
        if pixel_len > 16 * 1024 * 1024 {
            return None;
        }
        let pixel_end = pat_data_off.saturating_add(pixel_len).min(data.len());
        let mut pixel_bytes = vec![0u8; pixel_len];
        let avail = pixel_end.saturating_sub(pat_data_off);
        pixel_bytes[..avail].copy_from_slice(&data[pat_data_off..pixel_end]);

        let pm_table_off =
            u32::from_be_bytes([pixmap[42], pixmap[43], pixmap[44], pixmap[45]]) as usize;
        let ctab_slice = if pm_table_off != 0 && pm_table_off.saturating_add(8) <= data.len() {
            let ct_size =
                usize::from(u16::from_be_bytes([data[pm_table_off + 6], data[pm_table_off + 7]]));
            let ct_len = 8usize.saturating_add(ct_size.saturating_add(1).saturating_mul(8));
            let ct_end = pm_table_off.saturating_add(ct_len).min(data.len());
            Some(&data[pm_table_off..ct_end])
        } else {
            None
        };

        let mut pat1 = [0u8; 8];
        pat1.copy_from_slice(&data[20..28]);
        Some((pat_type, pixmap, pixel_bytes, ctab_slice, pat1))
    })();

    let Some((pat_type, mut pixmap, pixel_bytes, ctab_slice, pat1)) = parsed_compiled else {
        return ppc_process_alloc_handle_with_bytes(
            process_memory_manager,
            memory,
            heap_cursor,
            last_mem_error,
            handles,
            data,
        );
    };

    let mut allocated = Vec::with_capacity(6);
    let ctab_handle = if let Some(ctab_bytes) = ctab_slice {
        let h = ppc_process_alloc_handle_with_bytes(
            process_memory_manager,
            memory,
            heap_cursor,
            last_mem_error,
            handles,
            ctab_bytes,
        );
        if h == 0 {
            return 0;
        }
        allocated.push(h);
        h
    } else {
        0
    };

    pixmap[0..4].copy_from_slice(&0u32.to_be_bytes());
    pixmap[42..46].copy_from_slice(&ctab_handle.to_be_bytes());

    let pat_map = ppc_process_alloc_handle_with_bytes(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        &pixmap,
    );
    if pat_map != 0 {
        allocated.push(pat_map);
    }
    let pat_data = ppc_process_alloc_handle_with_bytes(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        &pixel_bytes,
    );
    if pat_data != 0 {
        allocated.push(pat_data);
    }
    let pat_xdata = ppc_process_alloc_handle(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        0,
        true,
    );
    if pat_xdata != 0 {
        allocated.push(pat_xdata);
    }
    let pat_xmap = ppc_process_alloc_handle(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        0,
        true,
    );
    if pat_xmap != 0 {
        allocated.push(pat_xmap);
    }

    let mut record = [0u8; 28];
    record[0..2].copy_from_slice(&pat_type.to_be_bytes());
    record[2..6].copy_from_slice(&pat_map.to_be_bytes());
    record[6..10].copy_from_slice(&pat_data.to_be_bytes());
    record[10..14].copy_from_slice(&pat_xdata.to_be_bytes());
    record[14..16].copy_from_slice(&0xFFFFu16.to_be_bytes());
    record[16..20].copy_from_slice(&pat_xmap.to_be_bytes());
    record[20..28].copy_from_slice(&pat1);

    let pat = if [pat_map, pat_data, pat_xdata, pat_xmap].contains(&0) {
        0
    } else {
        ppc_process_alloc_handle_with_bytes(
            process_memory_manager,
            memory,
            heap_cursor,
            last_mem_error,
            handles,
            &record,
        )
    };

    if pat == 0 {
        for nested in allocated.into_iter().rev() {
            let _ = ppc_dispose_process_native_handle(
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                nested,
            );
        }
        return 0;
    }

    pat
}

#[allow(clippy::too_many_arguments)]
fn ppc_get_icon_suite(
    cpu: &PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &mut ProcessVfsResourceRecords,
    current_resource_refnum: i16,
    resource_load_enabled: bool,
    last_resource_error: &mut i16,
) -> i16 {
    let output = cpu.gpr[3];
    if memory.read_u32_be(output).is_none() {
        *last_mem_error = PPC_PARAM_ERR;
        return PPC_PARAM_ERR;
    }
    let resource_id = cpu.gpr[4] as u16 as i16;
    let selector = cpu.gpr[5];
    let resource_types = [
        (0x0000_0001, u32::from_be_bytes(*b"ICN#")),
        (0x0000_0002, u32::from_be_bytes(*b"icl4")),
        (0x0000_0004, u32::from_be_bytes(*b"icl8")),
        (0x0000_0100, u32::from_be_bytes(*b"ics#")),
        (0x0000_0200, u32::from_be_bytes(*b"ics4")),
        (0x0000_0400, u32::from_be_bytes(*b"ics8")),
        (0x0001_0000, u32::from_be_bytes(*b"icm#")),
        (0x0002_0000, u32::from_be_bytes(*b"icm4")),
        (0x0004_0000, u32::from_be_bytes(*b"icm8")),
    ];
    let mut entries = Vec::new();
    for (selector_bit, resource_type) in resource_types {
        if selector & selector_bit == 0 {
            continue;
        }
        let mut resource_cpu = PpcCpu::new();
        resource_cpu.gpr[3] = resource_type;
        resource_cpu.gpr[4] = resource_id as u16 as u32;
        let handle = ppc_get_resource(
            &mut resource_cpu,
            process_memory_manager,
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            vfs_resources,
            current_resource_refnum,
            false,
            resource_load_enabled,
            last_resource_error,
        );
        if handle != 0 {
            entries.push((resource_type, handle));
        }
    }

    // Icon suites are opaque to applications. Keep a compact guest-memory
    // record so the other Icon Utilities imports can select family members
    // without application-specific state: magic, default label, count, then
    // resource type/Handle pairs.
    let mut bytes = Vec::with_capacity(10 + entries.len() * 8);
    bytes.extend_from_slice(&PPC_ICON_SUITE_MAGIC.to_be_bytes());
    bytes.extend_from_slice(&0u32.to_be_bytes());
    bytes.extend_from_slice(&(entries.len() as u16).to_be_bytes());
    for (resource_type, handle) in entries {
        bytes.extend_from_slice(&resource_type.to_be_bytes());
        bytes.extend_from_slice(&handle.to_be_bytes());
    }
    let suite = ppc_process_alloc_handle_with_bytes(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        &bytes,
    );
    if suite == 0 {
        let _ = memory.write_u32_be(output, 0);
        *last_mem_error = PPC_MEM_FULL_ERR;
        return PPC_MEM_FULL_ERR;
    }
    let _ = memory.write_u32_be(output, suite);
    *last_mem_error = PPC_NO_ERR;
    *last_resource_error = PPC_NO_ERR;
    PPC_NO_ERR
}

/// A FamRec with one 12-point association and no width, kerning or style tables.
/// Every family gets the same fixed metrics rather than its built-in face's.
pub(super) fn ppc_synthetic_fond_bytes(font_id: i16) -> Vec<u8> {
    let mut fond = vec![0; 60];
    fond[2..4].copy_from_slice(&font_id.to_be_bytes());
    fond[6..8].copy_from_slice(&255i16.to_be_bytes());
    fond[8..10].copy_from_slice(&0x0C00i16.to_be_bytes());
    fond[10..12].copy_from_slice(&(-0x0400i16).to_be_bytes());
    fond[14..16].copy_from_slice(&0x1000i16.to_be_bytes());
    fond[50..52].copy_from_slice(&2i16.to_be_bytes());
    fond[54..56].copy_from_slice(&12i16.to_be_bytes());
    fond[58..60].copy_from_slice(&font_id.to_be_bytes());
    fond
}

#[cfg(test)]
mod synthetic_fond_tests {
    #[test]
    fn synthetic_fond_associates_the_family_with_one_strike() {
        let fond = super::ppc_synthetic_fond_bytes(20);
        let associations = crate::quickdraw::fonts::parse_fond_associations(20, &fond).unwrap();
        assert_eq!(associations.len(), 1);
        assert_eq!(associations[0].font_resource_id, 20);
        assert_eq!(associations[0].size, 12);
    }
}
