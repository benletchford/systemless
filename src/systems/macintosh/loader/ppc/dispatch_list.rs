//! Typed List Manager dispatch for PowerPC imports.

use super::*;

pub(super) const PPC_LIST_VIEW_OFFSET: u32 = 0;
pub(super) const PPC_LIST_PORT_OFFSET: u32 = 8;
pub(super) const PPC_LIST_INDENT_OFFSET: u32 = 12;
pub(super) const PPC_LIST_CELL_SIZE_OFFSET: u32 = 16;
pub(super) const PPC_LIST_VISIBLE_OFFSET: u32 = 20;
pub(super) const PPC_LIST_VSCROLL_OFFSET: u32 = 28;
pub(super) const PPC_LIST_HSCROLL_OFFSET: u32 = 32;
pub(super) const PPC_LIST_SEL_FLAGS_OFFSET: u32 = 36;
pub(super) const PPC_LIST_ACTIVE_OFFSET: u32 = 37;
pub(super) const PPC_LIST_FLAGS_OFFSET: u32 = 39;
pub(super) const PPC_LIST_CLICK_TIME_OFFSET: u32 = 40;
pub(super) const PPC_LIST_CLICK_LOC_OFFSET: u32 = 44;
pub(super) const PPC_LIST_MOUSE_LOC_OFFSET: u32 = 48;
pub(super) const PPC_LIST_LAST_CLICK_OFFSET: u32 = 56;
pub(super) const PPC_LIST_DATA_BOUNDS_OFFSET: u32 = 72;
pub(super) const PPC_LIST_CELLS_OFFSET: u32 = 80;
pub(super) const PPC_LIST_MAX_INDEX_OFFSET: u32 = 84;
pub(super) const PPC_LIST_CELL_ARRAY_OFFSET: u32 = 86;
pub(super) const PPC_LIST_REC_MIN_SIZE: u32 = 88;

/// Ticks an arrow or page area is held before it repeats, and between
/// repeats, as timed in a scrolling list on Mac OS 9.
const PPC_LIST_SCROLL_REPEAT_DELAY: u32 = 12;
const PPC_LIST_SCROLL_REPEAT_INTERVAL: u32 = 4;

/// An LClick call that keeps control while the mouse is down in one of the
/// list's scroll bars. The import runs again with the same registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PpcListScrollTracking {
    /// The import's arguments, stack pointer and link register.
    call: [u32; 5],
    control: u32,
    vertical: bool,
    part: i16,
    /// Whether the part is drawn as pressed.
    pressed: bool,
    next_step: u32,
}

pub(super) struct PpcListDispatchContext<'a> {
    pub(super) binding: &'a PpcImportBinding,
    pub(super) cpu: &'a mut PpcCpu,
    pub(super) memory: &'a mut PpcSectionMem,
    pub(super) process_memory_manager: &'a mut ProcessNativeMemoryManager,
    pub(super) heap_cursor: &'a mut u32,
    pub(super) heap_limit: u32,
    pub(super) last_mem_error: &'a mut i16,
    pub(super) handles: &'a mut Vec<PpcHandleRecord>,
    pub(super) controls: &'a mut Vec<PpcControlRecord>,
    pub(super) list_manager: &'a mut ProcessListManagerState,
    pub(super) gworlds: &'a [PpcGWorldRecord],
    pub(super) vfs_resources: &'a [PpcVfsResourceRecord],
    pub(super) current_resource_refnum: i16,
    pub(super) tick_count: u32,
}

pub(super) fn dispatch_list_import(context: PpcListDispatchContext<'_>) -> Option<PpcImportAction> {
    let PpcListDispatchContext {
        binding,
        cpu,
        memory,
        process_memory_manager,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        controls,
        list_manager,
        gworlds,
        vfs_resources,
        current_resource_refnum,
        tick_count,
    } = context;

    match binding.dispatcher_target {
        PpcImportDispatcherTarget::LNew => {
            // Inside Macintosh: More Macintosh Toolbox (1993), pp. 4-70--4-72:
            // construct the public ListRec, cell-data handle, bounds, default
            // cell dimensions, and variable cell-offset array.
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let proc_id = cpu.gpr[6] as u16 as i16;
            let list = ppc_list_new(
                cpu,
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                controls,
                list_manager,
            );
            *last_mem_error = if list == 0 {
                PPC_MEM_FULL_ERR
            } else {
                PPC_NO_ERR
            };
            // An application LDEF draws the list's cells; LNew sends it
            // lInitMsg first (More Macintosh Toolbox (1993), p. 4-102).
            if list != 0
                && super::dispatch_control_definition::ppc_application_list_definition(
                    memory,
                    vfs_resources,
                    current_resource_refnum,
                    proc_id,
                )
                .is_some()
            {
                // The standard LDEF sets indent in its own lInitMsg; an
                // application definition starts from LNew's cleared record.
                if let Some(list_ptr) = memory.read_u32_be(list).filter(|ptr| *ptr != 0) {
                    let _ = memory.write_u32_be(list_ptr + PPC_LIST_INDENT_OFFSET, 0);
                }
                list_manager.with_record_mut(list, |record| {
                    record.definition = proc_id;
                    record.definition_messages.borrow_mut().push((
                        super::dispatch_control_definition::PPC_LIST_INIT_MSG,
                        (0, 0),
                    ));
                });
            }
            list_manager.with_record_ref(list, |record| {
                if record.draw_enabled {
                    ppc_list_redraw(
                        memory,
                        handles,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        record,
                    );
                }
            });
            Some(PpcImportAction::Return(list))
        }
        PpcImportDispatcherTarget::LDispose => {
            if let Some(record) = list_manager.remove_record(cpu.gpr[3]) {
                let mut allocator = PpcProcessAllocatorView {
                    memory_manager: process_memory_manager,
                };
                let list_ptr = memory.read_u32_be(record.handle).unwrap_or(0);
                let control_handles = if list_ptr != 0 {
                    [
                        memory
                            .read_u32_be(list_ptr + PPC_LIST_VSCROLL_OFFSET)
                            .unwrap_or(0),
                        memory
                            .read_u32_be(list_ptr + PPC_LIST_HSCROLL_OFFSET)
                            .unwrap_or(0),
                    ]
                } else {
                    [0, 0]
                };
                for control_handle in control_handles {
                    if control_handle != 0 {
                        ppc_dispose_control(
                            Some(&mut allocator),
                            None,
                            memory,
                            heap_cursor,
                            heap_limit,
                            last_mem_error,
                            handles,
                            controls,
                            control_handle,
                        );
                    }
                }
                let _ = allocator.dispose_handle(
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    record.cells_handle,
                );
                let _ = allocator.dispose_handle(
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    record.handle,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LAddRow => {
            let count = cpu.gpr[3] as u16 as i16;
            let requested_row = cpu.gpr[4] as u16 as i16;
            let mut added_row = requested_row;
            list_manager.with_record_mut(cpu.gpr[5], |record| {
                // Inside Macintosh: More Macintosh Toolbox (1993), pp. 4-89--4-90:
                // rowNum outside dataBounds appends after the last row.
                let row = if (record.data_bounds.0..record.data_bounds.2).contains(&requested_row) {
                    requested_row
                } else {
                    record.data_bounds.2
                };
                added_row = row;
                if count > 0 {
                    record.cells = record
                        .cells
                        .drain()
                        .map(|((cell_row, cell_column), bytes)| {
                            let cell_row = if cell_row >= row {
                                cell_row.saturating_add(count)
                            } else {
                                cell_row
                            };
                            ((cell_row, cell_column), bytes)
                        })
                        .collect();
                    record.selected = record
                        .selected
                        .iter()
                        .map(|&(cell_row, cell_column)| {
                            let cell_row = if cell_row >= row {
                                cell_row.saturating_add(count)
                            } else {
                                cell_row
                            };
                            (cell_row, cell_column)
                        })
                        .collect();
                    record.data_bounds.2 = record.data_bounds.2.saturating_add(count);
                    ppc_list_recompute_visible(record);
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    let result = ppc_list_sync_guest_storage(
                        Some(&mut allocator),
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        record,
                    );
                    *last_mem_error = result;
                    if record.draw_enabled {
                        ppc_list_redraw(
                            memory,
                            handles,
                            controls,
                            gworlds,
                            vfs_resources,
                            current_resource_refnum,
                            record,
                        );
                    }
                }
            });
            Some(PpcImportAction::Return(ppc_i16_result(added_row)))
        }
        PpcImportDispatcherTarget::LDelRow => {
            let count = cpu.gpr[3] as u16 as i16;
            let row = cpu.gpr[4] as u16 as i16;
            list_manager.with_record_mut(cpu.gpr[5], |record| {
                let (_, rows) = ppc_list_dimensions(record.data_bounds);
                if count == 0 || (row >= record.data_bounds.0 && row < record.data_bounds.2) {
                    // More Macintosh Toolbox (1993), p. 4-91: zero removes
                    // every row, independent of the supplied row number.
                    let (first_row, delete_rows) = if count == 0 {
                        (0, rows)
                    } else {
                        let first_row = usize::try_from(row - record.data_bounds.0).unwrap_or(0);
                        let delete_rows = usize::try_from(count.max(0))
                            .unwrap_or(0)
                            .min(rows - first_row);
                        (first_row, delete_rows)
                    };
                    let first_row = record.data_bounds.0.saturating_add(first_row as i16);
                    let after_rows = first_row.saturating_add(delete_rows as i16);
                    record.cells = record
                        .cells
                        .drain()
                        .filter_map(|((cell_row, cell_column), bytes)| {
                            if (first_row..after_rows).contains(&cell_row) {
                                None
                            } else {
                                let cell_row = if cell_row >= after_rows {
                                    cell_row.saturating_sub(delete_rows as i16)
                                } else {
                                    cell_row
                                };
                                Some(((cell_row, cell_column), bytes))
                            }
                        })
                        .collect();
                    record.selected = record
                        .selected
                        .iter()
                        .filter_map(|&(cell_row, cell_column)| {
                            if (first_row..after_rows).contains(&cell_row) {
                                None
                            } else {
                                let cell_row = if cell_row >= after_rows {
                                    cell_row.saturating_sub(delete_rows as i16)
                                } else {
                                    cell_row
                                };
                                Some((cell_row, cell_column))
                            }
                        })
                        .collect();
                    record.data_bounds.2 = record
                        .data_bounds
                        .2
                        .saturating_sub(delete_rows.min(i16::MAX as usize) as i16);
                    ppc_list_recompute_visible(record);
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    let result = ppc_list_sync_guest_storage(
                        Some(&mut allocator),
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        record,
                    );
                    *last_mem_error = result;
                    if record.draw_enabled {
                        ppc_list_redraw(
                            memory,
                            handles,
                            controls,
                            gworlds,
                            vfs_resources,
                            current_resource_refnum,
                            record,
                        );
                    }
                }
            });
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LGetSelect => {
            let next = cpu.gpr[3] != 0;
            let cell_ptr = cpu.gpr[4];
            let result = list_manager
                .with_record_ref(cpu.gpr[5], |record| {
                    let v = memory.read_u16_be(cell_ptr)? as i16;
                    let h = memory.read_u16_be(cell_ptr + 2)? as i16;
                    let found = if next {
                        ppc_list_cell_index(record, v, h)?;
                        record.selected.range((v, h)..).next().copied()
                    } else {
                        ppc_list_cell_index(record, v, h)?;
                        record.selected.contains(&(v, h)).then_some((v, h))
                    }?;
                    let (v, h) = found;
                    if next {
                        let _ = memory.write_u16_be(cell_ptr, v as u16);
                        let _ = memory.write_u16_be(cell_ptr + 2, h as u16);
                    }
                    Some(1)
                })
                .flatten()
                .unwrap_or(0);
            Some(PpcImportAction::Return(result))
        }
        PpcImportDispatcherTarget::LNextCell => {
            // Boolean LNextCell(Boolean hNext, Boolean vNext, Cell *theCell,
            // ListHandle). Inside Macintosh: More Macintosh Toolbox (1993),
            // p. 4-80: advance across the row, down the column, or row by row
            // when both are set; false once no further cell exists.
            let (h_next, v_next, cell_ptr) =
                (cpu.gpr[3] & 0xff != 0, cpu.gpr[4] & 0xff != 0, cpu.gpr[5]);
            let result = list_manager
                .with_record_ref(cpu.gpr[6], |record| {
                    let v = memory.read_u16_be(cell_ptr)? as i16;
                    let h = memory.read_u16_be(cell_ptr + 2)? as i16;
                    let (top, left, bottom, right) = record.data_bounds;
                    let next = match (h_next, v_next) {
                        (true, true) if h + 1 < right => Some((v, h + 1)),
                        (true, true) if v + 1 < bottom => Some((v + 1, left)),
                        (true, false) if h + 1 < right => Some((v, h + 1)),
                        (false, true) if v + 1 < bottom => Some((v + 1, h)),
                        _ => None,
                    }
                    .filter(|&(v, h)| v >= top && h >= left)?;
                    let _ = memory.write_u16_be(cell_ptr, next.0 as u16);
                    let _ = memory.write_u16_be(cell_ptr + 2, next.1 as u16);
                    Some(1)
                })
                .flatten()
                .unwrap_or(0);
            Some(PpcImportAction::Return(result))
        }
        PpcImportDispatcherTarget::LSetSelect => {
            let v = (cpu.gpr[4] >> 16) as u16 as i16;
            let h = cpu.gpr[4] as u16 as i16;
            list_manager.with_record_mut(cpu.gpr[5], |record| {
                if ppc_list_cell_index(record, v, h).is_some() {
                    if cpu.gpr[3] != 0 {
                        record.selected.insert((v, h));
                    } else {
                        record.selected.remove(&(v, h));
                    }
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    let result = ppc_list_sync_guest_storage(
                        Some(&mut allocator),
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        record,
                    );
                    *last_mem_error = result;
                    if record.draw_enabled {
                        ppc_list_redraw(
                            memory,
                            handles,
                            controls,
                            gworlds,
                            vfs_resources,
                            current_resource_refnum,
                            record,
                        );
                    }
                }
            });
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LSetCell => {
            let length = usize::from(cpu.gpr[4] as u16);
            let bytes = ppc_memory_read_bytes(memory, cpu.gpr[3], length as u32);
            let v = (cpu.gpr[5] >> 16) as u16 as i16;
            let h = cpu.gpr[5] as u16 as i16;
            if let Some(bytes) = bytes {
                list_manager.with_record_mut(cpu.gpr[6], |record| {
                    if ppc_list_cell_index(record, v, h).is_some() {
                        record.cells.insert((v, h), bytes);
                        let mut allocator = PpcProcessAllocatorView {
                            memory_manager: process_memory_manager,
                        };
                        let result = ppc_list_sync_guest_storage(
                            Some(&mut allocator),
                            memory,
                            heap_cursor,
                            heap_limit,
                            last_mem_error,
                            handles,
                            record,
                        );
                        *last_mem_error = result;
                        if record.draw_enabled {
                            ppc_list_redraw(
                                memory,
                                handles,
                                controls,
                                gworlds,
                                vfs_resources,
                                current_resource_refnum,
                                record,
                            );
                        }
                    }
                });
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LAddToCell => {
            // LAddToCell(dataPtr, dataLen, theCell, lHandle) appends data to
            // the cell's existing data. More Macintosh Toolbox (1993), List
            // Manager, LAddToCell.
            let length = usize::from(cpu.gpr[4] as u16);
            let bytes = ppc_memory_read_bytes(memory, cpu.gpr[3], length as u32);
            let v = (cpu.gpr[5] >> 16) as u16 as i16;
            let h = cpu.gpr[5] as u16 as i16;
            if let Some(bytes) = bytes {
                list_manager.with_record_mut(cpu.gpr[6], |record| {
                    if ppc_list_cell_index(record, v, h).is_some() {
                        record.cells.entry((v, h)).or_default().extend(bytes);
                        let mut allocator = PpcProcessAllocatorView {
                            memory_manager: process_memory_manager,
                        };
                        let result = ppc_list_sync_guest_storage(
                            Some(&mut allocator),
                            memory,
                            heap_cursor,
                            heap_limit,
                            last_mem_error,
                            handles,
                            record,
                        );
                        *last_mem_error = result;
                        if record.draw_enabled {
                            ppc_list_redraw(
                                memory,
                                handles,
                                controls,
                                gworlds,
                                vfs_resources,
                                current_resource_refnum,
                                record,
                            );
                        }
                    }
                });
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LDraw => {
            // LDraw(theCell, lHandle) draws one cell even while automatic
            // drawing is off. Redrawing the list paints that cell along
            // with the visible cells around it.
            let v = (cpu.gpr[3] >> 16) as u16 as i16;
            let h = cpu.gpr[3] as u16 as i16;
            list_manager.with_record_ref(cpu.gpr[4], |record| {
                if ppc_list_cell_index(record, v, h).is_some() {
                    ppc_list_redraw(
                        memory,
                        handles,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        record,
                    );
                }
            });
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LGetCell => {
            let length_ptr = cpu.gpr[4];
            let requested = usize::from(
                (memory.read_u16_be(length_ptr).unwrap_or(0) as i16).max(0) as u16,
            );
            let v = (cpu.gpr[5] >> 16) as u16 as i16;
            let h = cpu.gpr[5] as u16 as i16;
            list_manager.with_record_ref(cpu.gpr[6], |record| {
                if ppc_list_cell_index(record, v, h).is_some() {
                    let bytes = record.cells.get(&(v, h)).map(Vec::as_slice).unwrap_or(&[]);
                    // More Macintosh Toolbox (1993), pp. 4-82--4-83: dataLen is
                    // an in/out buffer capacity. Copy up to dataLen bytes and
                    // write back the number of bytes actually copied.
                    let copy_len = bytes.len().min(requested);
                    if copy_len == 0
                        || memory.write_bytes(cpu.gpr[3], &bytes[..copy_len]).is_some()
                    {
                        let _ = memory.write_u16_be(length_ptr, copy_len as u16);
                    }
                }
            });
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LClick => {
            let v = (cpu.gpr[3] >> 16) as u16 as i16;
            let h = cpu.gpr[3] as u16 as i16;
            let modifiers = cpu.gpr[4] as u16;
            let mut double_click = false;
            list_manager.with_record_mut(cpu.gpr[5], |record| {
                if let Some(list_ptr) = memory.read_u32_be(record.handle).filter(|ptr| *ptr != 0) {
                    let active = memory
                        .read_u8(list_ptr + PPC_LIST_ACTIVE_OFFSET)
                        .unwrap_or(1)
                        != 0;
                    if let Some(view) = ppc_read_rect(memory, list_ptr + PPC_LIST_VIEW_OFFSET)
                        .filter(|view| {
                            active && v >= view.0 && v < view.2 && h >= view.1 && h < view.3
                        })
                    {
                        let visible = ppc_read_rect(memory, list_ptr + PPC_LIST_VISIBLE_OFFSET)
                            .unwrap_or(record.data_bounds);
                        let cell_v = memory
                            .read_u16_be(list_ptr + PPC_LIST_CELL_SIZE_OFFSET)
                            .unwrap_or(1) as i16;
                        let cell_h = memory
                            .read_u16_be(list_ptr + PPC_LIST_CELL_SIZE_OFFSET + 2)
                            .unwrap_or(1) as i16;
                        let row = visible
                            .0
                            .saturating_add(v.saturating_sub(view.0) / cell_v.max(1));
                        let column = visible
                            .1
                            .saturating_add(h.saturating_sub(view.1) / cell_h.max(1));
                        if ppc_list_cell_index(record, row, column).is_some() {
                            let previous_time = memory
                                .read_u32_be(list_ptr + PPC_LIST_CLICK_TIME_OFFSET)
                                .unwrap_or(0);
                            let previous_v = memory
                                .read_u16_be(list_ptr + PPC_LIST_LAST_CLICK_OFFSET)
                                .unwrap_or(u16::MAX)
                                as i16;
                            let previous_h = memory
                                .read_u16_be(list_ptr + PPC_LIST_LAST_CLICK_OFFSET + 2)
                                .unwrap_or(u16::MAX)
                                as i16;
                            let double_time = memory
                                .read_u32_be(crate::memory::globals::addr::DOUBLE_TIME)
                                .unwrap_or(PPC_DEFAULT_DOUBLE_TIME_TICKS);
                            double_click = previous_time != 0
                                && previous_v == row
                                && previous_h == column
                                && tick_count.wrapping_sub(previous_time) <= double_time;
                            if modifiers & 0x0300 == 0 {
                                record.selected.clear();
                                record.selected.insert((row, column));
                            } else if modifiers & 0x0100 != 0 {
                                if !record.selected.remove(&(row, column)) {
                                    record.selected.insert((row, column));
                                }
                            } else {
                                record.selected.insert((row, column));
                            }
                            record.last_click = (row, column);
                            record.last_click_tick = tick_count;
                            let _ =
                                memory.write_u16_be(list_ptr + PPC_LIST_CLICK_LOC_OFFSET, v as u16);
                            let _ = memory
                                .write_u16_be(list_ptr + PPC_LIST_CLICK_LOC_OFFSET + 2, h as u16);
                            let _ =
                                memory.write_u16_be(list_ptr + PPC_LIST_MOUSE_LOC_OFFSET, v as u16);
                            let _ = memory
                                .write_u16_be(list_ptr + PPC_LIST_MOUSE_LOC_OFFSET + 2, h as u16);
                            let _ = memory
                                .write_u16_be(list_ptr + PPC_LIST_LAST_CLICK_OFFSET, row as u16);
                            let _ = memory.write_u16_be(
                                list_ptr + PPC_LIST_LAST_CLICK_OFFSET + 2,
                                column as u16,
                            );
                            let _ = memory
                                .write_u32_be(list_ptr + PPC_LIST_CLICK_TIME_OFFSET, tick_count);
                            let mut allocator = PpcProcessAllocatorView {
                                memory_manager: process_memory_manager,
                            };
                            let result = ppc_list_sync_guest_storage(
                                Some(&mut allocator),
                                memory,
                                heap_cursor,
                                heap_limit,
                                last_mem_error,
                                handles,
                                record,
                            );
                            *last_mem_error = result;
                            if record.draw_enabled {
                                ppc_list_redraw(
                                    memory,
                                    handles,
                                    controls,
                                    gworlds,
                                    vfs_resources,
                                    current_resource_refnum,
                                    record,
                                );
                            }
                        }
                    }
                }
            });
            Some(PpcImportAction::Return(u32::from(double_click)))
        }
        PpcImportDispatcherTarget::LActivate => {
            let active = cpu.gpr[3] != 0;
            list_manager.with_record_mut(cpu.gpr[4], |record| {
                record.active = active;
                if let Some(list_ptr) = memory.read_u32_be(record.handle).filter(|ptr| *ptr != 0) {
                    let _ = memory.write_u8(list_ptr + PPC_LIST_ACTIVE_OFFSET, u8::from(active));
                    for offset in [PPC_LIST_VSCROLL_OFFSET, PPC_LIST_HSCROLL_OFFSET] {
                        let control_handle = memory.read_u32_be(list_ptr + offset).unwrap_or(0);
                        if let Some(control) = ppc_control_ptr(memory, control_handle) {
                            // LActivate: IM IV-276 describes hiding the bars.
                            // Mac OS 8.1 keeps contrlVis and sets contrlHilite=255
                            // (BasiliskII/SheepShaver probe).
                            let _ = memory.write_u8(
                                control + PPC_CONTROL_HILITE_OFFSET,
                                if active { 0 } else { 0xff },
                            );
                        }
                    }
                    if record.draw_enabled {
                        ppc_list_redraw(
                            memory,
                            handles,
                            controls,
                            gworlds,
                            vfs_resources,
                            current_resource_refnum,
                            record,
                        );
                    }
                }
            });
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LSetDrawingMode => {
            let draw_enabled = cpu.gpr[3] != 0;
            list_manager.with_record_mut(cpu.gpr[4], |record| {
                record.draw_enabled = draw_enabled;
                if let Some(list_ptr) = memory.read_u32_be(record.handle).filter(|ptr| *ptr != 0) {
                    for offset in [PPC_LIST_VSCROLL_OFFSET, PPC_LIST_HSCROLL_OFFSET] {
                        let control_handle = memory.read_u32_be(list_ptr + offset).unwrap_or(0);
                        if let Some(control) = ppc_control_ptr(memory, control_handle) {
                            // LDoDraw(FALSE) disables cell drawing, not control
                            // visibility (IM IV-275; Mac OS 8.1 oracle probe).
                            if draw_enabled {
                                let _ = memory.write_u8(control + PPC_CONTROL_VISIBLE_OFFSET, 0xff);
                            }
                        }
                    }
                }
                if draw_enabled {
                    ppc_list_redraw(
                        memory,
                        handles,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        record,
                    );
                }
            });
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LScroll => {
            // More Macintosh Toolbox (1993), pp. 4-89--4-90: scrolling is
            // pinned to dataBounds and redraws when automatic drawing is on.
            let d_cols = cpu.gpr[3] as u16 as i16;
            let d_rows = cpu.gpr[4] as u16 as i16;
            list_manager.with_record_mut(cpu.gpr[5], |record| {
                ppc_list_set_visible_origin(
                    record,
                    record.visible.0.saturating_add(d_rows),
                    record.visible.1.saturating_add(d_cols),
                );
                let result = ppc_list_sync_guest_visible(memory, record);
                *last_mem_error = result;
                if record.draw_enabled {
                    ppc_list_redraw(
                        memory,
                        handles,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        record,
                    );
                }
            });
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LAddColumn => {
            // More Macintosh Toolbox (LAddColumn): inserts count empty columns
            // before colNum (pinned to dataBounds) and returns the number of
            // the first inserted column; existing columns move right.
            let count = cpu.gpr[3] as u16 as i16;
            let requested_column = cpu.gpr[4] as u16 as i16;
            let mut added_column = requested_column;
            list_manager.with_record_mut(cpu.gpr[5], |record| {
                // Inside Macintosh: More Macintosh Toolbox (1993), pp. 4-88--4-89:
                // colNum outside dataBounds appends after the last column.
                let column =
                    if (record.data_bounds.1..record.data_bounds.3).contains(&requested_column) {
                        requested_column
                    } else {
                        record.data_bounds.3
                    };
                added_column = column;
                if count > 0 {
                    let shift = |(row, cell_column): (i16, i16)| {
                        if cell_column >= column {
                            (row, cell_column.saturating_add(count))
                        } else {
                            (row, cell_column)
                        }
                    };
                    record.cells = record
                        .cells
                        .drain()
                        .map(|(cell, bytes)| (shift(cell), bytes))
                        .collect();
                    record.selected = record.selected.iter().map(|&cell| shift(cell)).collect();
                    record.data_bounds.3 = record.data_bounds.3.saturating_add(count);
                    ppc_list_recompute_visible(record);
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    let result = ppc_list_sync_guest_storage(
                        Some(&mut allocator),
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        record,
                    );
                    *last_mem_error = result;
                    if record.draw_enabled {
                        ppc_list_redraw(
                            memory,
                            handles,
                            controls,
                            gworlds,
                            vfs_resources,
                            current_resource_refnum,
                            record,
                        );
                    }
                }
            });
            Some(PpcImportAction::Return(ppc_i16_result(added_column)))
        }
        PpcImportDispatcherTarget::LGetCellDataLocation => {
            // More Macintosh Toolbox (LGetCellDataLocation): the offset of
            // the cell's data in the cells handle and its length, or -1 in
            // both for a cell outside dataBounds. Cell data is stored in
            // row-major order, as ppc_list_sync_guest_storage lays it out.
            let (offset_ptr, length_ptr, cell) = (cpu.gpr[3], cpu.gpr[4], cpu.gpr[5]);
            let (v, h) = ((cell >> 16) as u16 as i16, cell as u16 as i16);
            let location = list_manager
                .with_record_ref(cpu.gpr[6], |record| {
                    let index = ppc_list_cell_index(record, v, h)?;
                    let cell_len = |cell: Option<(i16, i16)>| {
                        cell.and_then(|cell| record.cells.get(&cell))
                            .map_or(0, |bytes| bytes.len().min(0x7fff))
                    };
                    let offset = (0..index)
                        .map(|index| cell_len(ppc_list_cell_for_index(record, index)))
                        .sum::<usize>();
                    Some((offset.min(0x7fff) as i16, cell_len(Some((v, h))) as i16))
                })
                .flatten()
                .unwrap_or((-1, -1));
            let _ = memory.write_u16_be(offset_ptr, location.0 as u16);
            let _ = memory.write_u16_be(length_ptr, location.1 as u16);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LCellSize => {
            // More Macintosh Toolbox (LCellSize): sets cellSize, recomputes
            // the visible cells and redraws the list.
            let (v, h) = ((cpu.gpr[3] >> 16) as u16 as i16, cpu.gpr[3] as u16 as i16);
            list_manager.with_record_mut(cpu.gpr[4], |record| {
                record.cell_size = (v, h);
                ppc_list_recompute_visible(record);
                if let Some(list_ptr) = memory.read_u32_be(record.handle).filter(|ptr| *ptr != 0) {
                    let _ = memory.write_u16_be(list_ptr + PPC_LIST_CELL_SIZE_OFFSET, v as u16);
                    let _ = memory.write_u16_be(list_ptr + PPC_LIST_CELL_SIZE_OFFSET + 2, h as u16);
                }
                let result = ppc_list_sync_guest_geometry(memory, record);
                *last_mem_error = result;
                if record.draw_enabled {
                    ppc_list_redraw(
                        memory,
                        handles,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        record,
                    );
                }
            });
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LRect => {
            // More Macintosh Toolbox (LRect): the cell's rectangle in the
            // list port's local coordinates, measured from rView and the
            // first visible cell; an empty rectangle for a cell outside
            // dataBounds.
            let (rect_ptr, cell) = (cpu.gpr[3], cpu.gpr[4]);
            let (v, h) = ((cell >> 16) as u16 as i16, cell as u16 as i16);
            let cell_rect = |record: &PpcListRecord| {
                ppc_list_cell_index(record, v, h)?;
                let (cell_v, cell_h) = record.cell_size;
                let row = v.saturating_sub(record.visible.0).saturating_mul(cell_v);
                let column = h.saturating_sub(record.visible.1).saturating_mul(cell_h);
                let top = record.view_rect.0.saturating_add(row);
                let left = record.view_rect.1.saturating_add(column);
                Some((
                    top,
                    left,
                    top.saturating_add(cell_v),
                    left.saturating_add(cell_h),
                ))
            };
            let rect = list_manager
                .with_record_ref(cpu.gpr[5], cell_rect)
                .flatten()
                .unwrap_or((0, 0, 0, 0));
            let _ = ppc_write_rect(memory, rect_ptr, rect.0, rect.1, rect.2, rect.3);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LSize => {
            // More Macintosh Toolbox (1993), pp. 4-91--4-92: resize the
            // visible rectangle and redraw its contents as necessary.
            let width = cpu.gpr[3] as u16 as i16;
            let height = cpu.gpr[4] as u16 as i16;
            list_manager.with_record_mut(cpu.gpr[5], |record| {
                record.view_rect.2 = record.view_rect.0.saturating_add(height.max(0));
                record.view_rect.3 = record.view_rect.1.saturating_add(width.max(0));
                ppc_list_recompute_visible(record);
                let result = ppc_list_sync_guest_size(memory, record);
                *last_mem_error = result;
                if record.draw_enabled {
                    ppc_list_redraw(
                        memory,
                        handles,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        record,
                    );
                }
            });
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LUpdate => {
            list_manager.with_record_ref(cpu.gpr[4], |record| {
                if record.draw_enabled {
                    ppc_list_redraw(
                        memory,
                        handles,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        record,
                    );
                }
            });
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LAutoScroll => {
            list_manager.with_record_mut(cpu.gpr[3], |record| {
                // Only a cell out of view is brought to the top left corner; Mac
                // OS 9 leaves the list alone when the cell shows already. Like
                // LScroll, the new origin is pinned to the scroll bar range.
                let (top, left, bottom, right) = record.visible;
                let hidden = |&(row, column): &(i16, i16)| {
                    !(top..bottom).contains(&row) || !(left..right).contains(&column)
                };
                if let Some((row, column)) = record.selected.first().copied().filter(hidden) {
                    ppc_list_set_visible_origin(record, row, column);
                    *last_mem_error = ppc_list_sync_guest_visible(memory, record);
                    if record.draw_enabled {
                        ppc_list_redraw(
                            memory,
                            handles,
                            controls,
                            gworlds,
                            vfs_resources,
                            current_resource_refnum,
                            record,
                        );
                    }
                }
            });
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LLastClick => {
            // Cell LLastClick(ListHandle): the Cell result pointer arrives in r3.
            // Inside Macintosh: More Macintosh Toolbox (1993), p. 4-71.
            let cell = memory
                .read_u32_be(cpu.gpr[4])
                .filter(|ptr| *ptr != 0)
                .and_then(|list_ptr| memory.read_u32_be(list_ptr + PPC_LIST_LAST_CLICK_OFFSET))
                .unwrap_or(0xffff_ffff);
            if ppc_memory_can_write_bytes(memory, cpu.gpr[3], 4) {
                let _ = memory.write_u32_be(cpu.gpr[3], cell);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LSearch => {
            let requested = ppc_memory_read_bytes(memory, cpu.gpr[3], u32::from(cpu.gpr[4] as u16))
                .unwrap_or_default();
            let cell_ptr = cpu.gpr[6];
            let result = list_manager
                .with_record_ref(cpu.gpr[7], |record| {
                    let start_v = memory.read_u16_be(cell_ptr)? as i16;
                    let start_h = memory.read_u16_be(cell_ptr + 2)? as i16;
                    let start = ppc_list_cell_index(record, start_v, start_h)?;
                    let (columns, rows) = ppc_list_dimensions(record.data_bounds);
                    (start..columns.saturating_mul(rows)).find_map(|index| {
                        let cell = ppc_list_cell_for_index(record, index)?;
                        let bytes = record.cells.get(&cell).map(Vec::as_slice).unwrap_or(&[]);
                        (bytes.len() == requested.len()
                            && bytes
                                .iter()
                                .zip(&requested)
                                .all(|(left, right)| left.eq_ignore_ascii_case(right)))
                        .then_some(cell)
                    })
                })
                .flatten();
            if let Some((v, h)) = result {
                let _ = memory.write_u16_be(cell_ptr, v as u16);
                let _ = memory.write_u16_be(cell_ptr + 2, h as u16);
                Some(PpcImportAction::Return(1))
            } else {
                Some(PpcImportAction::Return(0))
            }
        }
        _ => None,
    }
}

/// Scrolls a list along one axis to the first row or column `target` picks,
/// and redraws it when it moved.
#[allow(clippy::too_many_arguments)]
fn ppc_list_scroll_to(
    memory: &mut PpcSectionMem,
    list_manager: &mut ProcessListManagerState,
    last_mem_error: &mut i16,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    list: u32,
    vertical: bool,
    target: impl FnOnce(&PpcListRecord) -> i16,
) {
    list_manager.with_record_mut(list, |record| {
        let before = record.visible;
        let origin = target(record);
        if vertical {
            ppc_list_set_visible_origin(record, origin, before.1);
        } else {
            ppc_list_set_visible_origin(record, before.0, origin);
        }
        *last_mem_error = ppc_list_sync_guest_visible(memory, record);
        if record.draw_enabled && record.visible != before {
            ppc_list_redraw(
                memory,
                handles,
                controls,
                gworlds,
                vfs_resources,
                current_resource_refnum,
                record,
            );
        }
    });
}

/// LClick in one of the list's scroll bars: tracks the mouse there until the
/// button is released and scrolls the list, or returns `None` for a point
/// anywhere else. Inside Macintosh Volume IV (1986), p. IV-273: LClick is also
/// called for the scroll bars, and keeps control until the mouse is released.
pub(super) fn ppc_list_track_scroll_bar(
    context: dispatch_control::PpcControlDispatchContext<'_>,
    list_manager: &mut ProcessListManagerState,
    tick_count: u32,
) -> Option<PpcImportAction> {
    let dispatch_control::PpcControlDispatchContext {
        cpu,
        memory,
        window_list,
        param_text,
        process_memory_manager,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        controls,
        gworlds,
        screen_clut,
        toolbox_startup,
        event_queue,
        input,
        vfs_resources,
        current_resource_refnum,
        last_resource_error,
        ..
    } = context;
    let (point, modifiers, list) = (cpu.gpr[3], cpu.gpr[4], cpu.gpr[5]);
    let call = [point, modifiers, list, cpu.gpr[1], cpu.lr];
    let resumed = toolbox_startup
        .list_scroll_tracking
        .take()
        .filter(|tracking| tracking.call == call);
    let mut tracking = match resumed {
        Some(tracking) => tracking,
        None => {
            list_manager.with_record_ref(list, |_| ())?;
            let list_ptr = memory.read_u32_be(list).filter(|ptr| *ptr != 0)?;
            let (v, h) = ((point >> 16) as u16 as i16, point as u16 as i16);
            [
                (PPC_LIST_VSCROLL_OFFSET, true),
                (PPC_LIST_HSCROLL_OFFSET, false),
            ]
            .into_iter()
            .find_map(|(offset, vertical)| {
                let control = memory
                    .read_u32_be(list_ptr + offset)
                    .filter(|handle| *handle != 0)?;
                let part = ppc_control_part_at_point(memory, controls, control, v, h)?;
                Some(PpcListScrollTracking {
                    call,
                    control,
                    vertical,
                    part,
                    pressed: false,
                    next_step: tick_count,
                })
            })?
        }
    };
    let PpcListScrollTracking {
        control,
        vertical,
        part,
        ..
    } = tracking;
    if part == 129 {
        // The scroll box: TrackControl draws the outline and sets the value.
        (cpu.gpr[3], cpu.gpr[4], cpu.gpr[5]) = (control, point, 0);
        let action = ppc_dispatch_legacy_control(
            PpcLegacyControlOperation::TrackControl,
            cpu,
            window_list,
            param_text,
            process_memory_manager,
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            controls,
            gworlds,
            screen_clut,
            toolbox_startup,
            event_queue,
            input,
            vfs_resources,
            current_resource_refnum,
            last_resource_error,
        );
        (cpu.gpr[3], cpu.gpr[4], cpu.gpr[5]) = (point, modifiers, list);
        if let Some(action @ PpcImportAction::Yield(_)) = action {
            toolbox_startup.list_scroll_tracking = Some(tracking);
            return Some(action);
        }
        if let Some(value) = ppc_control_ptr(memory, control)
            .and_then(|control| memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET))
        {
            ppc_list_scroll_to(
                memory,
                list_manager,
                last_mem_error,
                handles,
                controls,
                gworlds,
                vfs_resources,
                current_resource_refnum,
                list,
                vertical,
                |_| value as i16,
            );
        }
        return Some(PpcImportAction::Return(0));
    }
    let first = resumed.is_none();
    let input = if first {
        input
    } else {
        ppc_button_tracking_input(event_queue, input)
    };
    let over_part = {
        let owner = ppc_control_ptr(memory, control)
            .and_then(|control| memory.read_u32_be(control + PPC_CONTROL_OWNER_OFFSET))
            .unwrap_or(0);
        ppc_live_quickdraw_surface(memory, gworlds, owner).is_some_and(|surface| {
            let (left, top) = surface.local_point((0, 0));
            ppc_control_part_at_point(
                memory,
                controls,
                control,
                ppc_i32_to_i16_saturating(i32::from(input.mouse_v) - top),
                ppc_i32_to_i16_saturating(i32::from(input.mouse_h) - left),
            ) == Some(part)
        })
    };
    let pressed = input.mouse_button && over_part;
    let show = |memory: &mut PpcSectionMem, pressed| {
        let _ = ppc_show_scroll_part(
            memory,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            control,
            part,
            pressed,
        );
    };
    // The first step answers the click itself, however soon the button is up.
    let step =
        first || (pressed && dispatch_event::ppc_tick_is_due(tick_count, tracking.next_step));
    if tracking.pressed && (step || !pressed) {
        show(memory, false);
        tracking.pressed = false;
    }
    if step {
        ppc_list_scroll_to(
            memory,
            list_manager,
            last_mem_error,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            list,
            vertical,
            |record| {
                let (first, view, cell) = if vertical {
                    let view = record.view_rect.2.saturating_sub(record.view_rect.0);
                    (record.visible.0, view, record.cell_size.0)
                } else {
                    let view = record.view_rect.3.saturating_sub(record.view_rect.1);
                    (record.visible.1, view, record.cell_size.1)
                };
                // A page is every whole cell in view; Mac OS 9 repeats none.
                let page = (view / cell.max(1)).max(1);
                match part {
                    20 => first.saturating_sub(1),
                    21 => first.saturating_add(1),
                    22 => first.saturating_sub(page),
                    _ => first.saturating_add(page),
                }
            },
        );
        tracking.next_step = tick_count.wrapping_add(if first {
            PPC_LIST_SCROLL_REPEAT_DELAY
        } else {
            PPC_LIST_SCROLL_REPEAT_INTERVAL
        });
    }
    if pressed && !tracking.pressed {
        show(memory, true);
        tracking.pressed = true;
    }
    if input.mouse_button {
        toolbox_startup.list_scroll_tracking = Some(tracking);
        return Some(PpcImportAction::Yield(u64::MAX));
    }
    Some(PpcImportAction::Return(0))
}

fn ppc_list_dimensions(bounds: (i16, i16, i16, i16)) -> (usize, usize) {
    (
        usize::try_from(i32::from(bounds.3) - i32::from(bounds.1)).unwrap_or(0),
        usize::try_from(i32::from(bounds.2) - i32::from(bounds.0)).unwrap_or(0),
    )
}

fn ppc_list_visible_rect(
    view_rect: (i16, i16, i16, i16),
    data_bounds: (i16, i16, i16, i16),
    cell_size: (i16, i16),
) -> (i16, i16, i16, i16) {
    // More Macintosh Toolbox (1993), pp. 4-70--4-72 and 4-91--4-92:
    // visible includes any cell that intersects the view, so partial cells
    // round up to the next row or column.
    let (columns, rows) = ppc_list_dimensions(data_bounds);
    let cell_v = cell_size.0.max(1);
    let cell_h = cell_size.1.max(1);
    let view_height = (i32::from(view_rect.2) - i32::from(view_rect.0)).max(0);
    let view_width = (i32::from(view_rect.3) - i32::from(view_rect.1)).max(0);
    let visible_rows = usize::try_from((view_height + i32::from(cell_v) - 1) / i32::from(cell_v))
        .unwrap_or(0)
        .max(1)
        .min(rows);
    let visible_columns = usize::try_from((view_width + i32::from(cell_h) - 1) / i32::from(cell_h))
        .unwrap_or(0)
        .max(1)
        .min(columns);
    (
        data_bounds.0,
        data_bounds.1,
        data_bounds.0.saturating_add(visible_rows as i16),
        data_bounds.1.saturating_add(visible_columns as i16),
    )
}

fn ppc_list_set_visible_origin(record: &mut PpcListRecord, row: i16, column: i16) {
    record.set_visible_origin(row, column);
}

fn ppc_list_recompute_visible(record: &mut PpcListRecord) {
    let old_origin = (record.visible.0, record.visible.1);
    record.visible = ppc_list_visible_rect(record.view_rect, record.data_bounds, record.cell_size);
    ppc_list_set_visible_origin(record, old_origin.0, old_origin.1);
}

pub(super) fn ppc_list_cell_index(record: &PpcListRecord, v: i16, h: i16) -> Option<usize> {
    let (columns, rows) = ppc_list_dimensions(record.data_bounds);
    let column = usize::try_from(i32::from(h) - i32::from(record.data_bounds.1)).ok()?;
    let row = usize::try_from(i32::from(v) - i32::from(record.data_bounds.0)).ok()?;
    (column < columns && row < rows).then(|| row * columns + column)
}

fn ppc_list_cell_for_index(record: &PpcListRecord, index: usize) -> Option<(i16, i16)> {
    let (columns, rows) = ppc_list_dimensions(record.data_bounds);
    if columns == 0 || index >= columns.saturating_mul(rows) {
        return None;
    }
    Some((
        record
            .data_bounds
            .0
            .saturating_add((index / columns) as i16),
        record
            .data_bounds
            .1
            .saturating_add((index % columns) as i16),
    ))
}

fn ppc_list_scrollbar_bounds(record: &PpcListRecord, vertical: bool) -> (i16, i16, i16, i16) {
    // More Macintosh Toolbox (1993), pp. 4-75--4-76: standard list scroll
    // bars occupy the one-pixel border outside rView and a 16-pixel strip.
    if vertical {
        (
            record.view_rect.0.saturating_sub(1),
            record.view_rect.3,
            record.view_rect.2.saturating_add(1),
            record.view_rect.3.saturating_add(16),
        )
    } else {
        (
            record.view_rect.2,
            record.view_rect.1.saturating_sub(1),
            record.view_rect.2.saturating_add(16),
            record.view_rect.3.saturating_add(1),
        )
    }
}

fn ppc_list_scrollbar_limits(record: &PpcListRecord, vertical: bool) -> (i16, i16, i16) {
    record.scrollbar_limits(vertical)
}

fn ppc_list_sync_guest_scrollbars(memory: &mut PpcSectionMem, record: &PpcListRecord) -> i16 {
    let Some(list_ptr) = memory.read_u32_be(record.handle).filter(|ptr| *ptr != 0) else {
        return PPC_PARAM_ERR;
    };
    for (offset, vertical) in [
        (PPC_LIST_VSCROLL_OFFSET, true),
        (PPC_LIST_HSCROLL_OFFSET, false),
    ] {
        let control_handle = memory.read_u32_be(list_ptr + offset).unwrap_or(0);
        let Some(control) = ppc_control_ptr(memory, control_handle) else {
            continue;
        };
        let (top, left, bottom, right) = ppc_list_scrollbar_bounds(record, vertical);
        let (value, min, max) = ppc_list_scrollbar_limits(record, vertical);
        if ppc_write_rect(
            memory,
            control + PPC_CONTROL_RECT_OFFSET,
            top,
            left,
            bottom,
            right,
        )
        .is_none()
            || memory
                .write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, value as u16)
                .is_none()
            || memory
                .write_u16_be(control + PPC_CONTROL_MIN_OFFSET, min as u16)
                .is_none()
            || memory
                .write_u16_be(control + PPC_CONTROL_MAX_OFFSET, max as u16)
                .is_none()
        {
            return PPC_PARAM_ERR;
        }
    }
    PPC_NO_ERR
}

fn ppc_list_sync_guest_geometry(memory: &mut PpcSectionMem, record: &PpcListRecord) -> i16 {
    let Some(list_ptr) = memory.read_u32_be(record.handle).filter(|ptr| *ptr != 0) else {
        return PPC_PARAM_ERR;
    };
    if ppc_write_rect(
        memory,
        list_ptr + PPC_LIST_VIEW_OFFSET,
        record.view_rect.0,
        record.view_rect.1,
        record.view_rect.2,
        record.view_rect.3,
    )
    .is_none()
        || ppc_write_rect(
            memory,
            list_ptr + PPC_LIST_VISIBLE_OFFSET,
            record.visible.0,
            record.visible.1,
            record.visible.2,
            record.visible.3,
        )
        .is_none()
    {
        return PPC_PARAM_ERR;
    }
    ppc_list_sync_guest_scrollbars(memory, record)
}

fn ppc_list_sync_guest_visible(memory: &mut PpcSectionMem, record: &PpcListRecord) -> i16 {
    let Some(list_ptr) = memory.read_u32_be(record.handle).filter(|ptr| *ptr != 0) else {
        return PPC_PARAM_ERR;
    };
    if ppc_write_rect(
        memory,
        list_ptr + PPC_LIST_VISIBLE_OFFSET,
        record.visible.0,
        record.visible.1,
        record.visible.2,
        record.visible.3,
    )
    .is_none()
    {
        return PPC_PARAM_ERR;
    }
    ppc_list_sync_guest_scrollbars(memory, record)
}

fn ppc_list_sync_guest_size(memory: &mut PpcSectionMem, record: &PpcListRecord) -> i16 {
    let Some(list_ptr) = memory.read_u32_be(record.handle).filter(|ptr| *ptr != 0) else {
        return PPC_PARAM_ERR;
    };
    if memory
        .write_u16_be(
            list_ptr + PPC_LIST_VIEW_OFFSET + 4,
            record.view_rect.2 as u16,
        )
        .is_none()
        || memory
            .write_u16_be(
                list_ptr + PPC_LIST_VIEW_OFFSET + 6,
                record.view_rect.3 as u16,
            )
            .is_none()
    {
        return PPC_PARAM_ERR;
    }
    ppc_list_sync_guest_visible(memory, record)
}

fn ppc_list_sync_guest_storage(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    record: &PpcListRecord,
) -> i16 {
    let (columns, rows) = ppc_list_dimensions(record.data_bounds);
    let cell_count = columns.saturating_mul(rows);
    let offsets_size = (cell_count as u32).saturating_add(1).saturating_mul(2);
    let list_size = PPC_LIST_REC_MIN_SIZE.max(PPC_LIST_CELL_ARRAY_OFFSET + offsets_size);
    let result = ppc_allocator_view_resize_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        record.handle,
        list_size,
    );
    if result != PPC_NO_ERR {
        return result;
    }
    let data_size = (0..cell_count).fold(0u32, |size, index| {
        let bytes = ppc_list_cell_for_index(record, index)
            .and_then(|cell| record.cells.get(&cell))
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        size.saturating_add(bytes.len().min(0x7fff) as u32)
    });
    if data_size > 32_000 {
        return PPC_MEM_FULL_ERR;
    }
    let result = ppc_allocator_view_resize_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        record.cells_handle,
        data_size,
    );
    if result != PPC_NO_ERR {
        return result;
    }
    let result = ppc_list_sync_guest_geometry(memory, record);
    if result != PPC_NO_ERR {
        return result;
    }
    let Some(list_ptr) = memory.read_u32_be(record.handle).filter(|ptr| *ptr != 0) else {
        return PPC_PARAM_ERR;
    };
    if ppc_write_rect(
        memory,
        list_ptr + PPC_LIST_DATA_BOUNDS_OFFSET,
        record.data_bounds.0,
        record.data_bounds.1,
        record.data_bounds.2,
        record.data_bounds.3,
    )
    .is_none()
        || memory
            .write_u32_be(list_ptr + PPC_LIST_CELLS_OFFSET, record.cells_handle)
            .is_none()
        || memory
            .write_u16_be(
                list_ptr + PPC_LIST_MAX_INDEX_OFFSET,
                cell_count.saturating_mul(2).min(u16::MAX as usize) as u16,
            )
            .is_none()
    {
        return PPC_PARAM_ERR;
    }
    let data_ptr = memory.read_u32_be(record.cells_handle).unwrap_or(0);
    let mut offset = 0u16;
    for index in 0..cell_count {
        let cell = ppc_list_cell_for_index(record, index)
            .expect("List Manager index is inside dataBounds");
        let bytes = record.cells.get(&cell).map(Vec::as_slice).unwrap_or(&[]);
        let selection = if record.selected.contains(&cell) {
            0x8000
        } else {
            0
        };
        let _ = memory.write_u16_be(
            list_ptr + PPC_LIST_CELL_ARRAY_OFFSET + index as u32 * 2,
            selection | offset,
        );
        if !bytes.is_empty()
            && memory
                .write_bytes(data_ptr + u32::from(offset), bytes)
                .is_none()
        {
            return PPC_PARAM_ERR;
        }
        offset = offset.saturating_add(bytes.len().min(0x7fff) as u16);
    }
    let _ = memory.write_u16_be(
        list_ptr + PPC_LIST_CELL_ARRAY_OFFSET + cell_count as u32 * 2,
        offset,
    );
    PPC_NO_ERR
}

#[allow(clippy::too_many_arguments)]
fn ppc_list_new(
    cpu: &PpcCpu,
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &mut Vec<PpcControlRecord>,
    list_manager: &mut ProcessListManagerState,
) -> u32 {
    let (Some(view), Some(data_bounds)) = (
        ppc_read_rect(memory, cpu.gpr[3]),
        ppc_read_rect(memory, cpu.gpr[4]),
    ) else {
        return 0;
    };
    let (columns, rows) = ppc_list_dimensions(data_bounds);
    let Some(cell_count) = columns
        .checked_mul(rows)
        .filter(|count| *count <= i16::MAX as usize)
    else {
        return 0;
    };
    let list_handle = ppc_allocator_view_allocate_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        PPC_LIST_REC_MIN_SIZE + (cell_count as u32 + 1) * 2,
        true,
    );
    let cells_handle = ppc_allocator_view_allocate_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        0,
        true,
    );
    let Some(list_ptr) = memory.read_u32_be(list_handle).filter(|ptr| *ptr != 0) else {
        return 0;
    };
    let mut cell_v = (cpu.gpr[5] >> 16) as u16 as i16;
    let mut cell_h = cpu.gpr[5] as u16 as i16;
    if cell_v <= 0 {
        let font = ppc_current_text_font(memory, cpu.gpr[7]);
        let size = memory
            .read_u16_be(cpu.gpr[7].wrapping_add(PPC_CGRAF_PORT_TX_SIZE_OFFSET))
            .unwrap_or(PPC_QD_TEXT_SIZE_SYSTEM as u16) as i16;
        let (face, scale) = get_font_face_scaled(font, size);
        cell_v = face
            .metrics
            .ascent
            .saturating_add(face.metrics.descent)
            .saturating_add(face.metrics.leading)
            .saturating_mul(scale)
            .max(1);
    }
    if cell_h <= 0 {
        cell_h = if columns == 0 {
            1
        } else {
            (view.3.saturating_sub(view.1) / columns as i16).max(1)
        };
    }
    let visible = ppc_list_visible_rect(view, data_bounds, (cell_v, cell_h));
    let scroll_horiz = cpu.gpr[10] != 0;
    let scroll_vert = ppc_parameter_area_slot_addr(cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
        .and_then(|slot| memory.read_u32_be(slot))
        .unwrap_or(0)
        != 0;
    let draw_enabled = cpu.gpr[8] != 0;
    let record = PpcListRecord {
        handle: list_handle,
        cells_handle,
        view_rect: view,
        data_bounds,
        cell_size: (cell_v, cell_h),
        visible,
        port: cpu.gpr[7],
        draw_enabled,
        active: true,
        cells: std::collections::HashMap::new(),
        selected: std::collections::BTreeSet::new(),
        last_click: (-1, -1),
        last_click_tick: 0,
        definition: 0,
        definition_messages: Default::default(),
    };
    let v_scroll = if scroll_vert {
        ppc_new_control_record_values(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            controls,
            record.port,
            ppc_list_scrollbar_bounds(&record, true),
            &[],
            draw_enabled,
            ppc_list_scrollbar_limits(&record, true).0,
            ppc_list_scrollbar_limits(&record, true).1,
            ppc_list_scrollbar_limits(&record, true).2,
            16,
            0,
        )
    } else {
        0
    };
    let h_scroll = if scroll_horiz {
        ppc_new_control_record_values(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            controls,
            record.port,
            ppc_list_scrollbar_bounds(&record, false),
            &[],
            draw_enabled,
            ppc_list_scrollbar_limits(&record, false).0,
            ppc_list_scrollbar_limits(&record, false).1,
            ppc_list_scrollbar_limits(&record, false).2,
            16,
            0,
        )
    } else {
        0
    };
    if ppc_write_rect(
        memory,
        list_ptr + PPC_LIST_VIEW_OFFSET,
        view.0,
        view.1,
        view.2,
        view.3,
    )
    .is_none()
        || memory
            .write_u32_be(list_ptr + PPC_LIST_PORT_OFFSET, cpu.gpr[7])
            .is_none()
        || memory
            .write_u32_be(list_ptr + PPC_LIST_VSCROLL_OFFSET, v_scroll)
            .is_none()
        || memory
            .write_u32_be(list_ptr + PPC_LIST_HSCROLL_OFFSET, h_scroll)
            .is_none()
        || memory
            .write_u8(list_ptr + PPC_LIST_SEL_FLAGS_OFFSET, 0)
            .is_none()
        || memory
            .write_u8(list_ptr + PPC_LIST_ACTIVE_OFFSET, 1)
            .is_none()
        || memory
            .write_u16_be(
                list_ptr + PPC_LIST_INDENT_OFFSET,
                cell_v.saturating_sub(3) as u16,
            )
            .is_none()
        || memory
            .write_u16_be(list_ptr + PPC_LIST_INDENT_OFFSET + 2, 1)
            .is_none()
        || memory
            .write_u16_be(list_ptr + PPC_LIST_CELL_SIZE_OFFSET, cell_v as u16)
            .is_none()
        || memory
            .write_u16_be(list_ptr + PPC_LIST_CELL_SIZE_OFFSET + 2, cell_h as u16)
            .is_none()
        || ppc_write_rect(
            memory,
            list_ptr + PPC_LIST_VISIBLE_OFFSET,
            visible.0,
            visible.1,
            visible.2,
            visible.3,
        )
        .is_none()
        || memory
            .write_u8(list_ptr + PPC_LIST_FLAGS_OFFSET, 0)
            .is_none()
    {
        return 0;
    }
    if ppc_list_sync_guest_storage(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        &record,
    ) != PPC_NO_ERR
    {
        return 0;
    }
    list_manager.insert_record(list_handle, record);
    list_handle
}

pub(super) fn ppc_list_draw(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    record: &PpcListRecord,
) {
    let Some(list_ptr) = memory.read_u32_be(record.handle).filter(|ptr| *ptr != 0) else {
        return;
    };
    if super::dispatch_control_definition::ppc_list_has_application_definition(memory, record) {
        // An application LDEF draws each visible cell in response to
        // lDrawMsg, sent once the List Manager call returns (More Macintosh
        // Toolbox (1993), pp. 4-102--4-104). A newer redraw replaces any
        // draws still queued.
        let mut messages = record.definition_messages.borrow_mut();
        messages.retain(|&(message, _)| {
            message != super::dispatch_control_definition::PPC_LIST_DRAW_MSG
        });
        for row in record.visible.0..record.visible.2 {
            for column in record.visible.1..record.visible.3 {
                if ppc_list_cell_index(record, row, column).is_some() {
                    messages.push((
                        super::dispatch_control_definition::PPC_LIST_DRAW_MSG,
                        (row, column),
                    ));
                }
            }
        }
        return;
    }
    let Some((view_top, view_left, view_bottom, view_right)) =
        ppc_read_rect(memory, list_ptr + PPC_LIST_VIEW_OFFSET)
    else {
        return;
    };
    let Some(visible) = ppc_read_rect(memory, list_ptr + PPC_LIST_VISIBLE_OFFSET) else {
        return;
    };
    let cell_v = memory
        .read_u16_be(list_ptr + PPC_LIST_CELL_SIZE_OFFSET)
        .unwrap_or(1) as i16;
    let cell_h = memory
        .read_u16_be(list_ptr + PPC_LIST_CELL_SIZE_OFFSET + 2)
        .unwrap_or(1) as i16;
    let active = memory
        .read_u8(list_ptr + PPC_LIST_ACTIVE_OFFSET)
        .unwrap_or(1)
        != 0;
    let port = memory
        .read_u32_be(list_ptr + PPC_LIST_PORT_OFFSET)
        .unwrap_or(PPC_MAIN_GWORLD);
    if ppc_live_quickdraw_surface(memory, gworlds, port).is_none() {
        return;
    }
    let font = ppc_current_text_font(memory, port);
    let size = memory
        .read_u16_be(port.wrapping_add(PPC_CGRAF_PORT_TX_SIZE_OFFSET))
        .unwrap_or(PPC_QD_TEXT_SIZE_SYSTEM as u16) as i16;
    let (face, scale) = get_font_face_scaled(font, size);
    let ascent = face.metrics.ascent.saturating_mul(scale);
    for row in visible.0..visible.2 {
        for column in visible.1..visible.3 {
            if ppc_list_cell_index(record, row, column).is_none() {
                continue;
            }
            let top = view_top.saturating_add(row.saturating_sub(visible.0).saturating_mul(cell_v));
            let left =
                view_left.saturating_add(column.saturating_sub(visible.1).saturating_mul(cell_h));
            // List view coordinates are local to the list's port. Imaging
            // With QuickDraw (1994), pp. 2-9--2-10: map them through the
            // port's PixMap boundary before writing the backing pixels.
            let cell_rect = (
                top,
                left,
                top.saturating_add(cell_v).min(view_bottom),
                left.saturating_add(cell_h).min(view_right),
            );
            let selected = active && record.selected.contains(&(row, column));
            let background = if selected {
                PPC_RGB_BLACK
            } else {
                PPC_RGB_WHITE
            };
            let foreground = if selected {
                PPC_RGB_WHITE
            } else {
                PPC_RGB_BLACK
            };
            // The cell is drawn through the list's port, so the port's
            // visRgn and clipRgn bound it. A hidden window's visRgn is
            // empty, so nothing reaches the screen (Inside Macintosh
            // Volume I, I-283).
            let _ = ppc_paint_rect_bounds(memory, gworlds, port, cell_rect, background, None);
            // The standard LDEF draws each cell clipped to the cell
            // rectangle within rView, so a partly visible last row is cut
            // off at the list frame (Inside Macintosh: More Macintosh
            // Toolbox, 4-34; Mac OS 8.1 reference 15-lists).
            let _ = ppc_draw_text_bytes_clipped(
                memory,
                gworlds,
                port,
                (left.saturating_add(1), top.saturating_add(ascent)),
                font,
                size,
                PPC_QD_TEXT_MODE_SRC_OR,
                foreground,
                None,
                Some(cell_rect),
                record
                    .cells
                    .get(&(row, column))
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            );
        }
    }
}

/// Clears the part of the view below the last row and right of the last
/// column, where cells drawn before a scroll may remain.
fn ppc_list_erase_past_last_cell(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    record: &PpcListRecord,
) {
    let (top, left, bottom, right) = record.view_rect;
    let edge = |start: i16, first: i16, last: i16, cell: i16, end: i16| {
        let cells = i32::from(last.saturating_sub(first).max(0)) * i32::from(cell.max(1));
        i32::from(end).min(i32::from(start) + cells) as i16
    };
    let (first_row, first_column, last_row, last_column) = record.visible;
    let cells_bottom = edge(top, first_row, last_row, record.cell_size.0, bottom);
    let cells_right = edge(left, first_column, last_column, record.cell_size.1, right);
    for rect in [
        (cells_bottom, left, bottom, right),
        (top, cells_right, cells_bottom, right),
    ] {
        if rect.0 < rect.2 && rect.1 < rect.3 {
            let _ = ppc_paint_rect_bounds(memory, gworlds, record.port, rect, PPC_RGB_WHITE, None);
        }
    }
}

fn ppc_list_redraw(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    record: &PpcListRecord,
) {
    ppc_list_erase_past_last_cell(memory, gworlds, record);
    ppc_list_draw(memory, gworlds, record);
    let Some(list_ptr) = memory.read_u32_be(record.handle).filter(|ptr| *ptr != 0) else {
        return;
    };
    for offset in [PPC_LIST_VSCROLL_OFFSET, PPC_LIST_HSCROLL_OFFSET] {
        let Some(control_handle) = memory
            .read_u32_be(list_ptr + offset)
            .filter(|handle| *handle != 0)
        else {
            continue;
        };
        if !record.active {
            if let Some(control) = ppc_control_ptr(memory, control_handle) {
                // LUpdate's inactive-list scrollbar state on Mac OS 8.1.
                let _ = memory.write_u8(control + PPC_CONTROL_HILITE_OFFSET, 254);
            }
        }
        let _ = ppc_draw_control(
            memory,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            control_handle,
        );
    }
}
