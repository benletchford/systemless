use super::*;

pub(super) struct PpcCursorDispatchContext<'a> {
    pub(super) binding: &'a PpcImportBinding,
    pub(super) cpu: &'a mut PpcCpu,
    pub(super) memory: &'a mut PpcSectionMem,
    pub(super) process_memory_manager: &'a mut ProcessNativeMemoryManager,
    pub(super) heap_cursor: &'a mut u32,
    pub(super) heap_limit: u32,
    pub(super) last_mem_error: &'a mut i16,
    pub(super) handles: &'a mut Vec<PpcHandleRecord>,
    pub(super) vfs_resources: &'a mut ProcessVfsResourceRecords,
    pub(super) current_resource_refnum: i16,
    pub(super) last_resource_error: &'a mut i16,
    pub(super) cursor_state: &'a SharedProcessCursorState,
    pub(super) gworlds: &'a [PpcGWorldRecord],
    pub(super) current_gworld: u32,
    pub(super) screen_clut: &'a [[u16; 3]; 256],
    pub(super) process_input: &'a crate::process_context::SharedProcessInputState,
}

pub(super) fn dispatch_cursor_import(
    context: PpcCursorDispatchContext<'_>,
) -> Option<PpcImportAction> {
    let PpcCursorDispatchContext {
        binding,
        cpu,
        memory,
        process_memory_manager,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        vfs_resources,
        current_resource_refnum,
        last_resource_error,
        cursor_state,
        gworlds,
        current_gworld,
        screen_clut,
        process_input,
    } = context;

    match binding.dispatcher_target {
        PpcImportDispatcherTarget::InitCursor => {
            // InitCursor (_InitCursor)
            // Sets the standard arrow cursor and makes it visible.
            // PROCEDURE InitCursor;
            // Inside Macintosh: Imaging With QuickDraw (1994), p. 8-22.
            let _action = crate::cursor_manager::evaluate_init_cursor();
            cursor_state.init();
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetQDGlobalsArrow => {
            // Carbon's accessor copies the QuickDraw arrow Cursor into the
            // caller's 68-byte record and returns the same pointer.
            // Carbon Porting Guide (2002), "A Porting Example".
            let params = crate::cursor_manager::evaluate_get_qd_globals_arrow_parameters(cpu.gpr[3]);
            if !ppc_memory_can_write_bytes(
                memory,
                params.destination_ptr,
                crate::cursor_manager::CURSOR_RECORD_SIZE as u32,
            ) {
                return Some(PpcImportAction::Return(0));
            }
            let (data, mask, hot_v, hot_h) = crate::display::default_arrow_cursor();
            let _ = memory.write_bytes(
                params.destination_ptr + crate::cursor_manager::CURSOR_DATA_OFFSET as u32,
                &data,
            );
            let _ = memory.write_bytes(
                params.destination_ptr + crate::cursor_manager::CURSOR_MASK_OFFSET as u32,
                &mask,
            );
            let _ = memory.write_u16_be(
                params.destination_ptr + crate::cursor_manager::CURSOR_HOT_V_OFFSET as u32,
                hot_v as u16,
            );
            let _ = memory.write_u16_be(
                params.destination_ptr + crate::cursor_manager::CURSOR_HOT_H_OFFSET as u32,
                hot_h as u16,
            );
            Some(PpcImportAction::Return(params.destination_ptr))
        }
        PpcImportDispatcherTarget::HideCursor => {
            let _action = crate::cursor_manager::evaluate_hide_cursor();
            cursor_state.hide();
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::ShowCursor => {
            let _action = crate::cursor_manager::evaluate_show_cursor();
            cursor_state.show();
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::ShieldCursor => {
            // ShieldCursor decrements the cursor level and must be balanced by
            // ShowCursor. The mouse driver decides whether the shield rectangle
            // currently requires erasing the cursor.
            // Imaging With QuickDraw (1994), p. 8-29.
            let _params = crate::cursor_manager::evaluate_shield_cursor_parameters(
                cpu.gpr[3],
                cpu.gpr[4] as i16,
                (cpu.gpr[4] >> 16) as i16,
            );
            cursor_state.hide();
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::CrsrDevNextDevice => {
            let out = cpu.gpr[3];
            if out == 0 || !ppc_memory_can_write_bytes(memory, out, 4) {
                return Some(PpcImportAction::Return(ppc_i16_result(PPC_PARAM_ERR)));
            }
            let current = memory.read_u32_be(out).unwrap_or(0);
            let result = if current == 0 {
                let records = if let Some(records) = process_input.cursor_device_records() {
                    Some(records)
                } else {
                    let allocation = process_memory_manager.new_native_ptr(
                        memory,
                        crate::cursor_manager::CURSOR_DEVICE_STORAGE_SIZE,
                        true,
                    );
                    ppc_apply_process_native_allocator(
                        process_memory_manager,
                        memory,
                        heap_cursor,
                        last_mem_error,
                    );
                    crate::cursor_manager::CursorDeviceRecords::from_storage(allocation).and_then(
                        |records| {
                            memory.write_bytes(
                                records.device,
                                &records.initial_storage(
                                    process_input.mouse_position(),
                                    process_input.mouse_button_pressed(),
                                ),
                            )?;
                            process_input.set_cursor_device_records(records);
                            Some(records)
                        },
                    )
                };
                if let Some(records) = records {
                    let _ = memory.write_u32_be(out, records.device);
                    PPC_NO_ERR
                } else {
                    PPC_MEM_FULL_ERR
                }
            } else if process_input
                .cursor_device_records()
                .is_some_and(|records| records.device == current)
            {
                let _ = memory.write_u32_be(out, 0);
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcImportDispatcherTarget::CrsrDevMoveTo => {
            let Some(records) = process_input
                .cursor_device_records()
                .filter(|records| records.device == cpu.gpr[3])
            else {
                return Some(PpcImportAction::Return(ppc_i16_result(PPC_PARAM_ERR)));
            };
            if !ppc_memory_can_write_bytes(memory, records.data + 8, 14) {
                return Some(PpcImportAction::Return(ppc_i16_result(PPC_PARAM_ERR)));
            }
            let h = (cpu.gpr[4] as i32).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            let v = (cpu.gpr[5] as i32).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            process_input.set_mouse_position((v, h));
            for global in [
                crate::memory::globals::addr::M_TEMP,
                crate::memory::globals::addr::MOUSE_LOC,
                crate::memory::globals::addr::MOUSE_LOC2,
            ] {
                let _ =
                    memory.write_u32_be(global, (u32::from(v as u16) << 16) | u32::from(h as u16));
            }
            let _ = memory.write_bytes(
                records.data + 8,
                &crate::cursor_manager::cursor_device_position_bytes((v, h)),
            );
            let _ = memory.write_u8(records.data + 20, 1);
            Some(PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR)))
        }
        PpcImportDispatcherTarget::GetCursor => {
            let params = crate::cursor_manager::evaluate_get_cursor_parameters(cpu.gpr[3] as u16 as i16);
            Some(PpcImportAction::Return(ppc_get_cursor(
                params.cursor_id,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                current_resource_refnum,
                last_resource_error,
            )))
        }
        PpcImportDispatcherTarget::SetCursor => {
            let params = crate::cursor_manager::evaluate_set_cursor_parameters(cpu.gpr[3]);
            ppc_set_cursor(memory, params.cursor_ptr, cursor_state);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetCCursor => {
            let params = crate::cursor_manager::evaluate_get_ccursor_parameters(cpu.gpr[3] as u16 as i16);
            Some(PpcImportAction::Return(ppc_get_ccursor(
                params.cursor_id,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                current_resource_refnum,
                last_resource_error,
            )))
        }
        PpcImportDispatcherTarget::GetCIcon => {
            let params = crate::cursor_manager::evaluate_get_cicon_parameters(cpu.gpr[3] as u16 as i16);
            Some(PpcImportAction::Return(ppc_get_cicon(
                params.icon_id,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                current_resource_refnum,
                last_resource_error,
            )))
        }
        PpcImportDispatcherTarget::PlotCIcon => {
            let params = crate::cursor_manager::evaluate_plot_cicon_parameters(cpu.gpr[3], cpu.gpr[4]);
            let _ = ppc_plot_cicon(&params, memory, gworlds, current_gworld, screen_clut);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::PlotCIconHandle => {
            let params = crate::cursor_manager::evaluate_plot_cicon_parameters(cpu.gpr[3], cpu.gpr[6]);
            let result = ppc_plot_cicon_with_options(&params, cpu.gpr[4] as u16, cpu.gpr[5] as u16, memory, gworlds, current_gworld, screen_clut);
            Some(PpcImportAction::Return(ppc_i16_result(result.err().unwrap_or(0))))
        }
        PpcImportDispatcherTarget::PlotIconSuite => {
            let result = ppc_plot_icon_suite(
                cpu.gpr[3],
                cpu.gpr[4] as u16,
                cpu.gpr[5] as u16,
                cpu.gpr[6],
                memory,
                process_memory_manager,
                heap_cursor,
                last_mem_error,
                handles,
                gworlds,
                current_gworld,
                screen_clut,
            );
            Some(PpcImportAction::Return(ppc_i16_result(
                result.err().unwrap_or(0),
            )))
        }
        PpcImportDispatcherTarget::PtInIconSuite => {
            let inside = ppc_pt_in_icon_suite(
                cpu.gpr[3],
                cpu.gpr[4],
                cpu.gpr[5] as u16,
                cpu.gpr[6],
                memory,
                handles,
            );
            Some(PpcImportAction::Return(u32::from(inside)))
        }
        PpcImportDispatcherTarget::PlotIconID => {
            let result = ppc_plot_icon_id(
                cpu.gpr[3],
                cpu.gpr[4] as u16,
                cpu.gpr[5] as u16,
                cpu.gpr[6] as u16 as i16,
                memory,
                process_memory_manager,
                heap_cursor,
                last_mem_error,
                vfs_resources,
                current_resource_refnum,
                gworlds,
                current_gworld,
                screen_clut,
            );
            Some(PpcImportAction::Return(ppc_i16_result(
                result.err().unwrap_or(0),
            )))
        }
        PpcImportDispatcherTarget::IconIDToRgn => {
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let region = cpu.gpr[3];
            let result = ppc_icon_id_region_storage(
                region,
                cpu.gpr[4],
                cpu.gpr[5] as u16,
                cpu.gpr[6] as u16 as i16,
                memory,
                vfs_resources,
                current_resource_refnum,
            )
            .map_or_else(
                |error| error,
                |storage| {
                    ppc_write_region_storage(
                        Some(&mut allocator),
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        region,
                        &storage,
                    )
                },
            );
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcImportDispatcherTarget::DisposeCIcon => {
            let params = crate::cursor_manager::evaluate_dispose_cicon_parameters(cpu.gpr[3]);
            ppc_dispose_cicon(
                params.cicon_handle,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::SetCCursor => {
            let _params = crate::cursor_manager::evaluate_set_ccursor_parameters(cpu.gpr[3]);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::DisposeCCursor => {
            let params = crate::cursor_manager::evaluate_dispose_ccursor_parameters(cpu.gpr[3]);
            let handle = params.cursor_handle;
            if let Some(cursor) = process_memory_manager
                .native_allocation(handle)
                .filter(|record| {
                    record.ptr != 0
                        && record.size == 96
                        && !vfs_resources.iter().any(|resource| resource.handle == handle)
                })
            {
                let map_handle = memory.read_u32_be(cursor.ptr + 2).unwrap_or(0);
                let pixels = memory.read_u32_be(cursor.ptr + 6).unwrap_or(0);
                let table = process_memory_manager
                    .native_allocation(map_handle)
                    .filter(|record| record.ptr != 0 && record.size == 50)
                    .and_then(|record| memory.read_u32_be(record.ptr + 42))
                    .unwrap_or(0);
                for owned in [table, pixels, map_handle, handle]
                    .into_iter()
                    .filter(|owned| *owned != 0)
                {
                    let _ = ppc_dispose_process_native_handle(
                        process_memory_manager,
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        owned,
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        _ => None,
    }
}

fn ppc_get_ccursor(
    crsr_id: i16,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &mut [PpcVfsResourceRecord],
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
) -> u32 {
    let res_type = u32::from_be_bytes(*b"crsr");
    let Some(index) = ppc_vfs_resource_index(
        vfs_resources,
        current_resource_refnum,
        res_type,
        crsr_id,
        false,
    ) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let data = &vfs_resources[index].data;
    if let Some((cursor, pixmap, pixels, table)) = compiled_cursor_parts(data) {
        let mut allocated = [0; 4];
        for (handle, bytes) in allocated.iter_mut().zip([cursor, pixmap, pixels, table]) {
            *handle = ppc_process_alloc_handle_with_bytes(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                bytes,
            );
            if *handle == 0 {
                break;
            }
        }
        let [cursor_handle, map_handle, pixel_handle, table_handle] = allocated;
        let patched = (|| {
            if allocated.contains(&0) {
                return None;
            }
            let cursor = memory.read_u32_be(cursor_handle)?;
            let map = memory.read_u32_be(map_handle)?;
            let pixels = memory.read_u32_be(pixel_handle)?;
            memory.write_u32_be(cursor + 2, map_handle)?;
            memory.write_u32_be(cursor + 6, pixel_handle)?;
            memory.write_u32_be(cursor + 10, 0)?;
            memory.write_u16_be(cursor + 14, 0)?;
            memory.write_u32_be(cursor + 16, 0)?;
            memory.write_u32_be(map, pixels)?;
            memory.write_u32_be(map + 42, table_handle)
        })();
        if patched.is_some() {
            *last_resource_error = PPC_NO_ERR;
            return cursor_handle;
        }
        for handle in allocated.into_iter().filter(|handle| *handle != 0) {
            let _ = ppc_dispose_process_native_handle(
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                handle,
            );
        }
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    }
    ppc_materialize_vfs_resource_handle(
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
    )
}

/// Compiled crsr resources store offsets where the live CCrsr and PixMap
/// records store handles. Validate the ranges before allocating guest objects.
fn compiled_cursor_parts(data: &[u8]) -> Option<(&[u8], &[u8], &[u8], &[u8])> {
    let cursor = data.get(..96)?;
    if !matches!(cursor[..2], [0x80, 0x00] | [0x80, 0x01]) {
        return None;
    }
    let offset = |bytes: &[u8]| u32::from_be_bytes(bytes.try_into().unwrap()) as usize;
    let map_start = offset(&cursor[2..6]);
    let pixels_start = offset(&cursor[6..10]);
    let map_end = map_start.checked_add(50)?;
    if map_start < cursor.len() || pixels_start < map_end {
        return None;
    }
    let map = data.get(map_start..map_end)?;
    let table_start = offset(&map[42..46]);
    let pixels = data.get(pixels_start..table_start)?;
    if pixels.is_empty() {
        return None;
    }
    let table = data.get(table_start..)?;
    let last_entry = u16::from_be_bytes(table.get(6..8)?.try_into().ok()?);
    if last_entry > 255 {
        return None;
    }
    let table = table.get(..8 + (usize::from(last_entry) + 1) * 8)?;
    Some((cursor, map, pixels, table))
}

fn ppc_get_cicon(
    icon_id: i16,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
) -> u32 {
    let icon_type = u32::from_be_bytes(*b"cicn");
    let Some(index) = ppc_vfs_resource_index(
        vfs_resources,
        current_resource_refnum,
        icon_type,
        icon_id,
        false,
    ) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        if ppc_hle_trace_enabled() {
            eprintln!(
                "[PPC-TRACE] GetCIcon({}) current_ref={} -> NULL err={}",
                icon_id, current_resource_refnum, PPC_RES_NOT_FOUND_ERR
            );
        }
        return 0;
    };
    let data = &vfs_resources[index].data;
    let read_u16 = |offset: usize| {
        let bytes: [u8; 2] = data.get(offset..offset.checked_add(2)?)?.try_into().ok()?;
        Some(u16::from_be_bytes(bytes))
    };
    let Some(pm_top) = read_u16(6).map(|value| value as i16) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let Some(pm_bottom) = read_u16(10).map(|value| value as i16) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let icon_height = i32::from(pm_bottom) - i32::from(pm_top);
    let Some(mask_row_bytes) = read_u16(54).map(|value| usize::from(value & 0x3fff)) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let Some(bitmap_row_bytes) = read_u16(68).map(|value| usize::from(value & 0x3fff)) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let Ok(icon_height) = usize::try_from(icon_height) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let Some(mask_size) = mask_row_bytes.checked_mul(icon_height) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let Some(bitmap_size) = bitmap_row_bytes.checked_mul(icon_height) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let Some(color_table_offset) = 82usize
        .checked_add(mask_size)
        .and_then(|offset| offset.checked_add(bitmap_size))
    else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let Some(color_table_size) = read_u16(color_table_offset + 6)
        .and_then(|size| usize::from(size).checked_add(1))
        .and_then(|count| count.checked_mul(8))
        .and_then(|entries| entries.checked_add(8))
    else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let Some(pixel_data_offset) = color_table_offset.checked_add(color_table_size) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let (Some(color_table), Some(pixel_data)) = (
        data.get(color_table_offset..pixel_data_offset),
        data.get(pixel_data_offset..),
    ) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };

    // Imaging With QuickDraw (1994), pp. 4-105--4-106: the compiled cicn
    // stores its mask, monochrome bitmap, color table, and pixels inline.
    // GetCIcon returns a private live CIcon with address/Handle fields fixed
    // up to independently owned copies.
    let icon_handle = ppc_process_alloc_handle_with_bytes(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        data,
    );
    let color_table_handle = ppc_process_alloc_handle_with_bytes(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        color_table,
    );
    let pixel_data_handle = ppc_process_alloc_handle_with_bytes(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        pixel_data,
    );
    if icon_handle == 0 || color_table_handle == 0 || pixel_data_handle == 0 {
        let mut allocator = PpcProcessAllocatorView {
            memory_manager: process_memory_manager,
        };
        for handle in [icon_handle, color_table_handle, pixel_data_handle] {
            let _ = allocator.dispose_handle(
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                handle,
            );
        }
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    }
    let Some(icon_ptr) = memory.read_u32_be(icon_handle) else {
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    };
    let Some(pixel_data_ptr) = memory.read_u32_be(pixel_data_handle) else {
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    };
    let mask_data_ptr = icon_ptr + 82;
    let bitmap_data_ptr = mask_data_ptr + mask_size as u32;
    let patched = memory.write_u32_be(icon_ptr, pixel_data_ptr).is_some()
        && memory
            .write_u32_be(icon_ptr + 42, color_table_handle)
            .is_some()
        && memory.write_u32_be(icon_ptr + 50, mask_data_ptr).is_some()
        && memory
            .write_u32_be(icon_ptr + 64, bitmap_data_ptr)
            .is_some()
        && memory
            .write_u32_be(icon_ptr + 78, pixel_data_handle)
            .is_some();
    if !patched {
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    }
    *last_mem_error = PPC_NO_ERR;
    *last_resource_error = PPC_NO_ERR;
    if ppc_hle_trace_enabled() {
        let record = &vfs_resources[index];
        eprintln!(
            "[PPC-TRACE] GetCIcon({}) current_ref={} -> handle=${:08X} home_ref={} path=\"{}\" size={} pixel_size={}",
            icon_id,
            current_resource_refnum,
            icon_handle,
            record.ref_num,
            record.path,
            record.data.len(),
            pixel_data.len()
        );
    }
    icon_handle
}

fn ppc_cicon_color(
    memory: &mut PpcSectionMem,
    color_table_handle: u32,
    index: u8,
) -> Option<PpcRgbColor> {
    let color_table = memory.read_u32_be(color_table_handle)?;
    let count = u32::from(memory.read_u16_be(color_table + 6)?).checked_add(1)?;
    let mut ordinal = None;
    for entry_index in 0..count.min(256) {
        let entry = color_table.checked_add(8 + entry_index * 8)?;
        let value = memory.read_u16_be(entry)?;
        if entry_index == u32::from(index) {
            ordinal = Some(entry);
        }
        if value == u16::from(index) {
            return Some(PpcRgbColor {
                red: memory.read_u16_be(entry + 2)?,
                green: memory.read_u16_be(entry + 4)?,
                blue: memory.read_u16_be(entry + 6)?,
            });
        }
    }
    let entry = ordinal?;
    Some(PpcRgbColor {
        red: memory.read_u16_be(entry + 2)?,
        green: memory.read_u16_be(entry + 4)?,
        blue: memory.read_u16_be(entry + 6)?,
    })
}

fn ppc_scale_icon_coordinate(
    dst_coordinate: i16,
    dst_start: i16,
    dst_end: i16,
    src_start: i16,
    src_end: i16,
) -> Option<i16> {
    let dst_size = i32::from(dst_end) - i32::from(dst_start);
    let src_size = i32::from(src_end) - i32::from(src_start);
    if dst_size <= 0 || src_size <= 0 {
        return None;
    }
    let dst_offset = i32::from(dst_coordinate) - i32::from(dst_start);
    i16::try_from(i32::from(src_start) + dst_offset * src_size / dst_size).ok()
}

fn ppc_plot_cicon(
    params: &crate::cursor_manager::PlotCIconParameters,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    screen_clut: &[[u16; 3]; 256],
) -> bool {
    ppc_plot_cicon_with_options(params, 0, 0, memory, gworlds, current_gworld, screen_clut)
        .unwrap_or(false)
}

fn ppc_plot_cicon_with_options(
    params: &crate::cursor_manager::PlotCIconParameters,
    alignment: u16,
    transform: u16,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    _screen_clut: &[[u16; 3]; 256],
) -> Result<bool, i16> {
    if alignment & !0x000F != 0 || transform & !0x4703 != 0 {
        return Err(PPC_PARAM_ERR);
    }
    let rect_ptr = params.rect_ptr;
    let icon_handle = params.cicon_handle;
    let (Some(port_dst_rect), Some(icon_ptr)) = (
        ppc_read_rect(memory, rect_ptr),
        memory.read_u32_be(icon_handle).filter(|ptr| *ptr != 0),
    ) else {
        return Err(PPC_PARAM_ERR);
    };
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return Err(PPC_PARAM_ERR);
    };
    let front_buffer = surface.front_buffer;
    let (mut dst_top, mut dst_left, mut dst_bottom, mut dst_right) =
        surface.local_rect_i16(port_dst_rect);
    if !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return Err(PPC_PARAM_ERR);
    }
    let Some(pixel_base) = memory.read_u32_be(icon_ptr) else {
        return Err(PPC_PARAM_ERR);
    };
    let Some(pixel_row_bytes) = memory
        .read_u16_be(icon_ptr + 4)
        .map(|value| u32::from(value & 0x3fff))
    else {
        return Err(PPC_PARAM_ERR);
    };
    let pixel_bounds = (
        memory.read_u16_be(icon_ptr + 6).unwrap_or(0) as i16,
        memory.read_u16_be(icon_ptr + 8).unwrap_or(0) as i16,
        memory.read_u16_be(icon_ptr + 10).unwrap_or(0) as i16,
        memory.read_u16_be(icon_ptr + 12).unwrap_or(0) as i16,
    );
    let pixel_size = memory.read_u16_be(icon_ptr + 32).unwrap_or(0);
    let color_table_handle = memory.read_u32_be(icon_ptr + 42).unwrap_or(0);
    let mask_base = memory.read_u32_be(icon_ptr + 50).unwrap_or(0);
    let mask_row_bytes = u32::from(memory.read_u16_be(icon_ptr + 54).unwrap_or(0) & 0x3fff);
    let mask_bounds = (
        memory.read_u16_be(icon_ptr + 56).unwrap_or(0) as i16,
        memory.read_u16_be(icon_ptr + 58).unwrap_or(0) as i16,
        memory.read_u16_be(icon_ptr + 60).unwrap_or(0) as i16,
        memory.read_u16_be(icon_ptr + 62).unwrap_or(0) as i16,
    );
    let bmap_base = memory.read_u32_be(icon_ptr + 64).unwrap_or(0);
    let bmap_row_bytes = u32::from(memory.read_u16_be(icon_ptr + 68).unwrap_or(0) & 0x3fff);
    let bmap_bounds = (
        memory.read_u16_be(icon_ptr + 70).unwrap_or(0) as i16,
        memory.read_u16_be(icon_ptr + 72).unwrap_or(0) as i16,
        memory.read_u16_be(icon_ptr + 74).unwrap_or(0) as i16,
        memory.read_u16_be(icon_ptr + 76).unwrap_or(0) as i16,
    );
    // Inside Macintosh Volume V (1986), p. V-76; More Macintosh Toolbox (1993),
    // p. 5-25: on 1-bit and 2-bit destinations PlotCIcon draws the 1-bit
    // iconBMap (masked by iconMask) instead of iconPMap when iconBMap is present.
    let use_bmap = front_buffer.depth <= 2
        && bmap_base != 0
        && bmap_row_bytes != 0
        && bmap_bounds.2 > bmap_bounds.0
        && bmap_bounds.3 > bmap_bounds.1;
    let (src_base, src_row_bytes, src_pixel_size, src_bounds) = if use_bmap {
        (bmap_base, bmap_row_bytes, 1u16, bmap_bounds)
    } else {
        (pixel_base, pixel_row_bytes, pixel_size, pixel_bounds)
    };
    if dst_bottom <= dst_top
        || dst_right <= dst_left
        || src_bounds.2 <= src_bounds.0
        || src_bounds.3 <= src_bounds.1
        || mask_bounds.2 <= mask_bounds.0
        || mask_bounds.3 <= mask_bounds.1
    {
        return Err(PPC_PARAM_ERR);
    }

    if alignment != 0 {
        let mut opaque: Option<(i16, i16, i16, i16)> = None;
        for v in mask_bounds.0..mask_bounds.2 {
            for h in mask_bounds.1..mask_bounds.3 {
                if ppc_read_packed_bitmap_index(
                    memory,
                    mask_base,
                    mask_row_bytes,
                    1,
                    mask_bounds,
                    v,
                    h,
                ) == Some(1)
                {
                    opaque = Some(match opaque {
                        None => (v, h, v + 1, h + 1),
                        Some((t, l, b, r)) => (t.min(v), l.min(h), b.max(v + 1), r.max(h + 1)),
                    });
                }
            }
        }
        let Some((top, left, bottom, right)) = opaque else {
            return Ok(false);
        };
        // More Macintosh Toolbox, p. 5-21: stretch first, then align mask edges.
        let project =
            |value: i16, origin: i16, source_end: i16, target_start: i16, target_end: i16| {
                let numerator = (i64::from(value) - i64::from(origin))
                    * (i64::from(target_end) - i64::from(target_start));
                let denominator = i64::from(source_end) - i64::from(origin);
                i32::from(target_start) + ((numerator + denominator - 1) / denominator) as i32
            };
        let t = project(top, mask_bounds.0, mask_bounds.2, dst_top, dst_bottom);
        let b = project(bottom, mask_bounds.0, mask_bounds.2, dst_top, dst_bottom);
        let l = project(left, mask_bounds.1, mask_bounds.3, dst_left, dst_right);
        let r = project(right, mask_bounds.1, mask_bounds.3, dst_left, dst_right);
        let shift = |mode: u16, start: i16, end: i16, first: i32, last: i32| match mode {
            1 => (i32::from(start) + i32::from(end) - first - last) / 2,
            2 => i32::from(start) - first,
            3 => i32::from(end) - last,
            _ => 0,
        };
        let dv = shift(alignment & 3, dst_top, dst_bottom, t, b);
        let dh = shift((alignment >> 2) & 3, dst_left, dst_right, l, r);
        dst_top = i16::try_from(i32::from(dst_top) + dv).map_err(|_| PPC_PARAM_ERR)?;
        dst_bottom = i16::try_from(i32::from(dst_bottom) + dv).map_err(|_| PPC_PARAM_ERR)?;
        dst_left = i16::try_from(i32::from(dst_left) + dh).map_err(|_| PPC_PARAM_ERR)?;
        dst_right = i16::try_from(i32::from(dst_right) + dh).map_err(|_| PPC_PARAM_ERR)?;
    }
    let mut clips = Vec::new();
    for offset in [
        PPC_CGRAF_PORT_VIS_RGN_OFFSET,
        PPC_CGRAF_PORT_CLIP_RGN_OFFSET,
    ] {
        if let Some(handle) = memory.read_u32_be(current_gworld.wrapping_add(offset)) {
            if let Some(region) = ppc_region_storage(memory, handle) {
                clips.push(region);
            }
        }
    }
    // More Macintosh Toolbox (1993), pp. 5-25--5-26: PlotCIcon scales the
    // color PixMap (or 1-bit iconBMap on 1-/2-bit destinations) into the
    // destination rectangle and applies the icon mask.
    let mut drew = false;
    for dst_v in dst_top.max(0)..dst_bottom.min(front_buffer.height.min(i16::MAX as u32) as i16) {
        let Some(src_v) =
            ppc_scale_icon_coordinate(dst_v, dst_top, dst_bottom, src_bounds.0, src_bounds.2)
        else {
            continue;
        };
        let Some(mask_v) =
            ppc_scale_icon_coordinate(dst_v, dst_top, dst_bottom, mask_bounds.0, mask_bounds.2)
        else {
            continue;
        };
        for dst_h in dst_left.max(0)..dst_right.min(front_buffer.width.min(i16::MAX as u32) as i16)
        {
            let point = (
                dst_v.wrapping_add(surface.top),
                dst_h.wrapping_add(surface.left),
            );
            if !clips
                .iter()
                .all(|region| ppc_point_in_region_storage(region, point.0, point.1))
            {
                continue;
            }
            let Some(mask_h) =
                ppc_scale_icon_coordinate(dst_h, dst_left, dst_right, mask_bounds.1, mask_bounds.3)
            else {
                continue;
            };
            if ppc_read_packed_bitmap_index(
                memory,
                mask_base,
                mask_row_bytes,
                1,
                mask_bounds,
                mask_v,
                mask_h,
            ) != Some(1)
            {
                continue;
            }
            let Some(src_h) = ppc_scale_icon_coordinate(
                dst_h,
                dst_left,
                dst_right,
                src_bounds.1,
                src_bounds.3,
            ) else {
                continue;
            };
            let Some(index) = ppc_read_packed_bitmap_index(
                memory,
                src_base,
                src_row_bytes,
                src_pixel_size,
                src_bounds,
                src_v,
                src_h,
            ) else {
                continue;
            };
            let mut color = if use_bmap {
                if index != 0 {
                    PPC_RGB_BLACK
                } else {
                    PPC_RGB_WHITE
                }
            } else {
                let Some(color) = ppc_cicon_color(memory, color_table_handle, index) else {
                    continue;
                };
                color
            };
            // Icon Toolkit states are visual transforms, not changes to source data.
            // Apple TN QD18 permits system-dependent state appearance.
            let mut channels = [color.red, color.green, color.blue];
            let label = usize::from((transform >> 8) & 7);
            if label != 0 {
                const LABELS: [[u16; 3]; 8] = [
                    [0; 3],
                    [0x8888; 3],
                    [0, 0x8888, 0],
                    [0x8888, 0x2222, 0xAAAA],
                    [0, 0x7777, 0xFFFF],
                    [0xFFFF, 0xAAAA, 0],
                    [0xFFFF, 0x2222, 0],
                    [0xFFFF, 0xFFFF, 0],
                ];
                for (component, tint) in channels.iter_mut().zip(LABELS[label]) {
                    *component = ((u32::from(*component) + u32::from(tint)) / 2) as u16;
                }
            }
            match transform & 3 {
                1 => {
                    for component in &mut channels {
                        *component = ((u32::from(*component) + 0xFFFF) / 2) as u16;
                    }
                }
                2 => {
                    let gray =
                        ((u32::from(channels[0]) + u32::from(channels[1]) + u32::from(channels[2]))
                            / 3) as u16;
                    channels = [gray; 3];
                }
                3 => {
                    for component in &mut channels {
                        *component = ((u32::from(*component) + 3 * 0xFFFF) / 4) as u16;
                    }
                }
                _ => {}
            }
            if transform & 0x4000 != 0 {
                for component in &mut channels {
                    *component /= 2;
                }
            }
            color = PpcRgbColor {
                red: channels[0],
                green: channels[1],
                blue: channels[2],
            };
            let Some(raw_pixel) = ppc_quickdraw_surface_color_pixel(memory, surface, color) else {
                continue;
            };
            drew |= ppc_quickdraw_write_raw_pixel(
                memory,
                front_buffer,
                (i32::from(dst_h), i32::from(dst_v)),
                raw_pixel,
            );
        }
    }
    if ppc_hle_trace_enabled() {
        let (port_top, port_left, port_bottom, port_right) = port_dst_rect;
        eprintln!(
            "[PPC-TRACE] PlotCIcon rect=({}, {}, {}, {}) local=({}, {}, {}, {}) icon=${:08X} depth={} drew={}",
            port_top,
            port_left,
            port_bottom,
            port_right,
            dst_top,
            dst_left,
            dst_bottom,
            dst_right,
            icon_handle,
            front_buffer.depth,
            drew
        );
    }
    Ok(drew)
}

#[allow(clippy::too_many_arguments)]
fn ppc_dispose_cicon(
    icon_handle: u32,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
) {
    let icon_ptr = memory.read_u32_be(icon_handle).unwrap_or(0);
    let (color_table_handle, pixel_data_handle) = if icon_ptr == 0 {
        (0, 0)
    } else {
        (
            memory.read_u32_be(icon_ptr + 42).unwrap_or(0),
            memory.read_u32_be(icon_ptr + 78).unwrap_or(0),
        )
    };
    for handle in [color_table_handle, pixel_data_handle, icon_handle] {
        let _ = ppc_dispose_process_native_handle(
            process_memory_manager,
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            handle,
        );
    }
}

fn ppc_set_cursor(
    memory: &mut PpcSectionMem,
    cursor_ptr: u32,
    cursor_state: &SharedProcessCursorState,
) -> Option<()> {
    // SetCursor(crsr: Cursor) installs the 16-by-16 data and mask bitmaps plus
    // the Point hotspot stored at byte offset 64 in the 68-byte Cursor record.
    // Imaging With QuickDraw (1994), pp. 8-19 and 8-25.
    let mut data = [0; crate::cursor_manager::CURSOR_BITMAP_SIZE];
    let mut mask = [0; crate::cursor_manager::CURSOR_BITMAP_SIZE];
    memory.read_bytes_into(
        cursor_ptr.checked_add(crate::cursor_manager::CURSOR_DATA_OFFSET as u32)?,
        &mut data,
    )?;
    memory.read_bytes_into(
        cursor_ptr.checked_add(crate::cursor_manager::CURSOR_MASK_OFFSET as u32)?,
        &mut mask,
    )?;
    let hot_v = memory.read_u16_be(
        cursor_ptr.checked_add(crate::cursor_manager::CURSOR_HOT_V_OFFSET as u32)?,
    )? as i16;
    let hot_h = memory.read_u16_be(
        cursor_ptr.checked_add(crate::cursor_manager::CURSOR_HOT_H_OFFSET as u32)?,
    )? as i16;

    cursor_state.install(crate::display::CursorImage::mono(data, mask, hot_v, hot_h));
    Some(())
}

fn ppc_get_cursor(
    cursor_id: i16,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &mut Vec<PpcVfsResourceRecord>,
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
) -> u32 {
    let res_type = u32::from_be_bytes(*b"CURS");
    let index = match ppc_vfs_resource_index(
        vfs_resources,
        current_resource_refnum,
        res_type,
        cursor_id,
        false,
    ) {
        Some(index) => index,
        None => {
            let Some((data, mask, hot_v, hot_h)) =
                crate::trap::TrapDispatcher::system_cursor(cursor_id)
            else {
                *last_resource_error = PPC_RES_NOT_FOUND_ERR;
                return 0;
            };
            let mut cursor = Vec::with_capacity(68);
            cursor.extend_from_slice(&data);
            cursor.extend_from_slice(&mask);
            cursor.extend_from_slice(&(hot_v as u16).to_be_bytes());
            cursor.extend_from_slice(&(hot_h as u16).to_be_bytes());
            vfs_resources.push(PpcVfsResourceRecord {
                ref_num: 0,
                path: "__system__/CURS".to_string(),
                res_type,
                res_id: cursor_id,
                name: Vec::new(),
                data: cursor.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
            vfs_resources.len() - 1
        }
    };
    ppc_materialize_vfs_resource_handle(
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
    )
}

/// The icon family sizes to try for an icon ID drawn into `rect`, best first:
/// 0 is 32 by 32, 1 is 16 by 16 and 2 is 16 by 12.
fn ppc_icon_id_families((top, left, bottom, right): (i16, i16, i16, i16)) -> [usize; 3] {
    let height = i32::from(bottom) - i32::from(top);
    let small = height <= 16 && i32::from(right) - i32::from(left) <= 16;
    if small && height <= 12 {
        [2, 1, 0]
    } else if small {
        [1, 2, 0]
    } else {
        [0, 1, 2]
    }
}

/// IconIDToRgn: the region covered by the mask of the family member that
/// PlotIconID would draw into the rectangle with `alignment`.
/// More Macintosh Toolbox (1993), p. 5-37.
fn ppc_icon_id_region_storage(
    region: u32,
    rect: u32,
    alignment: u16,
    id: i16,
    memory: &mut PpcSectionMem,
    resources: &[PpcVfsResourceRecord],
    refnum: i16,
) -> Result<Vec<u8>, i16> {
    if alignment & !0xF != 0 || ppc_rgn_ptr(memory, region).is_none() {
        return Err(PPC_PARAM_ERR);
    }
    let rect = ppc_read_rect(memory, rect).ok_or(PPC_PARAM_ERR)?;
    for family in ppc_icon_id_families(rect) {
        let (width, height, mono) = [
            (32usize, 32usize, *b"ICN#"),
            (16, 16, *b"ics#"),
            (16, 12, *b"icm#"),
        ][family];
        let Some(index) =
            ppc_vfs_resource_index(resources, refnum, u32::from_be_bytes(mono), id, false)
        else {
            continue;
        };
        let plane = width * height / 8;
        let mask = resources[index]
            .data
            .as_slice()
            .get(plane..plane * 2)
            .ok_or(PPC_PARAM_ERR)?;
        let rows = PpcPlacedIconMask::new(mask, width, height, rect, alignment)
            .map_or_else(Vec::new, |placed| placed.rows(rect));
        return ppc_region_storage_from_rows(rect.0, &rows)
            .filter(|storage| storage.len() <= usize::from(u16::MAX))
            .ok_or(PPC_RGN_TOO_BIG_ERR);
    }
    Err(PPC_RES_NOT_FOUND_ERR)
}

// Icons.h: PlotIconID draws an icon family from the current resource chain.
#[allow(clippy::too_many_arguments)]
fn ppc_plot_icon_id(
    rect: u32,
    alignment: u16,
    transform: u16,
    id: i16,
    memory: &mut PpcSectionMem,
    allocator: &mut ProcessNativeMemoryManager,
    heap_cursor: &mut u32,
    last_mem_error: &mut i16,
    resources: &[PpcVfsResourceRecord],
    refnum: i16,
    gworlds: &[PpcGWorldRecord],
    port: u32,
    screen_clut: &[[u16; 3]; 256],
) -> Result<bool, i16> {
    if alignment & !0xF != 0 || transform & !0x4703 != 0 {
        return Err(PPC_PARAM_ERR);
    }
    let (t, l, b, r) = ppc_read_rect(memory, rect).ok_or(PPC_PARAM_ERR)?;
    let surface = ppc_live_quickdraw_surface(memory, gworlds, port).ok_or(PPC_PARAM_ERR)?;
    for family in ppc_icon_id_families((t, l, b, r)) {
        let (width, height, mono, color4, color8) = match family {
            0 => (32usize, 32usize, *b"ICN#", *b"icl4", *b"icl8"),
            1 => (16, 16, *b"ics#", *b"ics4", *b"ics8"),
            _ => (16, 12, *b"icm#", *b"icm4", *b"icm8"),
        };
        let find = |kind: [u8; 4]| {
            ppc_vfs_resource_index(resources, refnum, u32::from_be_bytes(kind), id, false)
                .map(|index| resources[index].data.as_slice())
        };
        let Some(bitmap) = find(mono) else {
            continue;
        };
        let plane = width * height / 8;
        if bitmap.len() < plane * 2 {
            return Err(PPC_PARAM_ERR);
        }
        let (depth, pixels) = if surface.front_buffer.depth >= 8 {
            if let Some(data) = find(color8) {
                (8u16, data)
            } else if let Some(data) = find(color4) {
                (4, data)
            } else {
                (1, &bitmap[..plane])
            }
        } else if surface.front_buffer.depth >= 4 {
            if let Some(data) = find(color4) {
                (4, data)
            } else {
                (1, &bitmap[..plane])
            }
        } else {
            (1, &bitmap[..plane])
        };
        let pixel_len = plane * usize::from(depth);
        if pixels.len() < pixel_len {
            return Err(PPC_PARAM_ERR);
        }
        return ppc_plot_icon_family(
            rect,
            alignment,
            transform,
            width,
            height,
            depth,
            bitmap,
            pixels,
            memory,
            allocator,
            heap_cursor,
            last_mem_error,
            gworlds,
            port,
            screen_clut,
        );
    }
    Err(PPC_RES_NOT_FOUND_ERR)
}

/// Select an existing suite member and plot it without changing its handles.
/// See More Macintosh Toolbox, Icon Utilities, PlotIconSuite (QD18).
#[allow(clippy::too_many_arguments)]
fn ppc_plot_icon_suite(
    rect: u32,
    alignment: u16,
    transform: u16,
    suite: u32,
    memory: &mut PpcSectionMem,
    allocator: &mut ProcessNativeMemoryManager,
    heap_cursor: &mut u32,
    last_mem_error: &mut i16,
    handles: &[PpcHandleRecord],
    gworlds: &[PpcGWorldRecord],
    port: u32,
    screen_clut: &[[u16; 3]; 256],
) -> Result<bool, i16> {
    // Keep the same supported transform contract as the classic suite path.
    if alignment & !0x000f != 0 || transform & !0x4001 != 0 {
        return Err(PPC_PARAM_ERR);
    }
    let bytes = ppc_handle_bytes(memory, handles, suite).ok_or(PPC_PARAM_ERR)?;
    if bytes.len() < 10 || &bytes[..4] != b"ISUT" || bytes[4..8] != [0; 4] {
        return Err(PPC_PARAM_ERR);
    }
    let count = usize::from(u16::from_be_bytes([bytes[8], bytes[9]]));
    if count > 9 || bytes.len() < 10 + count * 8 {
        return Err(PPC_PARAM_ERR);
    }
    let (top, left, bottom, right) = ppc_read_rect(memory, rect).ok_or(PPC_PARAM_ERR)?;
    let surface = ppc_live_quickdraw_surface(memory, gworlds, port).ok_or(PPC_PARAM_ERR)?;
    if bottom <= top || right <= left {
        return Ok(false);
    }
    let width = i32::from(right) - i32::from(left);
    let height = i32::from(bottom) - i32::from(top);
    let order = if width > 16 || height > 16 {
        [0, 1, 2]
    } else if height > 12 {
        [1, 0, 2]
    } else {
        [2, 1, 0]
    };
    let entries: Vec<(u32, u32)> = bytes[10..10 + count * 8]
        .chunks_exact(8)
        .map(|e| {
            (
                u32::from_be_bytes(e[..4].try_into().unwrap()),
                u32::from_be_bytes(e[4..].try_into().unwrap()),
            )
        })
        .collect();
    for family in order {
        let (w, h, mono, four, eight) = match family {
            0 => (32usize, 32usize, *b"ICN#", *b"icl4", *b"icl8"),
            1 => (16, 16, *b"ics#", *b"ics4", *b"ics8"),
            _ => (16, 12, *b"icm#", *b"icm4", *b"icm8"),
        };
        let plane = w * h / 8;
        let find = |kind: [u8; 4]| {
            entries
                .iter()
                .find(|(t, _)| *t == u32::from_be_bytes(kind))
                .map(|(_, h)| *h)
        };
        let Some(bitmap) = find(mono)
            .and_then(|h| ppc_handle_bytes(memory, handles, h))
            .filter(|b| b.len() >= plane * 2)
        else {
            continue;
        };
        let mut depth = 1u16;
        let mut pixels = bitmap[..plane].to_vec();
        for (candidate, kind) in [(8u16, eight), (4, four)] {
            if u32::from(candidate) > surface.front_buffer.depth {
                continue;
            }
            if let Some(data) = find(kind)
                .and_then(|h| ppc_handle_bytes(memory, handles, h))
                .filter(|b| b.len() >= plane * usize::from(candidate))
            {
                depth = candidate;
                pixels = data;
                break;
            }
        }
        return ppc_plot_icon_family(
            rect,
            alignment,
            transform,
            w,
            h,
            depth,
            &bitmap,
            &pixels,
            memory,
            allocator,
            heap_cursor,
            last_mem_error,
            gworlds,
            port,
            screen_clut,
        );
    }
    Err(-1000)
}

/// A one-bit icon mask stretched into a rectangle and then aligned by its
/// inked edges, as PlotCIcon draws it.
pub(super) struct PpcPlacedIconMask<'a> {
    mask: &'a [u8],
    mask_width: usize,
    mask_height: usize,
    /// Top left corner after alignment.
    top: i32,
    left: i32,
    width: i32,
    height: i32,
}

impl<'a> PpcPlacedIconMask<'a> {
    /// `None` when the rectangle or the mask is empty.
    pub(super) fn new(
        mask: &'a [u8],
        mask_width: usize,
        mask_height: usize,
        (top, left, bottom, right): (i16, i16, i16, i16),
        alignment: u16,
    ) -> Option<Self> {
        let (top, left) = (i32::from(top), i32::from(left));
        let (bottom, right) = (i32::from(bottom), i32::from(right));
        let mut placed = Self {
            mask,
            mask_width,
            mask_height,
            top,
            left,
            width: right - left,
            height: bottom - top,
        };
        if placed.width <= 0 || placed.height <= 0 {
            return None;
        }
        let mut ink: Option<(usize, usize, usize, usize)> = None;
        for y in 0..mask_height {
            for x in 0..mask_width {
                if placed.mask_at(x, y) {
                    ink = Some(match ink {
                        None => (y, x, y + 1, x + 1),
                        Some((t, l, b, r)) => (t.min(y), l.min(x), b.max(y + 1), r.max(x + 1)),
                    });
                }
            }
        }
        let (ink_top, ink_left, ink_bottom, ink_right) = ink?;
        let project = |value: usize, source: usize, start: i32, size: i32| {
            start + Self::project(value, source, size)
        };
        let shift = |mode: u16, start: i32, end: i32, first: i32, last: i32| match mode {
            1 => (start + end - first - last) / 2,
            2 => start - first,
            3 => end - last,
            _ => 0,
        };
        placed.top += shift(
            alignment & 3,
            top,
            bottom,
            project(ink_top, mask_height, top, placed.height),
            project(ink_bottom, mask_height, top, placed.height),
        );
        placed.left += shift(
            (alignment >> 2) & 3,
            left,
            right,
            project(ink_left, mask_width, left, placed.width),
            project(ink_right, mask_width, left, placed.width),
        );
        Some(placed)
    }

    /// The first of `size` destination pixels that shows source pixel `value`.
    fn project(value: usize, source: usize, size: i32) -> i32 {
        (value as i32 * size + source as i32 - 1) / source as i32
    }

    /// The horizontal inversion points of each row of `clip`.
    pub(super) fn rows(&self, clip: (i16, i16, i16, i16)) -> Vec<Vec<i16>> {
        let (top, left, bottom, right) = clip;
        let source_rows: Vec<Vec<i16>> = (0..self.mask_height)
            .map(|y| {
                let mut row = Vec::new();
                let mut x = 0;
                while x < self.mask_width {
                    let start = x;
                    while x < self.mask_width && self.mask_at(x, y) {
                        x += 1;
                    }
                    let [first, last] = [start, x].map(|x| {
                        (self.left + Self::project(x, self.mask_width, self.width))
                            .clamp(i32::from(left), i32::from(right)) as i16
                    });
                    if first < last {
                        // Runs that touch after scaling become one.
                        match row.last_mut() {
                            Some(end) if *end == first => *end = last,
                            _ => row.extend([first, last]),
                        }
                    }
                    x += 1;
                }
                row
            })
            .collect();
        (top..bottom)
            .map(|v| {
                let v = i32::from(v) - self.top;
                if (0..self.height).contains(&v) {
                    source_rows[(v * self.mask_height as i32 / self.height) as usize].clone()
                } else {
                    Vec::new()
                }
            })
            .collect()
    }

    fn mask_at(&self, x: usize, y: usize) -> bool {
        self.mask[y * self.mask_width / 8 + x / 8] & (0x80 >> (x % 8)) != 0
    }

    pub(super) fn covers(&self, v: i32, h: i32) -> bool {
        let (v, h) = (v - self.top, h - self.left);
        if v < 0 || h < 0 || v >= self.height || h >= self.width {
            return false;
        }
        self.mask_at(
            (h * self.mask_width as i32 / self.width) as usize,
            (v * self.mask_height as i32 / self.height) as usize,
        )
    }
}

/// PtInIconSuite: whether `point` lies in the mask of the suite member that
/// PlotIconSuite would draw into `rect` with `alignment`.
/// More Macintosh Toolbox (1993), Icon Utilities, p. 5-36.
fn ppc_pt_in_icon_suite(
    point: u32,
    rect: u32,
    alignment: u16,
    suite: u32,
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
) -> bool {
    let v = i32::from((point >> 16) as u16 as i16);
    let h = i32::from(point as u16 as i16);
    if alignment & !0x000f != 0 {
        return false;
    }
    let Some(bytes) = ppc_handle_bytes(memory, handles, suite) else {
        return false;
    };
    if bytes.len() < 10 || &bytes[..4] != b"ISUT" {
        return false;
    }
    let count = usize::from(u16::from_be_bytes([bytes[8], bytes[9]]));
    if count > 9 || bytes.len() < 10 + count * 8 {
        return false;
    }
    let Some((top, left, bottom, right)) = ppc_read_rect(memory, rect) else {
        return false;
    };
    let width = i32::from(right) - i32::from(left);
    let height = i32::from(bottom) - i32::from(top);
    // Same size preference as ppc_plot_icon_suite.
    let order = if width > 16 || height > 16 {
        [0, 1, 2]
    } else if height > 12 {
        [1, 0, 2]
    } else {
        [2, 1, 0]
    };
    let entries = &bytes[10..10 + count * 8];
    for family in order {
        let (w, hgt, mono) = match family {
            0 => (32usize, 32usize, *b"ICN#"),
            1 => (16, 16, *b"ics#"),
            _ => (16, 12, *b"icm#"),
        };
        let plane = w * hgt / 8;
        let Some(bitmap) = entries
            .chunks_exact(8)
            .find(|e| e[..4] == mono)
            .map(|e| u32::from_be_bytes(e[4..].try_into().unwrap()))
            .and_then(|handle| ppc_handle_bytes(memory, handles, handle))
            .filter(|b| b.len() >= plane * 2)
        else {
            continue;
        };
        let mask = &bitmap[plane..plane * 2];
        return PpcPlacedIconMask::new(mask, w, hgt, (top, left, bottom, right), alignment)
            .is_some_and(|mask| mask.covers(v, h));
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn ppc_plot_icon_family(
    rect: u32,
    alignment: u16,
    transform: u16,
    width: usize,
    height: usize,
    depth: u16,
    bitmap: &[u8],
    pixels: &[u8],
    memory: &mut PpcSectionMem,
    allocator: &mut ProcessNativeMemoryManager,
    heap_cursor: &mut u32,
    last_mem_error: &mut i16,
    gworlds: &[PpcGWorldRecord],
    port: u32,
    screen_clut: &[[u16; 3]; 256],
) -> Result<bool, i16> {
    let plane = width * height / 8;
    let pixel_len = plane * usize::from(depth);
    let (palette, count) =
        crate::trap::TrapDispatcher::standard_mac_indexed_clut(depth).ok_or(PPC_PARAM_ERR)?;
    let table_offset = 90 + plane;
    let pixels_offset = table_offset + 8 + count * 8;
    let mut bytes = vec![0u8; pixels_offset + pixel_len];
    // Private live CIcon record plus inline master pointers, mask, CLUT and pixels.
    bytes[4..6].copy_from_slice(&((width * usize::from(depth) / 8) as u16 | 0x8000).to_be_bytes());
    bytes[10..12].copy_from_slice(&(height as u16).to_be_bytes());
    bytes[12..14].copy_from_slice(&(width as u16).to_be_bytes());
    bytes[32..34].copy_from_slice(&depth.to_be_bytes());
    bytes[54..56].copy_from_slice(&((width / 8) as u16).to_be_bytes());
    bytes[60..62].copy_from_slice(&(height as u16).to_be_bytes());
    bytes[62..64].copy_from_slice(&(width as u16).to_be_bytes());
    bytes[90..table_offset].copy_from_slice(&bitmap[plane..plane * 2]);
    bytes[table_offset + 6..table_offset + 8].copy_from_slice(&((count - 1) as u16).to_be_bytes());
    for (index, color) in palette.iter().take(count).enumerate() {
        let offset = table_offset + 8 + index * 8;
        bytes[offset..offset + 2].copy_from_slice(&(index as u16).to_be_bytes());
        for (channel, value) in color.iter().enumerate() {
            bytes[offset + 2 + channel * 2..offset + 4 + channel * 2]
                .copy_from_slice(&value.to_be_bytes());
        }
    }
    bytes[pixels_offset..].copy_from_slice(&pixels[..pixel_len]);
    let base = allocator.new_native_ptr(memory, bytes.len() as u32, true);
    ppc_apply_process_native_allocator(allocator, memory, heap_cursor, last_mem_error);
    if base == 0 {
        return Err(PPC_MEM_FULL_ERR);
    }
    for (offset, pointer) in [
        (0, base + pixels_offset as u32),
        (42, base + 86),
        (50, base + 90),
        (82, base),
        (86, base + table_offset as u32),
    ] {
        bytes[offset..offset + 4].copy_from_slice(&pointer.to_be_bytes());
    }
    let result = if memory.write_bytes(base, &bytes).is_some() {
        let params = crate::cursor_manager::evaluate_plot_cicon_parameters(rect, base + 82);
        ppc_plot_cicon_with_options(
            &params,
            alignment,
            transform,
            memory,
            gworlds,
            port,
            screen_clut,
        )
    } else {
        Err(PPC_MEM_FULL_ERR)
    };
    let _ = allocator.dispose_native_ptr(base);
    ppc_apply_process_native_allocator(allocator, memory, heap_cursor, last_mem_error);
    result
}
