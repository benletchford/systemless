//! Typed TextEdit dispatch for PowerPC imports.

use super::*;
use crate::event_queue::EventQueue;
use std::collections::HashMap;

/// Whether TEIdle on the record `te_handle` blinks its caret now, by the
/// shared rule (`crate::text_edit::caret_blink_due`). Inside Macintosh: Text
/// (1993), p. 2-51.
pub(super) fn ppc_te_idle_blink_due(
    memory: &mut PpcSectionMem,
    te_handle: u32,
    tick_count: u32,
) -> bool {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return false;
    };
    crate::text_edit::caret_blink_due(
        memory
            .read_u16_be(te_ptr + PPC_TE_ACTIVE_OFFSET)
            .unwrap_or(0)
            != 0,
        (
            memory
                .read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)
                .unwrap_or(0),
            memory
                .read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)
                .unwrap_or(0),
        ),
        tick_count,
        memory
            .read_u32_be(te_ptr + PPC_TE_CARET_TIME_OFFSET)
            .unwrap_or(0),
        crate::text_edit::caret_interval(
            memory.read_u32_be(crate::memory::globals::addr::CARET_TIME),
        ),
    )
}

/// Advance the blink timer for both TEIdle and the modal dialog loop.
/// Each caller repaints with its own background and text style.
pub(super) fn ppc_te_blink_if_due(
    memory: &mut PpcSectionMem,
    handle: u32,
    now: u32,
) -> bool {
    if !ppc_te_idle_blink_due(memory, handle, now) {
        return false;
    }
    let Some(ptr) = ppc_te_record_ptr(memory, handle) else {
        return false;
    };
    let state = memory.read_u16_be(ptr + PPC_TE_CARET_STATE_OFFSET).unwrap_or(0);
    let _ = memory.write_u16_be(
        ptr + PPC_TE_CARET_STATE_OFFSET,
        crate::text_edit::toggled_caret_state(state),
    );
    let _ = memory.write_u32_be(ptr + PPC_TE_CARET_TIME_OFFSET, now);
    true
}

/// TEIdle on the run loop's fast path, which the run loop takes only when no
/// blink is due (`ppc_te_idle_blink_due`): there is nothing to change or draw.
/// A due blink goes through the full dispatcher, which redraws the caret.
pub(super) fn dispatch_te_idle_fast(
    _cpu: &PpcCpu,
    _memory: &mut PpcSectionMem,
    _tick_count: u32,
) -> PpcImportAction {
    PpcImportAction::ReturnPreserve
}

pub(super) struct PpcTextEditDispatchContext<'a> {
    pub(super) binding: &'a PpcImportBinding,
    pub(super) cpu: &'a mut PpcCpu,
    pub(super) memory: &'a mut PpcSectionMem,
    pub(super) process_memory_manager: &'a mut ProcessNativeMemoryManager,
    pub(super) heap_cursor: &'a mut u32,
    pub(super) heap_limit: u32,
    pub(super) last_mem_error: &'a mut i16,
    pub(super) handles: &'a mut Vec<PpcHandleRecord>,
    pub(super) toolbox_startup: &'a mut PpcToolboxStartupState,
    pub(super) current_gworld: u32,
    pub(super) tick_count: u32,
    pub(super) quickdraw_text_mode: i16,
    pub(super) quickdraw_text_size: i16,
    pub(super) quickdraw_fore_color: &'a PpcRgbColor,
    pub(super) quickdraw_back_color: &'a PpcRgbColor,
    pub(super) quickdraw_fore_indices: &'a mut HashMap<u32, u8>,
    pub(super) scrap: &'a mut PpcScrapState,
    pub(super) gworlds: &'a mut [PpcGWorldRecord],
    pub(super) input: PpcInputSnapshot,
    pub(super) event_queue: &'a mut EventQueue,
}

pub(super) fn dispatch_textedit_import(
    context: PpcTextEditDispatchContext<'_>,
) -> Option<PpcImportAction> {
    let PpcTextEditDispatchContext {
        binding,
        cpu,
        memory,
        process_memory_manager,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        toolbox_startup,
        current_gworld,
        tick_count,
        quickdraw_text_mode,
        quickdraw_text_size,
        quickdraw_fore_color,
        quickdraw_back_color,
        quickdraw_fore_indices,
        scrap,
        gworlds,
        input,
        event_queue,
    } = context;

    match binding.dispatcher_target {
        PpcImportDispatcherTarget::TEInit => {
            toolbox_startup.text_edit_initialized = true;
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let handle = ppc_te_scrap_handle(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
            );
            *last_mem_error = if handle == 0 {
                PPC_MEM_FULL_ERR
            } else {
                PPC_NO_ERR
            };
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TENew | PpcImportDispatcherTarget::TEStyleNew => {
            // Universal Interfaces exposes both constructors as native C
            // functions taking pointers to the destination and view Rects.
            // Inside Macintosh: Text (1993), pp. 2-78 and 2-85 through 2-86.
            let styled = matches!(
                binding.dispatcher_target,
                PpcImportDispatcherTarget::TEStyleNew
            );
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let te_handle = ppc_te_initialize_record(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                cpu.gpr[3],
                cpu.gpr[4],
                current_gworld,
                tick_count,
                quickdraw_text_mode,
                quickdraw_text_size,
                *quickdraw_fore_color,
                styled,
            );
            scrap.text_edit.register(te_handle);
            *last_mem_error = if te_handle == 0 {
                PPC_MEM_FULL_ERR
            } else {
                PPC_NO_ERR
            };
            Some(PpcImportAction::Return(te_handle))
        }
        PpcImportDispatcherTarget::TESetStyle => {
            // Universal Interfaces TextEdit.h: TESetStyle's native PPC ABI
            // is (short mode, const TextStyle *, Boolean redraw, TEHandle).
            let te_handle = cpu.gpr[6];
            let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
                return Some(PpcImportAction::ReturnPreserve);
            };
            let mut start = usize::from(
                memory
                    .read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)
                    .unwrap_or(0),
            );
            let mut end = usize::from(
                memory
                    .read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)
                    .unwrap_or(0),
            );
            if end < start {
                std::mem::swap(&mut start, &mut end);
            }
            let insertion_point = start == end;
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let style_result = if insertion_point {
                ppc_te_set_null_style(memory, te_handle, cpu.gpr[3] as u16, cpu.gpr[4])
            } else {
                ppc_te_set_style_for_range(
                    Some(&mut allocator),
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    te_handle,
                    start,
                    end,
                    cpu.gpr[3] as u16,
                    cpu.gpr[4],
                    None,
                )
            };
            if style_result && !insertion_point && cpu.gpr[5] != 0 {
                let _ = ppc_te_recalculate_layout(
                    Some(&mut allocator),
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    te_handle,
                );
                ppc_te_redraw(
                    memory,
                    handles,
                    gworlds,
                    toolbox_startup,
                    te_handle,
                    current_gworld,
                    *quickdraw_fore_color,
                    *quickdraw_back_color,
                    quickdraw_fore_indices,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEUseStyleScrap => {
            // TextEdit.h exposes the native PPC ABI as (rangeStart, rangeEnd,
            // StScrpHandle, redraw, TEHandle). Each scrap run starts at an
            // offset relative to rangeStart. Text (1993), p. 2-106.
            let range_start = cpu.gpr[3] as i32;
            let range_end = cpu.gpr[4] as i32;
            let scrap_handle = cpu.gpr[5];
            let redraw = cpu.gpr[6] != 0;
            let te_handle = cpu.gpr[7];
            let (start, end) = if range_end < range_start {
                (range_end, range_start)
            } else {
                (range_start, range_end)
            };
            if ppc_te_apply_style_scrap_to_range(
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                te_handle,
                scrap_handle,
                start.max(0) as usize,
                end.max(0) as usize,
                false,
            ) {
                let mut allocator = PpcProcessAllocatorView {
                    memory_manager: process_memory_manager,
                };
                let _ = ppc_te_recalculate_layout(
                    Some(&mut allocator),
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    te_handle,
                );
                if redraw {
                    ppc_te_redraw(
                        memory,
                        handles,
                        gworlds,
                        toolbox_startup,
                        te_handle,
                        current_gworld,
                        *quickdraw_fore_color,
                        *quickdraw_back_color,
                        quickdraw_fore_indices,
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEContinuousStyle => {
            // TextEdit stores mode and TextStyle as caller-owned out
            // parameters. Return true only when every requested attribute is
            // continuous across the current selection.
            let result =
                ppc_te_continuous_style(memory, handles, cpu.gpr[3], cpu.gpr[4], cpu.gpr[5]);
            Some(PpcImportAction::Return(u32::from(result)))
        }
        PpcImportDispatcherTarget::TEGetText => {
            // Inside Macintosh: Text (1993), p. 2-83: TEGetText returns the
            // CharsHandle stored in TERec.hText.
            let text_handle = memory
                .read_u32_be(cpu.gpr[3])
                .filter(|ptr| *ptr != 0)
                .and_then(|ptr| memory.read_u32_be(ptr + PPC_TE_HTEXT_OFFSET))
                .unwrap_or(0);
            Some(PpcImportAction::Return(text_handle))
        }
        PpcImportDispatcherTarget::TEDispose => {
            // Inside Macintosh: Text (1993), p. 2-79: dispose the TERec, its
            // text handle, and every auxiliary handle owned by a styled TERec.
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            ppc_te_dispose(
                Some(&mut allocator),
                None,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                cpu.gpr[3],
            );
            scrap.text_edit.remove(&cpu.gpr[3]);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEActivate { active } => {
            // Inside Macintosh: Text (1993), pp. 2-49–2-50: TEActivate shows
            // the selection or the caret at once, restarting its blink;
            // TEDeactivate removes them. Both redraw the record, as on 68K.
            if let Some(te_ptr) = ppc_te_record_ptr(memory, cpu.gpr[3]) {
                let _ =
                    memory.write_u16_be(te_ptr + PPC_TE_ACTIVE_OFFSET, if active { 1 } else { 0 });
                if active {
                    let (caret_time, caret_state) = crate::text_edit::restarted_caret(tick_count);
                    let _ = memory.write_u32_be(te_ptr + PPC_TE_CARET_TIME_OFFSET, caret_time);
                    let _ = memory.write_u16_be(te_ptr + PPC_TE_CARET_STATE_OFFSET, caret_state);
                }
                ppc_te_redraw(
                    memory,
                    handles,
                    gworlds,
                    toolbox_startup,
                    cpu.gpr[3],
                    current_gworld,
                    *quickdraw_fore_color,
                    *quickdraw_back_color,
                    quickdraw_fore_indices,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TESetClickLoop => {
            // TESetClickLoop (InterfaceLib)
            // Installs the application click-loop procedure in the edit record.
            // PROCEDURE TESetClickLoop(clickProc: ProcPtr; hTE: TEHandle);
            // Inside Macintosh: Text (1993), p. 2-117.
            if let Some(te_ptr) = ppc_te_record_ptr(memory, cpu.gpr[4]) {
                let _ = memory.write_u32_be(te_ptr + PPC_TE_CLIK_LOOP_OFFSET, cpu.gpr[3]);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TESetSelect => {
            // Text (1993), pp. 2-51–2-52: native parameters are start, end,
            // TEHandle; the public TERec stores the clamped offsets as words.
            if let Some(te_ptr) = ppc_te_record_ptr(memory, cpu.gpr[5]) {
                let length = u32::from(
                    memory
                        .read_u16_be(te_ptr + PPC_TE_LENGTH_OFFSET)
                        .unwrap_or(0),
                );
                let start = cpu.gpr[3].min(i16::MAX as u32).min(length);
                let end = cpu.gpr[4].min(i16::MAX as u32).min(length);
                let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, start as u16);
                let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, end as u16);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TESetText => {
            // Text (1993), pp. 2-50–2-51: copy the caller's byte range into
            // hText, resize it, recalculate lineStarts, and place the insertion
            // point after the copied text.
            let bytes = ppc_memory_read_bytes(memory, cpu.gpr[3], cpu.gpr[4]).unwrap_or_default();
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let result = ppc_te_set_text(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                cpu.gpr[5],
                &bytes,
            );
            *last_mem_error = result;
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TECalText => {
            // Inside Macintosh Volume I (1985), I-390: TECalText is how an
            // application tells TextEdit it changed hText itself, so the text
            // length comes from the handle again. NetHack's prompt line swaps
            // in each query with PtrToXHand and never writes teLength; a
            // stale length read past the new text, so typed answers landed
            // in leftovers of the previous prompt and the reply copy ran
            // off its buffer.
            if let Some(te_ptr) = ppc_te_record_ptr(memory, cpu.gpr[3]) {
                let text_handle = memory.read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET).unwrap_or(0);
                let text_ptr = memory.read_u32_be(text_handle).unwrap_or(0);
                let text_size = (text_handle != 0)
                    .then(|| {
                        process_memory_manager
                            .process_handle_size_from_master_pointer(text_handle, text_ptr)
                            .or_else(|| {
                                ppc_system_handle_record(memory, text_handle)
                                    .map(|record| record.size)
                            })
                    })
                    .flatten();
                if let Some(size) = text_size {
                    let _ = memory.write_u16_be(
                        te_ptr + PPC_TE_LENGTH_OFFSET,
                        size.min(u32::from(u16::MAX)) as u16,
                    );
                }
            }
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let result = ppc_te_recalculate_layout(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                cpu.gpr[3],
            );
            *last_mem_error = result;
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEInsert { styled } => {
            // Text (1993), pp. 2-58 and 2-82: both forms replace the current
            // selection with a copy of the byte range. The styled form's hST
            // precedes the final TEHandle argument in the native ABI.
            let te_handle = if styled { cpu.gpr[6] } else { cpu.gpr[5] };
            let bytes = ppc_memory_read_bytes(memory, cpu.gpr[3], cpu.gpr[4]).unwrap_or_default();
            let insert_start = ppc_te_record_ptr(memory, te_handle)
                .and_then(|te_ptr| {
                    let start = memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)?;
                    let end = memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)?;
                    Some(usize::from(start.min(end)))
                })
                .unwrap_or(0);
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let result = ppc_te_replace_selection(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                te_handle,
                &bytes,
            );
            // Text (1993), pp. 2-102--2-103: TEStyleInsert gives the inserted
            // text the runs in hST; with NIL hST it behaves like TEInsert.
            if styled
                && cpu.gpr[5] != 0
                && ppc_te_apply_style_scrap_to_range(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    te_handle,
                    cpu.gpr[5],
                    insert_start,
                    insert_start.saturating_add(bytes.len()),
                    true,
                )
            {
                let mut allocator = PpcProcessAllocatorView {
                    memory_manager: process_memory_manager,
                };
                let _ = ppc_te_recalculate_layout(
                    Some(&mut allocator),
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    te_handle,
                );
            }
            *last_mem_error = result;
            ppc_te_redraw(
                memory,
                handles,
                gworlds,
                toolbox_startup,
                te_handle,
                current_gworld,
                *quickdraw_fore_color,
                *quickdraw_back_color,
                quickdraw_fore_indices,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEDelete { dialog } => {
            let te_handle = if dialog {
                let dialog_ptr = cpu.gpr[3];
                let edit_field = memory
                    .read_u16_be(
                        dialog_ptr.wrapping_add(crate::dialog_manager::DIALOG_EDIT_FIELD_OFFSET),
                    )
                    .map(|val| val as i16)
                    .unwrap_or(-1);
                let text_handle = memory
                    .read_u32_be(
                        dialog_ptr.wrapping_add(crate::dialog_manager::DIALOG_TEXT_HANDLE_OFFSET),
                    )
                    .unwrap_or(0);
                match crate::dialog_manager::evaluate_dialog_edit_command(
                    dialog_ptr,
                    edit_field,
                    text_handle,
                ) {
                    Some(eval) => eval.text_handle(),
                    None => return Some(PpcImportAction::ReturnPreserve),
                }
            } else {
                cpu.gpr[3]
            };
            // Text (1993), p. 2-58: deleting is selection replacement with an
            // empty byte sequence and does not alter either scrap.
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let result = ppc_te_replace_selection(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                te_handle,
                &[],
            );
            *last_mem_error = result;
            ppc_te_redraw(
                memory,
                handles,
                gworlds,
                toolbox_startup,
                te_handle,
                current_gworld,
                *quickdraw_fore_color,
                *quickdraw_back_color,
                quickdraw_fore_indices,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEKey => {
            // Inside Macintosh: Text (1993), pp. 2-81--2-82: TEKey replaces
            // the selection, with Backspace deleting either that selection or
            // the preceding character, and moves the insertion point.
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let result = ppc_te_key(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                cpu.gpr[4],
                cpu.gpr[3] as u8,
            );
            *last_mem_error = result;
            ppc_te_redraw(
                memory,
                handles,
                gworlds,
                toolbox_startup,
                cpu.gpr[4],
                current_gworld,
                *quickdraw_fore_color,
                *quickdraw_back_color,
                quickdraw_fore_indices,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEClick => {
            // Inside Macintosh: Text (1993), p. 2-85: retain mouse ownership
            // until release, expanding or shortening the selection as it moves.
            let te_handle = cpu.gpr[5];
            let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
                scrap.text_edit.clear_click_tracking();
                return Some(PpcImportAction::ReturnPreserve);
            };
            let previous_selection = (
                memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET),
                memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET),
            );
            // The pointer may have moved again since mouse-up. Use this
            // press's release for both the selection endpoint and completion.
            let input = ppc_button_tracking_input(event_queue, input);
            let tracking = if let Some(mut tracking) = scrap.text_edit.take_click_tracking() {
                let port = memory
                    .read_u32_be(te_ptr + PPC_TE_IN_PORT_OFFSET)
                    .unwrap_or(0);
                let bounds = ppc_port_bounds_rect_addr(memory, port)
                    .and_then(|bounds_addr| ppc_read_rect(memory, bounds_addr))
                    .unwrap_or((0, 0, 0, 0));
                let v = input.mouse_v.wrapping_add(bounds.0);
                let h = input.mouse_h.wrapping_add(bounds.1);
                let offset = ppc_te_point_to_offset(memory, handles, te_handle, v, h).unwrap_or(0);
                if tracking.last_point != (v, h) {
                    let _ = memory.write_u16_be(
                        te_ptr + PPC_TE_SEL_START_OFFSET,
                        tracking.anchor.min(offset) as u16,
                    );
                    let _ = memory.write_u16_be(
                        te_ptr + PPC_TE_SEL_END_OFFSET,
                        tracking.anchor.max(offset) as u16,
                    );
                    tracking.last_point = (v, h);
                }
                tracking
            } else {
                let v = (cpu.gpr[3] >> 16) as i16;
                let h = cpu.gpr[3] as i16;
                let offset = ppc_te_point_to_offset(memory, handles, te_handle, v, h).unwrap_or(0);
                let old_start = memory
                    .read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)
                    .unwrap_or(0) as usize;
                let old_end = memory
                    .read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)
                    .unwrap_or(0) as usize;
                let anchor = if cpu.gpr[4] != 0 {
                    if offset < old_start {
                        old_end
                    } else {
                        old_start
                    }
                } else {
                    offset
                };
                ppc_te_click(
                    memory,
                    handles,
                    te_handle,
                    (v, h),
                    PpcCaretMode::TextEdit,
                    cpu.gpr[4] != 0,
                    tick_count,
                    None,
                );
                crate::text_edit::TextEditClickTracking {
                    handle: te_handle,
                    anchor,
                    native: true,
                    last_point: (v, h),
                }
            };
            if previous_selection
                != (
                    memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET),
                    memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET),
                )
            {
                let port = memory
                    .read_u32_be(te_ptr + PPC_TE_IN_PORT_OFFSET)
                    .unwrap_or(current_gworld);
                if let Some(view) = ppc_read_rect(memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET) {
                    let background = ppc_port_rgb_colors(memory, port)
                        .map_or(*quickdraw_back_color, |colors| colors.1);
                    ppc_paint_rect_bounds(memory, gworlds, port, view, background, None);
                }
                ppc_te_redraw(
                    memory,
                    handles,
                    gworlds,
                    toolbox_startup,
                    te_handle,
                    current_gworld,
                    *quickdraw_fore_color,
                    *quickdraw_back_color,
                    quickdraw_fore_indices,
                );
            }
            if input.mouse_button {
                scrap.text_edit.retain_click_tracking(tracking);
                Some(PpcImportAction::Yield(u64::MAX))
            } else {
                Some(PpcImportAction::ReturnPreserve)
            }
        }
        PpcImportDispatcherTarget::TEIdle => {
            // Text (1993), p. 2-51: TEIdle blinks the insertion caret of an
            // active record. The blink toggles caretState and repaints only the
            // caret's line, as the 68K TEIdle does (TeRepaint::CaretLine), so
            // a hidden caret's pixels are erased without painting the port
            // background over the rest of the view rectangle.
            if ppc_te_blink_if_due(memory, cpu.gpr[3], tick_count) {
                ppc_te_redraw_caret_line(
                    memory,
                    handles,
                    gworlds,
                    toolbox_startup,
                    cpu.gpr[3],
                    current_gworld,
                    *quickdraw_fore_color,
                    *quickdraw_back_color,
                    quickdraw_fore_indices,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEUpdate => {
            // Text (1993), p. 2-88: redraw the edit record within the caller's
            // update rectangle. The existing QuickDraw target clips writes to
            // its framebuffer; line layout comes from TECalText/TESetText.
            if let Some(update_rect) = ppc_read_rect(memory, cpu.gpr[3]) {
                ppc_te_erase_update_lines(
                    memory,
                    handles,
                    gworlds,
                    toolbox_startup,
                    cpu.gpr[4],
                    current_gworld,
                    update_rect,
                    *quickdraw_fore_color,
                    *quickdraw_back_color,
                    quickdraw_fore_indices,
                );
            }
            ppc_te_draw(
                memory,
                handles,
                gworlds,
                cpu.gpr[4],
                current_gworld,
                *quickdraw_fore_color,
                quickdraw_fore_indices,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TETextBox => {
            // Inside Macintosh: Text (1993), pp. 2-88--2-89: TETextBox uses
            // the current port's text state, wraps within the supplied local
            // rectangle, and honors the four public alignment constants.
            let bytes = if (cpu.gpr[4] as i32) < 0 {
                Vec::new()
            } else {
                ppc_memory_read_bytes(memory, cpu.gpr[3], cpu.gpr[4]).unwrap_or_default()
            };
            // TextBox clears its box before drawing, including empty text.
            // Imaging With QuickDraw (1994), Printing Hints, explicitly
            // describes TextBox calling EraseRect; Text (1993), pp. 2-88--2-89.
            if let Some(rect) = ppc_read_rect(memory, cpu.gpr[5]) {
                let _ = ppc_paint_rect_bounds(
                    memory,
                    gworlds,
                    current_gworld,
                    rect,
                    *quickdraw_back_color,
                    toolbox_startup
                        .quickdraw_back_indices
                        .get(&current_gworld)
                        .copied(),
                );
            }
            ppc_te_draw_text_box(
                memory,
                gworlds,
                current_gworld,
                &bytes,
                cpu.gpr[5],
                cpu.gpr[6] as u16 as i16,
                quickdraw_text_mode,
                quickdraw_text_size,
                *quickdraw_fore_color,
                quickdraw_fore_indices.get(&current_gworld).copied(),
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TESetAlignment => {
            if let Some(te_ptr) = ppc_te_record_ptr(memory, cpu.gpr[4]) {
                let _ = memory.write_u16_be(te_ptr + PPC_TE_JUST_OFFSET, cpu.gpr[3] as u16);
                ppc_te_redraw(
                    memory,
                    handles,
                    gworlds,
                    toolbox_startup,
                    cpu.gpr[4],
                    current_gworld,
                    *quickdraw_fore_color,
                    *quickdraw_back_color,
                    quickdraw_fore_indices,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEGetHeight => Some(PpcImportAction::Return(ppc_te_get_height(
            memory,
            cpu.gpr[5],
            cpu.gpr[4] as i32,
            cpu.gpr[3] as i32,
        ))),
        PpcImportDispatcherTarget::TEGetPoint => Some(PpcImportAction::Return(ppc_te_get_point(
            memory,
            handles,
            cpu.gpr[4],
            cpu.gpr[3] as u16,
        ))),
        PpcImportDispatcherTarget::TEScroll { .. } | PpcImportDispatcherTarget::TESelView => {
            let (te_handle, dh, dv, pinned) = match binding.dispatcher_target {
                PpcImportDispatcherTarget::TEScroll { pinned } => (
                    cpu.gpr[5],
                    cpu.gpr[3] as u16 as i16,
                    cpu.gpr[4] as u16 as i16,
                    pinned,
                ),
                // TESelView does nothing unless automatic scrolling is on.
                _ => {
                    let te_handle = cpu.gpr[3];
                    let delta = scrap
                        .text_edit
                        .feature_bit(te_handle, 0)
                        .then(|| ppc_te_sel_view_delta(memory, handles, te_handle))
                        .flatten();
                    let Some((dh, dv)) = delta else {
                        return Some(PpcImportAction::ReturnPreserve);
                    };
                    (te_handle, dh, dv, false)
                }
            };
            let moved = ppc_te_scroll(memory, te_handle, dh, dv, pinned);
            // Text (1993), p. 2-89: TEScroll scrolls the text within the
            // viewRect, leaving uncovered areas in the background color as
            // ScrollRect does. Erasing the viewRect before redrawing gives
            // the same image; redrawing over the old pixels would accumulate
            // srcOr text at every previous position.
            if let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle).filter(|_| moved) {
                let port = memory
                    .read_u32_be(te_ptr + PPC_TE_IN_PORT_OFFSET)
                    .filter(|port| *port != 0 && gworlds.iter().any(|g| g.port == *port))
                    .unwrap_or(current_gworld);
                if let Some(view) = ppc_read_rect(memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET) {
                    let _ = ppc_paint_rect_bounds(
                        memory,
                        gworlds,
                        port,
                        view,
                        *quickdraw_back_color,
                        toolbox_startup.quickdraw_back_indices.get(&port).copied(),
                    );
                }
            }
            ppc_te_redraw(
                memory,
                handles,
                gworlds,
                toolbox_startup,
                te_handle,
                current_gworld,
                *quickdraw_fore_color,
                *quickdraw_back_color,
                quickdraw_fore_indices,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEGetOffset => {
            // TextEdit.h: TEGetOffset(Point pt, TEHandle) passes the Point by
            // value, v in the high half of r3 and h in the low half.
            let (v, h) = ((cpu.gpr[3] >> 16) as u16 as i16, cpu.gpr[3] as u16 as i16);
            let offset = ppc_te_point_to_offset(memory, handles, cpu.gpr[4], v, h).unwrap_or(0);
            Some(PpcImportAction::Return(offset as u32))
        }
        PpcImportDispatcherTarget::TENumStyles => {
            let te_handle = cpu.gpr[5];
            let text_len = ppc_te_text_bytes(memory, handles, te_handle)
                .map(|text| text.len())
                .unwrap_or(0);
            let start = (cpu.gpr[3] as i32).max(0) as usize;
            let end = (cpu.gpr[4] as i32).max(0) as usize;
            let runs = ppc_te_style_runs(memory, handles, te_handle, text_len);
            let changes = runs
                .iter()
                .filter(|run| run.start > start && run.start < end)
                .count();
            Some(PpcImportAction::Return(1 + changes as u32))
        }
        PpcImportDispatcherTarget::TESetStyleHandle => {
            if let Some(te_ptr) = ppc_te_record_ptr(memory, cpu.gpr[4]) {
                if memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff) {
                    let _ = memory.write_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET, cpu.gpr[3]);
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEGetStyleHandle => {
            // Inside Macintosh: Text (TEGetStyleHandle): a styled record
            // (txSize -1) keeps its TEStyleHandle in txFont/txFace; a
            // monostyled record has none.
            let handle = ppc_te_record_ptr(memory, cpu.gpr[3])
                .filter(|te_ptr| memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff))
                .and_then(|te_ptr| memory.read_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET))
                .unwrap_or(0);
            Some(PpcImportAction::Return(handle))
        }
        PpcImportDispatcherTarget::TEReplaceStyle => {
            // Inside Macintosh: Text (TEReplaceStyle): within the selection,
            // every run whose attributes selected by mode equal oldStyle's
            // takes newStyle's values for those attributes. TextEdit.h's
            // PowerPC ABI is (mode, oldStyle, newStyle, fRedraw, hTE).
            let (mode, old_style, new_style) = (cpu.gpr[3] as u16, cpu.gpr[4], cpu.gpr[5]);
            let (redraw, te_handle) = (cpu.gpr[6] != 0, cpu.gpr[7]);
            let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
                return Some(PpcImportAction::ReturnPreserve);
            };
            let Some(text_len) =
                ppc_te_text_bytes(memory, handles, te_handle).map(|text| text.len())
            else {
                return Some(PpcImportAction::ReturnPreserve);
            };
            let selection = [PPC_TE_SEL_START_OFFSET, PPC_TE_SEL_END_OFFSET]
                .map(|offset| usize::from(memory.read_u16_be(te_ptr + offset).unwrap_or(0)));
            let start = selection[0].min(selection[1]).min(text_len);
            let end = selection[0].max(selection[1]).min(text_len);
            let old = (
                memory.read_u16_be(old_style).map(|font| font as i16),
                memory.read_u8(old_style + 2),
                memory
                    .read_u16_be(old_style + 4)
                    .map(|size| ppc_te_font_lookup_size(size as i16)),
                [0u32, 2, 4].map(|offset| memory.read_u16_be(old_style + 6 + offset)),
            );
            let runs = ppc_te_style_runs(memory, handles, te_handle, text_len);
            let mut segments = Vec::new();
            for (index, run) in runs.iter().enumerate() {
                let run_end = runs.get(index + 1).map_or(text_len, |next| next.start);
                let (from, to) = (run.start.max(start), run_end.min(end));
                let style = run.style;
                let color = [style.color.red, style.color.green, style.color.blue].map(Some);
                let matches = (mode & 0x0001 == 0 || old.0 == Some(style.font))
                    && (mode & 0x0002 == 0 || old.1 == Some(style.face))
                    && (mode & 0x0004 == 0 || old.2 == Some(style.size))
                    && (mode & 0x0008 == 0 || old.3 == color);
                if from < to && matches {
                    segments.push((from, to));
                }
            }
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let mut changed = false;
            for (from, to) in segments {
                changed |= ppc_te_set_style_for_range(
                    Some(&mut allocator),
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    te_handle,
                    from,
                    to,
                    mode & 0x001f,
                    new_style,
                    None,
                );
            }
            if changed && redraw {
                let _ = ppc_te_recalculate_layout(
                    Some(&mut allocator),
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    te_handle,
                );
                ppc_te_redraw(
                    memory,
                    handles,
                    gworlds,
                    toolbox_startup,
                    te_handle,
                    current_gworld,
                    *quickdraw_fore_color,
                    *quickdraw_back_color,
                    quickdraw_fore_indices,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEGetStyle => {
            // TextEdit.h: TEGetStyle(short offset, TextStyle *, short
            // *lineHeight, short *fontAscent, TEHandle). Inside Macintosh:
            // Text (1993), p. 2-95: a monostyled record reports its own font.
            let (offset, style_ptr, height_ptr, ascent_ptr, te_handle) = (
                cpu.gpr[3] as u16 as usize,
                cpu.gpr[4],
                cpu.gpr[5],
                cpu.gpr[6],
                cpu.gpr[7],
            );
            let text_len = ppc_te_text_bytes(memory, handles, te_handle)
                .map(|text| text.len())
                .unwrap_or(0);
            let runs = ppc_te_style_runs(memory, handles, te_handle, text_len);
            if !runs.is_empty() {
                let style = ppc_te_style_at_offset(&runs, offset.min(text_len));
                if ppc_memory_can_write_bytes(memory, style_ptr, 12) {
                    let _ = memory.write_u16_be(style_ptr, style.font as u16);
                    let _ = memory.write_u8(style_ptr + 2, style.face);
                    let _ = memory.write_u8(style_ptr + 3, 0);
                    let _ = memory.write_u16_be(style_ptr + 4, style.size as u16);
                    let _ = memory.write_u16_be(style_ptr + 6, style.color.red);
                    let _ = memory.write_u16_be(style_ptr + 8, style.color.green);
                    let _ = memory.write_u16_be(style_ptr + 10, style.color.blue);
                }
                if height_ptr != 0 {
                    let _ = memory.write_u16_be(height_ptr, style.line_height as u16);
                }
                if ascent_ptr != 0 {
                    let _ = memory.write_u16_be(ascent_ptr, style.ascent as u16);
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEAutoView => {
            // Inside Macintosh: Text (1993), pp. 2-90--2-91: TEAutoView
            // changes private feature state rather than a public TERec field.
            scrap
                .text_edit
                .set_feature_bit(cpu.gpr[4], 0, cpu.gpr[3] != 0);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEFeatureFlag => {
            // TEFeatureFlag tests or updates a feature and returns its prior state.
            // FUNCTION TEFeatureFlag(feature: Integer; action: Integer;
            //                        hTE: TEHandle): Integer;
            // Inside Macintosh: Text (1993), pp. 2-107--2-109.
            let feature = cpu.gpr[3] as u16;
            let action = cpu.gpr[4] as u16 as i16;
            let te_handle = cpu.gpr[5];
            let was_set = scrap.text_edit.feature_bit(te_handle, feature);
            if feature <= 4 {
                match action {
                    0 => scrap.text_edit.set_feature_bit(te_handle, feature, false),
                    1 => scrap.text_edit.set_feature_bit(te_handle, feature, true),
                    _ => {}
                }
            }
            Some(PpcImportAction::Return(u32::from(was_set)))
        }
        PpcImportDispatcherTarget::TECopy { cut, dialog } => {
            let te_handle = if dialog {
                let dialog_ptr = cpu.gpr[3];
                let edit_field = memory
                    .read_u16_be(
                        dialog_ptr.wrapping_add(crate::dialog_manager::DIALOG_EDIT_FIELD_OFFSET),
                    )
                    .map(|val| val as i16)
                    .unwrap_or(-1);
                let text_handle = memory
                    .read_u32_be(
                        dialog_ptr.wrapping_add(crate::dialog_manager::DIALOG_TEXT_HANDLE_OFFSET),
                    )
                    .unwrap_or(0);
                match crate::dialog_manager::evaluate_dialog_edit_command(
                    dialog_ptr,
                    edit_field,
                    text_handle,
                ) {
                    Some(eval) => eval.text_handle(),
                    None => return Some(PpcImportAction::ReturnPreserve),
                }
            } else {
                cpu.gpr[3]
            };
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let result = ppc_te_copy_or_cut(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                te_handle,
                cut,
            );
            *last_mem_error = result;
            ppc_te_redraw(
                memory,
                handles,
                gworlds,
                toolbox_startup,
                te_handle,
                current_gworld,
                *quickdraw_fore_color,
                *quickdraw_back_color,
                quickdraw_fore_indices,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TEPaste { dialog } => {
            let te_handle = if dialog {
                let dialog_ptr = cpu.gpr[3];
                let edit_field = memory
                    .read_u16_be(
                        dialog_ptr.wrapping_add(crate::dialog_manager::DIALOG_EDIT_FIELD_OFFSET),
                    )
                    .map(|val| val as i16)
                    .unwrap_or(-1);
                let text_handle = memory
                    .read_u32_be(
                        dialog_ptr.wrapping_add(crate::dialog_manager::DIALOG_TEXT_HANDLE_OFFSET),
                    )
                    .unwrap_or(0);
                match crate::dialog_manager::evaluate_dialog_edit_command(
                    dialog_ptr,
                    edit_field,
                    text_handle,
                ) {
                    Some(eval) => eval.text_handle(),
                    None => return Some(PpcImportAction::ReturnPreserve),
                }
            } else {
                cpu.gpr[3]
            };
            let bytes = ppc_te_scrap_bytes(memory);
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let result = ppc_te_replace_selection(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                te_handle,
                &bytes,
            );
            *last_mem_error = result;
            ppc_te_redraw(
                memory,
                handles,
                gworlds,
                toolbox_startup,
                te_handle,
                current_gworld,
                *quickdraw_fore_color,
                *quickdraw_back_color,
                quickdraw_fore_indices,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TETransferScrap { from_desktop } => {
            // Inside Macintosh: Text (1993), pp. 2-95--2-96: these functions
            // copy the TEXT flavor between TextEdit's private scrap and the
            // Scrap Manager's desktop scrap and return an OSErr.
            let result = if from_desktop {
                if let Some(flavor) = scrap.desktop.flavor(*b"TEXT") {
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    ppc_te_set_scrap_bytes(
                        Some(&mut allocator),
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        &flavor.data,
                    )
                } else {
                    PPC_NO_TYPE_ERR
                }
            } else {
                let bytes = ppc_te_scrap_bytes(memory);
                scrap.desktop.initialize_and_append_entry(*b"TEXT", bytes);
                PPC_NO_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcImportDispatcherTarget::TEScrapHandle => {
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let handle = ppc_te_scrap_handle(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
            );
            *last_mem_error = if handle == 0 {
                PPC_MEM_FULL_ERR
            } else {
                PPC_NO_ERR
            };
            Some(PpcImportAction::Return(handle))
        }
        PpcImportDispatcherTarget::TEGetStyleScrapHandle => {
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let handle = ppc_te_style_scrap_for_selection(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                cpu.gpr[3],
            );
            Some(PpcImportAction::Return(handle))
        }
        PpcImportDispatcherTarget::TEScrapLength { set } => {
            if set {
                let requested = cpu.gpr[3] as i32;
                let existing = ppc_te_scrap_bytes(memory);
                *last_mem_error = if requested < 0 {
                    PPC_PARAM_ERR
                } else {
                    let mut resized = existing;
                    resized.resize((requested as usize).min(i16::MAX as usize), 0);
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    ppc_te_set_scrap_bytes(
                        Some(&mut allocator),
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        &resized,
                    )
                };
                Some(PpcImportAction::ReturnPreserve)
            } else {
                let length = memory
                    .read_u16_be(crate::memory::globals::addr::TE_SCRP_LENGTH)
                    .unwrap_or(0);
                Some(PpcImportAction::Return(u32::from(length)))
            }
        }
        _ => None,
    }
}

/// Applies every run of a style scrap (`StScrpRec`) to the text that starts at
/// `range_start`, returning whether any run changed the record's styles.
///
/// Inside Macintosh: Text (1993), pp. 2-102--2-103 and 2-106: each
/// `ScrpSTElement`'s `scrpStartChar` is relative to the start of the range,
/// and a run lasts until the next element's start (or the end of the range).
#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_te_apply_style_scrap_to_range(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    te_handle: u32,
    scrap_handle: u32,
    range_start: usize,
    range_end: usize,
    keep_scrap_metrics: bool,
) -> bool {
    let Some(scrap_ptr) = memory.read_u32_be(scrap_handle).filter(|ptr| *ptr != 0) else {
        return false;
    };
    let count = memory
        .read_u16_be(scrap_ptr + PPC_TE_SCRAP_N_STYLES_OFFSET)
        .unwrap_or(0) as i16;
    if count <= 0 || range_start >= range_end {
        return false;
    }
    let element = |index: i16| {
        scrap_ptr + PPC_TE_SCRAP_STYLE_TAB_OFFSET + index as u32 * PPC_TE_SCRAP_ELEMENT_SIZE
    };
    let relative_start = |memory: &mut PpcSectionMem, index: i16| {
        memory
            .read_u32_be(element(index))
            .map(|start| (start as i32).max(0) as usize)
    };
    let text_style_ptr =
        ppc_process_heap_alloc(process_memory_manager, memory, heap_cursor, 12, true);
    if text_style_ptr == 0 {
        return false;
    }
    let mut changed = false;
    for index in 0..count {
        let source = element(index);
        let Some(start) = relative_start(memory, index) else {
            break;
        };
        let end = if index + 1 < count {
            relative_start(memory, index + 1).unwrap_or(usize::MAX)
        } else {
            usize::MAX
        };
        let start = range_start.saturating_add(start).min(range_end);
        let end = range_start.saturating_add(end).min(range_end);
        if start >= end {
            continue;
        }
        let font = memory
            .read_u16_be(source + PPC_TE_SCRAP_STYLE_FONT_OFFSET)
            .unwrap_or(0);
        let face = memory
            .read_u8(source + PPC_TE_SCRAP_STYLE_FACE_OFFSET)
            .unwrap_or(0);
        let size = memory
            .read_u16_be(source + PPC_TE_SCRAP_STYLE_SIZE_OFFSET)
            .unwrap_or(0);
        let _ = memory.write_u16_be(text_style_ptr, font);
        let _ = memory.write_u8(text_style_ptr + 2, face);
        let _ = memory.write_u16_be(text_style_ptr + 4, size);
        for offset in [0u32, 2, 4] {
            let component = memory
                .read_u16_be(source + PPC_TE_SCRAP_STYLE_COLOR_OFFSET + offset)
                .unwrap_or(0);
            let _ = memory.write_u16_be(text_style_ptr + 6 + offset, component);
        }
        // TEStyleInsert's PstStylGuts/AddStyle (TextEdit.a) copies each
        // ScrpSTElement from scrpHeight onward into the style table, so the
        // stored line height and ascent are kept rather than re-derived from
        // the font. TEUseStyleScrap goes through SetStyle, which recomputes.
        let stored_metrics = if keep_scrap_metrics {
            let height = memory
                .read_u16_be(source + PPC_TE_SCRAP_STYLE_HEIGHT_OFFSET)
                .unwrap_or(0) as i16;
            let ascent = memory
                .read_u16_be(source + PPC_TE_SCRAP_STYLE_ASCENT_OFFSET)
                .unwrap_or(0) as i16;
            // A zero height cannot lay out a line; fall back to the font.
            (height > 0 && ascent >= 0).then_some((height, ascent))
        } else {
            None
        };
        let mut allocator = PpcProcessAllocatorView {
            memory_manager: process_memory_manager,
        };
        // doAll (doFont | doFace | doSize | doColor): Text (1993), p. 2-89.
        changed |= ppc_te_set_style_for_range(
            Some(&mut allocator),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            te_handle,
            start,
            end,
            0x000f,
            text_style_ptr,
            stored_metrics,
        );
    }
    changed
}

/// TEUpdate -> Refresh -> DoDraw erases each line it redraws before drawing
/// it (DoErase on teSelRect, which ChkBounds widens to the full view width).
/// PrepLine skips lines that hold no characters, and space below the last
/// line is left alone: "TEUpdate does not erase the update rectangle"
/// (IM I-387). All strips are erased before any line is drawn, as the 68K
/// `TeRepaint::Update` path does. Apple TextEdit.a, DoDraw/PrepLine/ChkBounds.
#[allow(clippy::too_many_arguments)]
fn ppc_te_erase_update_lines(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    gworlds: &[PpcGWorldRecord],
    toolbox_startup: &mut PpcToolboxStartupState,
    te_handle: u32,
    current_gworld: u32,
    update_rect: (i16, i16, i16, i16),
    fore_color: PpcRgbColor,
    back_color: PpcRgbColor,
    fore_indices: &HashMap<u32, u8>,
) {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return;
    };
    let Some(text) = ppc_te_text_bytes(memory, handles, te_handle) else {
        return;
    };
    let Some(view) = ppc_read_rect(memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET) else {
        return;
    };
    let dest_top = ppc_read_rect(memory, te_ptr + PPC_TE_DEST_RECT_OFFSET)
        .map(|rect| rect.0)
        .unwrap_or(0);
    let port = memory
        .read_u32_be(te_ptr + PPC_TE_IN_PORT_OFFSET)
        .filter(|port| *port != 0 && gworlds.iter().any(|g| g.port == *port))
        .unwrap_or(current_gworld);
    // That EraseRect runs through the port's grafProcs.rectProc; a
    // replacement proc owns the erase (Imperialism draws its sales text over
    // wood through one), so leave the pixels alone, as the 68K path does.
    let graf_procs = memory.read_u32_be(port.wrapping_add(0x68)).unwrap_or(0);
    if graf_procs != 0 {
        let rect_proc = memory.read_u32_be(graf_procs.wrapping_add(8)).unwrap_or(0);
        if rect_proc != 0 && ppc_logical_trap_address(memory, 0xA8A0, true) != Some(rect_proc) {
            return;
        }
    }
    let styled = memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff);
    let style_runs = if styled {
        ppc_te_style_runs(memory, handles, te_handle, text.len())
    } else {
        Vec::new()
    };
    let (_, _, fallback_line_height, _) = ppc_te_metrics(memory, te_ptr);
    let n_lines = usize::from(memory.read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET).unwrap_or(0));
    let lines = crate::text_edit::record_lines(
        n_lines,
        |line| {
            memory
                .read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + line as u32 * 2)
                .map(usize::from)
        },
        text.len(),
    );
    let tops = ppc_te_line_tops(
        memory,
        te_ptr,
        &text,
        &style_runs,
        styled,
        lines.len(),
        dest_top,
        fallback_line_height,
    );
    for (index, &(start, end)) in lines.iter().enumerate() {
        let line_top = tops[index];
        if line_top >= view.2 {
            break;
        }
        let line_height = if styled {
            ppc_te_line_metrics_for_range(&style_runs, start, end).0
        } else {
            fallback_line_height
        };
        let line_bottom = line_top.saturating_add(line_height);
        if start >= end || line_bottom <= update_rect.0 || line_top >= update_rect.2 {
            continue;
        }
        let strip = (line_top.max(view.0), view.1, line_bottom.min(view.2), view.3);
        if strip.0 < strip.2 && strip.1 < strip.3 {
            super::dispatch_quickdraw::ppc_fill_port_background(
                memory,
                gworlds,
                toolbox_startup,
                fore_indices,
                port,
                strip,
                fore_color,
                back_color,
            );
        }
    }
}

/// The full-width strip of the visible line holding the insertion point
/// (selStart), clipped to the view rectangle: the only area a caret blink
/// changes. Falls back to the last visible line, as the 68K
/// `TeRepaint::CaretLine` path does. An empty record still has one line.
pub(super) fn ppc_te_caret_line_strip(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    te_handle: u32,
) -> Option<(i16, i16, i16, i16)> {
    let te_ptr = ppc_te_record_ptr(memory, te_handle)?;
    let text = ppc_te_text_bytes(memory, handles, te_handle)?;
    let view = ppc_read_rect(memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET)?;
    let dest_top = ppc_read_rect(memory, te_ptr + PPC_TE_DEST_RECT_OFFSET)?.0;
    let selection = usize::from(memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)?);
    let styled = memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff);
    let style_runs = if styled {
        ppc_te_style_runs(memory, handles, te_handle, text.len())
    } else {
        Vec::new()
    };
    let (_, _, fallback_line_height, _) = ppc_te_metrics(memory, te_ptr);
    let n_lines = usize::from(memory.read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET).unwrap_or(0));
    let lines = crate::text_edit::record_lines(
        n_lines,
        |line| {
            memory
                .read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + line as u32 * 2)
                .map(usize::from)
        },
        text.len(),
    );
    let tops = ppc_te_line_tops(
        memory,
        te_ptr,
        &text,
        &style_runs,
        styled,
        lines.len(),
        dest_top,
        fallback_line_height,
    );
    let mut affected = None;
    for (index, &(start, end)) in lines.iter().enumerate() {
        let line_top = tops[index];
        let line_height = if styled {
            ppc_te_line_metrics_for_range(&style_runs, start, end).0
        } else {
            fallback_line_height
        };
        let line_bottom = line_top.saturating_add(line_height);
        if line_bottom > view.0 && line_top < view.2 {
            affected = Some((line_top.max(view.0), line_bottom.min(view.2)));
            if selection >= start && selection <= end {
                break;
            }
        }
    }
    let (top, bottom) = affected?;
    (top < bottom && view.1 < view.3).then_some((top, view.1, bottom, view.3))
}

/// TEIdle's caret blink: erases the caret's line strip with the port's
/// background and redraws the record. The rest of the view rectangle is left
/// alone, so space below the text keeps whatever the application drew there
/// (TIM3's grey Goal panel). Inside Macintosh: Text (1993), p. 2-84.
#[allow(clippy::too_many_arguments)]
fn ppc_te_redraw_caret_line(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    gworlds: &[PpcGWorldRecord],
    toolbox_startup: &mut PpcToolboxStartupState,
    te_handle: u32,
    current_gworld: u32,
    fore_color: PpcRgbColor,
    back_color: PpcRgbColor,
    fore_indices: &HashMap<u32, u8>,
) {
    if let Some(strip) = ppc_te_caret_line_strip(memory, handles, te_handle) {
        let port = ppc_te_record_ptr(memory, te_handle)
            .and_then(|te_ptr| memory.read_u32_be(te_ptr + PPC_TE_IN_PORT_OFFSET))
            .filter(|port| *port != 0 && gworlds.iter().any(|g| g.port == *port))
            .unwrap_or(current_gworld);
        super::dispatch_quickdraw::ppc_fill_port_background(
            memory,
            gworlds,
            toolbox_startup,
            fore_indices,
            port,
            strip,
            fore_color,
            back_color,
        );
    }
    ppc_te_draw(
        memory,
        handles,
        gworlds,
        te_handle,
        current_gworld,
        fore_color,
        fore_indices,
    );
}

/// Erases the record's view rectangle with its port's background, then draws
/// the record, as every 68K TextEdit redraw does (`draw_te_contents` with
/// `erase_background`). Drawing over the old pixels instead leaves the
/// previous caret, and glyphs that moved, behind. Inside Macintosh: Text
/// (1993), pp. 2-16 and 2-29: viewRect bounds what TextEdit draws.
#[allow(clippy::too_many_arguments)]
fn ppc_te_redraw(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    gworlds: &[PpcGWorldRecord],
    toolbox_startup: &mut PpcToolboxStartupState,
    te_handle: u32,
    current_gworld: u32,
    fore_color: PpcRgbColor,
    back_color: PpcRgbColor,
    fore_indices: &HashMap<u32, u8>,
) {
    if let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) {
        let port = memory
            .read_u32_be(te_ptr + PPC_TE_IN_PORT_OFFSET)
            .filter(|port| *port != 0 && gworlds.iter().any(|g| g.port == *port))
            .unwrap_or(current_gworld);
        if let Some(view) = ppc_read_rect(memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET) {
            super::dispatch_quickdraw::ppc_fill_port_background(
                memory,
                gworlds,
                toolbox_startup,
                fore_indices,
                port,
                view,
                fore_color,
                back_color,
            );
        }
    }
    ppc_te_draw(
        memory,
        handles,
        gworlds,
        te_handle,
        current_gworld,
        fore_color,
        fore_indices,
    );
}
