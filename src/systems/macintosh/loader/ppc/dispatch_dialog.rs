//! Typed Dialog Manager dispatch for PowerPC imports.

use super::*;
use super::toolbox_startup::ModalEditDrag;
use crate::dialog_manager::{
    dialog_item_base_type, dialog_item_resource_type_u32, dialog_rect_to_global,
    dialog_target_for_event, dialog_text_rect, edit_text_frame_rect,
    evaluate_count_ditl, evaluate_count_ditl_parameters,
    evaluate_dialog_item_visibility_parameters, evaluate_dialog_select,
    evaluate_dialog_teardown_parameters, evaluate_draw_dialog_parameters,
    evaluate_find_dialog_item, evaluate_get_dialog_item,
    evaluate_get_dialog_item_as_control, evaluate_get_dialog_item_as_control_parameters,
    evaluate_get_dialog_item_parameters, evaluate_get_new_dialog_parameters,
    evaluate_get_std_filter_proc_parameters,
    evaluate_hide_dialog_item, evaluate_is_dialog_event_parameters,
    evaluate_modal_dialog_parameters,
    evaluate_select_dialog_item_text_parameters, evaluate_set_dialog_cancel_item_parameters,
    evaluate_set_dialog_default_item_parameters, evaluate_set_dialog_tracks_cursor_parameters,
    evaluate_show_dialog_item, evaluate_standard_alert_parameters, evaluate_update_dialog_parameters,
    evaluate_alert_parameters,
    extract_dialog_item_text_bytes, find_dialog_item_hit, global_to_dialog_local_point, offset_ditl_bytes, parse_ditl_items,
    DialogItemHeader, DialogItemRecord,
    GetNewDialogParameters, ParamTextParameters, SelectDialogItemTextParameters,
    evaluate_error_sound_parameters, ErrorSoundParameters,
    evaluate_alert_dialog_record_init, evaluate_find_dialog_item_parameters_packed,
    evaluate_get_dialog_item_text, evaluate_get_dialog_item_text_parameters,
    evaluate_param_text_parameters, evaluate_set_dialog_item_text, evaluate_set_dialog_item_text_parameters,
    evaluate_std_filter_proc, evaluate_std_filter_proc_event, evaluate_std_filter_proc_parameters,
    evaluate_dialog_item_default_button_outline,
    evaluate_dialog_cancel_item, evaluate_dialog_filter_cancel,
    evaluate_dialog_default_item, evaluate_get_dialog_cancel_item_parameters,
    evaluate_get_dialog_default_item_parameters,
    evaluate_could_dialog_parameters, evaluate_free_dialog_parameters,
    evaluate_could_alert_parameters, evaluate_free_alert_parameters,
    evaluate_move_dialog_item_parameters, evaluate_move_dialog_item_rect,
    evaluate_size_dialog_item_parameters, evaluate_size_dialog_item_rect,
    evaluate_append_dialog_item_list_parameters, evaluate_appended_dialog_bounds,
    evaluate_auto_size_dialog_parameters, evaluate_auto_size_dialog_bounds,
    evaluate_get_alert_stage, evaluate_set_dialog_font_parameters,
    evaluate_get_dialog_port, evaluate_get_dialog_window, evaluate_get_dialog_from_window,
    evaluate_get_dialog_keyboard_focus_item, evaluate_set_dialog_keyboard_focus_item_parameters,
    evaluate_get_dialog_text_edit_handle, evaluate_get_param_text_parameters,
    evaluate_set_dialog_timeout_parameters, evaluate_get_dialog_timeout_parameters,
    evaluate_dialog_timeout_remaining,
    evaluate_create_standard_alert_parameters, evaluate_run_standard_alert_parameters,
    evaluate_close_standard_sheet_parameters, evaluate_get_standard_alert_default_params_parameters,
    evaluate_get_modal_dialog_event_mask_parameters, evaluate_set_modal_dialog_event_mask_parameters,
    evaluate_flash_dialog_control_parameters, evaluate_get_dialog_item_init_parameters,
    evaluate_set_dialog_filter_parameters,
    evaluate_auto_position_dialog_parameters,
    evaluate_get_dialog_tracks_cursor_parameters,
    evaluate_is_dialog_tracks_cursor_parameters,
    evaluate_get_dialog_filter_parameters,
    evaluate_show_sheet_window_parameters,
    evaluate_sheet_window_bounds,
    evaluate_hide_sheet_window_parameters,
    evaluate_get_sheet_window_parent_parameters,
    evaluate_insert_dialog_item_parameters,
    evaluate_inserted_ditl_item_bytes,
    evaluate_remove_dialog_items_parameters,
    remove_dialog_items_range,
    DIALOG_ALERT_HIT_OFFSET, DIALOG_CANCEL_ITEM_OFFSET, DIALOG_DEFAULT_ITEM_OFFSET,
    DIALOG_EDIT_FIELD_OFFSET, DIALOG_EDIT_OPEN_OFFSET, DIALOG_ICON_SIZE,
    DIALOG_INITIAL_EDIT_FIELD, DIALOG_INITIAL_EDIT_OPEN,
    DIALOG_ITEMS_OFFSET, DIALOG_WINDOW_KIND_OFFSET, DIALOG_ITEM_BUTTON, DIALOG_ITEM_CHECKBOX, DIALOG_ITEM_DISABLED_FLAG,
    DIALOG_ITEM_EDIT_TEXT, DIALOG_ITEM_ICON, DIALOG_ITEM_PICTURE, DIALOG_ITEM_RADIO,
    DIALOG_ITEM_RESOURCE_CONTROL, DIALOG_ITEM_STATIC_TEXT,
    DIALOG_RECORD_SIZE, DIALOG_RESOURCE_ID_OFFSET, DIALOG_STANDARD_ALERT_OUTPUT_OFFSET,
    DIALOG_STANDARD_ALERT_STACK_OFFSET, DIALOG_TEXT_HANDLE_OFFSET,
    DIALOG_TIMEOUT_BUTTON_OFFSET, DIALOG_TIMEOUT_SECONDS_OFFSET, DIALOG_TIMEOUT_START_TICK_OFFSET,
    DIALOG_MODAL_EVENT_MASK_OFFSET, DIALOG_STANDARD_SHEET_COMMAND_OFFSET,
    DIALOG_TRACKS_CURSOR_OFFSET, DIALOG_FILTER_PROC_OFFSET, DIALOG_SHEET_PARENT_OFFSET,
    DIALOG_DEFAULT_MODAL_EVENT_MASK, ALERT_STD_CFSTRING_ALERT_PARAM_REC_SIZE,
    STD_CFSTRING_ALERT_VERSION_ONE, ALERT_STD_ALERT_OK_BUTTON,
};
use crate::trap::types::decode_mac_roman;

#[cfg(test)]
pub(super) const PPC_DIALOG_RECORD_SIZE: u32 = DIALOG_RECORD_SIZE;
#[cfg(test)]
pub(super) const PPC_DIALOG_ITEMS_OFFSET: u32 = DIALOG_ITEMS_OFFSET;
#[cfg(test)]
pub(super) const PPC_DIALOG_TEXT_HANDLE_OFFSET: u32 = DIALOG_TEXT_HANDLE_OFFSET;
#[cfg(test)]
pub(super) const PPC_DIALOG_EDIT_FIELD_OFFSET: u32 = DIALOG_EDIT_FIELD_OFFSET;
#[cfg(test)]
pub(super) const PPC_DIALOG_EDIT_OPEN_OFFSET: u32 = DIALOG_EDIT_OPEN_OFFSET;
#[cfg(test)]
pub(super) const PPC_DIALOG_DEFAULT_ITEM_OFFSET: u32 = DIALOG_DEFAULT_ITEM_OFFSET;
#[cfg(test)]
pub(super) const PPC_DIALOG_CANCEL_ITEM_OFFSET: u32 = DIALOG_CANCEL_ITEM_OFFSET;
#[cfg(test)]
pub(super) const PPC_DIALOG_RESOURCE_ID_OFFSET: u32 = DIALOG_RESOURCE_ID_OFFSET;
#[cfg(test)]
pub(super) const PPC_DIALOG_ITEM_DISABLED: u8 = DIALOG_ITEM_DISABLED_FLAG;
#[cfg(test)]
pub(super) const PPC_DIALOG_ITEM_USER_ITEM: u8 = crate::dialog_manager::DIALOG_ITEM_USER_ITEM;
#[cfg(test)]
pub(super) const PPC_DIALOG_ITEM_BUTTON: u8 = DIALOG_ITEM_BUTTON;
#[cfg(test)]
pub(super) const PPC_DIALOG_ITEM_CHECKBOX: u8 = DIALOG_ITEM_CHECKBOX;
#[cfg(test)]
pub(super) const PPC_DIALOG_ITEM_RESOURCE_CONTROL: u8 = DIALOG_ITEM_RESOURCE_CONTROL;
#[cfg(test)]
pub(super) const PPC_DIALOG_ITEM_STATIC_TEXT: u8 = DIALOG_ITEM_STATIC_TEXT;
#[cfg(test)]
pub(super) const PPC_DIALOG_ITEM_EDIT_TEXT: u8 = DIALOG_ITEM_EDIT_TEXT;
#[cfg(test)]
pub(super) const PPC_DIALOG_ITEM_ICON: u8 = DIALOG_ITEM_ICON;

pub(super) type PpcDialogTemplate = crate::dialog_manager::DialogTemplate;

pub(super) type PpcDialogItemView = DialogItemRecord;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PpcDialogCallbackCompletion {
    ReturnPreserve,
    Return(u32),
    Yield,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PpcDialogCallbackState {
    pub(super) import_pc: u32,
    pub(super) dialog: u32,
    pub(super) callbacks: Vec<(PpcCallbackTarget, u32)>,
    pub(super) next_callback: usize,
    pub(super) final_pc: u32,
    pub(super) restore_rtoc: u32,
    pub(super) import_args: [u32; 8],
    pub(super) completion: PpcDialogCallbackCompletion,
    /// Set while ModalDialog waits for the application's filter proc.
    pub(super) modal_filter: Option<PpcModalFilterCall>,
}

/// One ModalDialog filter call in flight: the event handed to the filter
/// (`None` for a null event), its EventRecord in the call frame, and the
/// caller's stack pointer to restore when the filter returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PpcModalFilterCall {
    pub(super) event: Option<PpcQueuedEvent>,
    pub(super) event_ptr: u32,
    pub(super) caller_sp: u32,
}

/// A ModalDialog filter call prepared by one ModalDialog pass. The frame
/// below the caller's stack pointer already holds the EventRecord; the
/// registers are staged by `ppc_call_modal_filter` once the caller's
/// registers are final, because the alert paths restore theirs after the
/// pass.
#[derive(Debug)]
pub(super) struct PpcModalFilterLaunch {
    target: PpcCallbackTarget,
    dialog: u32,
    item_hit_ptr: u32,
    frame_sp: u32,
    event: Option<PpcQueuedEvent>,
}

/// What the application's filter did with the event it was offered.
#[derive(Debug)]
pub(super) struct PpcModalFilterResult {
    pub(super) handled: bool,
    pub(super) event: Option<PpcQueuedEvent>,
}

/// The outcome of one ModalDialog pass.
pub(super) enum PpcModalDialogPass {
    Done(PpcImportAction),
    CallFilter(PpcModalFilterLaunch),
}

/// Linkage area (24 bytes), eight parameter words, and the EventRecord,
/// rounded to a 16-byte stack frame.
const PPC_MODAL_FILTER_FRAME_SIZE: u32 = 80;
const PPC_MODAL_FILTER_EVENT_OFFSET: u32 = 56;

pub(super) struct PpcDialogDispatchContext<'a> {
    pub(super) binding: &'a PpcImportBinding,
    pub(super) cpu: &'a mut PpcCpu,
    pub(super) memory: &'a mut PpcSectionMem,
    pub(super) process_memory_manager: &'a mut ProcessNativeMemoryManager,
    pub(super) heap_cursor: &'a mut u32,
    pub(super) heap_limit: u32,
    pub(super) last_mem_error: &'a mut i16,
    pub(super) handles: &'a mut Vec<PpcHandleRecord>,
    pub(super) controls: &'a mut Vec<PpcControlRecord>,
    pub(super) gworlds: &'a mut Vec<PpcGWorldRecord>,
    pub(super) screen_clut: &'a mut [[u16; 3]; 256],
    pub(super) color_manager_clut: &'a mut [[u16; 3]; 256],
    pub(super) current_gworld: &'a mut u32,
    pub(super) current_gdevice: &'a mut u32,
    pub(super) window_list: &'a SharedProcessWindowList,
    pub(super) blanking_window: Option<u32>,
    pub(super) toolbox_startup: &'a mut PpcToolboxStartupState,
    pub(super) event_queue: &'a mut EventQueue,
    pub(super) dialog_callback_stack: &'a mut Vec<PpcDialogCallbackState>,
    pub(super) vfs_resources: &'a mut ProcessVfsResourceRecords,
    pub(super) current_resource_refnum: i16,
    pub(super) last_resource_error: &'a mut i16,
    pub(super) param_text: &'a SharedProcessDialogText,
    pub(super) tick_count: u32,
    pub(super) input: PpcInputSnapshot,
    pub(super) quickdraw_text_mode: i16,
    pub(super) quickdraw_text_size: i16,
    pub(super) quickdraw_fore_color: &'a mut PpcRgbColor,
    pub(super) quickdraw_back_color: &'a mut PpcRgbColor,
    pub(super) quickdraw_fore_indices: &'a mut HashMap<u32, u8>,
}

pub(super) fn dispatch_dialog_import(
    mut context: PpcDialogDispatchContext<'_>,
) -> Option<PpcImportAction> {
    match context.binding.dispatcher_target {
        PpcImportDispatcherTarget::GetNewDialog => {
            let params = evaluate_get_new_dialog_parameters(
                context.cpu.gpr[3] as u16 as i16,
                context.cpu.gpr[4],
                context.cpu.gpr[5],
            );
            if ppc_hle_trace_enabled() {
                eprintln!(
                    "[PPC-TRACE] GetNewDialog id={} storage=${:08X} behind=${:08X} lr=${:08X}",
                    params.dialog_id(),
                    params.storage(),
                    params.behind(),
                    context.cpu.lr
                );
            }
            let previous_front =
                ppc_front_visible_process_window(context.memory, context.window_list);
            let dialog = ppc_get_new_dialog(
                context.cpu,
                context.process_memory_manager,
                context.memory,
                context.heap_cursor,
                context.heap_limit,
                context.last_mem_error,
                context.handles,
                context.controls,
                context.gworlds,
                context.window_list,
                context.vfs_resources,
                context.current_resource_refnum,
                context.last_resource_error,
                context.param_text,
                params,
                None,
            );
            if dialog != 0 {
                ppc_present_created_dialog(&mut context, previous_front, dialog);
            }
            return Some(PpcImportAction::Return(dialog));
        }
        PpcImportDispatcherTarget::NewDialog | PpcImportDispatcherTarget::NewFeaturesDialog => {
            // Universal Interfaces 3.4.1 Dialogs.h declares NewFeaturesDialog's
            // first nine arguments identically to NewDialog and appends an
            // Appearance flags word. PPC native ABI therefore already leaves
            // the DITL handle in parameter-area slot 8, exactly where
            // ppc_new_dialog reads it; Systemless renders the standard
            // non-themed dialog.
            let previous_front =
                ppc_front_visible_process_window(context.memory, context.window_list);
            let dialog = ppc_new_dialog(
                context.cpu,
                context.process_memory_manager,
                context.memory,
                context.heap_cursor,
                context.heap_limit,
                context.last_mem_error,
                context.handles,
                context.gworlds,
                context.window_list,
            );
            let dialog = if dialog != 0
                && !ppc_initialize_dialog_items(
                    context.process_memory_manager,
                    context.memory,
                    context.heap_cursor,
                    context.heap_limit,
                    context.last_mem_error,
                    context.handles,
                    context.controls,
                    context.param_text,
                    dialog,
                    0,
                    context.vfs_resources,
                    context.current_resource_refnum,
                    context.last_resource_error,
                ) {
                0
            } else {
                dialog
            };
            if dialog != 0 {
                ppc_present_created_dialog(&mut context, previous_front, dialog);
            }
            return Some(PpcImportAction::Return(dialog));
        }
        PpcImportDispatcherTarget::CloseDialog | PpcImportDispatcherTarget::DisposeDialog => {
            let window = context.cpu.gpr[3];
            let is_dispose =
                context.binding.dispatcher_target == PpcImportDispatcherTarget::DisposeDialog;
            let Some(params) = evaluate_dialog_teardown_parameters(window, is_dispose) else {
                return Some(PpcImportAction::ReturnPreserve);
            };
            context.toolbox_startup.dispose_dialog_count =
                context.toolbox_startup.dispose_dialog_count.saturating_add(1);
            context.toolbox_startup.last_disposed_dialog = params.dialog_ptr();
            ppc_teardown_dialog(&mut context, params.dialog_ptr(), params.dispose_record());
            return Some(PpcImportAction::ReturnPreserve);
        }
        PpcImportDispatcherTarget::AlertReturnDefault(kind) => {
            // Returning from the alert's filter restores the caller's
            // registers, so the alert finds its own arguments again.
            let filter_result = ppc_finish_modal_filter(
                context.cpu,
                context.memory,
                context.dialog_callback_stack,
            );
            let alert_id = context.cpu.gpr[3] as u16 as i16;
            let filter_proc = context.cpu.gpr[4];
            let params = evaluate_alert_parameters(alert_id, filter_proc, kind);
            if ppc_hle_trace_enabled() {
                eprintln!(
                    "[PPC-TRACE] {} id={} filter=${:08X} params={:?}",
                    params.kind().name(),
                    params.alert_id(),
                    params.filter_proc(),
                    context
                        .param_text
                        .iter()
                        .map(|bytes| decode_mac_roman(&bytes))
                        .collect::<Vec<_>>()
                );
            }
            return Some(ppc_run_modal_alert(
                &mut context,
                PpcModalAlertMode::Classic {
                    alert_id: params.alert_id(),
                    icon_id: params.kind().icon_id(),
                    filter_proc: params.filter_proc(),
                },
                filter_result,
            ));
        }
        PpcImportDispatcherTarget::StandardAlert => {
            // StandardAlert displays a modal alert and returns the chosen button
            // through outItemHit, with an OSErr in r3.
            // OSErr StandardAlert(AlertType, ConstStr255Param, ConstStr255Param,
            //                     const AlertStdAlertParamRec *, SInt16 *);
            // Apple Dialog Manager Reference, pp. 65, 75–76, 82–83.
            let filter_result = ppc_finish_modal_filter(
                context.cpu,
                context.memory,
                context.dialog_callback_stack,
            );
            let output = context.cpu.gpr[7];
            let can_write = ppc_memory_can_write_bytes(context.memory, output, 2);
            let params = match evaluate_standard_alert_parameters(
                context.cpu.gpr[3] as u16 as i16,
                context.cpu.gpr[4],
                context.cpu.gpr[5],
                context.cpu.gpr[6],
                output,
                true,
                can_write,
            ) {
                Ok(params) => params,
                Err(err) => return Some(PpcImportAction::Return(ppc_i16_result(err))),
            };
            if ppc_hle_trace_enabled() {
                eprintln!(
                    "[PPC-TRACE] StandardAlert id={} params={:?}",
                    params.alert_id(),
                    context
                        .param_text
                        .iter()
                        .map(|bytes| decode_mac_roman(&bytes))
                        .collect::<Vec<_>>()
                );
            }
            return Some(ppc_run_modal_alert(
                &mut context,
                PpcModalAlertMode::Standard {
                    alert_id: params.alert_id(),
                    alert_param_ptr: params.alert_param_ptr(),
                    item_hit_out_ptr: params.item_hit_out_ptr(),
                },
                filter_result,
            ));
        }
        _ => {}
    }

    let PpcDialogDispatchContext {
        binding,
        cpu,
        memory,
        process_memory_manager,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        controls,
        gworlds,
        screen_clut,
        color_manager_clut,
        current_gworld,
        current_gdevice,
        window_list,
        blanking_window,
        toolbox_startup,
        event_queue,
        dialog_callback_stack,
        vfs_resources,
        current_resource_refnum,
        last_resource_error,
        param_text,
        tick_count,
        input,
        quickdraw_text_mode,
        quickdraw_text_size,
        quickdraw_fore_color,
        quickdraw_back_color,
        quickdraw_fore_indices,
    } = context;
    let _ = (
        color_manager_clut,
        quickdraw_back_color,
        quickdraw_fore_indices,
    );

    match binding.dispatcher_target {
        PpcImportDispatcherTarget::InitDialogs => {
            let eval = crate::dialog_manager::evaluate_init_dialogs(cpu.gpr[3]);
            toolbox_startup.dialogs_initialized = true;
            toolbox_startup.dialog_resume_proc = eval.resume_proc();
            let _ = memory.write_u32_be(crate::memory::globals::addr::RESUME_PROC, eval.resume_proc());
            let _ = memory.write_u32_be(crate::memory::globals::addr::DA_BEEPER, eval.da_beeper());
            let _ = memory.write_u16_be(crate::memory::globals::addr::ALERT_STAGE, eval.initial_alert_stage() as u16);
            let _ = memory.write_u16_be(crate::memory::globals::addr::DLG_FONT, eval.initial_dialog_font() as u16);
            for i in 0..eval.da_strings_count() as u32 {
                let _ = memory.write_u32_be(crate::memory::globals::addr::DA_STRINGS + i * 4, 0);
            }
            param_text.clear();
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::ErrorSound => {
            let eval: ErrorSoundParameters = evaluate_error_sound_parameters(cpu.gpr[3]);
            let _ = memory.write_u32_be(crate::memory::globals::addr::DA_BEEPER, eval.sound_proc());
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetDialogItem => {
            ppc_get_dialog_item(cpu, memory, handles);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetDialogItemAsControl => {
            let dialog = cpu.gpr[3];
            let item_number = cpu.gpr[4] as u16 as usize;
            let control_out = cpu.gpr[5];
            let can_write = ppc_memory_can_write_bytes(memory, control_out, 4);
            let params = match evaluate_get_dialog_item_as_control_parameters(
                dialog,
                item_number,
                control_out,
                can_write,
            ) {
                Ok(params) => params,
                Err(err) => return Some(PpcImportAction::Return(ppc_i16_result(err))),
            };
            let item = ppc_dialog_items_for_dialog(memory, handles, params.dialog_ptr())
                .and_then(|items| {
                    crate::dialog_manager::get_item_at_1_indexed(&items, params.item_number()).cloned()
                });
            let control_result = match item {
                Some(item)
                    if item.item_type & 0x7f == DIALOG_ITEM_STATIC_TEXT
                        && ppc_dialog_uses_control_hierarchy(
                            memory,
                            window_list,
                            vfs_resources,
                            current_resource_refnum,
                            params.dialog_ptr(),
                        ) =>
                {
                    ppc_dialog_static_text_control(
                        process_memory_manager,
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        controls,
                        params.dialog_ptr(),
                        item.rect,
                    )
                    .ok_or(PPC_PARAM_ERR)
                }
                Some(item) => evaluate_get_dialog_item_as_control(item.item_type, item.handle),
                None => Err(PPC_PARAM_ERR),
            };
            let control = control_result.unwrap_or(0);
            let _ = memory.write_u32_be(params.control_out(), control);
            Some(PpcImportAction::Return(ppc_i16_result(if control_result.is_ok() {
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            })))
        }
        PpcImportDispatcherTarget::SetDialogItem => {
            ppc_set_dialog_item(cpu, memory, handles);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetDialogItemText => {
            // Macintosh Toolbox Essentials 1992, 6-130 through 6-131:
            // GetDialogItemText returns at most 255 bytes from the text-item
            // handle in its Str255 output parameter.
            let item_handle = cpu.gpr[3];
            let text_out_ptr = cpu.gpr[4];
            let can_write = ppc_memory_can_write_bytes(memory, text_out_ptr, 1);
            if let Some(params) =
                evaluate_get_dialog_item_text_parameters(item_handle, text_out_ptr, can_write)
            {
                let bytes = ppc_handle_bytes(memory, handles, params.item_handle()).unwrap_or_default();
                if let Some(eval) =
                    evaluate_get_dialog_item_text(params.item_handle(), params.text_out_ptr(), &bytes)
                {
                    if ppc_memory_can_write_bytes(memory, eval.text_out_ptr, u32::from(eval.len) + 1) {
                        let _ = memory.write_u8(eval.text_out_ptr, eval.len);
                        for (offset, byte) in eval.text.iter().copied().enumerate() {
                            let _ = memory.write_u8(eval.text_out_ptr + 1 + offset as u32, byte);
                        }
                    }
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::SetDialogItemText => {
            // Macintosh Toolbox Essentials 1992, 6-131: SetDialogItemText
            // replaces the contents of a statText/editText item handle with
            // the supplied Str255 and draws that item immediately. Preserve
            // this routine's void ABI and leave unrelated items untouched.
            let item_handle = cpu.gpr[3];
            let text_ptr = cpu.gpr[4];
            if let Some(params) = evaluate_set_dialog_item_text_parameters(item_handle, text_ptr) {
                let raw_text = ppc_read_pstring_bytes(memory, params.text_ptr()).unwrap_or_default();
                if let Some(eval) =
                    evaluate_set_dialog_item_text(params.item_handle(), params.text_ptr(), &raw_text)
                {
                    if ppc_hle_trace_enabled() {
                        eprintln!(
                            "[PPC-TRACE] SetDialogItemText handle=${:08X} text={:?}",
                            eval.item_handle,
                            eval.text
                        );
                    }
                    ppc_replace_dialog_item_text(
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
                        vfs_resources,
                        current_resource_refnum,
                        eval.item_handle,
                        &eval.bytes,
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::SetDialogDefaultItem => {
            // Appearance Manager 1.0 SetDialogDefaultItem records which item
            // Return activates and reports an OSErr.
            let dialog = cpu.gpr[3];
            let item = cpu.gpr[4] as u16 as i16;
            let result = evaluate_set_dialog_default_item_parameters(dialog, item);
            let os_err = match result {
                Ok(params) => {
                    if memory
                        .write_u16_be(
                            params.dialog_ptr() + DIALOG_DEFAULT_ITEM_OFFSET,
                            params.item_no() as u16,
                        )
                        .is_some()
                    {
                        PPC_NO_ERR
                    } else {
                        PPC_PARAM_ERR
                    }
                }
                Err(err) => err,
            };
            Some(PpcImportAction::Return(ppc_i16_result(os_err)))
        }
        PpcImportDispatcherTarget::GetDialogDefaultItem => {
            let dialog = cpu.gpr[3];
            let out_item_ptr = cpu.gpr[4];
            let can_write = ppc_memory_can_write_bytes(memory, out_item_ptr, 2);
            let result =
                evaluate_get_dialog_default_item_parameters(dialog, out_item_ptr, can_write);
            let os_err = match result {
                Ok(params) => {
                    let configured = memory
                        .read_u16_be(params.dialog_ptr() + DIALOG_DEFAULT_ITEM_OFFSET)
                        .map(|item| item as i16);
                    let default_item = evaluate_dialog_default_item(configured);
                    if memory
                        .write_u16_be(params.out_default_item_ptr(), default_item as u16)
                        .is_some()
                    {
                        PPC_NO_ERR
                    } else {
                        PPC_PARAM_ERR
                    }
                }
                Err(err) => err,
            };
            Some(PpcImportAction::Return(ppc_i16_result(os_err)))
        }
        PpcImportDispatcherTarget::SetDialogCancelItem => {
            // Macintosh Toolbox Essentials (1992), p. 6-165: the System 7
            // cancel item is Dialog Manager state rather than a public
            // DialogRecord field. Caller records use separate private storage.
            let dialog = cpu.gpr[3];
            let item = cpu.gpr[4] as u16 as i16;
            let result = evaluate_set_dialog_cancel_item_parameters(dialog, item);
            let os_err = match result {
                Ok(params) => {
                    if memory
                        .write_u16_be(
                            window_list.dialog_private_address(params.dialog_ptr(), DIALOG_CANCEL_ITEM_OFFSET),
                            params.item_no() as u16,
                        )
                        .is_some()
                    {
                        PPC_NO_ERR
                    } else {
                        PPC_PARAM_ERR
                    }
                }
                Err(err) => err,
            };
            Some(PpcImportAction::Return(ppc_i16_result(os_err)))
        }
        PpcImportDispatcherTarget::GetDialogCancelItem => {
            let dialog = cpu.gpr[3];
            let out_item_ptr = cpu.gpr[4];
            let can_write = ppc_memory_can_write_bytes(memory, out_item_ptr, 2);
            let result =
                evaluate_get_dialog_cancel_item_parameters(dialog, out_item_ptr, can_write);
            let os_err = match result {
                Ok(params) => {
                    let configured = memory
                        .read_u16_be(window_list.dialog_private_address(params.dialog_ptr(), DIALOG_CANCEL_ITEM_OFFSET))
                        .filter(|&item| item != 0)
                        .map(|item| item as i16);
                    let items = ppc_dialog_items_for_dialog(memory, handles, params.dialog_ptr())
                        .unwrap_or_default();
                    let cancel_item = ppc_dialog_cancel_item(memory, handles, &items, configured)
                        .unwrap_or(0);
                    if memory
                        .write_u16_be(params.out_cancel_item_ptr(), cancel_item)
                        .is_some()
                    {
                        PPC_NO_ERR
                    } else {
                        PPC_PARAM_ERR
                    }
                }
                Err(err) => err,
            };
            Some(PpcImportAction::Return(ppc_i16_result(os_err)))
        }
        PpcImportDispatcherTarget::SetDialogTracksCursor => {
            // SetDialogTracksCursor (DialogPtr, Boolean) returns OSErr.
            // Cursor tracking is performed by the host UI when applicable.
            let dialog = cpu.gpr[3];
            let tracks = cpu.gpr[4] != 0;
            let os_err = match evaluate_set_dialog_tracks_cursor_parameters(dialog, tracks) {
                Ok(_params) => {
                    if dialog != 0 {
                        let _ = memory.write_u8(window_list.dialog_private_address(dialog, DIALOG_TRACKS_CURSOR_OFFSET), if tracks { 1 } else { 0 });
                    }
                    PPC_NO_ERR
                }
                Err(err) => err,
            };
            Some(PpcImportAction::Return(ppc_i16_result(os_err)))
        }
        PpcImportDispatcherTarget::MoveDialogItem => {
            let dialog = cpu.gpr[3];
            let item_no = cpu.gpr[4] as u16 as i16;
            let in_horiz = cpu.gpr[5] as u16 as i16;
            let in_vert = cpu.gpr[6] as u16 as i16;
            let os_err = match evaluate_move_dialog_item_parameters(dialog, item_no, in_horiz, in_vert) {
                Ok(params) => ppc_update_dialog_item_rect(
                    memory,
                    handles,
                    params.dialog_ptr(),
                    params.item_number(),
                    |rect| evaluate_move_dialog_item_rect(rect, params.in_horiz(), params.in_vert()),
                ),
                Err(err) => err,
            };
            Some(PpcImportAction::Return(ppc_i16_result(os_err)))
        }
        PpcImportDispatcherTarget::SizeDialogItem => {
            let dialog = cpu.gpr[3];
            let item_no = cpu.gpr[4] as u16 as i16;
            let in_width = cpu.gpr[5] as u16 as i16;
            let in_height = cpu.gpr[6] as u16 as i16;
            let os_err = match evaluate_size_dialog_item_parameters(dialog, item_no, in_width, in_height) {
                Ok(params) => ppc_update_dialog_item_rect(
                    memory,
                    handles,
                    params.dialog_ptr(),
                    params.item_number(),
                    |rect| evaluate_size_dialog_item_rect(rect, params.in_width(), params.in_height()),
                ),
                Err(err) => err,
            };
            Some(PpcImportAction::Return(ppc_i16_result(os_err)))
        }
        PpcImportDispatcherTarget::AppendDialogItemList => {
            let dialog = cpu.gpr[3];
            let ditl_id = cpu.gpr[4] as u16 as i16;
            let method = cpu.gpr[5] as u16 as i16;
            let os_err = match evaluate_append_dialog_item_list_parameters(dialog, ditl_id, method) {
                Ok(params) => {
                    let ditl_index = ppc_vfs_resource_index(
                        vfs_resources,
                        current_resource_refnum,
                        u32::from_be_bytes(*b"DITL"),
                        params.ditl_id(),
                        false,
                    );
                    if let Some(ditl_index) = ditl_index {
                        let appended_bytes = vfs_resources[ditl_index].data.to_vec();
                        if let Some(appended_items) = ppc_parse_dialog_items(&appended_bytes) {
                            let live_items = ppc_dialog_live_items(memory, handles, params.dialog_ptr());
                            if let Some((handle, _ptr, current_bytes, current_items)) = live_items {
                                let (dv, dh, _result) = ppc_append_ditl_bytes_to_dialog(
                                    process_memory_manager,
                                    memory,
                                    heap_cursor,
                                    last_mem_error,
                                    handles,
                                    gworlds,
                                    params.dialog_ptr(),
                                    params.method(),
                                    handle,
                                    current_bytes,
                                    &current_items,
                                    appended_bytes,
                                    &appended_items,
                                );

                                if let Some(gworld) = gworlds.iter_mut().find(|gw| gw.port == params.dialog_ptr()) {
                                    let old_bounds = (0, 0, gworld.height as i16, gworld.width as i16);
                                    let new_bounds = evaluate_appended_dialog_bounds(
                                        old_bounds,
                                        appended_items.iter().map(|item| {
                                            (
                                                item.rect.0 + dv,
                                                item.rect.1 + dh,
                                                item.rect.2 + dv,
                                                item.rect.3 + dh,
                                            )
                                        }),
                                    );
                                    gworld.height = (new_bounds.2.max(old_bounds.2)) as u32;
                                    gworld.width = (new_bounds.3.max(old_bounds.3)) as u32;
                                    let _ = ppc_write_rect(
                                        memory,
                                        params.dialog_ptr() + 16,
                                        0,
                                        0,
                                        gworld.height as i16,
                                        gworld.width as i16,
                                    );
                                }
                                PPC_NO_ERR
                            } else {
                                PPC_PARAM_ERR
                            }
                        } else {
                            PPC_PARAM_ERR
                        }
                    } else {
                        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
                        PPC_RES_NOT_FOUND_ERR
                    }
                }
                Err(err) => err,
            };
            Some(PpcImportAction::Return(ppc_i16_result(os_err)))
        }
        PpcImportDispatcherTarget::AutoSizeDialog => {
            let dialog = cpu.gpr[3];
            let os_err = match evaluate_auto_size_dialog_parameters(dialog) {
                Ok(params) => {
                    let items = ppc_dialog_items_for_dialog(memory, handles, params.dialog_ptr())
                        .unwrap_or_default();
                    let current_bounds = if let Some(gworld) =
                        gworlds.iter().find(|gw| gw.port == params.dialog_ptr())
                    {
                        (0, 0, gworld.height as i16, gworld.width as i16)
                    } else if let Some(rect) = ppc_read_rect(memory, params.dialog_ptr() + 16) {
                        rect
                    } else {
                        (0, 0, 0, 0)
                    };
                    let new_bounds = evaluate_auto_size_dialog_bounds(
                        current_bounds,
                        items.iter().map(|item| item.rect),
                    );
                    if let Some(gworld) =
                        gworlds.iter_mut().find(|gw| gw.port == params.dialog_ptr())
                    {
                        gworld.height = (new_bounds.2.max(0)) as u32;
                        gworld.width = (new_bounds.3.max(0)) as u32;
                    }
                    let _ = ppc_write_rect(
                        memory,
                        params.dialog_ptr() + 16,
                        new_bounds.0,
                        new_bounds.1,
                        new_bounds.2,
                        new_bounds.3,
                    );
                    PPC_NO_ERR
                }
                Err(err) => err,
            };
            Some(PpcImportAction::Return(ppc_i16_result(os_err)))
        }
        PpcImportDispatcherTarget::CouldDialog => {
            let dialog_id = cpu.gpr[3] as u16 as i16;
            let _params = evaluate_could_dialog_parameters(dialog_id);
            *last_resource_error = 0;
            let _ = memory.write_u16_be(crate::memory::globals::addr::RES_ERR, 0);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FreeDialog => {
            let dialog_id = cpu.gpr[3] as u16 as i16;
            let _params = evaluate_free_dialog_parameters(dialog_id);
            *last_resource_error = 0;
            let _ = memory.write_u16_be(crate::memory::globals::addr::RES_ERR, 0);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::CouldAlert => {
            let alert_id = cpu.gpr[3] as u16 as i16;
            let _params = evaluate_could_alert_parameters(alert_id);
            *last_resource_error = 0;
            let _ = memory.write_u16_be(crate::memory::globals::addr::RES_ERR, 0);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FreeAlert => {
            let alert_id = cpu.gpr[3] as u16 as i16;
            let _params = evaluate_free_alert_parameters(alert_id);
            *last_resource_error = 0;
            let _ = memory.write_u16_be(crate::memory::globals::addr::RES_ERR, 0);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::StdFilterProc => Some(PpcImportAction::Return(
            ppc_standard_filter_proc(cpu, memory),
        )),
        PpcImportDispatcherTarget::GetStdFilterProc => {
            // Apple Dialog Manager Reference (2007), p. 38:
            // OSErr GetStdFilterProc(ModalFilterUPP *theProc).
            let out_proc = cpu.gpr[3];
            let can_write = ppc_memory_can_write_bytes(memory, out_proc, 4);
            let os_err = match evaluate_get_std_filter_proc_parameters(out_proc, can_write) {
                Ok(params) => {
                    if memory
                        .write_u32_be(params.out_proc(), PPC_STD_FILTER_TVECTOR)
                        .is_some()
                    {
                        PPC_NO_ERR
                    } else {
                        PPC_PARAM_ERR
                    }
                }
                Err(err) => err,
            };
            Some(PpcImportAction::Return(ppc_i16_result(os_err)))
        }
        PpcImportDispatcherTarget::GetAlertStage => {
            // Universal Interfaces 3.4.1 Dialogs.h:
            // SInt16 GetAlertStage(void);
            let raw_stage = memory
                .read_u16_be(crate::memory::globals::addr::ALERT_STAGE)
                .unwrap_or(0);
            let stage = evaluate_get_alert_stage(raw_stage);
            Some(PpcImportAction::Return(ppc_i16_result(stage)))
        }
        PpcImportDispatcherTarget::SetDialogFont => {
            // Universal Interfaces 3.4.1 Dialogs.h:
            // void SetDialogFont(SInt16 value);
            let font_num = cpu.gpr[3] as u16 as i16;
            let params = evaluate_set_dialog_font_parameters(font_num);
            let _ = memory.write_u16_be(
                crate::memory::globals::addr::DLG_FONT,
                params.font_num() as u16,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetDialogPort => {
            // Universal Interfaces 3.4.1 Dialogs.h:
            // CGrafPtr GetDialogPort(DialogRef dialog);
            let port = evaluate_get_dialog_port(cpu.gpr[3]);
            Some(PpcImportAction::Return(port))
        }
        PpcImportDispatcherTarget::GetDialogWindow => {
            // Universal Interfaces 3.4.1 Dialogs.h:
            // WindowRef GetDialogWindow(DialogRef dialog);
            let window = evaluate_get_dialog_window(cpu.gpr[3]);
            Some(PpcImportAction::Return(window))
        }
        PpcImportDispatcherTarget::GetDialogFromWindow => {
            // Universal Interfaces 3.4.1 Dialogs.h:
            // DialogRef GetDialogFromWindow(WindowRef window);
            let window_ptr = cpu.gpr[3];
            let window_kind = if window_ptr != 0
                && ppc_memory_can_read_bytes(memory, window_ptr + DIALOG_WINDOW_KIND_OFFSET, 2)
            {
                memory
                    .read_u16_be(window_ptr + DIALOG_WINDOW_KIND_OFFSET)
                    .map(|kind| kind as i16)
            } else {
                None
            };
            let dialog = evaluate_get_dialog_from_window(window_ptr, window_kind);
            Some(PpcImportAction::Return(dialog))
        }
        PpcImportDispatcherTarget::DrawDialog => {
            if let Some(action) = ppc_resume_dialog_callbacks(cpu, memory, dialog_callback_stack) {
                return Some(action);
            }
            let Some(params) = evaluate_draw_dialog_parameters(cpu.gpr[3]) else {
                return Some(PpcImportAction::ReturnPreserve);
            };
            let dialog = params.dialog_ptr();
            *current_gworld = dialog;
            *current_gdevice = ppc_gworld_device(gworlds, dialog).unwrap_or(*current_gdevice);
            let bounds = ppc_dialog_global_bounds(memory, gworlds, dialog);
            let items = ppc_dialog_items_for_dialog(memory, handles, dialog);
            let _ = ppc_draw_dialog(
                window_list,
                param_text,
                memory,
                handles,
                controls,
                gworlds,
                screen_clut,
                vfs_resources,
                current_resource_refnum,
                dialog,
            );
            Some(match (bounds, items) {
                (Some(bounds), Some(items)) => ppc_begin_dialog_callbacks(
                    cpu,
                    memory,
                    dialog_callback_stack,
                    dialog,
                    &items,
                    bounds,
                    PpcDialogCallbackCompletion::ReturnPreserve,
                ),
                _ => PpcImportAction::ReturnPreserve,
            })
        }
        PpcImportDispatcherTarget::ModalDialog => {
            let filter_result = ppc_finish_modal_filter(cpu, memory, dialog_callback_stack);
            let pass = ppc_modal_dialog(
                window_list,
                param_text,
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                controls,
                gworlds,
                current_gworld,
                current_gdevice,
                screen_clut,
                *quickdraw_fore_color,
                input,
                tick_count,
                event_queue,
                dialog_callback_stack,
                vfs_resources,
                current_resource_refnum,
                filter_result,
                toolbox_startup,
            );
            Some(match pass {
                PpcModalDialogPass::Done(action) => action,
                PpcModalDialogPass::CallFilter(launch) => {
                    ppc_call_modal_filter(cpu, memory, dialog_callback_stack, launch)
                }
            })
        }
        PpcImportDispatcherTarget::SelectDialogItemText => {
            if let Some(params) = evaluate_select_dialog_item_text_parameters(
                cpu.gpr[3],
                cpu.gpr[4] as u16 as usize,
                cpu.gpr[5] as u16 as i16,
                cpu.gpr[6] as u16 as i16,
            ) {
                let mut allocator = PpcProcessAllocatorView {
                    memory_manager: process_memory_manager,
                };
                ppc_select_dialog_item_text(
                    Some(&mut allocator),
                    None,
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    params,
                    tick_count,
                    quickdraw_text_mode,
                    quickdraw_text_size,
                    *quickdraw_fore_color,
                );
                // TESetSelect highlights the new selection immediately.
                if ppc_window_is_visible(memory, params.dialog_ptr()) {
                    let _ = ppc_draw_dialog(
                        window_list,
                        param_text,
                        memory,
                        handles,
                        controls,
                        gworlds,
                        screen_clut,
                        vfs_resources,
                        current_resource_refnum,
                        params.dialog_ptr(),
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::ParamText | PpcImportDispatcherTarget::ParamTextCString => {
            let params = evaluate_param_text_parameters(
                cpu.gpr[3],
                cpu.gpr[4],
                cpu.gpr[5],
                cpu.gpr[6],
            );
            // paramtext is the C glue for ParamText: its arguments are C strings.
            let c_strings =
                binding.dispatcher_target == PpcImportDispatcherTarget::ParamTextCString;
            param_text.with_mut(|slots| ppc_param_text(memory, &params, c_strings, slots));
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::DialogCompatibility(operation) => {
            Some(ppc_dispatch_dialog_compatibility(
                operation,
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                controls,
                gworlds,
                window_list,
                event_queue,
                blanking_window,
                screen_clut,
                current_gworld,
                current_gdevice,
                dialog_callback_stack,
                vfs_resources,
                current_resource_refnum,
                last_resource_error,
                param_text,
                tick_count,
                input,
                toolbox_startup,
                *quickdraw_fore_color,
            ))
        }
        _ => None,
    }
}

fn ppc_present_created_dialog(
    context: &mut PpcDialogDispatchContext<'_>,
    previous_front: Option<u32>,
    dialog: u32,
) {
    super::dispatch_window::ppc_present_new_visible_dialog_window(
        context.memory,
        context.gworlds,
        context.window_list,
        context.handles,
        previous_front,
        dialog,
        context.toolbox_startup.host_menu_bar_hidden,
    );
    *context.current_gworld = dialog;
    *context.current_gdevice =
        ppc_gworld_device(context.gworlds, dialog).unwrap_or(*context.current_gdevice);
    if ppc_window_is_visible(context.memory, dialog) {
        if let Some(port_rect) =
            ppc_read_rect(context.memory, dialog.wrapping_add(PPC_CWINDOW_PORT_RECT_OFFSET))
        {
            ppc_invalidate_window_local_rect(context.memory, dialog, port_rect);
        }
        ppc_enqueue_window_update_event(
            context.event_queue,
            dialog,
            context.tick_count,
            context.input,
        );
    }
}

pub(super) fn ppc_teardown_dialog(
    context: &mut PpcDialogDispatchContext<'_>,
    dialog: u32,
    dispose_record: bool,
) {
    let items_handle = context
        .memory
        .read_u32_be(dialog.wrapping_add(DIALOG_ITEMS_OFFSET))
        .unwrap_or(0);
    let items =
        ppc_dialog_items_for_dialog(context.memory, context.handles, dialog).unwrap_or_default();
    ppc_close_window(
        dialog,
        context.memory,
        context.process_memory_manager,
        context.window_list,
        context.heap_cursor,
        context.heap_limit,
        context.last_mem_error,
        context.handles,
        context.gworlds,
        context.current_gworld,
        context.current_gdevice,
        context.screen_clut,
        context.color_manager_clut,
        context.toolbox_startup,
        context.event_queue,
        context.tick_count,
        context.input,
        context.quickdraw_fore_color,
        context.quickdraw_back_color,
        context.quickdraw_fore_indices,
    );
    ppc_release_dialog_storage(
        context.process_memory_manager,
        context.memory,
        context.heap_cursor,
        context.heap_limit,
        context.last_mem_error,
        context.handles,
        context.controls,
        context.gworlds,
        context.window_list,
        context.event_queue,
        context.current_gworld,
        context.current_gdevice,
        dialog,
        items_handle,
        &items,
        dispose_record,
    );
}

fn ppc_update_dialog_item_rect(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    dialog_ptr: u32,
    item_number: usize,
    compute_rect: impl FnOnce((i16, i16, i16, i16)) -> (i16, i16, i16, i16),
) -> i16 {
    let Some((_handle, ptr, _bytes, items)) = ppc_dialog_live_items(memory, handles, dialog_ptr)
    else {
        return PPC_PARAM_ERR;
    };
    let Some(item) = crate::dialog_manager::get_item_at_1_indexed(&items, item_number) else {
        return PPC_PARAM_ERR;
    };
    let new_rect = compute_rect(item.rect);
    let item_addr = ptr + item.item_offset as u32;
    let rect_addr = item_addr + crate::dialog_manager::DITL_ITEM_RECT_OFFSET;
    let _ = memory.write_u16_be(rect_addr, new_rect.0 as u16);
    let _ = memory.write_u16_be(rect_addr + 2, new_rect.1 as u16);
    let _ = memory.write_u16_be(rect_addr + 4, new_rect.2 as u16);
    let _ = memory.write_u16_be(rect_addr + 6, new_rect.3 as u16);
    if item.handle != 0 {
        if let Some(control) = ppc_control_ptr(memory, item.handle) {
            let _ = ppc_write_rect(
                memory,
                control + PPC_CONTROL_RECT_OFFSET,
                new_rect.0,
                new_rect.1,
                new_rect.2,
                new_rect.3,
            );
        }
    }
    PPC_NO_ERR
}

#[allow(clippy::too_many_arguments)]
fn ppc_append_ditl_bytes_to_dialog(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    gworlds: &[PpcGWorldRecord],
    dialog_ptr: u32,
    method: i16,
    handle: u32,
    current_bytes: Vec<u8>,
    current_items: &[PpcDialogItemView],
    mut appended_bytes: Vec<u8>,
    appended_items: &[PpcDialogItemView],
) -> (i16, i16, i16) {
    let dialog_width = gworlds
        .iter()
        .find(|gworld| gworld.port == dialog_ptr)
        .map_or(0, |gworld| ppc_u32_to_i16_saturating(gworld.width));
    let dialog_height = gworlds
        .iter()
        .find(|gworld| gworld.port == dialog_ptr)
        .map_or(0, |gworld| ppc_u32_to_i16_saturating(gworld.height));
    let (dv, dh) = crate::dialog_manager::append_ditl_offset_delta(
        method,
        dialog_height,
        dialog_width,
        |item_no| {
            current_items
                .get(item_no.saturating_sub(1))
                .map(|item| (item.rect.0, item.rect.1))
        },
    );
    ppc_offset_ditl_items(&mut appended_bytes, appended_items, dv, dh);
    let total_count = current_items.len().saturating_add(appended_items.len());
    let mut combined = current_bytes;
    combined.extend_from_slice(appended_bytes.get(2..).unwrap_or_default());
    let count_minus_one = total_count.saturating_sub(1).min(i16::MAX as usize) as i16;
    combined[0..2].copy_from_slice(&count_minus_one.to_be_bytes());
    let size = u32::try_from(combined.len()).unwrap_or(u32::MAX);
    let mut allocator = PpcProcessAllocatorView {
        memory_manager: process_memory_manager,
    };
    let result = allocator.resize_handle(memory, heap_cursor, last_mem_error, handles, handle, size);
    *last_mem_error = result;
    if result == PPC_NO_ERR {
        if let Some(ptr) = memory.read_u32_be(handle) {
            let _ = memory.write_bytes(ptr, &combined);
        }
    }
    (dv, dh, result)
}

enum PpcModalAlertMode {
    Classic {
        alert_id: i16,
        icon_id: Option<i16>,
        filter_proc: u32,
    },
    Standard {
        alert_id: i16,
        alert_param_ptr: u32,
        item_hit_out_ptr: u32,
    },
}

fn ppc_run_modal_alert(
    context: &mut PpcDialogDispatchContext<'_>,
    mode: PpcModalAlertMode,
    filter_result: Option<PpcModalFilterResult>,
) -> PpcImportAction {
    let mut dialog = context.gworlds.iter().rev().find_map(|record| {
        let matches_call = match mode {
            PpcModalAlertMode::Classic { alert_id, .. } => {
                context
                    .memory
                    .read_u32_be(context.window_list.dialog_private_address(
                        record.port,
                        DIALOG_STANDARD_ALERT_OUTPUT_OFFSET,
                    ))
                    .unwrap_or(0)
                    == 0
                    && context.memory.read_u16_be(
                        context
                            .window_list
                            .dialog_private_address(record.port, DIALOG_RESOURCE_ID_OFFSET),
                    ) == Some(alert_id as u16)
            }
            PpcModalAlertMode::Standard {
                item_hit_out_ptr, ..
            } => {
                context.memory.read_u32_be(
                    context.window_list.dialog_private_address(
                        record.port,
                        DIALOG_STANDARD_ALERT_OUTPUT_OFFSET,
                    ),
                ) == Some(item_hit_out_ptr)
                    && context.memory.read_u32_be(
                        context.window_list.dialog_private_address(
                            record.port,
                            DIALOG_STANDARD_ALERT_STACK_OFFSET,
                        ),
                    ) == Some(context.cpu.gpr[1])
            }
        };
        (context
            .memory
            .read_u16_be(record.port + PPC_CWINDOW_WINDOW_KIND_OFFSET)
            == Some(2)
            && ppc_window_is_visible(context.memory, record.port)
            && matches_call)
            .then_some(record.port)
    });
    if dialog.is_none() {
        let (alert_id, is_standard) = match mode {
            PpcModalAlertMode::Classic { alert_id, .. } => (alert_id, false),
            PpcModalAlertMode::Standard { alert_id, .. } => (alert_id, true),
        };
        let created = ppc_new_alert_dialog(
            context.cpu,
            context.process_memory_manager,
            context.memory,
            context.heap_cursor,
            context.heap_limit,
            context.last_mem_error,
            context.handles,
            context.controls,
            context.gworlds,
            context.window_list,
            context.vfs_resources,
            context.current_resource_refnum,
            context.last_resource_error,
            alert_id,
            is_standard,
            context.param_text,
        );
        if created == 0 {
            let err_return = match mode {
                PpcModalAlertMode::Classic { .. } => ppc_i16_result(-1),
                PpcModalAlertMode::Standard { .. } => {
                    ppc_i16_result(*context.last_resource_error)
                }
            };
            return PpcImportAction::Return(err_return);
        }
        // StopAlert/NoteAlert/CautionAlert plot their standard icon
        // (ID 0/1/2) at ICRect; plain Alert plots none. ROM
        // DialogMgr.a DoAlert; Inside Macintosh Volume I, I-418.
        if let PpcModalAlertMode::Classic {
            icon_id: Some(icon_id),
            ..
        } = mode
        {
            let _ = context.memory.write_u16_be(
                context.window_list.dialog_private_address(
                    created,
                    crate::dialog_manager::DIALOG_ALERT_ICON_OFFSET,
                ),
                (icon_id as u16).wrapping_add(1),
            );
        }
        *context.current_gworld = created;
        *context.current_gdevice =
            ppc_gworld_device(context.gworlds, created).unwrap_or(*context.current_gdevice);
        let _ = ppc_draw_dialog(
            context.window_list,
            context.param_text,
            context.memory,
            context.handles,
            context.controls,
            context.gworlds,
            context.screen_clut,
            context.vfs_resources,
            context.current_resource_refnum,
            created,
        );
        dialog = Some(created);
    }
    let dialog = dialog.unwrap();
    *context.current_gworld = dialog;
    *context.current_gdevice =
        ppc_gworld_device(context.gworlds, dialog).unwrap_or(*context.current_gdevice);
    let caller_registers = PpcCallerRegisters::capture(context.cpu);
    context.cpu.gpr[3] = match mode {
        PpcModalAlertMode::Classic { filter_proc, .. } => filter_proc,
        PpcModalAlertMode::Standard {
            alert_param_ptr, ..
        } => {
            if alert_param_ptr == 0 {
                0
            } else {
                context
                    .memory
                    .read_u32_be(alert_param_ptr + 2)
                    .unwrap_or(0)
            }
        }
    };
    context.cpu.gpr[4] = context
        .window_list
        .dialog_private_address(dialog, DIALOG_ALERT_HIT_OFFSET);
    let pass = ppc_modal_dialog(
        context.window_list,
        context.param_text,
        context.cpu,
        context.process_memory_manager,
        context.memory,
        context.heap_cursor,
        context.heap_limit,
        context.last_mem_error,
        context.handles,
        context.controls,
        context.gworlds,
        context.current_gworld,
        context.current_gdevice,
        context.screen_clut,
        *context.quickdraw_fore_color,
        context.input,
        context.tick_count,
        context.event_queue,
        context.dialog_callback_stack,
        context.vfs_resources,
        context.current_resource_refnum,
        filter_result,
        context.toolbox_startup,
    );
    caller_registers.restore(context.cpu);
    let action = match pass {
        PpcModalDialogPass::Done(action) => action,
        // Stage the filter's arguments only now: the restore above
        // would discard them.
        PpcModalDialogPass::CallFilter(launch) => {
            return ppc_call_modal_filter(
                context.cpu,
                context.memory,
                context.dialog_callback_stack,
                launch,
            );
        }
    };
    if matches!(action, PpcImportAction::ReturnPreserve) {
        let hit = context
            .memory
            .read_u16_be(
                context
                    .window_list
                    .dialog_private_address(dialog, DIALOG_ALERT_HIT_OFFSET),
            )
            .unwrap_or(1);
        ppc_teardown_dialog(context, dialog, true);
        match mode {
            PpcModalAlertMode::Classic { .. } => PpcImportAction::Return(u32::from(hit)),
            PpcModalAlertMode::Standard {
                item_hit_out_ptr, ..
            } => {
                let _ = context.memory.write_u16_be(item_hit_out_ptr, hit);
                PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
            }
        }
    } else {
        action
    }
}

struct PpcDialogTemplateInit<'a> {
    bounds: (i16, i16, i16, i16),
    title: &'a [u8],
    items_handle: u32,
    storage: u32,
    visible: bool,
    proc_id: u32,
    behind: u32,
    go_away: bool,
    ref_con: u32,
    check_items_slot_before_scratch: bool,
}

#[allow(clippy::too_many_arguments)]
fn ppc_create_dialog_from_template(
    cpu: &PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    gworlds: &mut Vec<PpcGWorldRecord>,
    window_list: &SharedProcessWindowList,
    init: PpcDialogTemplateInit<'_>,
) -> Option<u32> {
    let scratch_size = 8u32.saturating_add(1 + init.title.len().min(255) as u32);
    let scratch = ppc_process_heap_alloc(
        process_memory_manager,
        memory,
        heap_cursor,
        scratch_size,
        true,
    );
    let prechecked_items_slot = if init.check_items_slot_before_scratch {
        let Some(slot) = ppc_parameter_area_slot_addr(cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
        else {
            *last_mem_error = PPC_PARAM_ERR;
            return None;
        };
        Some(slot)
    } else {
        None
    };
    if scratch == 0
        || ppc_write_rect(
            memory,
            scratch,
            init.bounds.0,
            init.bounds.1,
            init.bounds.2,
            init.bounds.3,
        )
        .is_none()
        || !ppc_write_pstring_bytes(memory, scratch + 8, init.title)
    {
        *last_mem_error = PPC_MEM_FULL_ERR;
        return None;
    }
    let items_slot = match prechecked_items_slot {
        Some(slot) => slot,
        None => {
            let Some(slot) =
                ppc_parameter_area_slot_addr(cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
            else {
                *last_mem_error = PPC_PARAM_ERR;
                return None;
            };
            slot
        }
    };
    let saved_items_slot = memory.read_u32_be(items_slot).unwrap_or(0);
    if memory.write_u32_be(items_slot, init.items_handle).is_none() {
        *last_mem_error = PPC_PARAM_ERR;
        return None;
    }
    let mut new_cpu = cpu.clone();
    new_cpu.gpr[3] = init.storage;
    new_cpu.gpr[4] = scratch;
    new_cpu.gpr[5] = scratch + 8;
    new_cpu.gpr[6] = u32::from(init.visible);
    new_cpu.gpr[7] = init.proc_id;
    new_cpu.gpr[8] = init.behind;
    new_cpu.gpr[9] = u32::from(init.go_away);
    new_cpu.gpr[10] = init.ref_con;
    let dialog = ppc_new_dialog(
        &new_cpu,
        process_memory_manager,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        gworlds,
        window_list,
    );
    let _ = memory.write_u32_be(items_slot, saved_items_slot);
    Some(dialog)
}

#[allow(clippy::too_many_arguments)]
fn ppc_release_dialog_storage(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &mut Vec<PpcControlRecord>,
    gworlds: &mut Vec<PpcGWorldRecord>,
    window_list: &SharedProcessWindowList,
    event_queue: &mut EventQueue,
    current_gworld: &mut u32,
    current_gdevice: &mut u32,
    dialog: u32,
    items_handle: u32,
    items: &[PpcDialogItemView],
    dispose_record: bool,
) {
    if dialog == 0 {
        return;
    }

    // Macintosh Toolbox Essentials (1992), pp. 6-119--6-120: CloseDialog
    // releases the dialog's standard items and their supporting structures;
    // DisposeDialog additionally releases the copied DITL and DialogRecord.
    // A DialogRecord TERec borrows its active edit item's text handle, so
    // detach that handle before disposing the TERec and then release each
    // manager-created text item exactly once.
    let te_handle = memory
        .read_u32_be(dialog.wrapping_add(DIALOG_TEXT_HANDLE_OFFSET))
        .unwrap_or(0);
    if let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) {
        let _ = memory.write_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET, 0);
    }
    {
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
            te_handle,
        );

        for offset in [PPC_DIALOG_ITEM_STYLE_HANDLE_OFFSET, PPC_DIALOG_COLOR_TABLE_HANDLE_OFFSET] {
            let slot = window_list.dialog_private_address(dialog, offset);
            let handle = memory.read_u32_be(slot).unwrap_or(0);
            if handle != 0 {
                let _ = allocator.dispose_handle(
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    handle,
                );
                let _ = memory.write_u32_be(slot, 0);
            }
        }

        ppc_dispose_window(
            &mut allocator,
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            controls,
            gworlds,
            window_list,
            event_queue,
            current_gworld,
            current_gdevice,
            dialog,
        );

        let items_ptr = memory.read_u32_be(items_handle).unwrap_or(0);
        for item in items {
            if crate::dialog_manager::is_dialog_item_disposable_text(item.item_type) {
                let _ = allocator.dispose_handle(
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    item.handle,
                );
                if items_ptr != 0 {
                    let _ = memory.write_u32_be(items_ptr.wrapping_add(item.item_offset as u32), 0);
                }
            }
        }
        if dispose_record {
            let _ = allocator.dispose_handle(
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                items_handle,
            );
        }
    }

    let _ = memory.write_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET, 0);
    let _ = memory.write_u16_be(
        dialog + DIALOG_EDIT_FIELD_OFFSET,
        DIALOG_INITIAL_EDIT_FIELD as u16,
    );
    let _ = memory.write_u16_be(
        dialog + DIALOG_EDIT_OPEN_OFFSET,
        DIALOG_INITIAL_EDIT_OPEN as u16,
    );
    if dispose_record {
        let _ = process_memory_manager.dispose_native_ptr(dialog);
        ppc_apply_process_native_allocator(
            process_memory_manager,
            memory,
            heap_cursor,
            last_mem_error,
        );
    }
}

fn ppc_param_text(
    memory: &mut PpcSectionMem,
    params: &ParamTextParameters,
    c_strings: bool,
    param_text: &mut [Vec<u8>; 4],
) {
    let mut storage: [Option<Vec<u8>>; crate::dialog_manager::PARAM_TEXT_SLOT_COUNT] =
        [None, None, None, None];
    for (index, slot_storage) in storage.iter_mut().enumerate() {
        let ptr = params.param(index);
        if ptr != 0 {
            let bytes = if c_strings {
                ppc_read_c_string_argument(memory, ptr)
            } else {
                ppc_read_pstring_bytes(memory, ptr)
            };
            if let Some(bytes) = bytes {
                *slot_storage = Some(bytes);
            }
        }
    }
    let eval = crate::dialog_manager::evaluate_param_text([
        storage[0].as_deref(),
        storage[1].as_deref(),
        storage[2].as_deref(),
        storage[3].as_deref(),
    ]);
    eval.apply_to(param_text);
    if ppc_hle_trace_enabled() {
        let strings = eval.decoded_strings(param_text);
        eprintln!("[PPC-TRACE] ParamText strings={:?}", strings);
    }
}

pub(super) fn ppc_apply_param_text<'a>(
    text: &'a [u8],
    param_text: &[Vec<u8>; 4],
) -> std::borrow::Cow<'a, [u8]> {
    crate::dialog_manager::apply_param_text(text, param_text)
}

fn ppc_dialog_live_items(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    dialog: u32,
) -> Option<(u32, u32, Vec<u8>, Vec<PpcDialogItemView>)> {
    let handle = memory.read_u32_be(dialog.checked_add(DIALOG_ITEMS_OFFSET)?)?;
    let ptr = memory.read_u32_be(handle)?;
    let bytes = ppc_handle_bytes(memory, handles, handle)?;
    let items = ppc_parse_dialog_items(&bytes)?;
    Some((handle, ptr, bytes, items))
}

fn ppc_dialog_item_end(bytes: &[u8], item: &PpcDialogItemView) -> Option<usize> {
    let payload_len = usize::from(*bytes.get(item.item_offset.checked_add(13)?)?);
    Some((item.item_offset.checked_add(14 + payload_len)? + 1) & !1)
}

fn ppc_offset_ditl_items(bytes: &mut [u8], items: &[PpcDialogItemView], dv: i16, dh: i16) {
    offset_ditl_bytes(bytes, items.iter().map(|item| item.item_offset), dv, dh);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PpcDialogCompatibilityOperation {
    AppendDitl,
    AutoPositionDialog,
    CloseStandardSheet,
    CountDitl,
    CreateStandardAlert,
    CreateStandardSheet,
    DialogSelect,
    FindDialogItem,
    FlashDialogControl,
    GetDialogFilter,
    GetDialogItemInit,
    GetDialogKeyboardFocusItem,
    GetDialogTextEditHandle,
    GetDialogTimeout,
    GetDialogTracksCursor,
    GetModalDialogEventMask,
    GetParamText,
    GetSheetWindowParent,
    GetStandardAlertDefaultParams,
    HideDialogItem,
    HideSheetWindow,
    InsertDialogItem,
    IsDialogEvent,
    IsDialogTracksCursor,
    RemoveDialogItems,
    RunStandardAlert,
    SetDialogFilter,
    SetDialogKeyboardFocusItem,
    SetDialogTimeout,
    SetModalDialogEventMask,
    ShortenDitl,
    ShowDialogItem,
    ShowSheetWindow,
    UpdateDialog,
}

pub(super) fn dispatch_is_dialog_event_fast(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    window_list: &SharedProcessWindowList,
    blanking_window: Option<u32>,
    gworlds: &[PpcGWorldRecord],
) -> PpcImportAction {
    let Some(params) = evaluate_is_dialog_event_parameters(cpu.gpr[3]) else {
        return PpcImportAction::Return(0);
    };
    let result = ppc_read_dialog_event(memory, params.event_ptr()).is_some_and(|event| {
        let dialog = ppc_dialog_for_event(
            memory,
            window_list,
            blanking_window,
            event.what,
            event.message,
        );
        let bounds = dialog.and_then(|d| ppc_dialog_global_bounds(memory, gworlds, d));
        crate::dialog_manager::is_dialog_event(
            event.what,
            event.message,
            event.where_v,
            event.where_h,
            dialog,
            bounds,
        )
    });
    PpcImportAction::Return(u32::from(result))
}

#[allow(clippy::too_many_arguments)]
fn ppc_dispatch_dialog_compatibility(
    operation: PpcDialogCompatibilityOperation,
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &mut Vec<PpcControlRecord>,
    gworlds: &mut Vec<PpcGWorldRecord>,
    window_list: &SharedProcessWindowList,
    event_queue: &mut EventQueue,
    blanking_window: Option<u32>,
    screen_clut: &[[u16; 3]; 256],
    current_gworld: &mut u32,
    current_gdevice: &mut u32,
    dialog_callback_stack: &mut Vec<PpcDialogCallbackState>,
    vfs_resources: &mut [PpcVfsResourceRecord],
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
    param_text: &SharedProcessDialogText,
    tick_count: u32,
    input: PpcInputSnapshot,
    toolbox_startup: &mut PpcToolboxStartupState,
    fore_color: PpcRgbColor,
) -> PpcImportAction {
    let dialog = cpu.gpr[3];
    match operation {
        PpcDialogCompatibilityOperation::IsDialogEvent => {
            dispatch_is_dialog_event_fast(cpu, memory, window_list, blanking_window, gworlds)
        }
        PpcDialogCompatibilityOperation::DialogSelect => {
            if let Some(action) = ppc_resume_dialog_callbacks(cpu, memory, dialog_callback_stack) {
                return action;
            }
            let Some(params) = crate::dialog_manager::evaluate_dialog_select_parameters(
                cpu.gpr[3],
                cpu.gpr[4],
                cpu.gpr[5],
            ) else {
                return PpcImportAction::Return(0);
            };
            let Some(event) = ppc_read_dialog_event(memory, params.event_ptr()) else {
                return PpcImportAction::Return(0);
            };
            let Some(dialog) = ppc_dialog_for_event(
                memory,
                window_list,
                blanking_window,
                event.what,
                event.message,
            )
            else {
                return PpcImportAction::Return(0);
            };
            let Some(bounds) = ppc_dialog_global_bounds(memory, gworlds, dialog) else {
                return PpcImportAction::Return(0);
            };
            let Some(items) = ppc_dialog_items_for_dialog(memory, handles, dialog) else {
                return PpcImportAction::Return(0);
            };

            let active_edit = {
                let edit_field = memory
                    .read_u16_be(dialog + DIALOG_EDIT_FIELD_OFFSET)
                    .unwrap_or(u16::MAX);
                if edit_field != u16::MAX {
                    let edit_item = (edit_field as i16).saturating_add(1);
                    items
                        .get(usize::from(edit_item as u16).saturating_sub(1))
                        .map(|item| (edit_item, item.item_type))
                } else {
                    None
                }
            };

            // DialogSelect gives a key-down or auto-key event for an enabled
            // editText item the handling ModalDialog gives it: Tab moves to
            // the next editText item, the arrow keys move the insertion
            // point, TextEdit takes the other characters, and the item is
            // redrawn. Macintosh Toolbox Essentials (1992), Dialog Manager,
            // "DialogSelect".
            let character = event.message as u8;
            if let Some((edit_item, _)) = active_edit.filter(|&(edit_item, item_type)| {
                matches!(event.what, 3 | 5)
                    && edit_item > 0
                    && crate::dialog_manager::is_dialog_item_enabled(item_type)
                    && crate::dialog_manager::is_dialog_item_edit_text(item_type)
                    && (character == 0x09 || ppc_dialog_edit_takes_character(character))
            }) {
                let previous_selection = toolbox_startup.modal_shift_selection.take();
                let edit = ppc_dialog_edit_key(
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
                    fore_color,
                    vfs_resources,
                    current_resource_refnum,
                    toolbox_startup,
                    dialog,
                    &items,
                    &PpcQueuedEvent {
                        what: event.what,
                        message: event.message,
                        when: event.when,
                        where_v: event.where_v,
                        where_h: event.where_h,
                        modifiers: event.modifiers,
                    },
                    tick_count,
                    false,
                    previous_selection,
                );
                if edit != Ok(true) {
                    toolbox_startup.modal_shift_selection = previous_selection;
                }
                if edit.is_err() {
                    return PpcImportAction::Return(0);
                }
                if params.has_dialog_out() {
                    let _ = memory.write_u32_be(params.dialog_out_ptr(), dialog);
                }
                if params.has_item_hit_out() {
                    // Tab makes another item the active one.
                    let item_hit = memory
                        .read_u16_be(dialog + DIALOG_EDIT_FIELD_OFFSET)
                        .map_or(edit_item as u16, |field| field.wrapping_add(1));
                    let _ = memory.write_u16_be(params.item_hit_ptr(), item_hit);
                }
                return PpcImportAction::Return(1);
            }

            let action = evaluate_dialog_select(
                event.what,
                event.message,
                event.where_v,
                event.where_h,
                Some(dialog),
                Some(bounds),
                active_edit,
                |v, h| {
                    ppc_dialog_item_at_global_point(memory, controls, &items, 0, bounds, v, h)
                        .and_then(|hit| {
                            let idx = usize::from(hit).saturating_sub(1);
                            items.get(idx).map(|item| (hit as i16, item.item_type))
                        })
                },
            );

            if action.should_set_dialog_ptr() && params.has_dialog_out() {
                let _ = memory.write_u32_be(params.dialog_out_ptr(), dialog);
            }
            if let Some(hit) = action.item_hit() {
                if params.has_item_hit_out() {
                    let _ = memory.write_u16_be(params.item_hit_ptr(), hit as u16);
                }
            }

            match action {
                crate::dialog_manager::DialogSelectAction::Update { .. } => {
                    *current_gworld = dialog;
                    *current_gdevice =
                        ppc_gworld_device(gworlds, dialog).unwrap_or(*current_gdevice);
                    let _ = ppc_draw_dialog(
                        window_list,
                        param_text,
                        memory,
                        handles,
                        controls,
                        gworlds,
                        screen_clut,
                        vfs_resources,
                        current_resource_refnum,
                        dialog,
                    );
                    // DialogSelect brackets its redraw with BeginUpdate and
                    // EndUpdate, so the dialog is validated afterwards.
                    // Macintosh Toolbox Essentials (1992), p. 6-128.
                    let update_rgn = memory
                        .read_u32_be(dialog.wrapping_add(PPC_CWINDOW_UPDATE_RGN_OFFSET))
                        .unwrap_or(0);
                    let _ = ppc_set_empty_rgn(memory, update_rgn);
                    event_queue.retain(|event| !(event.what == 6 && event.message == dialog));
                    ppc_begin_dialog_callbacks(
                        cpu,
                        memory,
                        dialog_callback_stack,
                        dialog,
                        &items,
                        bounds,
                        PpcDialogCallbackCompletion::Return(0),
                    )
                }
                crate::dialog_manager::DialogSelectAction::ItemHit {
                    item_no,
                    is_edit_text,
                    is_resource_control,
                    ..
                } => {
                    if is_edit_text {
                        let te_handle = memory
                            .read_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET)
                            .unwrap_or(0);
                        ppc_te_click(
                            memory,
                            handles,
                            te_handle,
                            (
                                event.where_v.saturating_sub(bounds.0),
                                event.where_h.saturating_sub(bounds.1),
                            ),
                            PpcCaretMode::Dialog,
                            event.modifiers & 0x0200 != 0,
                            event.when,
                            None,
                        );
                    } else if is_resource_control {
                        if let Some(item) =
                            items.get(usize::from(item_no as u16).saturating_sub(1))
                        {
                            // DialogSelect tracks controls with TrackControl
                            // (Macintosh Toolbox Essentials (1992), p. 6-128).
                            // A pop-up control's menu stays open while the
                            // button is held; DialogSelect re-reads the same
                            // event on re-entry and reports the item only once
                            // a menu item is chosen.
                            if event.what == 1 {
                                if let Some(action) =
                                    super::dispatch_control::ppc_dispatch_popup_track_control(
                                        cpu,
                                        memory,
                                        handles,
                                        controls,
                                        gworlds,
                                        screen_clut,
                                        vfs_resources,
                                        current_resource_refnum,
                                        toolbox_startup,
                                        input,
                                        item.handle,
                                        event.where_v.saturating_sub(bounds.0),
                                        event.where_h.saturating_sub(bounds.1),
                                    )
                                {
                                    return match action {
                                        PpcImportAction::Return(part)
                                        | PpcImportAction::ReturnWithExtraCycles(part, _) => {
                                            if part == 0 && params.has_item_hit_out() {
                                                let _ = memory
                                                    .write_u16_be(params.item_hit_ptr(), 0);
                                            }
                                            PpcImportAction::Return(u32::from(part != 0))
                                        }
                                        action => action,
                                    };
                                }
                            }
                            // A scroll box is dragged from the mouse-down
                            // point, which the re-read event still holds.
                            let start = (
                                event.where_v.saturating_sub(bounds.0),
                                event.where_h.saturating_sub(bounds.1),
                            );
                            if event.what == 1
                                && ppc_point_in_scroll_box(memory, controls, item.handle, start)
                            {
                                let input = ppc_button_tracking_input(event_queue, input);
                                let tracking = ppc_track_scroll_box(
                                    memory,
                                    handles,
                                    controls,
                                    gworlds,
                                    vfs_resources,
                                    current_resource_refnum,
                                    &mut toolbox_startup.scroll_outline,
                                    item.handle,
                                    start,
                                    input,
                                );
                                return match tracking {
                                    Some(PpcScrollBoxTracking::Held) => {
                                        PpcImportAction::Yield(u64::MAX)
                                    }
                                    Some(PpcScrollBoxTracking::Cancelled) => {
                                        if params.has_item_hit_out() {
                                            let _ = memory.write_u16_be(params.item_hit_ptr(), 0);
                                        }
                                        PpcImportAction::Return(0)
                                    }
                                    Some(PpcScrollBoxTracking::Dropped) | None => {
                                        PpcImportAction::Return(1)
                                    }
                                };
                            }
                            // A slider thumb follows the mouse until the
                            // button is released and settles at the release
                            // point (Mac OS 8 Control Manager Reference,
                            // TrackControl). Other controls keep the
                            // mouse-down point.
                            let slider = controls.iter().any(|record| {
                                record.handle == item.handle
                                    && (48..=63).contains(&record.proc_id)
                            });
                            let tracking_slider = slider && event.what == 1;
                            let input = if tracking_slider {
                                ppc_button_tracking_input(event_queue, input)
                            } else {
                                input
                            };
                            let (where_v, where_h) = if tracking_slider {
                                (input.mouse_v, input.mouse_h)
                            } else {
                                (event.where_v, event.where_h)
                            };
                            let _ = ppc_track_scroll_control_value(
                                memory,
                                handles,
                                controls,
                                gworlds,
                                vfs_resources,
                                current_resource_refnum,
                                item.handle,
                                where_v.saturating_sub(bounds.0),
                                where_h.saturating_sub(bounds.1),
                            );
                            if tracking_slider && input.mouse_button {
                                return PpcImportAction::Yield(u64::MAX);
                            }
                        }
                    }
                    PpcImportAction::Return(1)
                }
                _ => PpcImportAction::Return(0),
            }
        }
        PpcDialogCompatibilityOperation::CountDitl => {
            let count = evaluate_count_ditl_parameters(dialog).map_or(0, |params| {
                let items = ppc_dialog_items_for_dialog(memory, handles, params.dialog_ptr());
                let ditl_word = memory
                    .read_u32_be(params.dialog_ptr().wrapping_add(DIALOG_ITEMS_OFFSET))
                    .and_then(|items_handle| {
                        if items_handle != 0 {
                            memory.read_u32_be(items_handle)
                        } else {
                            None
                        }
                    })
                    .and_then(|ditl_ptr| {
                        if ditl_ptr != 0 {
                            memory.read_u16_be(ditl_ptr)
                        } else {
                            None
                        }
                    });
                let tracked_count = items.map_or(0, |i| i.len());
                evaluate_count_ditl(ditl_word, tracked_count)
            });
            PpcImportAction::Return(u32::from(count))
        }
        PpcDialogCompatibilityOperation::FindDialogItem => {
            // Inside Macintosh Volume IV, p. IV-60 and Macintosh Toolbox Essentials (1992), p. 6-125:
            // FindDialogItem takes dialog-local coordinates and returns the 0-indexed item number
            // of any item containing the point, whether enabled or disabled, or -1 if none match.
            // Control items use ppc_control_part_at_point so transparent group box bodies fall through.
            let found = evaluate_find_dialog_item_parameters_packed(dialog, cpu.gpr[4])
                .and_then(|params| {
                    ppc_dialog_items_for_dialog(memory, handles, params.dialog_ptr()).map(|items| {
                        evaluate_find_dialog_item(
                            items.iter().map(|item| (item.rect, item.item_type)),
                            params.pt_v(),
                            params.pt_h(),
                            |index| {
                                let item = &items[index];
                                if item.handle != 0
                                    && controls.iter().any(|record| record.handle == item.handle)
                                {
                                    ppc_control_part_at_point(
                                        memory,
                                        controls,
                                        item.handle,
                                        params.pt_v(),
                                        params.pt_h(),
                                    )
                                    .is_some_and(|part| part != 0)
                                } else {
                                    true
                                }
                            },
                        )
                    })
                })
                .unwrap_or(-1);
            PpcImportAction::Return(found as i32 as u32)
        }
        PpcDialogCompatibilityOperation::HideDialogItem
        | PpcDialogCompatibilityOperation::ShowDialogItem => {
            let item_number = cpu.gpr[4] as u16 as usize;
            if let Some(params) =
                evaluate_dialog_item_visibility_parameters(dialog, item_number)
            {
                if let Some((_handle, ptr, _bytes, items)) =
                    ppc_dialog_live_items(memory, handles, params.dialog_ptr())
                {
                    if let Some(item) =
                        crate::dialog_manager::get_item_at_1_indexed(&items, params.item_number())
                    {
                        let hide = operation == PpcDialogCompatibilityOperation::HideDialogItem;
                        let change = if hide {
                            evaluate_hide_dialog_item(item.item_type, item.rect)
                        } else {
                            evaluate_show_dialog_item(item.item_type, item.rect, None)
                        };
                        if let Some(change) = change {
                            let item_addr = ptr + item.item_offset as u32;
                            let _ = memory.write_u16_be(
                                item_addr + crate::dialog_manager::DITL_ITEM_RECT_OFFSET + 2,
                                change.new_rect().1 as u16,
                            );
                            let _ = memory.write_u16_be(
                                item_addr + crate::dialog_manager::DITL_ITEM_RECT_OFFSET + 6,
                                change.new_rect().3 as u16,
                            );
                            // A Dialog Manager control follows its item offscreen
                            // and back, so DrawControls/UpdateDialog skip it.
                            if matches!(
                                dialog_item_base_type(item.item_type),
                                DIALOG_ITEM_BUTTON
                                    | DIALOG_ITEM_CHECKBOX
                                    | DIALOG_ITEM_RADIO
                                    | DIALOG_ITEM_RESOURCE_CONTROL
                            ) && item.handle != 0
                                && controls.iter().any(|record| record.handle == item.handle)
                            {
                                if let Some(control) = ppc_control_ptr(memory, item.handle) {
                                    let rect = change.new_rect();
                                    let base = control + PPC_CONTROL_RECT_OFFSET;
                                    let _ = memory.write_u16_be(base, rect.0 as u16);
                                    let _ = memory.write_u16_be(base + 2, rect.1 as u16);
                                    let _ = memory.write_u16_be(base + 4, rect.2 as u16);
                                    let _ = memory.write_u16_be(base + 6, rect.3 as u16);
                                }
                            }
                            // HideDItem erases the item's enclosing rectangle and
                            // both calls add it to the update region (IM IV-59;
                            // MTE 1992, 6-123/6-124).
                            if ppc_window_is_visible(memory, params.dialog_ptr()) {
                                if hide {
                                    let palette = ppc_ui_theme(gworlds).provider().palette();
                                    let background = window_list
                                        .dialog_color_table(params.dialog_ptr())
                                        .and_then(|handle| ppc_window_content_color(memory, handle))
                                        .unwrap_or_else(|| ppc_theme_rgb(palette.window_background));
                                    let _ = ppc_paint_window_background_bounds(
                                        memory,
                                        gworlds,
                                        params.dialog_ptr(),
                                        change.enclosing_rect(),
                                        background,
                                    );
                                }
                                ppc_invalidate_window_local_rect(
                                    memory,
                                    params.dialog_ptr(),
                                    change.enclosing_rect(),
                                );
                            }
                        }
                    }
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcDialogCompatibilityOperation::AppendDitl => {
            let Some(params) = crate::dialog_manager::evaluate_append_ditl_parameters(
                dialog,
                cpu.gpr[4],
                cpu.gpr[5] as u16 as i16,
            ) else {
                return PpcImportAction::ReturnPreserve;
            };
            let Some((handle, _ptr, current_bytes, current_items)) =
                ppc_dialog_live_items(memory, handles, params.dialog_ptr())
            else {
                return PpcImportAction::ReturnPreserve;
            };
            let Some(appended_bytes) = ppc_handle_bytes(memory, handles, params.ditl_handle()) else {
                return PpcImportAction::ReturnPreserve;
            };
            let Some(appended_items) = ppc_parse_dialog_items(&appended_bytes) else {
                return PpcImportAction::ReturnPreserve;
            };
            let current_items_len = current_items.len();
            let (_dv, _dh, result) = ppc_append_ditl_bytes_to_dialog(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                gworlds,
                params.dialog_ptr(),
                params.method(),
                handle,
                current_bytes,
                &current_items,
                appended_bytes,
                &appended_items,
            );
            if result == PPC_NO_ERR {
                // AppendDITL creates the appended items' controls and handles as NewDialog does.
                ppc_initialize_dialog_items(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    controls,
                    param_text,
                    params.dialog_ptr(),
                    current_items_len,
                    vfs_resources,
                    current_resource_refnum,
                    last_resource_error,
                );
                // The native renderer targets the screen; a hidden dialog draws when shown.
                if ppc_window_is_visible(memory, params.dialog_ptr()) {
                    let _ = ppc_draw_dialog(
                        window_list,
                        param_text,
                        memory,
                        handles,
                        controls,
                        gworlds,
                        screen_clut,
                        vfs_resources,
                        current_resource_refnum,
                        params.dialog_ptr(),
                    );
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcDialogCompatibilityOperation::ShortenDitl => {
            let Some(params) = crate::dialog_manager::evaluate_shorten_ditl_parameters(
                dialog,
                usize::from(cpu.gpr[4] as u16),
            ) else {
                return PpcImportAction::ReturnPreserve;
            };
            let Some((handle, _ptr, mut bytes, items)) =
                ppc_dialog_live_items(memory, handles, params.dialog_ptr())
            else {
                return PpcImportAction::ReturnPreserve;
            };
            let (retained, count_minus_one) =
                crate::dialog_manager::shorten_ditl_counts(items.len(), params.number_items());
            // Removed items take their Dialog Manager-created controls with them.
            let visible = ppc_window_is_visible(memory, params.dialog_ptr());
            // Removed items are erased in the dialog's content colour: its
            // dctb when it has one (Quake's grey Options tab panes).
            let background = window_list
                .dialog_color_table(params.dialog_ptr())
                .and_then(|handle| ppc_window_content_color(memory, handle))
                .unwrap_or_else(|| {
                    ppc_theme_rgb(ppc_ui_theme(gworlds).provider().palette().window_background)
                });
            for item in items.iter().skip(retained) {
                let base_type = dialog_item_base_type(item.item_type);
                if visible {
                    // Edit text frames are drawn outside the item's rect.
                    let erased = (
                        item.rect.0.saturating_sub(4),
                        item.rect.1.saturating_sub(4),
                        item.rect.2.saturating_add(4),
                        item.rect.3.saturating_add(4),
                    );
                    let _ = ppc_paint_window_background_bounds(
                        memory,
                        gworlds,
                        params.dialog_ptr(),
                        erased,
                        background,
                    );
                    // Like HideControl, the erased area joins the update
                    // region so retained items under it (Marathon 2's
                    // user-item pane frame) redraw on the next update.
                    ppc_invalidate_window_local_rect(memory, params.dialog_ptr(), erased);
                    ppc_enqueue_window_update_event(event_queue, params.dialog_ptr(), tick_count, input);
                }
                if matches!(
                    base_type,
                    DIALOG_ITEM_BUTTON
                        | DIALOG_ITEM_CHECKBOX
                        | DIALOG_ITEM_RADIO
                        | DIALOG_ITEM_RESOURCE_CONTROL
                ) && item.handle != 0
                {
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    ppc_dispose_control(
                        Some(&mut allocator),
                        None,
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        controls,
                        item.handle,
                    );
                }
            }
            // The dialog's TERec borrows the active edit item's text handle;
            // release it before that handle is disposed, as CloseDialog does.
            let edit_field_ptr = params.dialog_ptr().wrapping_add(DIALOG_EDIT_FIELD_OFFSET);
            if memory
                .read_u16_be(edit_field_ptr)
                .is_some_and(|field| field != u16::MAX && usize::from(field) >= retained)
            {
                let te_handle_ptr = params.dialog_ptr().wrapping_add(DIALOG_TEXT_HANDLE_OFFSET);
                let te_handle = memory.read_u32_be(te_handle_ptr).unwrap_or(0);
                if let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) {
                    let _ = memory.write_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET, 0);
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
                        te_handle,
                    );
                }
                let _ = memory.write_u32_be(te_handle_ptr, 0);
                let _ = memory.write_u16_be(edit_field_ptr, u16::MAX);
                let _ = memory
                    .write_u16_be(params.dialog_ptr().wrapping_add(DIALOG_EDIT_OPEN_OFFSET), 0);
            }
            for item in items.iter().skip(retained) {
                if crate::dialog_manager::is_dialog_item_disposable_text(item.item_type)
                    && item.handle != 0
                {
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    let _ = allocator.dispose_handle(
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        item.handle,
                    );
                }
            }
            let end = if retained == 0 {
                2
            } else {
                ppc_dialog_item_end(&bytes, &items[retained - 1]).unwrap_or(bytes.len())
            };
            bytes.truncate(end);
            bytes[0..2].copy_from_slice(&count_minus_one.to_be_bytes());
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let result = allocator.resize_handle(
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                handle,
                u32::try_from(bytes.len()).unwrap_or(u32::MAX),
            );
            *last_mem_error = result;
            if result == PPC_NO_ERR {
                if let Some(ptr) = memory.read_u32_be(handle) {
                    let _ = memory.write_bytes(ptr, &bytes);
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcDialogCompatibilityOperation::UpdateDialog => {
            if let Some(action) = ppc_resume_dialog_callbacks(cpu, memory, dialog_callback_stack) {
                return action;
            }
            let Some(params) = evaluate_update_dialog_parameters(dialog, cpu.gpr[4]) else {
                return PpcImportAction::ReturnPreserve;
            };
            let dialog = params.dialog_ptr();
            *current_gworld = dialog;
            *current_gdevice = ppc_gworld_device(gworlds, dialog).unwrap_or(*current_gdevice);
            let bounds = ppc_dialog_global_bounds(memory, gworlds, dialog);
            let items = ppc_dialog_items_for_dialog(memory, handles, dialog);
            let _ = ppc_draw_dialog(
                window_list,
                param_text,
                memory,
                handles,
                controls,
                gworlds,
                screen_clut,
                vfs_resources,
                current_resource_refnum,
                dialog,
            );
            match (bounds, items) {
                (Some(bounds), Some(items)) => ppc_begin_dialog_callbacks(
                    cpu,
                    memory,
                    dialog_callback_stack,
                    dialog,
                    &items,
                    bounds,
                    PpcDialogCallbackCompletion::ReturnPreserve,
                ),
                _ => PpcImportAction::ReturnPreserve,
            }
        }
        PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem => {
            let edit_field = if dialog != 0 && ppc_memory_can_read_bytes(memory, dialog + DIALOG_EDIT_FIELD_OFFSET, 2) {
                memory.read_u16_be(dialog + DIALOG_EDIT_FIELD_OFFSET).map(|f| f as i16)
            } else {
                None
            };
            let item = evaluate_get_dialog_keyboard_focus_item(dialog, edit_field);
            PpcImportAction::Return(ppc_i16_result(item))
        }
        PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem => {
            let item_index = cpu.gpr[4] as u16 as i16;
            let result = evaluate_set_dialog_keyboard_focus_item_parameters(dialog, item_index);
            let os_err = match result {
                Ok(params) => {
                    let target_field = params.target_edit_field();
                    if memory
                        .write_u16_be(params.dialog_ptr() + DIALOG_EDIT_FIELD_OFFSET, target_field as u16)
                        .is_some()
                    {
                        PPC_NO_ERR
                    } else {
                        PPC_PARAM_ERR
                    }
                }
                Err(err) => err,
            };
            PpcImportAction::Return(ppc_i16_result(os_err))
        }
        PpcDialogCompatibilityOperation::GetDialogTextEditHandle => {
            let text_handle = if dialog != 0 && ppc_memory_can_read_bytes(memory, dialog + DIALOG_TEXT_HANDLE_OFFSET, 4) {
                memory.read_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET)
            } else {
                None
            };
            let handle = evaluate_get_dialog_text_edit_handle(dialog, text_handle);
            PpcImportAction::Return(handle)
        }
        PpcDialogCompatibilityOperation::GetParamText => {
            let params = evaluate_get_param_text_parameters(
                cpu.gpr[3],
                cpu.gpr[4],
                cpu.gpr[5],
                cpu.gpr[6],
            );
            for index in 0..crate::dialog_manager::PARAM_TEXT_SLOT_COUNT {
                let ptr = params.param(index);
                if ptr != 0 {
                    let slot_bytes = param_text.slot(index).unwrap_or_default();
                    let _ = ppc_write_pstring_bytes(memory, ptr, &slot_bytes);
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcDialogCompatibilityOperation::SetDialogTimeout => {
            let button = cpu.gpr[4] as u16 as i16;
            let seconds = cpu.gpr[5];
            let result = evaluate_set_dialog_timeout_parameters(dialog, button, seconds);
            let os_err = match result {
                Ok(params) => {
                    if memory
                        .write_u16_be(window_list.dialog_private_address(params.dialog_ptr(), DIALOG_TIMEOUT_BUTTON_OFFSET), params.button_to_press() as u16)
                        .is_some()
                        && memory
                            .write_u32_be(window_list.dialog_private_address(params.dialog_ptr(), DIALOG_TIMEOUT_SECONDS_OFFSET), params.seconds_to_wait())
                            .is_some()
                        && memory
                            .write_u32_be(window_list.dialog_private_address(params.dialog_ptr(), DIALOG_TIMEOUT_START_TICK_OFFSET), tick_count)
                            .is_some()
                    {
                        PPC_NO_ERR
                    } else {
                        PPC_PARAM_ERR
                    }
                }
                Err(err) => err,
            };
            PpcImportAction::Return(ppc_i16_result(os_err))
        }
        PpcDialogCompatibilityOperation::GetDialogTimeout => {
            let out_button_ptr = cpu.gpr[4];
            let out_seconds_ptr = cpu.gpr[5];
            let out_remaining_ptr = cpu.gpr[6];
            let button_writable = out_button_ptr == 0 || ppc_memory_can_write_bytes(memory, out_button_ptr, 2);
            let seconds_writable = out_seconds_ptr == 0 || ppc_memory_can_write_bytes(memory, out_seconds_ptr, 4);
            let remaining_writable = out_remaining_ptr == 0 || ppc_memory_can_write_bytes(memory, out_remaining_ptr, 4);
            let result = evaluate_get_dialog_timeout_parameters(
                dialog,
                out_button_ptr,
                button_writable,
                out_seconds_ptr,
                seconds_writable,
                out_remaining_ptr,
                remaining_writable,
            );
            let os_err = match result {
                Ok(params) => {
                    let button = memory.read_u16_be(window_list.dialog_private_address(params.dialog_ptr(), DIALOG_TIMEOUT_BUTTON_OFFSET)).unwrap_or(0);
                    let seconds = memory.read_u32_be(window_list.dialog_private_address(params.dialog_ptr(), DIALOG_TIMEOUT_SECONDS_OFFSET)).unwrap_or(0);
                    let start_tick = memory.read_u32_be(window_list.dialog_private_address(params.dialog_ptr(), DIALOG_TIMEOUT_START_TICK_OFFSET)).unwrap_or(0);
                    let remaining = evaluate_dialog_timeout_remaining(seconds, start_tick, tick_count);
                    if params.out_button_ptr() != 0 {
                        let _ = memory.write_u16_be(params.out_button_ptr(), button);
                    }
                    if params.out_seconds_ptr() != 0 {
                        let _ = memory.write_u32_be(params.out_seconds_ptr(), seconds);
                    }
                    if params.out_remaining_ptr() != 0 {
                        let _ = memory.write_u32_be(params.out_remaining_ptr(), remaining);
                    }
                    PPC_NO_ERR
                }
                Err(err) => err,
            };
            PpcImportAction::Return(ppc_i16_result(os_err))
        }
        PpcDialogCompatibilityOperation::CreateStandardAlert
        | PpcDialogCompatibilityOperation::CreateStandardSheet => {
            let output = cpu.gpr[7];
            let can_write = ppc_memory_can_write_bytes(memory, output, 4);
            let params = match evaluate_create_standard_alert_parameters(
                cpu.gpr[3] as u16 as i16,
                cpu.gpr[4],
                cpu.gpr[5],
                cpu.gpr[6],
                output,
                can_write,
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let created = ppc_new_alert_dialog(
                cpu,
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                controls,
                gworlds,
                window_list,
                vfs_resources,
                current_resource_refnum,
                last_resource_error,
                params.alert_type(),
                true,
                param_text,
            );
            if created == 0 {
                return PpcImportAction::Return(ppc_i16_result(*last_resource_error));
            }
            *current_gworld = created;
            *current_gdevice = ppc_gworld_device(gworlds, created).unwrap_or(*current_gdevice);
            let _ = memory.write_u32_be(params.out_alert_ptr(), created);
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::RunStandardAlert => {
            let output = cpu.gpr[5];
            let can_write = ppc_memory_can_write_bytes(memory, output, 2);
            let params = match evaluate_run_standard_alert_parameters(
                cpu.gpr[3],
                cpu.gpr[4],
                output,
                can_write,
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let alert_dialog = params.dialog_ptr();
            let hit = memory
                .read_u16_be(alert_dialog + DIALOG_DEFAULT_ITEM_OFFSET)
                .filter(|&item| item > 0)
                .unwrap_or(1);
            let items_handle = memory
                .read_u32_be(alert_dialog + DIALOG_ITEMS_OFFSET)
                .unwrap_or(0);
            let items = ppc_dialog_items_for_dialog(memory, handles, alert_dialog).unwrap_or_default();
            ppc_release_dialog_storage(
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                controls,
                gworlds,
                window_list,
                event_queue,
                current_gworld,
                current_gdevice,
                alert_dialog,
                items_handle,
                &items,
                true,
            );
            let _ = memory.write_u16_be(params.out_item_hit_ptr(), hit);
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::CloseStandardSheet => {
            let params = match evaluate_close_standard_sheet_parameters(
                cpu.gpr[3],
                cpu.gpr[4],
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let sheet = params.sheet_ptr();
            let _ = memory.write_u32_be(window_list.dialog_private_address(sheet, DIALOG_STANDARD_SHEET_COMMAND_OFFSET), params.result_command());
            let items_handle = memory
                .read_u32_be(sheet + DIALOG_ITEMS_OFFSET)
                .unwrap_or(0);
            let items = ppc_dialog_items_for_dialog(memory, handles, sheet).unwrap_or_default();
            ppc_release_dialog_storage(
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                controls,
                gworlds,
                window_list,
                event_queue,
                current_gworld,
                current_gdevice,
                sheet,
                items_handle,
                &items,
                true,
            );
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams => {
            let param_ptr = cpu.gpr[3];
            let version = cpu.gpr[4];
            let can_write = ppc_memory_can_write_bytes(memory, param_ptr, ALERT_STD_CFSTRING_ALERT_PARAM_REC_SIZE);
            let params = match evaluate_get_standard_alert_default_params_parameters(
                param_ptr,
                version,
                can_write,
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let ptr = params.param_ptr();
            let _ = memory.write_u32_be(ptr, STD_CFSTRING_ALERT_VERSION_ONE);
            let _ = memory.write_u8(ptr + 4, 0);
            let _ = memory.write_u8(ptr + 5, 0);
            let _ = memory.write_u16_be(ptr + 6, 0);
            let _ = memory.write_u32_be(ptr + 8, 0);
            let _ = memory.write_u32_be(ptr + 12, 0);
            let _ = memory.write_u32_be(ptr + 16, 0);
            let _ = memory.write_u16_be(ptr + 20, ALERT_STD_ALERT_OK_BUTTON as u16);
            let _ = memory.write_u16_be(ptr + 22, 0);
            let _ = memory.write_u16_be(ptr + 24, 0);
            let _ = memory.write_u16_be(ptr + 26, 0);
            let _ = memory.write_u32_be(ptr + 28, 0);
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::GetModalDialogEventMask => {
            let out_mask = cpu.gpr[4];
            let can_write = ppc_memory_can_write_bytes(memory, out_mask, 2);
            let params = match evaluate_get_modal_dialog_event_mask_parameters(
                cpu.gpr[3],
                out_mask,
                can_write,
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let mask = match memory.read_u16_be(window_list.dialog_private_address(params.dialog_ptr(), DIALOG_MODAL_EVENT_MASK_OFFSET)) {
                Some(0) | None => DIALOG_DEFAULT_MODAL_EVENT_MASK,
                Some(m) => m,
            };
            let _ = memory.write_u16_be(params.out_mask_ptr(), mask);
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::SetModalDialogEventMask => {
            let params = match evaluate_set_modal_dialog_event_mask_parameters(
                cpu.gpr[3],
                cpu.gpr[4] as u16,
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let _ = memory.write_u16_be(
                window_list.dialog_private_address(params.dialog_ptr(), DIALOG_MODAL_EVENT_MASK_OFFSET),
                params.mask(),
            );
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::FlashDialogControl => {
            let params = match evaluate_flash_dialog_control_parameters(
                cpu.gpr[3],
                cpu.gpr[4] as i16,
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            if ppc_hle_trace_enabled() {
                eprintln!(
                    "[PPC-TRACE] FlashDialogControl dialog=0x{:08X} item={}",
                    params.dialog_ptr(),
                    params.item_index(),
                );
            }
            PpcImportAction::ReturnPreserve
        }
        PpcDialogCompatibilityOperation::GetDialogItemInit => {
            let params = match evaluate_get_dialog_item_init_parameters(
                cpu.gpr[3],
                cpu.gpr[4] as i16,
                cpu.gpr[5],
                cpu.gpr[6],
                cpu.gpr[7],
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let items = ppc_dialog_items_for_dialog(memory, handles, params.dialog_ptr()).unwrap_or_default();
            if let Some(item) = crate::dialog_manager::get_item_at_1_indexed(&items, params.item_index() as usize) {
                if params.out_type_ptr() != 0 {
                    let _ = memory.write_u16_be(params.out_type_ptr(), item.item_type as u16);
                }
                if params.out_handle_ptr() != 0 {
                    let _ = memory.write_u32_be(params.out_handle_ptr(), item.handle);
                }
                if params.out_rect_ptr() != 0 {
                    let _ = memory.write_u16_be(params.out_rect_ptr(), item.rect.0 as u16);
                    let _ = memory.write_u16_be(params.out_rect_ptr() + 2, item.rect.1 as u16);
                    let _ = memory.write_u16_be(params.out_rect_ptr() + 4, item.rect.2 as u16);
                    let _ = memory.write_u16_be(params.out_rect_ptr() + 6, item.rect.3 as u16);
                }
                PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
            } else {
                PpcImportAction::Return(ppc_i16_result(PPC_PARAM_ERR))
            }
        }
        PpcDialogCompatibilityOperation::SetDialogFilter => {
            let params = match evaluate_set_dialog_filter_parameters(
                cpu.gpr[3],
                cpu.gpr[4],
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let _ = memory.write_u32_be(
                window_list.dialog_private_address(params.dialog_ptr(), DIALOG_FILTER_PROC_OFFSET),
                params.filter_proc(),
            );
            if ppc_hle_trace_enabled() {
                eprintln!(
                    "[PPC-TRACE] SetDialogFilter dialog=0x{:08X} filter=0x{:08X}",
                    params.dialog_ptr(),
                    params.filter_proc(),
                );
            }
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::AutoPositionDialog => {
            let dialog = cpu.gpr[3];
            let parent = cpu.gpr[4];
            let position = cpu.gpr[5] as u16;
            let params = match evaluate_auto_position_dialog_parameters(dialog, parent, position) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let Some(content_bounds) = ppc_dialog_global_bounds(memory, gworlds, params.dialog_ptr())
                .or_else(|| ppc_read_rect(memory, params.dialog_ptr().wrapping_add(16)))
            else {
                return PpcImportAction::Return(ppc_i16_result(PPC_PARAM_ERR));
            };
            let parent_structure = if params.parent_ptr() != 0 {
                ppc_dialog_global_bounds(memory, gworlds, params.parent_ptr())
                    .or_else(|| ppc_read_rect(memory, params.parent_ptr().wrapping_add(16)))
            } else {
                None
            };
            let screen = gworlds.iter().find(|record| record.port == PPC_MAIN_GWORLD);
            let screen_width = screen.map_or(ppc_main_screen_width(), |record| record.width) as i32;
            let screen_height = screen.map_or(ppc_main_screen_height(), |record| record.height) as i32;
            let new_bounds = crate::dialog_manager::evaluate_dialog_position_bounds(
                content_bounds,
                params.method(),
                Some(crate::dialog_manager::dialog_dbox_frame_rect(content_bounds)),
                parent_structure,
                screen_width,
                screen_height,
                ppc_live_menu_bar_height(memory),
            );
            let _ = ppc_move_window_coordinates(
                memory,
                window_list,
                gworlds,
                params.dialog_ptr(),
                new_bounds.1,
                new_bounds.0,
            );
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::GetDialogTracksCursor => {
            let dialog = cpu.gpr[3];
            let out_tracks_ptr = cpu.gpr[4];
            let can_write = ppc_memory_can_write_bytes(memory, out_tracks_ptr, 1);
            let params = match evaluate_get_dialog_tracks_cursor_parameters(
                dialog,
                out_tracks_ptr,
                can_write,
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let tracks = if params.dialog_ptr() != 0 {
                memory.read_u8(window_list.dialog_private_address(params.dialog_ptr(), DIALOG_TRACKS_CURSOR_OFFSET)).unwrap_or(0)
            } else {
                0
            };
            let _ = memory.write_u8(params.out_tracks_ptr(), tracks);
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::IsDialogTracksCursor => {
            let dialog = cpu.gpr[3];
            let dialog_ptr = match evaluate_is_dialog_tracks_cursor_parameters(dialog) {
                Ok(ptr) => ptr,
                Err(_) => return PpcImportAction::Return(0),
            };
            let tracks = if dialog_ptr != 0 {
                memory.read_u8(window_list.dialog_private_address(dialog_ptr, DIALOG_TRACKS_CURSOR_OFFSET)).unwrap_or(0) != 0
            } else {
                false
            };
            PpcImportAction::Return(if tracks { 1 } else { 0 })
        }
        PpcDialogCompatibilityOperation::GetDialogFilter => {
            let dialog = cpu.gpr[3];
            let out_proc = cpu.gpr[4];
            let can_write = ppc_memory_can_write_bytes(memory, out_proc, 4);
            let params = match evaluate_get_dialog_filter_parameters(dialog, out_proc, can_write) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let filter = memory
                .read_u32_be(window_list.dialog_private_address(params.dialog_ptr(), DIALOG_FILTER_PROC_OFFSET))
                .unwrap_or(0);
            let _ = memory.write_u32_be(params.out_proc_ptr(), filter);
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::ShowSheetWindow => {
            let sheet = cpu.gpr[3];
            let parent = cpu.gpr[4];
            let params = match evaluate_show_sheet_window_parameters(sheet, parent) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let _ = memory.write_u32_be(
                window_list.dialog_private_address(params.sheet_ptr(), DIALOG_SHEET_PARENT_OFFSET),
                params.parent_ptr(),
            );
            if params.parent_ptr() != 0 {
                let parent_bounds = ppc_dialog_global_bounds(memory, gworlds, params.parent_ptr())
                    .or_else(|| ppc_read_rect(memory, params.parent_ptr().wrapping_add(16)));
                let sheet_bounds = ppc_dialog_global_bounds(memory, gworlds, params.sheet_ptr())
                    .or_else(|| ppc_read_rect(memory, params.sheet_ptr().wrapping_add(16)));
                if let (Some(parent_bounds), Some(sheet_bounds)) = (parent_bounds, sheet_bounds) {
                    let target = evaluate_sheet_window_bounds(parent_bounds, sheet_bounds);
                    let width = (target.3.saturating_sub(target.1).max(0)) as u32;
                    let height = (target.2.saturating_sub(target.0).max(0)) as u32;
                    let _ = ppc_size_window_dimensions(
                        memory,
                        window_list,
                        gworlds,
                        params.sheet_ptr(),
                        width,
                        height,
                    );
                    let _ = ppc_move_window_coordinates(
                        memory,
                        window_list,
                        gworlds,
                        params.sheet_ptr(),
                        target.1,
                        target.0,
                    );
                }
            }
            let _ = memory.write_u8(params.sheet_ptr() + 104, 1);
            window_list.bring_to_front(params.sheet_ptr());
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::HideSheetWindow => {
            let sheet = cpu.gpr[3];
            let params = match evaluate_hide_sheet_window_parameters(sheet) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let _ = memory.write_u8(params.sheet_ptr() + 104, 0);
            window_list.remove_window(params.sheet_ptr());
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::GetSheetWindowParent => {
            let sheet = cpu.gpr[3];
            let out_parent = cpu.gpr[4];
            let can_write = ppc_memory_can_write_bytes(memory, out_parent, 4);
            let params = match evaluate_get_sheet_window_parent_parameters(sheet, out_parent, can_write) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            let parent = memory
                .read_u32_be(window_list.dialog_private_address(params.sheet_ptr(), DIALOG_SHEET_PARENT_OFFSET))
                .unwrap_or(0);
            let _ = memory.write_u32_be(params.out_parent_ptr(), parent);
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::InsertDialogItem => {
            let dialog = cpu.gpr[3];
            let after_item = cpu.gpr[4] as i16;
            let item_type = cpu.gpr[5] as i16;
            let item_handle = cpu.gpr[6];
            let box_ptr = cpu.gpr[7];
            let box_rect = (
                memory.read_u16_be(box_ptr).unwrap_or(0) as i16,
                memory.read_u16_be(box_ptr + 2).unwrap_or(0) as i16,
                memory.read_u16_be(box_ptr + 4).unwrap_or(0) as i16,
                memory.read_u16_be(box_ptr + 6).unwrap_or(0) as i16,
            );
            let params = match evaluate_insert_dialog_item_parameters(
                dialog,
                after_item,
                item_type,
                item_handle,
                box_rect,
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            if let Some((handle, _ptr, bytes, items)) = ppc_dialog_live_items(memory, handles, params.dialog_ptr()) {
                let insert_idx = if params.after_item() <= 0 {
                    0
                } else {
                    (params.after_item() as usize).min(items.len())
                };
                let insert_pos = if insert_idx == 0 {
                    2
                } else if insert_idx >= items.len() {
                    bytes.len()
                } else {
                    ppc_dialog_item_end(&bytes, &items[insert_idx - 1]).unwrap_or(bytes.len())
                };
                let new_item_bytes = evaluate_inserted_ditl_item_bytes(
                    params.item_type(),
                    params.item_handle(),
                    params.box_rect(),
                    &[],
                );
                let mut new_bytes = Vec::with_capacity(bytes.len() + new_item_bytes.len());
                new_bytes.extend_from_slice(&bytes[..insert_pos]);
                new_bytes.extend_from_slice(&new_item_bytes);
                new_bytes.extend_from_slice(&bytes[insert_pos..]);
                let new_count = items.len() + 1;
                let count_minus_one = (new_count.saturating_sub(1)) as u16;
                new_bytes[0..2].copy_from_slice(&count_minus_one.to_be_bytes());
                let mut allocator = PpcProcessAllocatorView {
                    memory_manager: process_memory_manager,
                };
                let result = allocator.resize_handle(
                    memory,
                    heap_cursor,
                    last_mem_error,
                    handles,
                    handle,
                    u32::try_from(new_bytes.len()).unwrap_or(u32::MAX),
                );
                *last_mem_error = result;
                if result == PPC_NO_ERR {
                    if let Some(target_ptr) = memory.read_u32_be(handle) {
                        let _ = memory.write_bytes(target_ptr, &new_bytes);
                    }
                }
            }
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
        PpcDialogCompatibilityOperation::RemoveDialogItems => {
            let dialog = cpu.gpr[3];
            let item_no = cpu.gpr[4] as i16;
            let amount = cpu.gpr[5] as i16;
            let dispose_data = cpu.gpr[6] != 0;
            let params = match evaluate_remove_dialog_items_parameters(
                dialog,
                item_no,
                amount,
                dispose_data,
            ) {
                Ok(p) => p,
                Err(err) => return PpcImportAction::Return(ppc_i16_result(err)),
            };
            if let Some((handle, _ptr, bytes, items)) = ppc_dialog_live_items(memory, handles, params.dialog_ptr()) {
                let (start_idx, end_idx) = remove_dialog_items_range(
                    items.len(),
                    params.item_no() as usize,
                    params.amount_to_remove() as usize,
                );
                if start_idx < end_idx && start_idx < items.len() {
                    let start_pos = if start_idx == 0 {
                        2
                    } else {
                        ppc_dialog_item_end(&bytes, &items[start_idx - 1]).unwrap_or(2)
                    };
                    let end_pos = ppc_dialog_item_end(&bytes, &items[end_idx - 1]).unwrap_or(bytes.len());
                    let mut new_bytes = Vec::with_capacity(bytes.len());
                    new_bytes.extend_from_slice(&bytes[..start_pos]);
                    new_bytes.extend_from_slice(&bytes[end_pos..]);
                    let removed_count = end_idx - start_idx;
                    let new_count = items.len().saturating_sub(removed_count);
                    let count_minus_one = (new_count.saturating_sub(1)) as u16;
                    new_bytes[0..2].copy_from_slice(&count_minus_one.to_be_bytes());
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    let result = allocator.resize_handle(
                        memory,
                        heap_cursor,
                        last_mem_error,
                        handles,
                        handle,
                        u32::try_from(new_bytes.len()).unwrap_or(u32::MAX),
                    );
                    *last_mem_error = result;
                    if result == PPC_NO_ERR {
                        if let Some(target_ptr) = memory.read_u32_be(handle) {
                            let _ = memory.write_bytes(target_ptr, &new_bytes);
                        }
                    }
                }
            }
            PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR))
        }
    }
}

pub(super) fn ppc_parse_dialog_template(bytes: &[u8]) -> Option<PpcDialogTemplate> {
    crate::dialog_manager::parse_dialog_template(bytes)
}

pub(super) fn ppc_parse_dialog_items(bytes: &[u8]) -> Option<Vec<PpcDialogItemView>> {
    parse_ditl_items(bytes)
}

/// Live MBarHeight: auto-positioning excludes the menu bar the guest
/// actually has, so an app that zeroes MBarHeight (a hidden menu bar)
/// positions against the whole main screen, as the 68K Dialog Manager does.
fn ppc_live_menu_bar_height(memory: &mut PpcSectionMem) -> i32 {
    i32::from(memory.read_u16_be(PPC_MBAR_HEIGHT_ADDR).unwrap_or(20) as i16).max(0)
}

fn ppc_position_dialog_bounds(
    memory: &mut PpcSectionMem,
    bounds: (i16, i16, i16, i16),
    position: u16,
    gworlds: &[PpcGWorldRecord],
    window_list: &SharedProcessWindowList,
) -> (i16, i16, i16, i16) {
    let screen = gworlds.iter().find(|record| record.port == PPC_MAIN_GWORLD);
    let screen_width = screen.map_or(ppc_main_screen_width(), |record| record.width) as i32;
    let screen_height = screen.map_or(ppc_main_screen_height(), |record| record.height) as i32;
    // Parent-relative positions ($A80A/$B00A/$B80A) use the front window,
    // as the 68K Dialog Manager does; with no window they fall back to the
    // main screen (Macintosh Toolbox Essentials, Dialog Manager).
    let parent = ppc_front_visible_window(memory, gworlds, window_list)
        .and_then(|window| ppc_window_global_content_bounds(memory, gworlds, window));
    crate::dialog_manager::evaluate_dialog_position_bounds(
        bounds,
        position,
        Some(crate::dialog_manager::dialog_dbox_frame_rect(bounds)),
        parent,
        screen_width,
        screen_height,
        ppc_live_menu_bar_height(memory),
    )
}

type PpcAlertTemplate = ((i16, i16, i16, i16), Vec<u8>, u16, u16, u16, u32);

fn ppc_standard_alert_template(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
) -> Result<PpcAlertTemplate, i16> {
    // AlertStdAlertParamRec uses classic two-byte structure alignment.
    // Apple Dialog Manager Reference, pp. 75–76, 82–85.
    let params = cpu.gpr[6];
    if cpu.gpr[3] > 3 || (params != 0 && memory.read_u16_be(params + 22).is_none()) {
        return Err(PPC_PARAM_ERR);
    }
    let read_text = |memory: &mut PpcSectionMem, ptr| {
        if ptr == 0 {
            Ok(Vec::new())
        } else {
            ppc_read_pstring_bytes(memory, ptr).ok_or(PPC_PARAM_ERR)
        }
    };
    let primary = read_text(memory, cpu.gpr[4])?;
    let secondary = read_text(memory, cpu.gpr[5])?;
    let mut labels = Vec::new();
    for (index, fallback) in [
        b"OK".as_slice(),
        b"Cancel".as_slice(),
        b"Don\xD5t Save".as_slice(),
    ]
    .into_iter()
    .enumerate()
    {
        let ptr = if params == 0 {
            if index == 0 {
                u32::MAX
            } else {
                0
            }
        } else {
            memory
                .read_u32_be(params + 6 + index as u32 * 4)
                .ok_or(PPC_PARAM_ERR)?
        };
        labels.push(if ptr == u32::MAX {
            fallback.to_vec()
        } else {
            read_text(memory, ptr)?
        });
    }
    let help = params != 0 && memory.read_u8(params + 1).unwrap_or(0) != 0;
    labels.push(if help { b"?".to_vec() } else { Vec::new() });
    let default_item = if params == 0 {
        1
    } else {
        memory.read_u16_be(params + 18).ok_or(PPC_PARAM_ERR)?
    };
    let cancel_item = if params == 0 {
        0
    } else {
        memory.read_u16_be(params + 20).ok_or(PPC_PARAM_ERR)?
    };
    for item in [default_item, cancel_item] {
        if item > 4 || (item != 0 && labels[usize::from(item - 1)].is_empty()) {
            return Err(PPC_PARAM_ERR);
        }
    }
    let movable = params != 0 && memory.read_u8(params).unwrap_or(0) != 0;
    let position = if params == 0 {
        0
    } else {
        memory.read_u16_be(params + 22).ok_or(PPC_PARAM_ERR)?
    };
    let width = 440i16;
    let text_left = if cpu.gpr[3] == crate::dialog_manager::ALERT_TYPE_PLAIN as u32 {
        20
    } else {
        64
    };
    let text_width = width - text_left - 20;
    let primary_height = (ppc_dialog_text_lines(&primary, text_width).len() as i16 * 16).max(16);
    let secondary_height = if secondary.is_empty() {
        0
    } else {
        ppc_dialog_text_lines(&secondary, text_width).len() as i16 * 16 + 8
    };
    let text_bottom = 20 + primary_height + secondary_height;
    let button_top = text_bottom.max(60) + 20;
    let height = button_top + 40;
    let mut items = vec![0, 0];
    let mut count = 0u16;
    let mut append = |kind: u8, rect: (i16, i16, i16, i16), bytes: &[u8]| {
        items.extend_from_slice(&0u32.to_be_bytes());
        for value in [rect.0, rect.1, rect.2, rect.3] {
            items.extend_from_slice(&value.to_be_bytes());
        }
        items.push(kind);
        items.push(bytes.len() as u8);
        items.extend_from_slice(bytes);
        if items.len() % 2 != 0 {
            items.push(0);
        }
        count += 1;
    };
    let mut right = width - 20;
    for label in &labels {
        if label.is_empty() {
            // Keep standard button IDs stable when optional buttons are absent.
            append(
                DIALOG_ITEM_STATIC_TEXT | DIALOG_ITEM_DISABLED_FLAG,
                (0, 0, 0, 0),
                &[],
            );
        } else {
            let button_width =
                ppc_text_width_bytes(PPC_QD_TEXT_FONT_DEFAULT, PPC_QD_TEXT_SIZE_SYSTEM, 0, label)
                    .saturating_add(24)
                    .max(60);
            append(
                DIALOG_ITEM_BUTTON,
                (button_top, right - button_width, button_top + 20, right),
                label,
            );
            right -= button_width + 12;
        }
    }
    append(
        DIALOG_ITEM_STATIC_TEXT | DIALOG_ITEM_DISABLED_FLAG,
        (20, text_left, 20 + primary_height, width - 20),
        &primary,
    );
    append(
        DIALOG_ITEM_STATIC_TEXT | DIALOG_ITEM_DISABLED_FLAG,
        (28 + primary_height, text_left, text_bottom, width - 20),
        &secondary,
    );
    if let Some(icon_id) = crate::dialog_manager::alert_icon_id(cpu.gpr[3] as u16) {
        append(
            DIALOG_ITEM_ICON | DIALOG_ITEM_DISABLED_FLAG,
            (20, 20, 20 + DIALOG_ICON_SIZE, 20 + DIALOG_ICON_SIZE),
            &icon_id.to_be_bytes(),
        );
    }
    items[..2].copy_from_slice(&(count - 1).to_be_bytes());
    let left = (ppc_main_screen_width() as i16 - width).max(0) / 2;
    let top = (ppc_main_screen_height() as i16 - height).max(0) / 3;
    Ok((
        (top, left, top + height, left + width),
        items,
        default_item,
        cancel_item,
        position,
        if movable { 5 } else { 1 },
    ))
}

#[allow(clippy::too_many_arguments)]
fn ppc_new_alert_dialog(
    cpu: &PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &mut Vec<PpcControlRecord>,
    gworlds: &mut Vec<PpcGWorldRecord>,
    window_list: &SharedProcessWindowList,
    vfs_resources: &mut [PpcVfsResourceRecord],
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
    alert_id: i16,
    standard: bool,
    param_text: &SharedProcessDialogText,
) -> u32 {
    let (bounds, ditl_bytes, default_item, cancel_item, position, proc_id) = if standard {
        match ppc_standard_alert_template(cpu, memory) {
            Ok(template) => template,
            Err(error) => {
                *last_resource_error = error;
                return 0;
            }
        }
    } else {
        let Some(alert_index) = ppc_vfs_resource_index(
            vfs_resources,
            current_resource_refnum,
            u32::from_be_bytes(*b"ALRT"),
            alert_id,
            false,
        ) else {
            *last_resource_error = PPC_RES_NOT_FOUND_ERR;
            return 0;
        };
        let alert = &ppc_vfs_resource_current_bytes(memory, &vfs_resources[alert_index]);
        if alert.len() < 12 {
            *last_resource_error = PPC_PARAM_ERR;
            return 0;
        }
        let Some(template) = crate::dialog_manager::parse_alert_template(alert) else {
            *last_resource_error = PPC_PARAM_ERR;
            return 0;
        };
        let current_stage = memory
            .read_u16_be(crate::memory::globals::addr::ALERT_STAGE)
            .unwrap_or(crate::dialog_manager::INITIAL_ALERT_STAGE);
        let eval = crate::dialog_manager::evaluate_alert_invocation(
            alert_id,
            template.stages,
            current_stage,
        );
        let _ = memory.write_u16_be(
            crate::memory::globals::addr::ALERT_STAGE,
            eval.next_stage(),
        );
        let _ = memory.write_u16_be(
            crate::memory::globals::addr::ANUMBER,
            eval.anumber(),
        );
        let Some(default_item) = eval.default_item() else {
            *last_resource_error = PPC_NO_ERR;
            return 0;
        };
        let Some(ditl_index) = ppc_vfs_resource_index(
            vfs_resources,
            current_resource_refnum,
            u32::from_be_bytes(*b"DITL"),
            template.items_id,
            false,
        ) else {
            *last_resource_error = PPC_RES_NOT_FOUND_ERR;
            return 0;
        };
        let ditl_bytes = vfs_resources[ditl_index].data.to_vec();
        (
            template.bounds,
            ditl_bytes,
            default_item as u16,
            0u16,
            template.position,
            1u32,
        )
    };
    if ppc_parse_dialog_items(&ditl_bytes).is_none() {
        *last_resource_error = PPC_PARAM_ERR;
        return 0;
    }
    let items_handle = ppc_process_alloc_handle_with_bytes(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        &ditl_bytes,
    );
    if items_handle == 0 {
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    }
    let bounds = ppc_position_dialog_bounds(memory, bounds, position, gworlds, window_list);
    let Some(dialog) = ppc_create_dialog_from_template(
        cpu,
        process_memory_manager,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        gworlds,
        window_list,
        PpcDialogTemplateInit {
            bounds,
            title: &[],
            items_handle,
            storage: 0,
            visible: true,
            proc_id,
            behind: u32::MAX,
            go_away: false,
            ref_con: alert_id as u16 as u32,
            check_items_slot_before_scratch: true,
        },
    ) else {
        return 0;
    };
    let dialog = if dialog != 0
        && !ppc_initialize_dialog_items(
            process_memory_manager,
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            controls,
            param_text,
            dialog,
            0,
            vfs_resources,
            current_resource_refnum,
            last_resource_error,
        ) {
        if let Some(private_storage) = window_list.take_caller_dialog_private_storage(dialog) {
            process_memory_manager.release_native_scratch(private_storage);
        }
        0
    } else {
        dialog
    };
    if dialog != 0 {
        let init = evaluate_alert_dialog_record_init(
            items_handle,
            alert_id,
            default_item as i16,
            cancel_item as i16,
        );
        let _ = memory.write_u16_be(window_list.dialog_private_address(dialog, DIALOG_RESOURCE_ID_OFFSET), init.alert_id() as u16);
        let _ = memory.write_u16_be(dialog + DIALOG_DEFAULT_ITEM_OFFSET, init.default_item() as u16);
        let _ = memory.write_u16_be(window_list.dialog_private_address(dialog, DIALOG_ALERT_HIT_OFFSET), init.alert_hit() as u16);
        let _ = memory.write_u16_be(window_list.dialog_private_address(dialog, DIALOG_CANCEL_ITEM_OFFSET), init.cancel_item() as u16);
        let dialog_font = crate::dialog_manager::evaluate_dialog_font(
            memory
                .read_u16_be(crate::memory::globals::addr::DLG_FONT)
                .unwrap_or(0),
        );
        let _ = memory.write_u16_be(
            dialog + crate::dialog_manager::DIALOG_TX_FONT_OFFSET,
            dialog_font as u16,
        );
        if standard {
            let _ = memory.write_u32_be(window_list.dialog_private_address(dialog, DIALOG_STANDARD_ALERT_OUTPUT_OFFSET), cpu.gpr[7]);
            let _ = memory.write_u32_be(window_list.dialog_private_address(dialog, DIALOG_STANDARD_ALERT_STACK_OFFSET), cpu.gpr[1]);
        }
        *last_resource_error = PPC_NO_ERR;
    }
    dialog
}

/// Where and how a caller that builds a dialog from an application's
/// template shows it, in place of the template's own rectangle and
/// visibility. Standard File positions its dialogs at the `where` argument
/// and keeps them hidden until the dialog hook's first call returns
/// (Inside Macintosh: Files (1992), chapter 3, "Writing a Dialog Hook
/// Function").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PpcDialogPlacement {
    /// Global (top, left) of the dialog's content.
    pub(super) origin: (i16, i16),
    pub(super) visible: bool,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_get_new_dialog(
    cpu: &PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &mut Vec<PpcControlRecord>,
    gworlds: &mut Vec<PpcGWorldRecord>,
    window_list: &SharedProcessWindowList,
    vfs_resources: &mut [PpcVfsResourceRecord],
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
    param_text: &SharedProcessDialogText,
    params: GetNewDialogParameters,
    placement: Option<PpcDialogPlacement>,
) -> u32 {
    let dialog_id = params.dialog_id();
    let Some(dlog_index) = ppc_vfs_resource_index(
        vfs_resources,
        current_resource_refnum,
        u32::from_be_bytes(*b"DLOG"),
        dialog_id,
        false,
    ) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    // Applications commonly centre an already-loaded 'DLOG' before calling
    // GetNewDialog (Five Stones offsets its registration dialog's rect).
    let dlog_bytes = ppc_vfs_resource_current_bytes(memory, &vfs_resources[dlog_index]);
    let Some(template) = ppc_parse_dialog_template(&dlog_bytes) else {
        *last_resource_error = PPC_PARAM_ERR;
        return 0;
    };
    let Some(ditl_index) = ppc_vfs_resource_index(
        vfs_resources,
        current_resource_refnum,
        u32::from_be_bytes(*b"DITL"),
        template.items_id,
        false,
    ) else {
        *last_resource_error = PPC_RES_NOT_FOUND_ERR;
        return 0;
    };
    let ditl_bytes = vfs_resources[ditl_index].data.to_vec();
    if ppc_parse_dialog_items(&ditl_bytes).is_none() {
        *last_resource_error = PPC_PARAM_ERR;
        return 0;
    }
    // GetNewDialog copies the DITL into an application-owned handle. Item
    // handles are then installed in that copy, so GetDialogItem and guest
    // mutations observe the same live list rather than the resource bytes.
    let items_handle = ppc_process_alloc_handle_with_bytes(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        &ditl_bytes,
    );
    if items_handle == 0 {
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    }
    let bounds = match placement {
        Some(PpcDialogPlacement {
            origin: (top, left),
            ..
        }) => (
            top,
            left,
            top.saturating_add(template.bounds.2.saturating_sub(template.bounds.0)),
            left.saturating_add(template.bounds.3.saturating_sub(template.bounds.1)),
        ),
        None => ppc_position_dialog_bounds(
            memory,
            template.bounds,
            template.position,
            gworlds,
            window_list,
        ),
    };
    let Some(dialog) = ppc_create_dialog_from_template(
        cpu,
        process_memory_manager,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        gworlds,
        window_list,
        PpcDialogTemplateInit {
            bounds,
            title: &template.title,
            items_handle,
            storage: params.storage(),
            visible: placement.map_or(template.visible, |placement| placement.visible),
            proc_id: template.proc_id as u16 as u32,
            behind: params.behind(),
            go_away: template.go_away,
            ref_con: template.ref_con,
            check_items_slot_before_scratch: false,
        },
    ) else {
        return 0;
    };
    // Item styles require a matching dialog color table. The style table
    // follows the DITL ID, whereas the color table follows the DLOG ID.
    let has_color_table = ppc_vfs_resource_index(
        vfs_resources,
        current_resource_refnum,
        u32::from_be_bytes(*b"dctb"),
        dialog_id,
        false,
    )
    .is_some();
    if dialog != 0 && has_color_table {
        // The dctb becomes the dialog window's color table; its content
        // entry colors the dialog surface. Keep a dialog-owned copy.
        if let Some(index) = ppc_vfs_resource_index(
            vfs_resources,
            current_resource_refnum,
            u32::from_be_bytes(*b"dctb"),
            dialog_id,
            false,
        ) {
            let bytes = vfs_resources[index].data.to_vec();
            let color_table = ppc_process_alloc_handle_with_bytes(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                &bytes,
            );
            let _ = memory.write_u32_be(
                window_list.dialog_private_address(dialog, PPC_DIALOG_COLOR_TABLE_HANDLE_OFFSET),
                color_table,
            );
            window_list.set_dialog_color_table(dialog, color_table);
            // DialogMgr.a GetNewDialog/setUpCDialog creates a dctb dialog
            // invisible, calls SetWinColor, then ShowWindow (or ShowHide).
            // SetWinColor (WindowMgr.a) makes wContentColor the port's
            // RGBBackColor, so later EraseRect/TETextBox calls use it, and the
            // reveal erases the content with it. The window was created
            // visible and painted with the default surface before the table
            // existed; erase it again with the table's color.
            if let Some(content_color) = ppc_window_content_color(memory, color_table) {
                let _ = ppc_write_port_rgb_color(
                    memory,
                    dialog,
                    PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET,
                    content_color,
                );
            }
            if ppc_window_is_visible(memory, dialog) {
                super::dispatch_window::ppc_paint_revealed_window_content(
                    memory,
                    gworlds,
                    window_list,
                    handles,
                    dialog,
                );
            }
        }
        if let Some(index) = ppc_vfs_resource_index(
            vfs_resources,
            current_resource_refnum,
            u32::from_be_bytes(*b"ictb"),
            template.items_id,
            false,
        ) {
            // A dialog owns its copy even after CurResFile or resources change.
            let bytes = vfs_resources[index].data.to_vec();
            let style_handle = ppc_process_alloc_handle_with_bytes(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                &bytes,
            );
            let _ = memory.write_u32_be(window_list.dialog_private_address(dialog, PPC_DIALOG_ITEM_STYLE_HANDLE_OFFSET), style_handle);
        }
    }
    let dialog = if dialog != 0
        && !ppc_initialize_dialog_items(
            process_memory_manager,
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            controls,
            param_text,
            dialog,
            0,
            vfs_resources,
            current_resource_refnum,
            last_resource_error,
        ) {
        0
    } else {
        dialog
    };
    if dialog != 0 {
        let _ = memory.write_u16_be(window_list.dialog_private_address(dialog, DIALOG_RESOURCE_ID_OFFSET), dialog_id as u16);
        *last_resource_error = PPC_NO_ERR;
    }
    dialog
}

#[allow(clippy::too_many_arguments)]
fn ppc_new_dialog(
    cpu: &PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    gworlds: &mut Vec<PpcGWorldRecord>,
    window_list: &SharedProcessWindowList,
) -> u32 {
    let requested_storage = cpu.gpr[3];
    let bounds_ptr = cpu.gpr[4];
    let title_ptr = cpu.gpr[5];
    let visible = cpu.gpr[6] != 0;
    let proc_id = cpu.gpr[7] as u16 as i16;
    let behind = cpu.gpr[8];
    let go_away = cpu.gpr[9] != 0;
    let ref_con = cpu.gpr[10];
    let items = ppc_parameter_area_slot_addr(cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
        .and_then(|addr| memory.read_u32_be(addr))
        .unwrap_or(0);

    let Ok(params) = crate::dialog_manager::evaluate_new_dialog_parameters(
        requested_storage,
        bounds_ptr,
        title_ptr,
        visible,
        proc_id,
        behind,
        go_away,
        ref_con,
        items,
        true,
    ) else {
        *last_mem_error = PPC_PARAM_ERR;
        return 0;
    };

    let mut caller_private_storage = 0;
    let storage = match params.storage_policy() {
        crate::dialog_manager::DialogStoragePolicy::AllocateNew => {
            let storage = process_memory_manager.new_native_ptr(memory, DIALOG_RECORD_SIZE, true);
            ppc_apply_process_native_allocator(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
            );
            storage
        }
        crate::dialog_manager::DialogStoragePolicy::CallerSupplied(requested) => {
            let public_size = crate::dialog_manager::DIALOG_PUBLIC_RECORD_SIZE;
            if ppc_memory_can_write_bytes(memory, requested, public_size) {
                caller_private_storage = process_memory_manager.new_native_scratch(
                    memory, DIALOG_RECORD_SIZE - public_size,
                );
                ppc_apply_process_native_allocator(process_memory_manager, memory, heap_cursor, last_mem_error);
                if caller_private_storage == 0 {
                    *last_mem_error = PPC_MEM_FULL_ERR;
                    return 0;
                }
                let _ = memory.write_bytes(requested, &vec![0; public_size as usize]);
                requested
            } else {
                0
            }
        }
    };
    if storage == 0 {
        *last_mem_error = match params.storage_policy() {
            crate::dialog_manager::DialogStoragePolicy::AllocateNew => PPC_MEM_FULL_ERR,
            crate::dialog_manager::DialogStoragePolicy::CallerSupplied(_) => PPC_PARAM_ERR,
        };
        return 0;
    }

    let mut window_cpu = cpu.clone();
    window_cpu.gpr[3] = storage;
    window_cpu.gpr[4] = params.bounds_ptr();
    window_cpu.gpr[5] = params.title_ptr();
    window_cpu.gpr[6] = u32::from(params.is_visible());
    window_cpu.gpr[7] = params.proc_id() as u16 as u32;
    window_cpu.gpr[8] = params.behind();
    window_cpu.gpr[9] = u32::from(params.go_away());
    window_cpu.gpr[10] = params.ref_con();
    let mut allocator = PpcProcessAllocatorView {
        memory_manager: process_memory_manager,
    };
    let dialog = ppc_new_cwindow(
        &window_cpu,
        Some(&mut allocator),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        gworlds,
        window_list,
    );
    if dialog == 0 {
        if caller_private_storage != 0 {
            allocator.memory_manager.release_native_scratch(caller_private_storage);
        }
        return 0;
    }
    if caller_private_storage != 0 {
        if let Some(previous) = window_list.set_caller_dialog_private_storage(dialog, caller_private_storage) {
            allocator.memory_manager.release_native_scratch(previous);
        }
    }

    let title = ppc_read_pstring_bytes(memory, params.title_ptr()).unwrap_or_default();
    let mut title_string = Vec::with_capacity(title.len().saturating_add(1));
    title_string.push(title.len().min(255) as u8);
    title_string.extend(title.into_iter().take(255));
    let title_handle = allocator.allocate_handle_with_bytes(
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        &title_string,
    );
    let init = crate::dialog_manager::evaluate_dialog_record_init(params.items());
    if title_handle == 0
        || memory
            .write_u16_be(
                dialog + PPC_CWINDOW_WINDOW_KIND_OFFSET,
                init.window_kind(),
            )
            .is_none()
        || memory.write_u32_be(dialog + 134, title_handle).is_none()
        || memory
            .write_u32_be(dialog + DIALOG_ITEMS_OFFSET, init.items_handle())
            .is_none()
        || memory
            .write_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET, init.text_handle())
            .is_none()
        || memory
            .write_u16_be(
                dialog + DIALOG_EDIT_FIELD_OFFSET,
                init.edit_field() as u16,
            )
            .is_none()
        || memory
            .write_u16_be(
                dialog + DIALOG_EDIT_OPEN_OFFSET,
                init.edit_open() as u16,
            )
            .is_none()
        || memory
            .write_u16_be(
                dialog + DIALOG_DEFAULT_ITEM_OFFSET,
                init.default_item() as u16,
            )
            .is_none()
    {
        if let Some(private_storage) = window_list.take_caller_dialog_private_storage(dialog) {
            allocator.memory_manager.release_native_scratch(private_storage);
        }
        *last_mem_error = if title_handle == 0 {
            PPC_MEM_FULL_ERR
        } else {
            PPC_PARAM_ERR
        };
        return 0;
    }

    let dialog_font = crate::dialog_manager::evaluate_dialog_font(
        memory
            .read_u16_be(crate::memory::globals::addr::DLG_FONT)
            .unwrap_or(0),
    );
    let _ = memory.write_u16_be(
        dialog + crate::dialog_manager::DIALOG_TX_FONT_OFFSET,
        dialog_font as u16,
    );
    let _ = memory.write_u16_be(
        window_list.dialog_private_address(dialog, DIALOG_MODAL_EVENT_MASK_OFFSET),
        DIALOG_DEFAULT_MODAL_EVENT_MASK,
    );

    // Macintosh Toolbox Essentials (1992), pp. 6-115--6-118: NewDialog's
    // first eight parameters construct its window; the ninth installs the
    // caller-owned DITL handle in the DialogRecord, whose editing state starts
    // closed with no selected edit field and item 1 as the default button.
    // Like NewCWindow, a new dialog window clips every window behind it out of
    // its visRgn (Inside Macintosh: Macintosh Toolbox Essentials, p. 4-13), so
    // a backdrop window's later update drawing cannot paint over the dialog.
    ppc_recalculate_window_vis_regions(
        process_memory_manager,
        memory,
        window_list,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
    );
    *last_mem_error = PPC_NO_ERR;
    dialog
}

#[allow(clippy::too_many_arguments)]
fn ppc_initialize_dialog_items(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &mut Vec<PpcControlRecord>,
    _param_text: &SharedProcessDialogText,
    dialog: u32,
    first_item: usize,
    vfs_resources: &mut [PpcVfsResourceRecord],
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
) -> bool {
    let Some(items_handle) = memory
        .read_u32_be(dialog.wrapping_add(DIALOG_ITEMS_OFFSET))
        .filter(|handle| *handle != 0)
    else {
        return true;
    };
    let Some(ditl_bytes) = ppc_handle_bytes(memory, handles, items_handle) else {
        *last_mem_error = PPC_PARAM_ERR;
        return false;
    };
    let Some(items) = ppc_parse_dialog_items(&ditl_bytes) else {
        *last_resource_error = PPC_PARAM_ERR;
        return false;
    };
    let Some(items_ptr) = memory.read_u32_be(items_handle).filter(|ptr| *ptr != 0) else {
        *last_mem_error = PPC_PARAM_ERR;
        return false;
    };

    // Macintosh Toolbox Essentials (1992), pp. 6-26--6-42 and 6-120--6-121:
    // Dialog Manager copies the DITL, replaces each item's placeholder with
    // its live handle, and uses Control Manager records owned by the dialog
    // for buttons, checkboxes, radio buttons, and resource-defined controls.
    let mut first_edit = None;
    for (item_index, item) in items.into_iter().enumerate().skip(first_item) {
        let base_type = dialog_item_base_type(item.item_type);
        let mut missing_resource = false;
        let item_handle = match base_type {
            DIALOG_ITEM_BUTTON | DIALOG_ITEM_CHECKBOX | DIALOG_ITEM_RADIO => {
                let proc_id =
                    crate::dialog_manager::dialog_item_control_proc_id(base_type).unwrap_or(0);
                let mut allocator = PpcProcessAllocatorView {
                    memory_manager: process_memory_manager,
                };
                ppc_new_control_record_values(
                    Some(&mut allocator),
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    controls,
                    dialog,
                    item.rect,
                    &item.payload,
                    true,
                    0,
                    0,
                    1,
                    proc_id,
                    0,
                )
            }
            DIALOG_ITEM_RESOURCE_CONTROL => {
                let resource_id = item.resource_id().unwrap_or(0);
                let resource_type = dialog_item_resource_type_u32(base_type).unwrap_or(0);
                if let Some(index) = ppc_vfs_resource_index(
                    vfs_resources,
                    current_resource_refnum,
                    resource_type,
                    resource_id,
                    false,
                ) {
                    let bytes = ppc_vfs_resource_current_bytes(memory, &vfs_resources[index]);
                    if bytes.len() < 23 {
                        *last_resource_error = PPC_PARAM_ERR;
                        return false;
                    }
                    let title_len = usize::from(bytes[22]).min(bytes.len().saturating_sub(23));
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    ppc_new_control_record_values(
                        Some(&mut allocator),
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        controls,
                        dialog,
                        item.rect,
                        &bytes[23..23 + title_len],
                        bytes[10] != 0,
                        i16::from_be_bytes([bytes[8], bytes[9]]),
                        i16::from_be_bytes([bytes[14], bytes[15]]),
                        i16::from_be_bytes([bytes[12], bytes[13]]),
                        i16::from_be_bytes([bytes[16], bytes[17]]),
                        u32::from_be_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]),
                    )
                } else {
                    missing_resource = true;
                    *last_resource_error = PPC_RES_NOT_FOUND_ERR;
                    0
                }
            }
            DIALOG_ITEM_STATIC_TEXT => {
                // Preserve placeholders for readback and later ParamText calls.
                ppc_process_alloc_handle_with_bytes(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    last_mem_error,
                    handles,
                    &item.payload,
                )
            }
            DIALOG_ITEM_EDIT_TEXT => ppc_process_alloc_handle_with_bytes(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                &item.payload,
            ),
            DIALOG_ITEM_ICON | DIALOG_ITEM_PICTURE => {
                let resource_id = item.resource_id().unwrap_or(0);
                let resource_type = dialog_item_resource_type_u32(base_type).unwrap_or(0);
                if let Some(index) = ppc_vfs_resource_index(
                    vfs_resources,
                    current_resource_refnum,
                    resource_type,
                    resource_id,
                    false,
                ) {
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
                } else {
                    missing_resource = true;
                    *last_resource_error = PPC_RES_NOT_FOUND_ERR;
                    0
                }
            }
            _ => item.handle,
        };
        if item_handle == 0
            && !missing_resource
            && matches!(
                base_type,
                DIALOG_ITEM_BUTTON
                    | DIALOG_ITEM_CHECKBOX
                    | DIALOG_ITEM_RADIO
                    | DIALOG_ITEM_RESOURCE_CONTROL
                    | DIALOG_ITEM_STATIC_TEXT
                    | DIALOG_ITEM_EDIT_TEXT
                    | DIALOG_ITEM_ICON
                    | DIALOG_ITEM_PICTURE
            )
        {
            if *last_mem_error == PPC_NO_ERR && *last_resource_error == PPC_NO_ERR {
                *last_mem_error = PPC_MEM_FULL_ERR;
            }
            return false;
        }
        if base_type == DIALOG_ITEM_RESOURCE_CONTROL {
            ppc_initialize_popup_control(
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                controls,
                vfs_resources,
                current_resource_refnum,
                last_resource_error,
                item_handle,
            );
            ppc_initialize_tab_control(
                memory,
                controls,
                vfs_resources,
                current_resource_refnum,
                item_handle,
            );
        }
        if memory
            .write_u32_be(items_ptr.wrapping_add(item.item_offset as u32), item_handle)
            .is_none()
        {
            *last_mem_error = PPC_PARAM_ERR;
            return false;
        }
        if base_type == DIALOG_ITEM_EDIT_TEXT && first_edit.is_none() {
            first_edit = Some((item_index, item_handle, item.rect));
        }
    }
    let edit_open = first_item > 0
        && memory.read_u16_be(dialog + DIALOG_EDIT_OPEN_OFFSET).unwrap_or(0) != 0;
    if let Some((item_index, item_handle, rect)) = first_edit.filter(|_| !edit_open) {
        let mut allocator = PpcProcessAllocatorView {
            memory_manager: process_memory_manager,
        };
        let te_handle = ppc_te_create_for_dialog_item(
            Some(&mut allocator),
            None,
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            dialog,
            item_handle,
            rect,
            0,
            PPC_QD_TEXT_MODE_SRC_OR,
            PPC_QD_TEXT_SIZE_SYSTEM,
            PpcRgbColor {
                red: 0,
                green: 0,
                blue: 0,
            },
        );
        if te_handle == 0
            || memory
                .write_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET, te_handle)
                .is_none()
            || memory
                .write_u16_be(
                    dialog + DIALOG_EDIT_FIELD_OFFSET,
                    item_index.min(i16::MAX as usize) as u16,
                )
                .is_none()
            || memory
                .write_u16_be(dialog + DIALOG_EDIT_OPEN_OFFSET, 1)
                .is_none()
        {
            *last_mem_error = PPC_MEM_FULL_ERR;
            return false;
        }
    }
    *last_resource_error = PPC_NO_ERR;
    true
}

// Keep viewRect fixed for clipping. Moving destRect also moves the origin
// used by TextEdit hit testing, selection highlighting and caret drawing.
// Return whether the existing line breaks need to be recomputed.
fn ppc_scroll_dialog_line(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    te_handle: u32,
    te_ptr: u32,
    focus: u16,
) -> bool {
    let Some((top, left, bottom, right)) = ppc_read_rect(memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET) else {
        return false;
    };
    let (font, size, height, _) = ppc_te_metrics(memory, te_ptr);
    let width = right.saturating_sub(left);
    if width < 3 || bottom.saturating_sub(top) >= height.saturating_mul(2)
        || memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff)
        || memory.read_u16_be(te_ptr + PPC_TE_JUST_OFFSET) != Some(0)
    {
        return false;
    }
    let Some(text) = ppc_te_text_bytes(memory, handles, te_handle) else {
        return false;
    };
    let dest = te_ptr + PPC_TE_DEST_RECT_OFFSET;
    let Some((_, origin, _, old_right)) = ppc_read_rect(memory, dest) else {
        return false;
    };
    if text.contains(&b'\r') {
        // Pasting a hard break ends horizontal scrolling.
        return old_right == i16::MAX
            && ppc_write_rect(memory, dest, top, left, bottom, right).is_some();
    }
    // Allow one pixel each for the left inset and the insertion bar.
    let available = width - 2;
    let total = ppc_text_bytes_advance_for_font(&text, font, size);
    let limit = (total - available).max(0);
    let caret = ppc_text_bytes_advance_for_font(&text[..usize::from(focus).min(text.len())], font, size);
    let previous = left.saturating_sub(origin).min(limit);
    let scroll = previous.clamp((caret - available).max(0), caret);
    let x = left.saturating_sub(scroll);
    let new_right = if limit > 0 { i16::MAX } else { right };
    if (origin, old_right) == (x, new_right) {
        return false;
    }
    let _ = ppc_write_rect(memory, dest, top, x, bottom, new_right);
    memory.read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET).is_some_and(|n| n > 1)
}

#[allow(clippy::too_many_arguments)]
fn ppc_te_create_for_dialog_item(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    mut legacy_handle_states: Option<&mut Vec<PpcHandleStateRecord>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    dialog: u32,
    item_text_handle: u32,
    rect: (i16, i16, i16, i16),
    tick_count: u32,
    text_mode: i16,
    text_size: i16,
    fore_color: PpcRgbColor,
) -> u32 {
    let scratch = ppc_allocator_view_reserve_bytes(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        16,
        true,
    );
    if scratch == 0
        || ppc_write_rect(memory, scratch, rect.0, rect.1, rect.2, rect.3).is_none()
        || ppc_write_rect(memory, scratch + 8, rect.0, rect.1, rect.2, rect.3).is_none()
    {
        return 0;
    }
    let te_handle = ppc_te_initialize_record(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        scratch,
        scratch + 8,
        dialog,
        tick_count,
        text_mode,
        text_size,
        fore_color,
        false,
    );
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return 0;
    };
    let temporary_text_handle = memory
        .read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET)
        .unwrap_or(0);
    let length = handles
        .iter()
        .find(|record| record.handle == item_text_handle)
        .map(|record| record.size.min(i16::MAX as u32) as u16)
        .unwrap_or(0);
    if memory
        .write_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET, item_text_handle)
        .is_none()
        || memory
            .write_u16_be(te_ptr + PPC_TE_LENGTH_OFFSET, length)
            .is_none()
    {
        return 0;
    }
    ppc_te_forget_handle(
        allocator.as_deref_mut(),
        legacy_handle_states.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        temporary_text_handle,
    );
    // Rebinding an overflowing field after Tab must not wrap the borrowed
    // text. Set the single-line width before building the line table, with
    // the start visible for the initial selection or mouse hit test.
    ppc_scroll_dialog_line(memory, handles, te_handle, te_ptr, 0);
    if ppc_te_recalculate_layout(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        te_handle,
    ) != PPC_NO_ERR
    {
        return 0;
    }
    // Macintosh Toolbox Essentials (1992), pp. 6-135--6-137: when a
    // dialog opens its first editText item, Dialog Manager activates the
    // shared TERec and selects the item's initial text. The first typed
    // character therefore replaces resource placeholder/default text.
    if let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) {
        let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, 0);
        let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, length);
        let _ = memory.write_u16_be(te_ptr + PPC_TE_ACTIVE_OFFSET, 1);
        let (caret_time, caret_state) = crate::text_edit::restarted_caret(tick_count);
        let _ = memory.write_u32_be(te_ptr + PPC_TE_CARET_TIME_OFFSET, caret_time);
        let _ = memory.write_u16_be(te_ptr + PPC_TE_CARET_STATE_OFFSET, caret_state);
    }
    te_handle
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_select_dialog_item_text(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    mut legacy_handle_states: Option<&mut Vec<PpcHandleStateRecord>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    params: SelectDialogItemTextParameters,
    tick_count: u32,
    text_mode: i16,
    text_size: i16,
    fore_color: PpcRgbColor,
) {
    let Some(item_index) = params.item_index() else {
        return;
    };
    let Some(item) = ppc_dialog_items_for_dialog(memory, handles, params.dialog_ptr())
        .and_then(|items| items.get(item_index).cloned())
        .filter(|item| item.is_edit_text())
    else {
        return;
    };
    let current_field = memory
        .read_u16_be(params.dialog_ptr() + DIALOG_EDIT_FIELD_OFFSET)
        .unwrap_or(u16::MAX) as usize;
    let mut te_handle = memory
        .read_u32_be(params.dialog_ptr() + DIALOG_TEXT_HANDLE_OFFSET)
        .unwrap_or(0);
    if current_field != item_index || ppc_te_record_ptr(memory, te_handle).is_none() {
        if let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) {
            // A DialogRecord's TERec borrows the live DITL text handle; detach
            // it before disposing the old edit record when focus changes.
            let _ = memory.write_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET, 0);
            ppc_te_dispose(
                allocator.as_deref_mut(),
                legacy_handle_states.as_deref_mut(),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                te_handle,
            );
        }
        te_handle = ppc_te_create_for_dialog_item(
            allocator,
            legacy_handle_states,
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            params.dialog_ptr(),
            item.handle,
            item.rect,
            tick_count,
            text_mode,
            text_size,
            fore_color,
        );
        if te_handle == 0 {
            return;
        }
        let _ = memory.write_u32_be(params.dialog_ptr() + DIALOG_TEXT_HANDLE_OFFSET, te_handle);
        let _ = memory.write_u16_be(
            params.dialog_ptr() + DIALOG_EDIT_FIELD_OFFSET,
            item_index.min(i16::MAX as usize) as u16,
        );
        let _ = memory.write_u16_be(params.dialog_ptr() + DIALOG_EDIT_OPEN_OFFSET, 1);
    }
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return;
    };
    let length = memory
        .read_u16_be(te_ptr + PPC_TE_LENGTH_OFFSET)
        .unwrap_or(0) as usize;
    let Some(eval) = params.evaluate_selection(item.is_edit_text(), length) else {
        return;
    };
    let _ = memory.write_u16_be(params.dialog_ptr() + DIALOG_EDIT_FIELD_OFFSET, eval.edit_field);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, eval.sel_start);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, eval.sel_end);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_ACTIVE_OFFSET, 1);
    let (caret_time, caret_state) = crate::text_edit::restarted_caret(tick_count);
    let _ = memory.write_u32_be(te_ptr + PPC_TE_CARET_TIME_OFFSET, caret_time);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_CARET_STATE_OFFSET, caret_state);
}

fn ppc_get_dialog_item(cpu: &mut PpcCpu, memory: &mut PpcSectionMem, handles: &[PpcHandleRecord]) {
    let dialog = cpu.gpr[3];
    let item_number = cpu.gpr[4] as u16 as usize;
    let item_type_ptr = cpu.gpr[5];
    let item_handle_ptr = cpu.gpr[6];
    let item_rect_ptr = cpu.gpr[7];
    let can_write_type = ppc_optional_output_can_write(memory, item_type_ptr, 2);
    let can_write_handle = ppc_optional_output_can_write(memory, item_handle_ptr, 4);
    let can_write_rect = ppc_optional_output_can_write(memory, item_rect_ptr, 8);
    let Some(params) = evaluate_get_dialog_item_parameters(
        dialog,
        item_number,
        item_type_ptr,
        item_handle_ptr,
        item_rect_ptr,
        can_write_type,
        can_write_handle,
        can_write_rect,
    ) else {
        return;
    };
    let header = ppc_dialog_items_for_dialog(memory, handles, params.dialog_ptr())
        .map(|items| evaluate_get_dialog_item(&items, params.item_number(), |item| item.header()))
        .unwrap_or(DialogItemHeader::ZERO);

    if params.item_type_ptr() != 0 {
        let _ = memory.write_u16_be(params.item_type_ptr(), header.item_type);
    }
    if params.item_handle_ptr() != 0 {
        let _ = memory.write_u32_be(params.item_handle_ptr(), header.handle);
    }
    if params.item_rect_ptr() != 0 {
        let _ = ppc_write_rect(
            memory,
            params.item_rect_ptr(),
            header.rect.0,
            header.rect.1,
            header.rect.2,
            header.rect.3,
        );
    }
}

fn ppc_set_dialog_item(cpu: &PpcCpu, memory: &mut PpcSectionMem, handles: &[PpcHandleRecord]) {
    let dialog = cpu.gpr[3];
    let item_number = cpu.gpr[4] as u16 as usize;
    let item_type = cpu.gpr[5] as u16;
    let item_handle = cpu.gpr[6];
    let rect_ptr = cpu.gpr[7];
    let Some(rect) = ppc_read_rect(memory, rect_ptr) else {
        return;
    };
    let Some(params) = crate::dialog_manager::evaluate_set_dialog_item_parameters(
        dialog,
        item_number,
        item_type,
        item_handle,
        rect,
    ) else {
        return;
    };
    let Some(items_handle) = memory.read_u32_be(params.dialog_ptr().wrapping_add(DIALOG_ITEMS_OFFSET)) else {
        return;
    };
    let Some(items_ptr) = memory.read_u32_be(items_handle).filter(|ptr| *ptr != 0) else {
        return;
    };
    let Some(item) = ppc_handle_bytes(memory, handles, items_handle)
        .and_then(|bytes| ppc_parse_dialog_items(&bytes))
        .and_then(|items| {
            crate::dialog_manager::get_item_at_1_indexed(&items, params.item_number()).cloned()
        })
    else {
        return;
    };
    let item_addr = items_ptr.wrapping_add(item.item_offset as u32);
    // Macintosh Toolbox Essentials (1992), pp. 6-120--6-123: mutate the
    // live DITL item's handle, Rect, and type in place without drawing it.
    let _ = memory.write_u32_be(item_addr + crate::dialog_manager::DITL_ITEM_HANDLE_OFFSET, params.item_handle());
    let _ = ppc_write_rect(
        memory,
        item_addr + crate::dialog_manager::DITL_ITEM_RECT_OFFSET,
        params.rect().0,
        params.rect().1,
        params.rect().2,
        params.rect().3,
    );
    let _ = memory.write_u8(item_addr + crate::dialog_manager::DITL_ITEM_TYPE_OFFSET, params.item_type());
}

pub(super) fn ppc_dialog_items_for_dialog(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    dialog: u32,
) -> Option<Vec<PpcDialogItemView>> {
    let items_handle = memory.read_u32_be(dialog.checked_add(DIALOG_ITEMS_OFFSET)?)?;
    let bytes = ppc_handle_bytes(memory, handles, items_handle)?;
    ppc_parse_dialog_items(&bytes)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PpcDialogEvent {
    what: u16,
    message: u32,
    when: u32,
    where_v: i16,
    where_h: i16,
    modifiers: u16,
}

fn ppc_read_dialog_event(memory: &mut PpcSectionMem, event_ptr: u32) -> Option<PpcDialogEvent> {
    Some(PpcDialogEvent {
        what: memory.read_u16_be(event_ptr)?,
        message: memory.read_u32_be(event_ptr.checked_add(2)?)?,
        when: memory.read_u32_be(event_ptr.checked_add(6)?)?,
        where_v: memory.read_u16_be(event_ptr.checked_add(10)?)? as i16,
        where_h: memory.read_u16_be(event_ptr.checked_add(12)?)? as i16,
        modifiers: memory.read_u16_be(event_ptr.checked_add(14)?)?,
    })
}

pub(super) fn ppc_standard_filter_proc(cpu: &PpcCpu, memory: &mut PpcSectionMem) -> u32 {
    // Inside Macintosh Volume I (1985), p. I-415;
    // Macintosh Toolbox Essentials (1992), p. 6-144;
    // Apple Dialog Manager Reference (2007), p. 43:
    // the standard filter returns TRUE and sets itemHit to the default item for Return or Enter.
    let dialog = cpu.gpr[3];
    let event_ptr = cpu.gpr[4];
    let item_hit_ptr = cpu.gpr[5];
    let Some(params) = evaluate_std_filter_proc_parameters(dialog, event_ptr, item_hit_ptr) else {
        return 0;
    };
    let Some(event) = ppc_read_dialog_event(memory, params.event_ptr()) else {
        return 0;
    };
    let default_item = params
        .dialog_ptr()
        .checked_add(DIALOG_DEFAULT_ITEM_OFFSET)
        .and_then(|address| memory.read_u16_be(address))
        .map(|item| item as i16);
    let eval = evaluate_std_filter_proc_event(
        event.what,
        event.message,
        event.modifiers,
        default_item,
    );
    if let Some(item_hit) = eval.item_hit() {
        if memory
            .write_u16_be(params.item_hit_ptr(), item_hit as u16)
            .is_none()
        {
            return 0;
        }
    }
    eval.boolean_result()
}

fn ppc_dialog_for_event(
    memory: &mut PpcSectionMem,
    window_list: &SharedProcessWindowList,
    blanking_window: Option<u32>,
    what: u16,
    message: u32,
) -> Option<u32> {
    // Inside Macintosh Volume I (1985), pp. I-416--I-417: update and
    // activate events name their window in `message`; other dialog events
    // are routed to the active dialog only when it is the front window.
    let front_dialog = blanking_window
        .or_else(|| ppc_front_visible_process_window(memory, window_list))
        .filter(|window| {
            memory.read_u16_be(window.wrapping_add(PPC_CWINDOW_WINDOW_KIND_OFFSET))
                == Some(crate::dialog_manager::DIALOG_WINDOW_KIND)
        });
    dialog_target_for_event(
        what,
        message,
        |target| {
            memory.read_u16_be(target.wrapping_add(PPC_CWINDOW_WINDOW_KIND_OFFSET))
                == Some(crate::dialog_manager::DIALOG_WINDOW_KIND)
        },
        front_dialog,
    )
}

pub(super) fn ppc_dialog_global_bounds(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    dialog: u32,
) -> Option<(i16, i16, i16, i16)> {
    let record = gworlds.iter().find(|record| record.port == dialog)?;
    let (pixel_top, pixel_left, _, _) = ppc_read_rect(memory, record.pixmap.checked_add(6)?)?;
    let top = pixel_top.saturating_neg();
    let left = pixel_left.saturating_neg();
    Some((
        top,
        left,
        top.saturating_add(ppc_u32_to_i16_saturating(record.height)),
        left.saturating_add(ppc_u32_to_i16_saturating(record.width)),
    ))
}

fn ppc_dialog_rect_to_global(
    bounds: (i16, i16, i16, i16),
    rect: (i16, i16, i16, i16),
) -> (i16, i16, i16, i16) {
    dialog_rect_to_global(bounds, rect)
}

fn ppc_dialog_draw_callbacks(
    memory: &mut PpcSectionMem,
    items: &[PpcDialogItemView],
    bounds: (i16, i16, i16, i16),
    default_rtoc: u32,
) -> Vec<(PpcCallbackTarget, u32)> {
    crate::dialog_manager::evaluate_dialog_user_item_numbers(
        items.iter().map(|item| (item.has_user_proc(), item.rect)),
        bounds,
        None,
    )
    .into_iter()
    .filter_map(|item_number| {
        let item = &items[item_number - 1];
        let target = ppc_resolve_callback_target(memory, item.handle, default_rtoc, None)?;
        memory.read_u32_be(target.entry)?;
        Some((target, u32::try_from(item_number).unwrap_or(u32::MAX)))
    })
    .collect()
}

fn ppc_next_dialog_callback(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    dialog_callback_stack: &mut Vec<PpcDialogCallbackState>,
) -> PpcImportAction {
    loop {
        let Some(state) = dialog_callback_stack.last_mut() else {
            return PpcImportAction::ReturnPreserve;
        };
        if state.next_callback >= state.callbacks.len() {
            let state = dialog_callback_stack.pop().unwrap();
            cpu.lr = state.final_pc;
            cpu.gpr[2] = state.restore_rtoc;
            // Guest user-item callbacks may overwrite volatile argument registers.
            // Resume the Toolbox import with its original arguments so ModalDialog
            // writes itemHit through the caller's pointer.
            // Inside Macintosh Volume I, I-414–I-415.
            cpu.gpr[3..11].copy_from_slice(&state.import_args);
            return match state.completion {
                PpcDialogCallbackCompletion::ReturnPreserve => PpcImportAction::ReturnPreserve,
                PpcDialogCallbackCompletion::Return(value) => PpcImportAction::Return(value),
                PpcDialogCallbackCompletion::Yield => PpcImportAction::Yield(u64::MAX),
            };
        }
        let (target, item_number) = state.callbacks[state.next_callback];
        let dialog = state.dialog;
        let restore_rtoc = state.restore_rtoc;
        state.next_callback += 1;
        if install_powerpc_call_arguments(cpu, memory, &[dialog, item_number]).is_none() {
            continue;
        }
        return GuestCallEffect::call_guest(
            GuestCallRequest::new(GuestCallTarget {
                isa: GuestIsa::PowerPc,
                entry: target.entry,
                rtoc: target.rtoc,
            }),
            GuestCallContinuation::to_powerpc(
                PPC_GUEST_CALL_RETURN_PC,
                cpu.pc,
                restore_rtoc,
                PpcNativeReturnGpr3::Preserve,
            ),
        )
        .into_ppc_import_action()
        .expect("validated dialog callback must be native PowerPC");
    }
}

fn ppc_resume_dialog_callbacks(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    dialog_callback_stack: &mut Vec<PpcDialogCallbackState>,
) -> Option<PpcImportAction> {
    (cpu.lr == cpu.pc
        && dialog_callback_stack
            .last()
            .is_some_and(|state| state.import_pc == cpu.pc))
    .then(|| ppc_next_dialog_callback(cpu, memory, dialog_callback_stack))
}

fn ppc_begin_dialog_callbacks(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    dialog_callback_stack: &mut Vec<PpcDialogCallbackState>,
    dialog: u32,
    items: &[PpcDialogItemView],
    bounds: (i16, i16, i16, i16),
    completion: PpcDialogCallbackCompletion,
) -> PpcImportAction {
    let callbacks = ppc_dialog_draw_callbacks(memory, items, bounds, cpu.gpr[2]);
    if callbacks.is_empty() {
        return match completion {
            PpcDialogCallbackCompletion::ReturnPreserve => PpcImportAction::ReturnPreserve,
            PpcDialogCallbackCompletion::Return(value) => PpcImportAction::Return(value),
            PpcDialogCallbackCompletion::Yield => PpcImportAction::Yield(u64::MAX),
        };
    }
    dialog_callback_stack.push(PpcDialogCallbackState {
        import_pc: cpu.pc,
        dialog,
        callbacks,
        next_callback: 0,
        final_pc: cpu.lr,
        restore_rtoc: cpu.gpr[2],
        import_args: cpu.gpr[3..11].try_into().unwrap(),
        completion,
        modal_filter: None,
    });
    ppc_next_dialog_callback(cpu, memory, dialog_callback_stack)
}

/// A decoded dialog icon: `width * height` pixels in row order, `None`
/// where the icon's mask leaves the destination untouched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PpcDialogIconImage {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) pixels: Vec<Option<PpcRgbColor>>,
}

/// Resolve a dialog `iconItem` the way the Color Dialog Manager does: a
/// 'cicn' with the item's resource ID is preferred, otherwise the 1-bit
/// 'ICON' is used (Macintosh Toolbox Essentials (1992), pp. 6-29--6-30 and
/// 6-153), falling back to the System file icons Systemless supplies.
/// Absent resources draw nothing, as PlotIcon/PlotCIcon would with no icon.
pub(super) fn ppc_dialog_icon_item_image(
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    resource_id: i16,
) -> Option<PpcDialogIconImage> {
    let find = |kind: [u8; 4]| {
        ppc_vfs_resource_index(
            vfs_resources,
            current_resource_refnum,
            u32::from_be_bytes(kind),
            resource_id,
            false,
        )
        .map(|index| vfs_resources[index].data.as_slice())
    };
    if let Some(image) = find(*b"cicn").and_then(ppc_decode_dialog_cicn) {
        return Some(image);
    }
    let icon = find(*b"ICON").or_else(|| {
        crate::dialog_manager::system_icon_bitmap(resource_id).map(|bitmap| &bitmap[..])
    })?;
    // Inside Macintosh Volume I, I-205: an ICON is a 32x32 1-bit bitmap
    // with 4-byte rows. Set bits draw in black; clear bits leave the
    // dialog's white background as it is.
    if icon.len() < 128 {
        return None;
    }
    let pixels = (0..32 * 32)
        .map(|index| {
            let (row, col) = (index / 32, index % 32);
            (icon[row * 4 + col / 8] & (0x80 >> (col % 8)) != 0).then_some(PPC_RGB_BLACK)
        })
        .collect();
    Some(PpcDialogIconImage {
        width: 32,
        height: 32,
        pixels,
    })
}

/// Decode a compiled 'cicn' resource. Imaging With QuickDraw (1994),
/// p. 4-106: a 50-byte PixMap, 14-byte mask BitMap, 14-byte 1-bit BitMap
/// and 4-byte iconData handle are followed by the mask bits, the 1-bit
/// image, the ColorTable and finally the PixMap's pixel data.
fn ppc_decode_dialog_cicn(data: &[u8]) -> Option<PpcDialogIconImage> {
    let word = |offset: usize| -> Option<u16> {
        Some(u16::from_be_bytes(
            data.get(offset..offset + 2)?.try_into().ok()?,
        ))
    };
    let pm_row_bytes = usize::from(word(4)? & 0x3FFF);
    let height = i32::from(word(10)? as i16) - i32::from(word(6)? as i16);
    let width = i32::from(word(12)? as i16) - i32::from(word(8)? as i16);
    let pixel_size = word(32)?;
    let mask_row_bytes = usize::from(word(54)? & 0x3FFF);
    let bmap_row_bytes = usize::from(word(68)? & 0x3FFF);
    if width <= 0 || height <= 0 || pm_row_bytes == 0 || mask_row_bytes == 0 {
        return None;
    }
    if !matches!(pixel_size, 1 | 2 | 4 | 8) {
        return None;
    }
    let (width, height) = (width as usize, height as usize);
    let mask_start = 82usize;
    let bmap_start = mask_start.checked_add(mask_row_bytes.checked_mul(height)?)?;
    let ctab_start = bmap_start.checked_add(bmap_row_bytes.checked_mul(height)?)?;
    let ct_flags = word(ctab_start + 4)?;
    let ct_size = usize::from(word(ctab_start + 6)?);
    let pixel_start = ctab_start.checked_add(8 + (ct_size + 1) * 8)?;
    let mask = data.get(mask_start..bmap_start)?;
    let pixel_data =
        data.get(pixel_start..pixel_start.checked_add(pm_row_bytes.checked_mul(height)?)?)?;
    // ColorSpec.value names the source index unless ctFlags marks the table
    // as a device table, whose entries are indexed by position.
    let mut colors: [Option<PpcRgbColor>; 256] = [None; 256];
    for ordinal in 0..=ct_size {
        let entry = ctab_start + 8 + ordinal * 8;
        let value = if ct_flags & 0x8000 != 0 {
            ordinal
        } else {
            usize::from(word(entry)?)
        };
        if let Some(slot) = colors.get_mut(value) {
            slot.get_or_insert(PpcRgbColor {
                red: word(entry + 2)?,
                green: word(entry + 4)?,
                blue: word(entry + 6)?,
            });
        }
    }
    let depth = usize::from(pixel_size);
    let mut pixels = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let masked = mask
                .get(y * mask_row_bytes + x / 8)
                .is_some_and(|byte| byte & (0x80 >> (x % 8)) != 0);
            if !masked {
                pixels.push(None);
                continue;
            }
            let bit = x * depth;
            let byte = *pixel_data.get(y * pm_row_bytes + bit / 8)?;
            let index = (byte >> (8 - depth - bit % 8)) & ((1u16 << depth) - 1) as u8;
            pixels.push(Some(colors[usize::from(index)].unwrap_or(PPC_RGB_BLACK)));
        }
    }
    Some(PpcDialogIconImage {
        width,
        height,
        pixels,
    })
}

/// Draw a decoded icon scaled into `rect`, leaving masked-out pixels alone.
pub(super) fn ppc_draw_front_icon_image(
    memory: &mut PpcSectionMem,
    front: PpcFrontBuffer,
    rect: (i16, i16, i16, i16),
    icon: &PpcDialogIconImage,
) -> bool {
    let width = i32::from(rect.3) - i32::from(rect.1);
    let height = i32::from(rect.2) - i32::from(rect.0);
    if width <= 0 || height <= 0 || icon.width == 0 || icon.height == 0 {
        return false;
    }
    let mut resolved: Vec<(PpcRgbColor, u16)> = Vec::new();
    let mut wrote = false;
    for dy in 0..height {
        let sy = (dy as usize * icon.height) / height as usize;
        for dx in 0..width {
            let sx = (dx as usize * icon.width) / width as usize;
            let Some(color) = icon.pixels[sy * icon.width + sx] else {
                continue;
            };
            let pixel = match resolved.iter().find(|(known, _)| *known == color) {
                Some(&(_, pixel)) => pixel,
                None => {
                    let Some(pixel) = ppc_front_rgb_pixel(memory, front, color) else {
                        return wrote;
                    };
                    resolved.push((color, pixel));
                    pixel
                }
            };
            wrote |= ppc_quickdraw_write_raw_pixel(
                memory,
                front,
                (i32::from(rect.1) + dx, i32::from(rect.0) + dy),
                pixel,
            );
        }
    }
    wrote
}

/// The raw front-buffer pixel nearest to `color`.
pub(super) fn ppc_front_rgb_pixel(
    memory: &mut PpcSectionMem,
    front: PpcFrontBuffer,
    color: PpcRgbColor,
) -> Option<u16> {
    Some(match front.depth {
        depth @ (1 | 2 | 4 | 8) => {
            let fallback = TrapDispatcher::standard_mac_indexed_clut(depth as u16)
                .map(|(clut, _)| clut)
                .unwrap_or_else(TrapDispatcher::standard_mac_8bpp_clut);
            let clut = if front.base_addr == PPC_MAIN_SCREEN_BASE {
                ppc_read_ctable_clut(memory, PPC_MAIN_CTABLE_HANDLE, &fallback).unwrap_or(fallback)
            } else {
                fallback
            };
            u16::from(ppc_rgb_color_to_index_in_clut(
                color,
                &clut,
                ppc_indexed_depth_entry_count(depth).unwrap_or(1),
            ))
        }
        16 => ppc_rgb_color_to_rgb555(color),
        _ => return None,
    })
}

pub(super) fn ppc_fill_front_rect(
    memory: &mut PpcSectionMem,
    front: PpcFrontBuffer,
    rect: (i16, i16, i16, i16),
    color: PpcRgbColor,
) -> bool {
    let top = i32::from(rect.0).max(0).min(front.height as i32);
    let left = i32::from(rect.1).max(0).min(front.width as i32);
    let bottom = i32::from(rect.2).max(0).min(front.height as i32);
    let right = i32::from(rect.3).max(0).min(front.width as i32);
    if top >= bottom || left >= right {
        return false;
    }
    let Some(pixel) = ppc_front_rgb_pixel(memory, front, color) else {
        return false;
    };
    let mut wrote = false;
    for y in top..bottom {
        for x in left..right {
            wrote |= ppc_quickdraw_write_raw_pixel(memory, front, (x, y), pixel);
        }
    }
    wrote
}

pub(super) fn ppc_frame_front_rect(
    memory: &mut PpcSectionMem,
    front: PpcFrontBuffer,
    rect: (i16, i16, i16, i16),
    color: PpcRgbColor,
    thickness: i16,
) -> bool {
    let mut wrote = false;
    for inset in 0..thickness.max(1) {
        let inset_rect = (
            rect.0.saturating_add(inset),
            rect.1.saturating_add(inset),
            rect.2.saturating_sub(inset),
            rect.3.saturating_sub(inset),
        );
        wrote |= ppc_fill_front_rect(
            memory,
            front,
            (
                inset_rect.0,
                inset_rect.1,
                inset_rect.0.saturating_add(1),
                inset_rect.3,
            ),
            color,
        );
        wrote |= ppc_fill_front_rect(
            memory,
            front,
            (
                inset_rect.2.saturating_sub(1),
                inset_rect.1,
                inset_rect.2,
                inset_rect.3,
            ),
            color,
        );
        wrote |= ppc_fill_front_rect(
            memory,
            front,
            (
                inset_rect.0,
                inset_rect.1,
                inset_rect.2,
                inset_rect.1.saturating_add(1),
            ),
            color,
        );
        wrote |= ppc_fill_front_rect(
            memory,
            front,
            (
                inset_rect.0,
                inset_rect.3.saturating_sub(1),
                inset_rect.2,
                inset_rect.3,
            ),
            color,
        );
    }
    wrote
}

pub(super) fn ppc_frame_front_round_rect(
    memory: &mut PpcSectionMem,
    front: PpcFrontBuffer,
    rect: (i16, i16, i16, i16),
    oval: i16,
    thickness: i16,
    color: PpcRgbColor,
) -> bool {
    let slot = memory.presentation();
    let detail = if matches!(front.depth, 8 | 16) {
        let fallback = TrapDispatcher::standard_mac_8bpp_clut();
        let clut = if front.base_addr == PPC_MAIN_SCREEN_BASE {
            ppc_read_ctable_clut(memory, PPC_MAIN_CTABLE_HANDLE, &fallback).unwrap_or(fallback)
        } else {
            fallback
        };
        let foreground = if front.depth == 16 {
            u32::from(ppc_rgb_color_to_rgb555(color))
        } else {
            u32::from(ppc_rgb_color_to_index_in_clut(color, &clut, 256))
        };
        slot.rounded_control_corners(
            (rect.0.into(), rect.1.into(), rect.2.into(), rect.3.into()),
            oval.into(),
            thickness.into(),
            front.depth as u16,
            None,
            foreground,
            |x, y, lane| {
                if x < 0 || y < 0 || x >= front.width as i32 || y >= front.height as i32 {
                    return None;
                }
                let address = front.base_addr
                    + y as u32 * front.row_bytes
                    + x as u32 * (front.depth / 8)
                    + lane;
                Some((address, memory.read_u8(address)?))
            },
        )
    } else {
        None
    };
    let outer = Rect {
        top: rect.0,
        left: rect.1,
        bottom: rect.2,
        right: rect.3,
    };
    let inner = Rect {
        top: rect.0.saturating_add(thickness),
        left: rect.1.saturating_add(thickness),
        bottom: rect.2.saturating_sub(thickness),
        right: rect.3.saturating_sub(thickness),
    };
    let outer_spans = TrapDispatcher::compute_rrect_spans(&outer, oval, oval);
    let inner_spans = TrapDispatcher::compute_rrect_spans(
        &inner,
        oval.saturating_sub(thickness.saturating_mul(2)),
        oval.saturating_sub(thickness.saturating_mul(2)),
    );
    let mut wrote = false;
    for y in rect.0..rect.2 {
        let Some(&(outer_left, outer_right)) = outer_spans.get((y - rect.0) as usize) else {
            continue;
        };
        let inner_span = if y >= inner.top && y < inner.bottom {
            inner_spans.get((y - inner.top) as usize).copied()
        } else {
            None
        };
        let (inner_left, inner_right) = inner_span.unwrap_or((outer_right, outer_left));
        wrote |= ppc_fill_front_rect(
            memory,
            front,
            (
                y,
                outer_left,
                y.saturating_add(1),
                inner_left.min(outer_right),
            ),
            color,
        );
        wrote |= ppc_fill_front_rect(
            memory,
            front,
            (
                y,
                inner_right.max(outer_left),
                y.saturating_add(1),
                outer_right,
            ),
            color,
        );
    }
    slot.finish_rounded_control(detail, |address| memory.read_u8(address).unwrap_or(0));
    wrote
}

// Macintosh Toolbox Essentials (1992), pp. 6-161--6-164: ictb text styles.
// Dialog-owned item color table, addressed through its private storage.
const PPC_DIALOG_ITEM_STYLE_HANDLE_OFFSET: u32 = crate::dialog_manager::DIALOG_ITEM_STYLE_HANDLE_OFFSET;
const PPC_DIALOG_COLOR_TABLE_HANDLE_OFFSET: u32 =
    crate::dialog_manager::DIALOG_COLOR_TABLE_HANDLE_OFFSET;

#[derive(Clone, Copy, Debug)]
pub(super) struct PpcDialogItemTextStyle {
    pub(super) font: i16,
    pub(super) size: i16,
    pub(super) face: u8,
    pub(super) mode: i16,
    pub(super) foreground: PpcRgbColor,
    pub(super) background: Option<PpcRgbColor>,
}

fn ppc_default_dialog_text_style(foreground: PpcRgbColor) -> PpcDialogItemTextStyle {
    PpcDialogItemTextStyle {
        font: PPC_QD_TEXT_FONT_DEFAULT,
        size: PPC_QD_TEXT_SIZE_SYSTEM,
        face: 0,
        mode: PPC_QD_TEXT_MODE_SRC_OR,
        foreground,
        background: None,
    }
}

/// Without an item color table, the Dialog Manager draws statText and
/// editText items through TextEdit in the dialog's own grafPort, so its
/// txFont, txFace and txSize apply. SetDialogFont/SetDAFont seed txFont at
/// creation, and applications may also call TextFont/TextSize on the port.
/// Inside Macintosh Volume I (1985), pp. I-405 and I-412. Ports still at the
/// system font defaults keep the standard dialog text path.
fn ppc_dialog_port_text_style(
    memory: &mut PpcSectionMem,
    dialog: u32,
    foreground: PpcRgbColor,
) -> Option<PpcDialogItemTextStyle> {
    let font = memory.read_u16_be(dialog + PPC_CGRAF_PORT_TX_FONT_OFFSET)? as i16;
    let face = memory.read_u8(dialog + PPC_CGRAF_PORT_TX_FACE_OFFSET)?;
    let size = memory.read_u16_be(dialog + PPC_CGRAF_PORT_TX_SIZE_OFFSET)? as i16;
    if font == PPC_QD_TEXT_FONT_DEFAULT && face == 0 && matches!(size, 0 | 12) {
        return None;
    }
    Some(PpcDialogItemTextStyle {
        font,
        size: if size <= 0 { PPC_QD_TEXT_SIZE_SYSTEM } else { size },
        face,
        mode: PPC_QD_TEXT_MODE_SRC_OR,
        foreground,
        background: None,
    })
}

/// The dialog's TERec draws its open editText item. DialogMgr.a (DTextItem,
/// TstContinue) brackets TEUpdate and TEClick with SetUpText/RestoreTE: the
/// item's ictb font, face and size are copied into the TERec for the call
/// and the record's own values restored afterwards, so the open field is
/// measured and drawn in the same style TextBox uses for the other items.
/// Styled records keep their style runs.
#[allow(clippy::too_many_arguments)]
fn ppc_with_dialog_edit_style<R>(
    window_list: &SharedProcessWindowList,
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    resources: &[PpcVfsResourceRecord],
    dialog: u32,
    index: usize,
    te_handle: u32,
    foreground: PpcRgbColor,
    f: impl FnOnce(&mut PpcSectionMem, PpcRgbColor) -> R,
) -> R {
    let style = ppc_dialog_item_text_style(window_list, memory, handles, resources, dialog, index, foreground)
        .or_else(|| ppc_dialog_port_text_style(memory, dialog, foreground));
    let te_ptr = ppc_te_record_ptr(memory, te_handle)
        .filter(|te_ptr| memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) != Some(0xffff));
    let (Some(style), Some(te_ptr)) = (style, te_ptr) else {
        return f(memory, foreground);
    };
    let saved = (
        memory.read_u16_be(te_ptr + PPC_TE_TX_FONT_OFFSET),
        memory.read_u8(te_ptr + PPC_TE_TX_FACE_OFFSET),
        memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET),
    );
    let _ = memory.write_u16_be(te_ptr + PPC_TE_TX_FONT_OFFSET, style.font as u16);
    let _ = memory.write_u8(te_ptr + PPC_TE_TX_FACE_OFFSET, style.face);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET, style.size as u16);
    let result = f(memory, style.foreground);
    if let Some(font) = saved.0 {
        let _ = memory.write_u16_be(te_ptr + PPC_TE_TX_FONT_OFFSET, font);
    }
    if let Some(face) = saved.1 {
        let _ = memory.write_u8(te_ptr + PPC_TE_TX_FACE_OFFSET, face);
    }
    if let Some(size) = saved.2 {
        let _ = memory.write_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET, size);
    }
    result
}

fn ppc_dialog_item_text_style(
    window_list: &SharedProcessWindowList,
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    resources: &[PpcVfsResourceRecord],
    dialog: u32,
    index: usize,
    foreground: PpcRgbColor,
) -> Option<PpcDialogItemTextStyle> {
    let handle = memory.read_u32_be(window_list.dialog_private_address(dialog, PPC_DIALOG_ITEM_STYLE_HANDLE_OFFSET))?;
    let bytes = ppc_handle_bytes(memory, handles, handle)?;
    let word = |offset: usize| -> Option<u16> {
        Some(u16::from_be_bytes(
            bytes.get(offset..offset.checked_add(2)?)?.try_into().ok()?,
        ))
    };
    let entry = index.checked_mul(4)?;
    let flags = word(entry)?;
    let offset = usize::from(word(entry.checked_add(2)?)?);
    if flags == 0 || offset == 0 {
        return None;
    }
    bytes.get(offset..offset.checked_add(20)?)?;
    let mut font = memory
        .read_u16_be(dialog + PPC_CGRAF_PORT_TX_FONT_OFFSET)
        .unwrap_or(0) as i16;
    let mut size = memory
        .read_u16_be(dialog + PPC_CGRAF_PORT_TX_SIZE_OFFSET)
        .unwrap_or(12) as i16;
    if size == 0 {
        size = PPC_QD_TEXT_SIZE_SYSTEM;
    }
    if flags & 0x8001 != 0 {
        let stored = word(offset)?;
        if flags & 0x8000 != 0 {
            let name_offset = usize::from(stored);
            if let Some(&length) = bytes.get(name_offset) {
                if let Some(name) =
                    bytes.get(name_offset + 1..name_offset + 1 + usize::from(length))
                {
                    let name = decode_mac_roman(name);
                    font = font_id_for_name(&name)
                        .or_else(|| ppc_vfs_font_id_for_name(resources, &name))
                        .unwrap_or(font);
                }
            }
        } else {
            font = stored as i16;
        }
    }
    let stored_size = word(offset + 4)? as i16;
    if flags & 4 != 0 {
        size = stored_size;
    }
    if flags & 0x10 != 0 {
        size = size.saturating_add(stored_size);
    }
    let color = |offset| -> Option<PpcRgbColor> {
        Some(PpcRgbColor {
            red: word(offset)?,
            green: word(offset + 2)?,
            blue: word(offset + 4)?,
        })
    };
    Some(PpcDialogItemTextStyle {
        font,
        size,
        // The resource stores Style in the low byte of a 16-bit word.
        face: if flags & 2 != 0 {
            word(offset + 2)? as u8
        } else {
            ppc_current_text_style(memory, dialog)
        },
        mode: if flags & 0x4000 != 0 {
            word(offset + 18)? as i16
        } else {
            PPC_QD_TEXT_MODE_SRC_OR
        },
        foreground: if flags & 8 != 0 {
            color(offset + 6)?
        } else {
            foreground
        },
        background: if flags & 0x2000 != 0 {
            Some(color(offset + 12)?)
        } else {
            None
        },
    })
}

pub(super) fn ppc_draw_styled_dialog_text(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    rect: (i16, i16, i16, i16),
    bytes: &[u8],
    style: PpcDialogItemTextStyle,
    item_type: u8,
    port: Option<u32>,
) {
    let (face, numerator, denominator) = get_font_face_scale_ratio(style.font, style.size);
    let metrics = face.metrics;
    // TETextBox lays text out in a monostyled edit record, whose line height
    // is the port font's ascent, descent and leading (Inside Macintosh: Text
    // (1993), pp. 2-26 and 2-89): GetFontInfo's values, a built-in family's
    // measured classic metrics where they apply, as on the 68K side.
    let classic = crate::quickdraw::fonts::classic_font_info(style.font, style.size, style.face);
    let ascent = classic.map_or_else(
        || ppc_scale_font_value(i32::from(metrics.ascent), numerator, denominator),
        |classic| classic.ascent,
    );
    let line_height = classic
        .map_or_else(
            || {
                ppc_scale_font_value(
                    i32::from(metrics.ascent)
                        + i32::from(metrics.descent)
                        + i32::from(metrics.leading),
                    numerator,
                    denominator,
                )
            },
            |classic| classic.ascent + classic.descent + classic.leading,
        )
        .max(1);
    let (glyph_font, face_bits) =
        crate::quickdraw::fonts::styled_face(style.font, style.size, style.face);
    let text_style = QuickDrawTextStyle::from_bits(face_bits);
    // Match the open editor's single-line layout when focus leaves an
    // edit item. Keep the original clip rectangle and explicit line breaks.
    let wrap_width = if item_type == DIALOG_ITEM_EDIT_TEXT
        && rect.2.saturating_sub(rect.0) < line_height.saturating_mul(2)
    {
        i16::MAX
    } else {
        rect.3.saturating_sub(rect.1).max(1)
    };
    let lines = crate::quickdraw::text::wrap_classic_text(
        bytes,
        wrap_width,
        |_, byte| {
            let advance = get_glyph(glyph_font, face.size, byte as char)
                .map(|(glyph, _)| text_style.glyph_advance(i32::from(glyph.advance)))
                .unwrap_or(6);
            ppc_scale_font_value(advance, numerator, denominator)
        },
    );
    if let Some(background) = style.background {
        if let Some(port) = port {
            let _ = ppc_paint_rect_bounds(memory, gworlds, port, rect, background, None);
        } else if let Some(front) = ppc_front_buffer_for_gworld(gworlds, PPC_MAIN_GWORLD) {
            let _ = ppc_fill_front_rect(memory, front, rect, background);
        }
    }
    for (index, line) in lines.iter().enumerate() {
        let top = rect.0.saturating_add(
            i16::try_from(index)
                .unwrap_or(i16::MAX)
                .saturating_mul(line_height),
        );
        if top >= rect.2 {
            break;
        }
        let draw = |memory: &mut PpcSectionMem| {
            ppc_draw_text_bytes_styled_clipped(
                memory,
                gworlds,
                port.unwrap_or(PPC_MAIN_GWORLD),
                (rect.1, top.saturating_add(ascent)),
                style.font,
                style.size,
                style.mode,
                style.foreground,
                None,
                style.face,
                Some(rect),
                &bytes[line.start..line.visible_end],
            )
        };
        if port.is_some() {
            let _ = draw(memory);
        } else {
            let _ = ppc_with_unclipped_screen_port(memory, draw);
        }
    }
}

pub(super) fn ppc_dialog_text_lines(bytes: &[u8], max_width: i16) -> Vec<Vec<u8>> {
    crate::quickdraw::text::wrap_classic_text(bytes, max_width, |_, byte| {
        ppc_text_byte_advance_for_font(byte, PPC_QD_TEXT_FONT_DEFAULT, PPC_QD_TEXT_SIZE_SYSTEM)
    })
    .into_iter()
    .map(|line| bytes[line.start..line.visible_end].to_vec())
    .collect()
}

pub(super) fn ppc_draw_dialog_text(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    rect: (i16, i16, i16, i16),
    bytes: &[u8],
    color: PpcRgbColor,
) {
    let max_width = rect.3.saturating_sub(rect.1).max(1);
    let lines = ppc_dialog_text_lines(bytes, max_width);
    for (index, line) in lines.iter().enumerate() {
        let baseline = rect
            .0
            .saturating_add(12)
            .saturating_add(i16::try_from(index).unwrap_or(i16::MAX).saturating_mul(16));
        if baseline >= rect.2 {
            break;
        }
        let _ = ppc_with_unclipped_screen_port(memory, |memory| ppc_draw_text_bytes(
            memory,
            gworlds,
            PPC_MAIN_GWORLD,
            (rect.1, baseline),
            PPC_QD_TEXT_FONT_DEFAULT,
            PPC_QD_TEXT_SIZE_SYSTEM,
            PPC_QD_TEXT_MODE_SRC_OR,
            color,
            None,
            line,
        ));
    }
}

fn ppc_dialog_item_title(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    item: &PpcDialogItemView,
) -> Vec<u8> {
    let base_type = dialog_item_base_type(item.item_type);
    if matches!(
        base_type,
        DIALOG_ITEM_BUTTON | DIALOG_ITEM_CHECKBOX | DIALOG_ITEM_RADIO
    ) {
        return memory
            .read_u32_be(item.handle)
            .filter(|ptr| *ptr != 0)
            .and_then(|ptr| ppc_read_pstring_bytes(memory, ptr + PPC_CONTROL_TITLE_OFFSET))
            .unwrap_or_else(|| item.payload.clone());
    }
    let handle_bytes = ppc_handle_bytes(memory, handles, item.handle);
    extract_dialog_item_text_bytes(base_type, handle_bytes.as_deref(), &item.payload).to_vec()
}

pub(super) fn ppc_draw_dialog(
    window_list: &SharedProcessWindowList,
    param_text: &SharedProcessDialogText,
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    screen_clut: &[[u16; 3]; 256],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    dialog: u32,
) -> bool {
    ppc_draw_dialog_items(
        window_list,
        param_text,
        memory,
        handles,
        controls,
        gworlds,
        screen_clut,
        vfs_resources,
        current_resource_refnum,
        dialog,
        None,
    )
}

/// Appearance Manager 1.0 'dlgx' flag kDialogFlagsUseControlHierarchy.
const PPC_DIALOG_FLAGS_USE_CONTROL_HIERARCHY: u32 = 1 << 1;

/// Whether a dialog's 'dlgx' (same ID as its 'DLOG') asks for an embedding
/// hierarchy. In such a dialog every item is a control, so
/// GetDialogItemAsControl succeeds for statText items too (Appearance
/// Manager 1.0: "Dialog items as controls"; Dialogs.h 'dlgx' flags).
fn ppc_dialog_uses_control_hierarchy(
    memory: &mut PpcSectionMem,
    window_list: &SharedProcessWindowList,
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    dialog: u32,
) -> bool {
    let Some(dialog_id) = memory
        .read_u16_be(window_list.dialog_private_address(dialog, DIALOG_RESOURCE_ID_OFFSET))
        .map(|id| id as i16)
    else {
        return false;
    };
    ppc_vfs_resource_index(
        vfs_resources,
        current_resource_refnum,
        u32::from_be_bytes(*b"dlgx"),
        dialog_id,
        false,
    )
    .and_then(|index| vfs_resources[index].data.get(2..6))
    .is_some_and(|flags| {
        u32::from_be_bytes([flags[0], flags[1], flags[2], flags[3]])
            & PPC_DIALOG_FLAGS_USE_CONTROL_HIERARCHY
            != 0
    })
}

/// The kControlStaticTextProc control standing for a statText item of a
/// control-hierarchy dialog, created on first request. The Dialog Manager
/// keeps drawing the item from its text handle; the control routes
/// SetControlData(kControlStaticTextTextTag) to that handle.
#[allow(clippy::too_many_arguments)]
fn ppc_dialog_static_text_control(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &mut Vec<PpcControlRecord>,
    dialog: u32,
    rect: (i16, i16, i16, i16),
) -> Option<u32> {
    let existing = controls.iter().find_map(|record| {
        if record.proc_id != super::dispatch_control::PPC_CONTROL_STATIC_TEXT_PROC {
            return None;
        }
        let control = ppc_control_ptr(memory, record.handle)?;
        (memory.read_u32_be(control + PPC_CONTROL_OWNER_OFFSET) == Some(dialog)
            && ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET) == Some(rect))
        .then_some(record.handle)
    });
    if existing.is_some() {
        return existing;
    }
    let mut allocator = PpcProcessAllocatorView {
        memory_manager: process_memory_manager,
    };
    let handle = ppc_new_control_record_values(
        Some(&mut allocator),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        controls,
        dialog,
        rect,
        &[],
        true,
        0,
        0,
        0,
        super::dispatch_control::PPC_CONTROL_STATIC_TEXT_PROC,
        0,
    );
    (handle != 0).then_some(handle)
}

/// Replaces a statText/editText item's text handle contents and redraws the
/// item in each visible dialog that owns it (SetDialogItemText, Macintosh
/// Toolbox Essentials (1992), p. 6-131).
#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_replace_dialog_item_text(
    window_list: &SharedProcessWindowList,
    param_text: &SharedProcessDialogText,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    screen_clut: &[[u16; 3]; 256],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    item_handle: u32,
    bytes: &[u8],
) {
    let mut allocator = PpcProcessAllocatorView {
        memory_manager: process_memory_manager,
    };
    let result = allocator.resize_handle(
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        item_handle,
        bytes.len() as u32,
    );
    *last_mem_error = result;
    if *last_mem_error == PPC_NO_ERR {
        if let Some(ptr) = memory.read_u32_be(item_handle) {
            for (offset, byte) in bytes.iter().copied().enumerate() {
                let _ = memory.write_u8(ptr + offset as u32, byte);
            }
        }
        for dialog in window_list.windows() {
            let kind = memory
                .read_u16_be(dialog + DIALOG_WINDOW_KIND_OFFSET)
                .map(|kind| kind as i16);
            if evaluate_get_dialog_from_window(dialog, kind) == 0 {
                continue;
            }
            // The active editText item shares its handle with
            // the dialog's TERec, whose layout must follow it.
            let te_handle = memory
                .read_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET)
                .unwrap_or(0);
            if let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) {
                if memory.read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET)
                    == Some(item_handle)
                {
                    let _ = memory.write_u16_be(
                        te_ptr + PPC_TE_LENGTH_OFFSET,
                        bytes.len() as u16,
                    );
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
            }
            if !ppc_window_is_visible(memory, dialog) {
                continue;
            }
            let _ = ppc_draw_dialog_items(
                window_list,
                param_text,
                memory, handles, controls, gworlds, screen_clut,
                vfs_resources, current_resource_refnum, dialog,
                Some(item_handle),
            );
        }
    }
}

fn ppc_draw_dialog_items(
    window_list: &SharedProcessWindowList,
    param_text: &SharedProcessDialogText,
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    screen_clut: &[[u16; 3]; 256],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    dialog: u32,
    text_handle: Option<u32>,
) -> bool {
    let Some(front) = ppc_front_buffer_for_gworld(gworlds, PPC_MAIN_GWORLD) else {
        return false;
    };
    let Some(bounds) = ppc_dialog_global_bounds(memory, gworlds, dialog) else {
        return false;
    };
    let Some(items) = ppc_dialog_items_for_dialog(memory, handles, dialog) else {
        return false;
    };
    // Macintosh Toolbox Essentials (1992), p. 6-142: DrawDialog redraws
    // items, controls, text, and user-item callbacks. It does not erase the
    // dialog surface: applications may have already drawn custom contents
    // outside those items. Window creation supplies the initial background.
    if text_handle.is_none() {
        let icon = memory
            .read_u16_be(window_list.dialog_private_address(
                dialog,
                crate::dialog_manager::DIALOG_ALERT_ICON_OFFSET,
            ))
            .unwrap_or(0);
        if let Some(image) = icon.checked_sub(1).and_then(|id| {
            ppc_dialog_icon_item_image(vfs_resources, current_resource_refnum, id as i16)
        }) {
            let rect = ppc_dialog_rect_to_global(bounds, crate::dialog_manager::ALERT_ICON_RECT);
            let _ = ppc_draw_front_icon_image(memory, front, rect, &image);
        }
    }
    let palette = ppc_ui_theme(gworlds).provider().palette();
    let default_item = memory
        .read_u16_be(dialog.wrapping_add(DIALOG_DEFAULT_ITEM_OFFSET))
        .unwrap_or(1) as usize;
    // Control items are Control Manager controls. DITL controls are created in
    // item order and NewControl prepends each to the window's control list,
    // so DrawControls draws them in reverse item order with the earliest
    // control frontmost. Inside Macintosh Volume I (1985), pp. I-319 and
    // I-322; Macintosh Toolbox Essentials (1992), pp. 5-87--5-88.
    // DialogMgr.a DrawDialog and UpdtDialog call _DrawControls/_UpdtControl
    // first and only then ScanAD the remaining items (DCtrlItem is a no-op),
    // so picture, icon and text items draw over any control they overlap.
    // Lode Runner 2's About alert covers its PICT with an untitled push
    // button that dismisses the box on a click.
    let is_control = |item: &PpcDialogItemView| {
        matches!(
            dialog_item_base_type(item.item_type),
            DIALOG_ITEM_BUTTON..=DIALOG_ITEM_RESOURCE_CONTROL
        )
    };
    let draw_order = items
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, item)| is_control(item))
        .chain(items.iter().enumerate().filter(|(_, item)| !is_control(item)));
    let mut default_outlines = Vec::new();
    for (index, item) in draw_order {
        if text_handle.is_some_and(|handle| {
            item.handle != handle
                || !matches!(
                    dialog_item_base_type(item.item_type),
                    DIALOG_ITEM_STATIC_TEXT | DIALOG_ITEM_EDIT_TEXT
                )
        }) {
            continue;
        }
        // Imaging With QuickDraw (1994), pp. 2-20--2-21: drawing is clipped
        // to the port's visible region. Some applications deliberately keep
        // inactive DITL items beyond the DialogRecord's portRect; the native
        // dialog renderer targets the screen directly, so reject those items
        // here rather than letting their placeholder text escape the window.
        if !crate::dialog_manager::dialog_item_intersects_bounds(bounds, item.rect) {
            continue;
        }
        let rect = ppc_dialog_rect_to_global(bounds, item.rect);
        let base_type = dialog_item_base_type(item.item_type);
        match base_type {
            DIALOG_ITEM_BUTTON | DIALOG_ITEM_CHECKBOX | DIALOG_ITEM_RADIO => {
                // Macintosh Toolbox Essentials (1992), pp. 5-4--5-6 and
                // 6-26--6-42: DITL buttons, checkboxes, and radio buttons are
                // live Control Manager controls. Draw the materialized record
                // so its CDEF, value, visibility, and title determine the
                // result instead of treating every item as a push button.
                let _ = ppc_draw_control_inner(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    item.handle,
                    true,
                );
                if ppc_ui_theme(gworlds) == UiThemeId::ClassicSystem7 {
                    // The default-button ring is drawn after DrawDialog by
                    // the Alert code or the standard filter, so it stays on
                    // top of the picture and text items drawn below.
                    default_outlines.extend(evaluate_dialog_item_default_button_outline(
                        (index + 1) as i16,
                        default_item as i16,
                        item.item_type,
                        rect,
                    ));
                }
            }
            DIALOG_ITEM_STATIC_TEXT | DIALOG_ITEM_EDIT_TEXT => {
                let raw_text = ppc_dialog_item_title(memory, handles, item);
                let text = if dialog_item_base_type(item.item_type) == DIALOG_ITEM_STATIC_TEXT {
                    param_text.with_ref(|slots| ppc_apply_param_text(&raw_text, slots).into_owned())
                } else {
                    raw_text
                };
                if text_handle.is_some() {
                    // DialogMgr.a SetIText erases the item through the dialog
                    // port, whose RGBBackColor SetWinColor set to the dctb
                    // content colour (Antibody's grey Registration totals).
                    let background = window_list
                        .dialog_color_table(dialog)
                        .and_then(|handle| ppc_window_content_color(memory, handle))
                        .unwrap_or_else(|| ppc_theme_rgb(palette.window_background));
                    let mut style = ppc_dialog_item_text_style(
                        window_list,
                        memory,
                        handles,
                        vfs_resources,
                        dialog,
                        index,
                        ppc_theme_rgb(palette.frame_dark),
                    )
                    .or_else(|| {
                        ppc_dialog_port_text_style(memory, dialog, ppc_theme_rgb(palette.frame_dark))
                    })
                    .unwrap_or_else(|| ppc_default_dialog_text_style(ppc_theme_rgb(palette.frame_dark)));
                    let _ = ppc_paint_rect_bounds(
                        memory,
                        gworlds,
                        dialog,
                        item.rect,
                        style.background.unwrap_or(background),
                        None,
                    );
                    // The item rectangle is dialog-local. Drawing through its
                    // port preserves visRgn/clipRgn, including occluding windows.
                    style.background = None;
                    ppc_draw_styled_dialog_text(
                        memory,
                        gworlds,
                        dialog_text_rect(item.rect),
                        &text,
                        style,
                        base_type,
                        Some(dialog),
                    );
                    continue;
                }
                if base_type == DIALOG_ITEM_EDIT_TEXT {
                    // Text (1993), p. 2-88: TEUpdate redraws within the view
                    // rectangle. Clear this manager-owned edit item before
                    // repainting so focus changes cannot retain a previous
                    // selection or duplicate glyphs in the field.
                    let _ = ppc_fill_front_rect(
                        memory,
                        front,
                        rect,
                        ppc_theme_rgb(palette.window_background),
                    );
                    let outer = edit_text_frame_rect(rect);
                    let _ = ppc_frame_front_rect(
                        memory,
                        front,
                        outer,
                        ppc_theme_rgb(palette.frame_dark),
                        1,
                    );
                }
                // DialogMgr.a DTextItem: the open field is erased and redrawn
                // by TEUpdate through the dialog's TERec, which also owns its
                // selection and caret. Drawing its item text here as well
                // would overprint the TERec's glyphs.
                if base_type == DIALOG_ITEM_EDIT_TEXT
                    && memory
                        .read_u16_be(dialog + DIALOG_EDIT_FIELD_OFFSET)
                        .is_some_and(|field| usize::from(field) == index)
                {
                    let te_handle = memory
                        .read_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET)
                        .unwrap_or(0);
                    if ppc_te_record_ptr(memory, te_handle).is_some() {
                        ppc_with_dialog_edit_style(
                            window_list,
                            memory,
                            handles,
                            vfs_resources,
                            dialog,
                            index,
                            te_handle,
                            ppc_theme_rgb(palette.frame_dark),
                            |memory, color| {
                                ppc_te_draw(
                                    memory,
                                    handles,
                                    gworlds,
                                    te_handle,
                                    dialog,
                                    color,
                                    &HashMap::new(),
                                )
                            },
                        );
                        continue;
                    }
                }
                let selected = if base_type == DIALOG_ITEM_EDIT_TEXT
                    && memory
                        .read_u16_be(dialog + DIALOG_EDIT_FIELD_OFFSET)
                        .is_some_and(|field| usize::from(field) == index)
                {
                    memory
                        .read_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET)
                        .and_then(|handle| ppc_te_record_ptr(memory, handle))
                        .is_some_and(|te_ptr| {
                            memory
                                .read_u16_be(te_ptr + PPC_TE_ACTIVE_OFFSET)
                                .unwrap_or(0)
                                != 0
                                && memory
                                    .read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)
                                    .unwrap_or(0)
                                    < memory
                                        .read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)
                                        .unwrap_or(0)
                        })
                } else {
                    false
                };
                if selected {
                    let interior = (
                        rect.0,
                        rect.1,
                        rect.0.saturating_add(16).min(rect.2),
                        rect.3,
                    );
                    if !ppc_draw_themed_selection(memory, gworlds, PPC_MAIN_GWORLD, interior) {
                        let _ = ppc_fill_front_rect(
                            memory,
                            front,
                            interior,
                            ppc_theme_rgb(palette.frame_dark),
                        );
                    }
                }
                let text_rect =
                    if matches!(base_type, DIALOG_ITEM_STATIC_TEXT | DIALOG_ITEM_EDIT_TEXT) {
                        dialog_text_rect(rect)
                    } else {
                        rect
                    };
                let color = if selected && ppc_ui_theme(gworlds) == UiThemeId::ClassicSystem7 {
                    ppc_theme_rgb(palette.window_background)
                } else {
                    ppc_theme_rgb(palette.frame_dark)
                };
                let styled = ppc_dialog_item_text_style(
                    window_list,
                    memory,
                    handles,
                    vfs_resources,
                    dialog,
                    index,
                    color,
                )
                .or_else(|| ppc_dialog_port_text_style(memory, dialog, color))
                .or_else(|| {
                    (base_type == DIALOG_ITEM_EDIT_TEXT
                        && text_rect.2.saturating_sub(text_rect.0) < 2 * 16)
                        .then(|| ppc_default_dialog_text_style(color))
                });
                if base_type == DIALOG_ITEM_STATIC_TEXT {
                    // DialogMgr.a draws statText items with TETextBox, which
                    // erases the item rectangle using the dialog port's
                    // background (set to dctb's wContentColor by SetWinColor)
                    // before drawing, preventing ParamText updates from
                    // overprinting prior text (Inside Macintosh: Text (1993),
                    // p. 2-116).
                    let background = styled
                        .and_then(|style| style.background)
                        .or_else(|| {
                            window_list
                                .dialog_color_table(dialog)
                                .and_then(|handle| ppc_window_content_color(memory, handle))
                        })
                        .unwrap_or_else(|| ppc_theme_rgb(palette.window_background));
                    let _ = ppc_paint_rect_bounds(
                        memory,
                        gworlds,
                        dialog,
                        item.rect,
                        background,
                        None,
                    );
                }
                if let Some(mut style) = styled {
                    if selected || base_type == DIALOG_ITEM_STATIC_TEXT {
                        if selected {
                            style.foreground = color;
                        }
                        style.background = None;
                    }
                    ppc_draw_styled_dialog_text(
                        memory, gworlds, text_rect, &text, style, base_type, None,
                    );
                } else {
                    ppc_draw_dialog_text(memory, gworlds, text_rect, &text, color);
                }
            }
            DIALOG_ITEM_PICTURE => {
                let Some(bytes) = ppc_handle_bytes(memory, handles, item.handle) else {
                    continue;
                };
                // DrawPicture clips to the dialog port's clipRgn and visRgn
                // like any QuickDraw drawing (Imaging With QuickDraw (1994),
                // pp. 2-20--2-21); a picture item rectangle may extend
                // past the window's content.
                if let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, dialog) {
                    let dst_clip = ppc_picture_port_clip(memory, dialog, surface);
                    let _ = ppc_draw_pict_bytes_clipped(
                        memory,
                        surface.front_buffer,
                        &bytes,
                        surface.local_rect_i16(item.rect),
                        screen_clut,
                        0,
                        false,
                        Some(&dst_clip),
                    );
                } else {
                    let _ = ppc_draw_pict_bytes_to_16bpp(
                        memory,
                        front,
                        &bytes,
                        rect,
                        screen_clut,
                        0,
                        false,
                    );
                }
            }
            DIALOG_ITEM_ICON => {
                if let Some(icon) = item.resource_id().and_then(|id| {
                    ppc_dialog_icon_item_image(vfs_resources, current_resource_refnum, id)
                }) {
                    let _ = ppc_draw_front_icon_image(memory, front, rect, &icon);
                }
            }
            DIALOG_ITEM_RESOURCE_CONTROL => {
                let _ = ppc_draw_control_inner(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    item.handle,
                    true,
                );
            }
            _ => {}
        }
    }
    for outline in default_outlines {
        let _ = ppc_frame_front_round_rect(
            memory,
            front,
            outline.outer_rect(),
            outline.oval(),
            outline.thickness(),
            ppc_theme_rgb(palette.frame_dark),
        );
    }
    if text_handle.is_some() {
        return true;
    }
    // Resource-control DITL entries can retain the resource handle after the
    // Control Manager has materialized the live control. Draw live pop-up
    // controls owned by the dialog as a final pass so SetControlValue calls
    // made before the dialog is positioned cannot leave them missing or at
    // stale local coordinates.
    for record in controls {
        if !crate::control_manager::is_popup_button_proc(record.proc_id & 0x0fff) {
            continue;
        }
        let Some(control) = ppc_control_ptr(memory, record.handle) else {
            continue;
        };
        if memory.read_u32_be(control.wrapping_add(PPC_CONTROL_OWNER_OFFSET)) != Some(dialog) {
            continue;
        }
        let _ = ppc_draw_control_inner(
            memory,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            record.handle,
            true,
        );
    }
    true
}

/// The first enabled item after item number `after` under a global point.
fn ppc_dialog_item_at_global_point(
    memory: &mut PpcSectionMem,
    controls: &[PpcControlRecord],
    items: &[PpcDialogItemView],
    after: u16,
    bounds: (i16, i16, i16, i16),
    where_v: i16,
    where_h: i16,
) -> Option<u16> {
    // A control item with a live Control Manager record is returned only when
    // its CDEF reports a real part under the point. FindControl returns 0 for
    // an inactive control (Inside Macintosh: Macintosh Toolbox Essentials
    // (1992), p. 5-89); group boxes report kControlNoPart for their body (see
    // ppc_control_part_at_point; unverified). Both Some(0) and None skip the
    // item and let the click fall through to whatever it encloses. Items
    // without a live record still fall back to their DITL rect.
    //
    // Dialog-owned control records keep contrlRect in dialog-local
    // coordinates, so the global point is rebased before asking the CDEF.
    // FindDialogItem already passes an empty origin and therefore stays local.
    let (local_v, local_h) = global_to_dialog_local_point(bounds, where_v, where_h);
    let items = items.get(usize::from(after)..)?;
    let hit_idx = find_dialog_item_hit(
        items.iter().map(|item| (item.rect, item.item_type)),
        local_v,
        local_h,
        true,
        |index| {
            let item = &items[index];
            if item.handle != 0 && controls.iter().any(|record| record.handle == item.handle) {
                ppc_control_part_at_point(memory, controls, item.handle, local_v, local_h)
                    .is_some_and(|part| part != 0)
            } else {
                true
            }
        },
    )?;
    u16::try_from(usize::from(after) + hit_idx + 1).ok()
}

/// Tracks the pop-up control `control_handle` for ModalDialog. Returns `None`
/// when the control is not a pop-up with a menu, leaving the caller's own
/// handling in place. While the menu is open ModalDialog stays parked on its
/// import; once an item is chosen, `item_no` is stored through `item_hit_ptr`
/// and ModalDialog returns. Dismissing the menu without a choice keeps the
/// dialog waiting for the next event.
#[allow(clippy::too_many_arguments)]
fn ppc_modal_dialog_track_popup(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    screen_clut: &[[u16; 3]; 256],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    startup: &mut PpcToolboxStartupState,
    input: PpcInputSnapshot,
    control_handle: u32,
    item_no: u16,
    item_hit_ptr: u32,
    start_v: i16,
    start_h: i16,
) -> Option<PpcImportAction> {
    let (_, menu_handle) = super::dispatch_control::ppc_popup_control_menu_cpu(
        cpu,
        memory,
        controls,
        gworlds,
        control_handle,
    )?;
    if menu_handle == 0 {
        return None;
    }
    let action = super::dispatch_control::ppc_dispatch_popup_track_control(
        cpu,
        memory,
        handles,
        controls,
        gworlds,
        screen_clut,
        vfs_resources,
        current_resource_refnum,
        startup,
        input,
        control_handle,
        start_v,
        start_h,
    )?;
    Some(match action {
        PpcImportAction::Return(part) | PpcImportAction::ReturnWithExtraCycles(part, _)
            if part != 0 =>
        {
            let _ = memory.write_u16_be(item_hit_ptr, item_no);
            PpcImportAction::ReturnPreserve
        }
        PpcImportAction::Return(_) | PpcImportAction::ReturnWithExtraCycles(..) => {
            PpcImportAction::Yield(u64::MAX)
        }
        action => action,
    })
}

/// Continues a ModalDialog pop-up session started by
/// [`ppc_modal_dialog_track_popup`]. The retained menu session is keyed on the
/// PopUpMenuSelect registers its control would pass, so the control is found
/// again by matching those against the open native pop-up.
#[allow(clippy::too_many_arguments)]
fn ppc_resume_modal_dialog_popup(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    screen_clut: &[[u16; 3]; 256],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    startup: &mut PpcToolboxStartupState,
    input: PpcInputSnapshot,
    items: &[PpcDialogItemView],
    item_hit_ptr: u32,
) -> Option<PpcImportAction> {
    startup.execution.menu().as_ref()?;
    let open_popup = startup.execution.menu().context().native_popup()?;
    let (index, control, rect) = items.iter().enumerate().find_map(|(index, item)| {
        if item.handle == 0 {
            return None;
        }
        let (popup_cpu, menu_handle) = super::dispatch_control::ppc_popup_control_menu_cpu(
            cpu,
            memory,
            controls,
            gworlds,
            item.handle,
        )?;
        let control = ppc_control_ptr(memory, item.handle)?;
        (menu_handle != 0 && ppc_popup_menu_call(&popup_cpu) == open_popup).then(|| {
            (
                index,
                item.handle,
                ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET),
            )
        })
    })?;
    let (top, left, bottom, right) = rect?;
    ppc_modal_dialog_track_popup(
        cpu,
        memory,
        handles,
        controls,
        gworlds,
        screen_clut,
        vfs_resources,
        current_resource_refnum,
        startup,
        input,
        control,
        u16::try_from(index + 1).ok()?,
        item_hit_ptr,
        top.saturating_add(bottom) / 2,
        left.saturating_add(right) / 2,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_track_dialog_popup(
    memory: &mut PpcSectionMem,
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    dialog: u32,
    item_rect: (i16, i16, i16, i16),
    input: PpcInputSnapshot,
) -> bool {
    let Some((record, control)) = controls.iter().find_map(|record| {
        if !crate::control_manager::is_popup_button_proc(record.proc_id & 0x0fff) {
            return None;
        }
        let control = ppc_control_ptr(memory, record.handle)?;
        (memory.read_u32_be(control + PPC_CONTROL_OWNER_OFFSET) == Some(dialog)
            && ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET) == Some(item_rect))
        .then_some((record, control))
    }) else {
        return false;
    };
    let Some(resource_index) = ppc_vfs_resource_index(
        vfs_resources,
        current_resource_refnum,
        u32::from_be_bytes(*b"MENU"),
        record.popup_menu_id,
        false,
    ) else {
        return false;
    };
    let Some((_, _, menu_items)) = ppc_decode_menu_items(&vfs_resources[resource_index].data)
    else {
        return false;
    };
    let selected = memory
        .read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)
        .unwrap_or(1)
        .max(1);
    let Some(dialog_bounds) = ppc_dialog_global_bounds(memory, gworlds, dialog) else {
        return false;
    };
    let global_rect = ppc_dialog_rect_to_global(dialog_bounds, item_rect);
    if input.mouse_h < global_rect.1 || input.mouse_h >= global_rect.3 {
        return false;
    }
    // Macintosh Toolbox Essentials (1992), pp. 3-104--3-105: the current
    // item is aligned with the pop-up control while the mouse tracks the
    // vertically stacked menu. Use the live pointer position so scripted and
    // interactive drags can choose a different row before the mouse-up event.
    let menu_top = i32::from(global_rect.0)
        .saturating_sub(i32::from(selected.saturating_sub(1)).saturating_mul(16));
    let relative_v = i32::from(input.mouse_v).saturating_sub(menu_top);
    if relative_v < 0 {
        return false;
    }
    let item = usize::try_from(relative_v / 16).unwrap_or(usize::MAX) + 1;
    if item == 0 || item > menu_items.len() || !menu_items[item - 1].enabled {
        return false;
    }
    let item = u16::try_from(item).unwrap_or(u16::MAX);
    if item == selected {
        return false;
    }
    memory
        .write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, item)
        .is_some()
}

fn ppc_dialog_cancel_item(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    items: &[PpcDialogItemView],
    configured_cancel: Option<i16>,
) -> Option<u16> {
    evaluate_dialog_cancel_item(
        configured_cancel,
        items
            .iter()
            .map(|item| (item.item_type, ppc_dialog_item_title(memory, handles, item))),
    )
    .to_u16()
}

/// The caller's PowerPC registers, saved while an alert reuses ModalDialog's
/// register arguments. ModalDialog runs host code only: it reads its
/// arguments and stages callback arguments in registers, and guest callbacks
/// leave as actions the run loop starts after the restore. Restoring the
/// registers therefore discards those writes exactly as a private copy of the
/// CPU would, without copying its instruction caches on every idle pass.
#[derive(Clone, Copy)]
struct PpcCallerRegisters {
    gpr: [u32; 32],
    fpr: [u64; 32],
    cr: u32,
    lr: u32,
    ctr: u32,
    xer: u32,
    fpscr: u32,
    msr: u32,
    pc: u32,
    alignment_policy: PpcAlignmentPolicy,
    time_base: u64,
    reservation: Option<u32>,
}

impl PpcCallerRegisters {
    fn capture(cpu: &PpcCpu) -> Self {
        Self {
            gpr: cpu.gpr,
            fpr: cpu.fpr,
            cr: cpu.cr,
            lr: cpu.lr,
            ctr: cpu.ctr,
            xer: cpu.xer,
            fpscr: cpu.fpscr,
            msr: cpu.msr,
            pc: cpu.pc,
            alignment_policy: cpu.alignment_policy,
            time_base: cpu.time_base(),
            reservation: cpu.reservation_address(),
        }
    }

    fn restore(self, cpu: &mut PpcCpu) {
        debug_assert_eq!(
            (cpu.time_base(), cpu.reservation_address()),
            (self.time_base, self.reservation),
            "host dialog code must not execute guest instructions"
        );
        cpu.gpr = self.gpr;
        cpu.fpr = self.fpr;
        cpu.cr = self.cr;
        cpu.lr = self.lr;
        cpu.ctr = self.ctr;
        cpu.xer = self.xer;
        cpu.fpscr = self.fpscr;
        cpu.msr = self.msr;
        cpu.pc = self.pc;
        cpu.alignment_policy = self.alignment_policy;
    }
}

/// Prepare a call of the application's ModalDialog filter for `event`. The
/// EventRecord lives in a stack frame below the caller's stack pointer, as it
/// would in ModalDialog's own frame, so an idle dialog that offers the filter
/// a null event on every pass allocates nothing. Returns `None`, leaving
/// ModalDialog to handle the event itself, when there is no native filter or
/// the frame cannot be written.
fn ppc_prepare_modal_filter(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    dialog: u32,
    filter_proc: u32,
    item_hit_ptr: u32,
    event: Option<PpcQueuedEvent>,
    input: PpcInputSnapshot,
    tick_count: u32,
) -> Option<PpcModalFilterLaunch> {
    if filter_proc == 0 {
        return None;
    }
    let target = ppc_resolve_callback_target(memory, filter_proc, cpu.gpr[2], None)?;
    memory.read_u32_be(target.entry)?;
    let caller_sp = cpu.gpr[1];
    let frame_sp = caller_sp.checked_sub(PPC_MODAL_FILTER_FRAME_SIZE)? & !0xF;
    if !memory.preflight_writable_range(frame_sp, caller_sp - frame_sp) {
        return None;
    }
    // A null event carries the current tick count, mouse location, and
    // modifiers, with btnState set while the mouse button is up.
    let (what, message, when, where_v, where_h, modifiers) = match event.as_ref() {
        Some(event) => (
            event.what,
            event.message,
            event.when,
            event.where_v,
            event.where_h,
            event.modifiers,
        ),
        None => (
            0,
            0,
            tick_count,
            input.mouse_v,
            input.mouse_h,
            ppc_current_event_modifiers(input),
        ),
    };
    let event_ptr = frame_sp + PPC_MODAL_FILTER_EVENT_OFFSET;
    // Back chain to the caller's frame.
    memory.write_u32_be(frame_sp, caller_sp)?;
    ppc_write_event_record(
        memory, event_ptr, what, message, when, where_v, where_h, modifiers,
    )
    .then_some(PpcModalFilterLaunch {
        target,
        dialog,
        item_hit_ptr,
        frame_sp,
        event,
    })
}

/// Enter the application's filter as filter(dialog, &event, &itemHit). The
/// CPU must hold the registers of the import's caller: they are what
/// `ppc_finish_modal_filter` restores when the filter returns, so an alert
/// that re-dispatches afterwards reads its own arguments again.
pub(super) fn ppc_call_modal_filter(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    dialog_callback_stack: &mut Vec<PpcDialogCallbackState>,
    launch: PpcModalFilterLaunch,
) -> PpcImportAction {
    let event_ptr = launch.frame_sp + PPC_MODAL_FILTER_EVENT_OFFSET;
    let caller_sp = cpu.gpr[1];
    dialog_callback_stack.push(PpcDialogCallbackState {
        import_pc: cpu.pc,
        dialog: launch.dialog,
        callbacks: Vec::new(),
        next_callback: 0,
        final_pc: cpu.lr,
        restore_rtoc: cpu.gpr[2],
        import_args: cpu.gpr[3..11].try_into().unwrap(),
        completion: PpcDialogCallbackCompletion::ReturnPreserve,
        modal_filter: Some(PpcModalFilterCall {
            event: launch.event,
            event_ptr,
            caller_sp,
        }),
    });
    cpu.gpr[1] = launch.frame_sp;
    install_powerpc_call_arguments(
        cpu,
        memory,
        &[launch.dialog, event_ptr, launch.item_hit_ptr],
    )
    .expect("ModalDialog preflighted the filter frame");
    // The filter returns a Boolean in the low byte of r3.
    GuestCallEffect::call_guest(
        GuestCallRequest::new(GuestCallTarget {
            isa: GuestIsa::PowerPc,
            entry: launch.target.entry,
            rtoc: launch.target.rtoc,
        }),
        GuestCallContinuation::to_powerpc(
            PPC_GUEST_CALL_RETURN_PC,
            cpu.pc,
            cpu.gpr[2],
            PpcNativeReturnGpr3::Mask(0xff),
        ),
    )
    .into_ppc_import_action()
    .expect("resolved modal filter must be native PowerPC")
}

/// The stack pointer a dialog callback in flight for `dialog` was entered
/// with, given the import's own stack pointer.
pub(super) fn ppc_dialog_callback_sp(
    dialog_callback_stack: &[PpcDialogCallbackState],
    dialog: u32,
    import_sp: u32,
) -> Option<u32> {
    let state = dialog_callback_stack
        .last()
        .filter(|state| state.dialog == dialog)?;
    Some(state.modal_filter.as_ref().map_or(import_sp, |call| {
        call.event_ptr - PPC_MODAL_FILTER_EVENT_OFFSET
    }))
}

/// When the import is re-dispatched because the filter returned, restore
/// the caller's stack pointer, link register, TOC, and argument registers,
/// and report the filter's Boolean together with the event as the filter
/// left it in the record.
pub(super) fn ppc_finish_modal_filter(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    dialog_callback_stack: &mut Vec<PpcDialogCallbackState>,
) -> Option<PpcModalFilterResult> {
    if cpu.lr != cpu.pc
        || !dialog_callback_stack
            .last()
            .is_some_and(|state| state.import_pc == cpu.pc && state.modal_filter.is_some())
    {
        return None;
    }
    let state = dialog_callback_stack.pop().unwrap();
    let call = state.modal_filter.unwrap();
    let handled = cpu.gpr[3] & 0xff != 0;
    // The filter may rewrite the record; ModalDialog continues with the event
    // the record now holds, a null event if its `what` is now nullEvent.
    let event_ptr = call.event_ptr;
    let event = ppc_read_event_record(memory, event_ptr)
        .map_or(call.event, |event| (event.what != 0).then_some(event));
    cpu.gpr[1] = call.caller_sp;
    cpu.lr = state.final_pc;
    cpu.gpr[2] = state.restore_rtoc;
    cpu.gpr[3..11].copy_from_slice(&state.import_args);
    Some(PpcModalFilterResult { handled, event })
}

/// GetNextEvent mask ModalDialog reads with: every event except disk
/// inserts and the OS and high-level events (DialogMgr.a ModalDialog).
pub(super) const PPC_MODAL_DIALOG_EVENT_MASK: u16 = 0x017F;

fn ppc_read_event_record(memory: &mut PpcSectionMem, event_ptr: u32) -> Option<PpcQueuedEvent> {
    Some(PpcQueuedEvent {
        what: memory.read_u16_be(event_ptr)?,
        message: memory.read_u32_be(event_ptr + 2)?,
        when: memory.read_u32_be(event_ptr + 6)?,
        where_v: memory.read_u16_be(event_ptr + 10)? as i16,
        where_h: memory.read_u16_be(event_ptr + 12)? as i16,
        modifiers: memory.read_u16_be(event_ptr + 14)?,
    })
}

/// Whether a dialog's active editText item takes `character` as text or as
/// an editing key. Return, Enter and Tab are handled separately. On Mac OS
/// 8.1, Escape inserts its glyph if the modal filter found no Cancel item.
/// ModalDialog filters function-key characters before editing.
const fn ppc_dialog_edit_takes_character(character: u8) -> bool {
    matches!(
        character,
        0x01..=0x02 | 0x04..=0x08 | 0x0a..=0x0c | 0x0e..=0xff
    )
}

/// Offers a key-down or auto-key event to the active editText item of
/// `dialog`: Tab moves to the next editText item, the arrow keys move the
/// insertion point, and other characters go to TextEdit, after which the
/// dialog is redrawn. ModalDialog and DialogSelect share this handling
/// (Macintosh Toolbox Essentials (1992), Dialog Manager, "ModalDialog" and
/// "DialogSelect"). `previous_selection` is the shift-selection state taken
/// before the event. Returns whether the event changed the text, the
/// selection or the active item, or the error when TextEdit could not apply
/// it.
#[allow(clippy::too_many_arguments)]
fn ppc_dialog_edit_key(
    window_list: &SharedProcessWindowList,
    param_text: &SharedProcessDialogText,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    screen_clut: &[[u16; 3]; 256],
    fore_color: PpcRgbColor,
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    startup: &mut PpcToolboxStartupState,
    dialog: u32,
    items: &[PpcDialogItemView],
    event: &PpcQueuedEvent,
    tick_count: u32,
    modal: bool,
    previous_selection: Option<(u32, u16, u16)>,
) -> Result<bool, i16> {
    let mut handled_edit_event = false;
    let mut result = PPC_NO_ERR;
    let shift = event.modifiers & 0x0200 != 0;
    let character = event.message as u8;
    let command = event.modifiers & crate::dialog_manager::MODIFIER_CMD_KEY != 0;
    // Mac OS 8.1 ModalDialog ignores the function-key character even
    // when produced by Control-P. Leave DialogSelect and stored text alone.
    if modal && character == 0x10 {
        return Ok(false);
    }
    // In Mac OS 8.1 dialogs, Help and Control-E toggle Balloon Help
    // without replacing the selection. Ignore auto-key repeats.
    if character == 0x05 && !command {
        if event.what == 3 {
            startup.help_balloons_enabled = !startup.help_balloons_enabled;
        }
        return Ok(false);
    }
    let decision = crate::dialog_manager::evaluate_modal_dialog_key(
        event.what,
        event.message,
        event.modifiers,
    );
    if decision == crate::dialog_manager::DialogFilterDecision::AdvanceEditTextFocus {
        // Tab moves the insertion point to the next editText item and
        // selects its whole text. Inside Macintosh Volume I, p. I-416;
        // Macintosh Toolbox Essentials (1992), p. 6-88.
        let edit_field = memory
            .read_u16_be(dialog + DIALOG_EDIT_FIELD_OFFSET)
            .unwrap_or(u16::MAX);
        let current = if edit_field == u16::MAX {
            0
        } else {
            usize::from(edit_field) + 1
        };
        if let Some(next) = crate::dialog_manager::find_next_edit_text_item(
            items.iter().map(|item| item.item_type),
            current,
        ) {
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            ppc_select_dialog_item_text(
                Some(&mut allocator),
                None,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                SelectDialogItemTextParameters::new(dialog, next, 0, i16::MAX),
                event.when,
                PPC_QD_TEXT_MODE_SRC_OR,
                PPC_QD_TEXT_SIZE_SYSTEM,
                fore_color,
            );
            handled_edit_event = true;
            let _ = ppc_draw_dialog(
                window_list,
                param_text,
                memory,
                handles,
                controls,
                gworlds,
                screen_clut,
                vfs_resources,
                current_resource_refnum,
                dialog,
            );
        }
    } else if ppc_dialog_edit_takes_character(character) {
        // Mac OS 8.1 inserts these control symbols literally, including
        // those produced by Control-letter chords.
        let te_handle = memory
            .read_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET)
            .unwrap_or(0);
        // Mac OS 8.1 ModalDialog leaves Command-A to the application's filter.
        // Preserve DialogSelect's modeless shortcut.
        let select_all = !modal && command && character.eq_ignore_ascii_case(&b'a');
        if select_all {
            if let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) {
                let length = memory
                    .read_u16_be(te_ptr + PPC_TE_LENGTH_OFFSET)
                    .unwrap_or(0);
                let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, 0);
                let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, length);
                handled_edit_event = true;
            }
        } else if !command && matches!(character, 0x1c..=0x1f) {
            // Move the selection in place. Committing a TEKey edit would
            // replace the text and forget the first click of a pair.
            let horizontal = matches!(character, 0x1c | 0x1d);
            if let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle).filter(|ptr| {
                horizontal || matches!(memory.read_u16_be(*ptr + PPC_TE_N_LINES_OFFSET), Some(0 | 1))
            }) {
                let length = memory.read_u16_be(te_ptr + PPC_TE_LENGTH_OFFSET).unwrap_or(0);
                let start = memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET).unwrap_or(0).min(length);
                let end = memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET).unwrap_or(0).min(length);
                // TERec stores sorted endpoints. Reuse direction only
                // while the guest still has the same selection.
                // In Mac OS 8.1 single-line fields Shift-Left/Right
                // move just like plain arrows, even after a drag.
                let extend_line = horizontal && shift
                    && memory.read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET).is_some_and(|n| n > 1);
                let direction = previous_selection.filter(|&(handle, a, f)| {
                    extend_line && handle == te_handle && (a.min(f), a.max(f)) == (start, end)
                });
                let (anchor, focus) = match direction {
                    Some((_, a, f)) => (a, f),
                    _ if matches!(character, 0x1c | 0x1e) => (end, start),
                    _ => (start, end),
                };
                let extend = extend_line && (start == end || direction.is_some());
                let caret = match character {
                    0x1c => focus.saturating_sub(1),
                    0x1d => focus.saturating_add(1).min(length),
                    0x1e => 0,
                    _ => length,
                };
                let anchor = if extend {
                    startup.modal_shift_selection = Some((te_handle, anchor, caret));
                    anchor
                } else {
                    caret
                };
                let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, caret.min(anchor));
                let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, caret.max(anchor));
                handled_edit_event = true;
            }
        } else if command && matches!(character.to_ascii_lowercase(), b'c' | b'x' | b'v') {
            // Share the guest TextEdit scrap with DialogCopy, DialogCut and DialogPaste.
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            if character.eq_ignore_ascii_case(&b'v') {
                let bytes = ppc_te_scrap_bytes(memory);
                // Like DialogPaste, even an empty scrap replaces the selection.
                result = ppc_te_replace_selection(
                    Some(&mut allocator), memory, heap_cursor, heap_limit,
                    last_mem_error, handles, te_handle, &bytes,
                );
                handled_edit_event = result == PPC_NO_ERR;
            } else {
                let cut = character.eq_ignore_ascii_case(&b'x');
                result = ppc_te_copy_or_cut(
                    Some(&mut allocator), memory, heap_cursor, heap_limit,
                    last_mem_error, handles, te_handle, cut,
                );
                // Copy leaves the selection and its moving edge intact.
                handled_edit_event = cut && result == PPC_NO_ERR;
            }
            *last_mem_error = result;
        } else if !command {
            // TEKey only sees the byte. An unhandled Command shortcut
            // must not move the caret or change the text.
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            // Mac OS 8.1 ModalDialog inserts a literal Forward Delete
            // glyph. Keep TEKey's forward deletion for modeless fields.
            result = if modal && character == 0x7f {
                ppc_te_replace_selection(
                    Some(&mut allocator), memory, heap_cursor, heap_limit,
                    last_mem_error, handles, te_handle, &[character],
                )
            } else {
                ppc_te_key(
                    Some(&mut allocator), memory, heap_cursor, heap_limit,
                    last_mem_error, handles, te_handle, character,
                )
            };
            *last_mem_error = result;
            handled_edit_event = result == PPC_NO_ERR;
        }
        if handled_edit_event {
            if let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) {
                let (time, state) = crate::text_edit::restarted_caret(tick_count);
                let _ = memory.write_u32_be(te_ptr + PPC_TE_CARET_TIME_OFFSET, time);
                let _ = memory.write_u16_be(te_ptr + PPC_TE_CARET_STATE_OFFSET, state);
                // Committing text already clears clickTime. Selection-only
                // actions keep the original double-click deadline.
                // Mac OS 8.1 reveals the beginning of an overflowing field on Select All.
                let focus = if select_all {
                    0
                } else {
                    startup.modal_shift_selection
                        .filter(|(handle, _, _)| *handle == te_handle)
                        .map(|(_, _, focus)| focus)
                        .or_else(|| memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET))
                        .unwrap_or(0)
                };
                let index = memory.read_u16_be(dialog + DIALOG_EDIT_FIELD_OFFSET).unwrap_or(0);
                let reflow = ppc_with_dialog_edit_style(
                    window_list, memory, handles, vfs_resources, dialog, usize::from(index),
                    te_handle, fore_color, |memory, _| {
                        ppc_scroll_dialog_line(memory, handles, te_handle, te_ptr, focus)
                    },
                );
                // The first overflowing edit may already have wrapped.
                if reflow {
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    *last_mem_error = ppc_te_recalculate_layout(
                        Some(&mut allocator), memory, heap_cursor, heap_limit,
                        last_mem_error, handles, te_handle,
                    );
                }
            }
            let _ = ppc_draw_dialog(
                window_list,
                param_text,
                memory,
                handles,
                controls,
                gworlds,
                screen_clut,
                vfs_resources,
                current_resource_refnum,
                dialog,
            );
        }
    }
    if result == PPC_NO_ERR {
        Ok(handled_edit_event)
    } else {
        Err(result)
    }
}

/// One ModalDialog pass. `filter_result` is what the application's filter
/// did with the event of the previous pass, when this pass resumes after it.
pub(super) fn ppc_modal_dialog(
    window_list: &SharedProcessWindowList,
    param_text: &SharedProcessDialogText,
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    current_gworld: &mut u32,
    current_gdevice: &mut u32,
    screen_clut: &[[u16; 3]; 256],
    fore_color: PpcRgbColor,
    input: PpcInputSnapshot,
    tick_count: u32,
    event_queue: &mut VecDeque<PpcQueuedEvent>,
    dialog_callback_stack: &mut Vec<PpcDialogCallbackState>,
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    filter_result: Option<PpcModalFilterResult>,
    startup: &mut PpcToolboxStartupState,
) -> PpcModalDialogPass {
    use PpcModalDialogPass::Done;
    if filter_result.is_none() {
        if let Some(action) = ppc_resume_dialog_callbacks(cpu, memory, dialog_callback_stack) {
            return Done(action);
        }
    }
    let filter_proc = cpu.gpr[3];
    let item_hit_ptr = cpu.gpr[4];
    let can_write = ppc_memory_can_write_bytes(memory, item_hit_ptr, 2);
    let Some(params) = evaluate_modal_dialog_parameters(filter_proc, item_hit_ptr, can_write) else {
        return Done(PpcImportAction::ReturnPreserve);
    };
    let mut event = match filter_result {
        // A filter that returns true has handled the event and stored the
        // item number through itemHit; ModalDialog returns without looking
        // at the event.
        Some(PpcModalFilterResult { handled: true, .. }) => {
            if ppc_hle_trace_enabled() {
                eprintln!(
                    "[PPC-TRACE] ModalDialog filter=${:08X} handled -> item {}",
                    params.filter_proc(),
                    memory.read_u16_be(params.item_hit_ptr()).unwrap_or(0)
                );
            }
            return Done(PpcImportAction::ReturnPreserve);
        }
        Some(PpcModalFilterResult { event, .. }) => Some(event),
        None => None,
    };
    let dialog = if memory.read_u16_be(current_gworld.wrapping_add(PPC_CWINDOW_WINDOW_KIND_OFFSET))
        == Some(2)
    {
        *current_gworld
    } else {
        gworlds
            .iter()
            .rev()
            .find(|record| {
                memory.read_u16_be(record.port.wrapping_add(PPC_CWINDOW_WINDOW_KIND_OFFSET))
                    == Some(2)
                    && ppc_window_is_visible(memory, record.port)
            })
            .map(|record| record.port)
            .unwrap_or(0)
    };
    let Some(bounds) = ppc_dialog_global_bounds(memory, gworlds, dialog) else {
        return Done(PpcImportAction::ReturnPreserve);
    };
    let Some(items) = ppc_dialog_items_for_dialog(memory, handles, dialog) else {
        return Done(PpcImportAction::ReturnPreserve);
    };
    *current_gworld = dialog;
    *current_gdevice = ppc_gworld_device(gworlds, dialog).unwrap_or(*current_gdevice);
    // ModalDialog tracks standard buttons until mouse-up. Invert only when
    // crossing its boundary or releasing, so a drag out restores the face
    // without repainting option labels, the default ring or user items.
    let track_button = |memory: &mut PpcSectionMem,
                        item_no: u16,
                        pressed: bool,
                        input: PpcInputSnapshot| {
        // An item in front of the button passed the press on to it.
        let inside = ppc_dialog_item_at_global_point(
            memory, controls, &items, item_no - 1, bounds, input.mouse_v, input.mouse_h,
        ) == Some(item_no);
        if pressed != (input.mouse_button && inside) {
            let item = &items[usize::from(item_no) - 1];
            let rect = memory
                .read_u32_be(item.handle)
                .filter(|&control| control != 0)
                .and_then(|control| ppc_read_rect(memory, control.wrapping_add(PPC_CONTROL_RECT_OFFSET)))
                .unwrap_or(item.rect);
            let proc_id = match dialog_item_base_type(item.item_type) {
                DIALOG_ITEM_CHECKBOX => 1,
                DIALOG_ITEM_RADIO => 2,
                _ => 0,
            };
            let (top, rows) = ppc_button_feedback_rows(ppc_ui_theme(gworlds), rect, proc_id);
            ppc_invert_rows(memory, gworlds, dialog, top, rows);
        }
        inside
    };
    let mut rejected_item = 0;
    if event.is_none() {
        match ppc_step_control_definition_tracking(cpu, startup) {
            Some(PpcControlTrackingStep::Continue) => return Done(PpcImportAction::Continue),
            Some(PpcControlTrackingStep::Finished {
                item: Some((item_no, press)),
                part: Some(part),
            }) => {
                if part != 0 {
                    let _ = memory.write_u16_be(params.item_hit_ptr(), item_no);
                    return Done(PpcImportAction::ReturnPreserve);
                }
                // The definition reported no part, so the press falls through
                // to the items after this one. The filter has already seen it.
                rejected_item = item_no;
                event = Some(Some(press));
            }
            _ => {}
        }
    }
    if event.is_none() {
        // TEClick tracks a held press synchronously. Keep the original
        // insertion point fixed even when the pointer crosses it.
        if let Some(mut drag) = startup.modal_edit_drag.take() {
            let ModalEditDrag {
                dialog: owner, item: index, handle, anchor: (start, end), extend, ..
            } = drag;
            if owner == dialog && index < items.len()
                && memory.read_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET) == Some(handle)
            {
                let tracking = ppc_button_tracking_input(event_queue, input);
                let changed = ppc_with_dialog_edit_style(
                    window_list, memory, handles, vfs_resources, dialog, index, handle, fore_color,
                    |memory, _| {
                        let ptr = ppc_te_record_ptr(memory, handle)?;
                        let mut h = tracking.mouse_h.saturating_sub(bounds.1);
                        // ModalDialog can poll repeatedly within one tick. Match
                        // the 68K approximation of Mac OS 8.1 edge scrolling.
                        let mut scroll = false;
                        let previous = drag.last_scroll_tick.take();
                        if let Some((_, _, _, i16::MAX)) = ppc_read_rect(memory, ptr + PPC_TE_DEST_RECT_OFFSET) {
                            let (_, left, _, right) = ppc_read_rect(memory, ptr + PPC_TE_VIEW_RECT_OFFSET)?;
                            if h < left || h >= right {
                                if previous.is_some_and(|last| tick_count.wrapping_sub(last) < 5) {
                                    drag.last_scroll_tick = previous;
                                    h = h.clamp(left, right);
                                } else {
                                    let (_, _, height, _) = ppc_te_metrics(memory, ptr);
                                    scroll = true;
                                    h = if h < left {
                                        left.saturating_sub(height)
                                    } else {
                                        right.saturating_add(height)
                                    };
                                }
                            }
                        }
                        // Mac OS 8.1 tracks a drag outside a single-line editText
                        // vertically to the start or end, regardless of the column.
                        let v = tracking.mouse_v.saturating_sub(bounds.0);
                        let (top, _, bottom, _) = ppc_read_rect(memory, ptr + PPC_TE_VIEW_RECT_OFFSET)?;
                        let single_line = memory.read_u16_be(ptr + PPC_TE_N_LINES_OFFSET) == Some(1)
                            && bottom.saturating_sub(top) < ppc_te_metrics(memory, ptr).2.saturating_mul(2);
                        let offset = if single_line && (v < top || v >= bottom) {
                            scroll = true;
                            if v < top {
                                0
                            } else {
                                usize::from(memory.read_u16_be(ptr + PPC_TE_LENGTH_OFFSET)?)
                            }
                        } else {
                            ppc_te_hit_test(memory, handles, handle, v, h, PpcCaretMode::Dialog)?.0
                        };
                        // A double-click holds the entire word. On a rapid
                        // Shift-drag only the opposite caret stays fixed, so
                        // even a multiword selection can shrink (Mac OS 8.1).
                        let (fixed_left, fixed_right) = if extend && start != end {
                            let fixed = if memory.read_u16_be(ptr + PPC_TE_CLICK_LOC_OFFSET) == Some(start) {
                                end
                            } else {
                                start
                            };
                            (fixed, fixed)
                        } else {
                            (start, end)
                        };
                        // Track the character crossed by the caret, unlike
                        // the initial double-click which targets the glyph.
                        let range = if start == end {
                            let caret = offset.min(i16::MAX as usize) as u16;
                            (start.min(caret), end.max(caret))
                        } else if offset < usize::from(fixed_left) || offset > usize::from(fixed_right) {
                            let text = ppc_te_text_bytes(memory, handles, handle)?;
                            let crossed = if offset < usize::from(fixed_left) { offset } else { offset - 1 };
                            let (left, right) = ppc_te_record_word_bounds(memory, handle, ptr, &text, crossed);
                            (
                                left.min(usize::from(fixed_left)) as u16,
                                fixed_right.max(right.min(i16::MAX as usize) as u16),
                            )
                        } else {
                            (fixed_left, fixed_right)
                        };
                        // TERec sorts the endpoints. Preserve the moving edge for
                        // Shift-arrows even when mouse-up repeats the last position.
                        if !tracking.mouse_button && range != (start, end) {
                            startup.modal_shift_selection = Some(if range.0 < start {
                                (handle, range.1, range.0)
                            } else {
                                (handle, range.0, range.1)
                            });
                        }
                        let start_ptr = ptr + PPC_TE_SEL_START_OFFSET;
                        let end_ptr = ptr + PPC_TE_SEL_END_OFFSET;
                        // Whole-word selection can stay unchanged while the
                        // pointer tracks through a word wider than the field.
                        let dest = ptr + PPC_TE_DEST_RECT_OFFSET;
                        let scrolled = scroll && {
                            let before = ppc_read_rect(memory, dest);
                            ppc_scroll_dialog_line(memory, handles, handle, ptr, offset as u16);
                            before != ppc_read_rect(memory, dest)
                        };
                        if scrolled && v >= top && v < bottom {
                            drag.last_scroll_tick = Some(tick_count);
                        }
                        if (memory.read_u16_be(start_ptr)?, memory.read_u16_be(end_ptr)?) == range {
                            return Some(scrolled);
                        }
                        // A word drag keeps the original double-click deadline for
                        // a rapid Shift-click. A character drag breaks the pair.
                        if start == end {
                            let _ = memory.write_u32_be(ptr + PPC_TE_CLICK_TIME_OFFSET, 0);
                        }
                        let _ = memory.write_u16_be(start_ptr, range.0);
                        let _ = memory.write_u16_be(end_ptr, range.1);
                        Some(true)
                    },
                );
                if changed == Some(true) {
                    let _ = ppc_draw_dialog(
                        window_list, param_text, memory, handles, controls, gworlds,
                        screen_clut, vfs_resources, current_resource_refnum, dialog,
                    );
                }
                if tracking.mouse_button && changed.is_some() {
                    startup.modal_edit_drag = Some(drag);
                    return Done(PpcImportAction::Yield(u64::MAX));
                }
            }
        }
        if let Some((owner, item_no, pressed)) = startup.modal_dialog_button.take() {
            if owner == dialog && usize::from(item_no) <= items.len() {
                let tracking = ppc_button_tracking_input(event_queue, input);
                let inside = track_button(memory, item_no, pressed, tracking);
                if tracking.mouse_button {
                    startup.modal_dialog_button = Some((dialog, item_no, inside));
                    return Done(PpcImportAction::Yield(u64::MAX));
                }
                if inside {
                    let _ = memory.write_u16_be(params.item_hit_ptr(), item_no);
                    return Done(PpcImportAction::ReturnPreserve);
                }
            }
        }
        // A pop-up menu opened by an earlier mouse-down is still being
        // tracked; keep following it instead of reading new events.
        if let Some(action) = ppc_resume_modal_dialog_popup(
            cpu,
            memory,
            handles,
            controls,
            gworlds,
            screen_clut,
            vfs_resources,
            current_resource_refnum,
            startup,
            input,
            &items,
            params.item_hit_ptr(),
        ) {
            return Done(action);
        }
        // So does a scroll box, which is reported once it is dropped.
        if let Some((scroll_dialog, item_no, handle, start)) =
            startup.modal_dialog_scroll_box.take()
        {
            if scroll_dialog == dialog {
                let input = ppc_button_tracking_input(event_queue, input);
                let tracking = ppc_track_scroll_box(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    &mut startup.scroll_outline,
                    handle,
                    start,
                    input,
                );
                match tracking {
                    Some(PpcScrollBoxTracking::Held) => {
                        startup.modal_dialog_scroll_box =
                            Some((scroll_dialog, item_no, handle, start));
                        return Done(PpcImportAction::Yield(u64::MAX));
                    }
                    Some(PpcScrollBoxTracking::Dropped) => {
                        let _ = memory.write_u16_be(params.item_hit_ptr(), item_no);
                        return Done(PpcImportAction::ReturnPreserve);
                    }
                    Some(PpcScrollBoxTracking::Cancelled) => {
                        return Done(PpcImportAction::Yield(u64::MAX));
                    }
                    None => {}
                }
            }
            startup.scroll_outline = None;
        }
        // A slider thumb dragged by an earlier mouse-down keeps following
        // the mouse; the item is reported once the button is released.
        if let Some((slider_dialog, item_no, handle, grab)) = startup.modal_dialog_slider.take() {
            if slider_dialog == dialog {
                let input = ppc_button_tracking_input(event_queue, input);
                let _ = ppc_track_scroll_control_value(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    handle,
                    input.mouse_v.saturating_sub(bounds.0).saturating_sub(grab.0),
                    input.mouse_h.saturating_sub(bounds.1).saturating_sub(grab.1),
                );
                if input.mouse_button {
                    startup.modal_dialog_slider = Some((slider_dialog, item_no, handle, grab));
                    return Done(PpcImportAction::Yield(u64::MAX));
                }
                let _ = memory.write_u16_be(params.item_hit_ptr(), item_no);
                return Done(PpcImportAction::ReturnPreserve);
            }
        }
    }
    let event = match event {
        // The filter has seen this event and declined it.
        Some(event) => event,
        None => {
            // ModalDialog offers every event, null events included, to the
            // application's filter before handling it itself. It reads them
            // with GetNextEvent (mask $017F, DialogMgr.a ModalDialog), so
            // activate events come before older updates and disk or
            // high-level events stay queued for the application.
            let event = ppc_matching_event_index(event_queue, PPC_MODAL_DIALOG_EVENT_MASK, false)
                .and_then(|index| event_queue.remove(index));
            if let Some(launch) = ppc_prepare_modal_filter(
                cpu,
                memory,
                dialog,
                params.filter_proc(),
                params.item_hit_ptr(),
                event,
                input,
                tick_count,
            ) {
                return PpcModalDialogPass::CallFilter(launch);
            }
            event
        }
    };
    let mut handled_edit_event = false;
    let mut popup_action = None;
    let hit = match event.as_ref().map(|event| event.what) {
        Some(1) => event.as_ref().and_then(|event| {
            let hit = ppc_dialog_item_at_global_point(
                memory,
                controls,
                &items,
                rejected_item,
                bounds,
                event.where_v,
                event.where_h,
            );
            let current_field = memory
                .read_u16_be(dialog + DIALOG_EDIT_FIELD_OFFSET)
                .unwrap_or(u16::MAX) as usize;
            let index = hit.and_then(|number| usize::from(number).checked_sub(1));
            // A press elsewhere breaks the double-click sequence, even when
            // it misses every item and leaves the text selection unchanged.
            if index != Some(current_field) {
                if let Some(ptr) = memory
                    .read_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET)
                    .filter(|&handle| handle != 0)
                    .and_then(|handle| ppc_te_record_ptr(memory, handle))
                {
                    let _ = memory.write_u32_be(ptr + PPC_TE_CLICK_TIME_OFFSET, 0);
                }
            }
            let hit = hit?;
            let item_index = index?;
            let item = items.get(item_index)?;
            if item.is_edit_text() {
                if current_field != item_index {
                    startup.modal_shift_selection = None;
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    ppc_select_dialog_item_text(
                        Some(&mut allocator),
                        None,
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        SelectDialogItemTextParameters::new(
                            dialog,
                            usize::from(hit),
                            0,
                            i16::MAX,
                        ),
                        event.when,
                        PPC_QD_TEXT_MODE_SRC_OR,
                        PPC_QD_TEXT_SIZE_SYSTEM,
                        fore_color,
                    );
                    let _ = ppc_draw_dialog(
                        window_list,
                        param_text,
                        memory,
                        handles,
                        controls,
                        gworlds,
                        screen_clut,
                        vfs_resources,
                        current_resource_refnum,
                        dialog,
                    );
                }
                let te_handle = memory
                    .read_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET)
                    .unwrap_or(0);
                let anchor = ppc_with_dialog_edit_style(
                    window_list,
                    memory,
                    handles,
                    vfs_resources,
                    dialog,
                    item_index,
                    te_handle,
                    fore_color,
                    |memory, _| {
                        ppc_te_click(
                            memory,
                            handles,
                            te_handle,
                            (
                                event.where_v.saturating_sub(bounds.0),
                                event.where_h.saturating_sub(bounds.1),
                            ),
                            PpcCaretMode::Dialog,
                            event.modifiers & 0x0200 != 0,
                            event.when,
                            Some(&mut startup.modal_shift_selection),
                        )
                    },
                );
                // A quick drag can already have its release queued on this pass.
                let queued_release = event_queue.iter().find(|e| matches!(e.what, 1 | 2))
                    .is_some_and(|e| e.what == 2);
                if input.mouse_button || queued_release {
                    if let Some(anchor) = anchor {
                        startup.modal_edit_drag = Some(ModalEditDrag {
                            dialog, item: item_index, handle: te_handle, anchor,
                            last_scroll_tick: None,
                            extend: event.modifiers & 0x0200 != 0,
                        });
                    }
                }
                // TEClick redraws the selection it sets (Text (1993),
                // p. 2-79); a click in a newly opened field collapses the
                // whole-text selection to an insertion point.
                let _ = ppc_draw_dialog(
                    window_list,
                    param_text,
                    memory,
                    handles,
                    controls,
                    gworlds,
                    screen_clut,
                    vfs_resources,
                    current_resource_refnum,
                    dialog,
                );
                handled_edit_event = true;
                None
            } else {
                if input.mouse_button && matches!(
                    dialog_item_base_type(item.item_type),
                    DIALOG_ITEM_BUTTON | DIALOG_ITEM_CHECKBOX | DIALOG_ITEM_RADIO
                ) {
                    let inside = track_button(memory, hit, false, input);
                    startup.modal_dialog_button = Some((dialog, hit, inside));
                    popup_action = Some(PpcImportAction::Yield(u64::MAX));
                    return None;
                }
                if item.is_resource_control() {
                    // ModalDialog tracks a pop-up control with TrackControl,
                    // which opens the pop-up menu and follows the mouse until
                    // the button is released (Macintosh Toolbox Essentials
                    // (1992), pp. 5-26 and 6-82). The dialog reports the item
                    // once a menu item has been chosen.
                    let (local_v, local_h) =
                        global_to_dialog_local_point(bounds, event.where_v, event.where_h);
                    if let Some(action) = ppc_modal_dialog_track_popup(
                        cpu,
                        memory,
                        handles,
                        controls,
                        gworlds,
                        screen_clut,
                        vfs_resources,
                        current_resource_refnum,
                        startup,
                        input,
                        item.handle,
                        hit,
                        params.item_hit_ptr(),
                        local_v,
                        local_h,
                    ) {
                        popup_action = Some(action);
                        return None;
                    }
                    // A control with its own definition may track itself, as
                    // an application's pop-up menu does.
                    if ppc_begin_control_definition_tracking(
                        cpu,
                        memory,
                        controls,
                        vfs_resources,
                        current_resource_refnum,
                        startup,
                        item.handle,
                        Some((hit, *event)),
                        (local_v, local_h),
                    ) {
                        popup_action = Some(PpcImportAction::Continue);
                        return None;
                    }
                }
                // So does a scroll box, whose value is set when it is dropped.
                let start = global_to_dialog_local_point(bounds, event.where_v, event.where_h);
                if item.is_resource_control()
                    && ppc_point_in_scroll_box(memory, controls, item.handle, start)
                {
                    let input = ppc_button_tracking_input(event_queue, input);
                    startup.scroll_outline = None;
                    match ppc_track_scroll_box(
                        memory,
                        handles,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        &mut startup.scroll_outline,
                        item.handle,
                        start,
                        input,
                    ) {
                        Some(PpcScrollBoxTracking::Held) => {
                            startup.modal_dialog_scroll_box =
                                Some((dialog, hit, item.handle, start));
                            popup_action = Some(PpcImportAction::Yield(u64::MAX));
                            return None;
                        }
                        Some(PpcScrollBoxTracking::Cancelled) => {
                            popup_action = Some(PpcImportAction::Yield(u64::MAX));
                            return None;
                        }
                        Some(PpcScrollBoxTracking::Dropped) | None => return Some(hit),
                    }
                }
                // ModalDialog tracks a slider with TrackControl too: the
                // thumb follows the mouse until the button is released
                // (Mac OS 8 Control Manager Reference, TrackControl).
                let slider = controls.iter().find(|record| {
                    item.is_resource_control()
                        && record.handle == item.handle
                        && (48..=63).contains(&record.proc_id)
                });
                if let Some(slider) = slider {
                    let start = global_to_dialog_local_point(bounds, event.where_v, event.where_h);
                    let grab = ppc_slider_grab_offset(memory, item.handle, slider.proc_id, start)
                        .unwrap_or_default();
                    let input = ppc_button_tracking_input(event_queue, input);
                    let _ = ppc_track_scroll_control_value(
                        memory,
                        handles,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        item.handle,
                        input.mouse_v.saturating_sub(bounds.0).saturating_sub(grab.0),
                        input.mouse_h.saturating_sub(bounds.1).saturating_sub(grab.1),
                    );
                    if input.mouse_button {
                        startup.modal_dialog_slider = Some((dialog, hit, item.handle, grab));
                        popup_action = Some(PpcImportAction::Yield(u64::MAX));
                        return None;
                    }
                }
                if item.is_resource_control()
                    && ppc_track_dialog_popup(
                        memory,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        dialog,
                        item.rect,
                        input,
                    )
                {
                    let _ = ppc_draw_dialog(
                        window_list,
                        param_text,
                        memory,
                        handles,
                        controls,
                        gworlds,
                        screen_clut,
                        vfs_resources,
                        current_resource_refnum,
                        dialog,
                    );
                }
                Some(hit)
            }
        }),
        Some(3 | 5) => {
            let event = event.as_ref().unwrap();
            let previous_selection = startup.modal_shift_selection.take();
            let decision = crate::dialog_manager::evaluate_modal_dialog_key(
                event.what,
                event.message,
                event.modifiers,
            );
            let default_item = memory
                .read_u16_be(dialog + DIALOG_DEFAULT_ITEM_OFFSET)
                .map(|item| item as i16);
            let filter_eval = evaluate_std_filter_proc(decision, default_item);
            let key_hit = if let Some(item_hit) = filter_eval.item_hit() {
                Some(item_hit as u16)
            } else if let Some(cancel_hit) = evaluate_dialog_filter_cancel(
                decision,
                if decision == crate::dialog_manager::DialogFilterDecision::TriggerCancelButton {
                    let configured_cancel = memory
                        .read_u16_be(window_list.dialog_private_address(dialog, DIALOG_CANCEL_ITEM_OFFSET))
                        .filter(|item| *item != 0)
                        .map(|item| item as i16);
                    ppc_dialog_cancel_item(memory, handles, &items, configured_cancel)
                        .map(|item| item as i16)
                } else {
                    None
                },
            ) {
                Some(cancel_hit as u16)
            } else {
                handled_edit_event = ppc_dialog_edit_key(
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
                    fore_color,
                    vfs_resources,
                    current_resource_refnum,
                    startup,
                    dialog,
                    &items,
                    event,
                    tick_count,
                    true,
                    previous_selection,
                )
                .unwrap_or(false);
                None
            };
            // Ignored keys leave the moving edge intact. TERec alone only
            // records the sorted endpoints, so it cannot recover direction.
            if key_hit.is_none() && !handled_edit_event {
                startup.modal_shift_selection = previous_selection;
            }
            key_hit
        }
        // ModalDialog owns the event loop. Blink only after the application
        // filter declines a null event, without repainting other dialog items.
        None | Some(0) => {
            let index = memory.read_u16_be(dialog + DIALOG_EDIT_FIELD_OFFSET).unwrap_or(u16::MAX);
            let index = usize::from(index);
            let handle = memory.read_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET).unwrap_or(0);
            if handle != 0 && items.get(index).is_some_and(|item| item.is_edit_text())
                && super::dispatch_textedit::ppc_te_blink_if_due(memory, handle, tick_count)
            {
                let palette = ppc_ui_theme(gworlds).provider().palette();
                ppc_with_dialog_edit_style(
                    window_list, memory, handles, vfs_resources, dialog, index, handle,
                    ppc_theme_rgb(palette.frame_dark),
                    |memory, color| {
                        if let Some(strip) = super::dispatch_textedit::ppc_te_caret_line_strip(memory, handles, handle) {
                            let _ = ppc_paint_rect_bounds(
                                memory, gworlds, dialog, strip, ppc_theme_rgb(palette.window_background), None,
                            );
                        }
                        ppc_te_draw(memory, handles, gworlds, handle, dialog, color, &HashMap::new());
                    },
                );
            }
            None
        }
        Some(6) => {
            let _ = ppc_draw_dialog(
                window_list,
                param_text,
                memory,
                handles,
                controls,
                gworlds,
                screen_clut,
                vfs_resources,
                current_resource_refnum,
                dialog,
            );
            return Done(ppc_begin_dialog_callbacks(
                cpu,
                memory,
                dialog_callback_stack,
                dialog,
                &items,
                bounds,
                PpcDialogCallbackCompletion::Yield,
            ));
        }
        _ => None,
    };
    if let Some(action) = popup_action {
        return Done(action);
    }
    if let Some(hit) = hit {
        let _ = memory.write_u16_be(params.item_hit_ptr(), hit);
        if ppc_hle_trace_enabled() {
            eprintln!(
                "[PPC-TRACE] ModalDialog dialog=${dialog:08X} filter=${:08X} -> item {}",
                params.filter_proc(), hit
            );
        }
        Done(PpcImportAction::ReturnPreserve)
    } else {
        if handled_edit_event && ppc_hle_trace_enabled() {
            let text = memory
                .read_u32_be(dialog + DIALOG_TEXT_HANDLE_OFFSET)
                .and_then(|handle| ppc_te_text_bytes(memory, handles, handle))
                .unwrap_or_default();
            eprintln!(
                "[PPC-TRACE] ModalDialog dialog=${dialog:08X} edit={:?}",
                String::from_utf8_lossy(&text)
            );
        }
        if event
            .as_ref()
            .is_some_and(|event| event.what == 8 && event.message == dialog)
        {
            // DialogSelect stores its result through itemHit even when no
            // item is hit (-1; DialogMgr.a NotDS), as it does for the
            // dialog's own activate event. Filters that later return true
            // without storing an item rely on that: Odyssey's welcome dialog
            // filter swallows update events, and its itemHit local still
            // held "Open Game" after a cancelled SFPGetFile, reopening the
            // file dialog forever.
            let _ = memory.write_u16_be(params.item_hit_ptr(), u16::MAX);
        }
        // ModalDialog is synchronous. Keep the PC at the import until a host
        // event selects an enabled item; returning item 0 makes guest code
        // spin and advances its state contrary to the Toolbox contract.
        Done(PpcImportAction::Yield(u64::MAX))
    }
}
