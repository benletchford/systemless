//! Typed Control Manager dispatch for PowerPC imports.

use super::*;

fn ppc_scroll_arrow_interior(
    (mut top, mut left, mut bottom, mut right): (i16, i16, i16, i16),
    decrement: bool,
) -> (i16, i16, i16, i16) {
    let (start, end) = if bottom.saturating_sub(top) >= right.saturating_sub(left) {
        (&mut top, &mut bottom)
    } else {
        (&mut left, &mut right)
    };
    if decrement {
        *end = (*end).min(start.saturating_add(16));
    } else {
        *start = (*start).max(end.saturating_sub(16));
    }
    (top + 1, left + 1, bottom - 1, right - 1)
}

/// Shows a scroll bar's arrow or page area as pressed or released.
#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_show_scroll_part(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    handle: u32,
    part: i16,
    pressed: bool,
) -> Option<()> {
    let control = ppc_control_ptr(memory, handle)?;
    let owner = memory.read_u32_be(control + PPC_CONTROL_OWNER_OFFSET)?;
    // The scroll bar renderer uses contrlHilite to select
    // the arrow or page. Leave the value to the caller.
    let hilite = if pressed { part as u8 } else { 0 };
    memory.write_u8(control + PPC_CONTROL_HILITE_OFFSET, hilite)?;
    if matches!(part, 20 | 21) && ppc_ui_theme(gworlds) == UiThemeId::ClassicSystem7 {
        // Invert the face and glyph together. The classic
        // arrow and selection fill are both black.
        let rect = ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET)?;
        let face = ppc_scroll_arrow_interior(rect, part == 20);
        let rows = ppc_round_rect_rows(face, 0, 0);
        ppc_invert_rows(memory, gworlds, owner, face.0, rows);
    } else {
        let _ = ppc_draw_control(
            memory,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            handle,
        );
    }
    Some(())
}

pub(super) fn ppc_button_feedback_rows(
    theme: UiThemeId,
    rect: (i16, i16, i16, i16),
    proc_id: i16,
) -> (i16, Vec<Vec<i16>>) {
    match proc_id {
        0..=2 if theme == UiThemeId::ClassicSystem7 => {
            // Leave the one-pixel frame intact when inverting the face.
            let (top, left, bottom, right) = match proc_id {
                1 => crate::control_manager::standard_checkbox_layout(rect).indicator,
                2 => crate::control_manager::standard_radio_button_layout(rect).indicator,
                _ => rect,
            };
            if bottom.saturating_sub(top) <= 2 || right.saturating_sub(left) <= 2 {
                return (top, Vec::new());
            }
            let face = (top + 1, left + 1, bottom - 1, right - 1);
            let rows = match proc_id {
                1 => ppc_round_rect_rows(face, 0, 0),
                2 => ppc_oval_rows(face),
                _ => {
                    let oval = crate::control_manager::STANDARD_BUTTON_OVAL - 2;
                    ppc_round_rect_rows(face, oval, oval)
                }
            };
            (face.0, rows)
        }
        1 => {
            let indicator = crate::control_manager::standard_checkbox_layout(rect).indicator;
            (indicator.0, ppc_round_rect_rows(indicator, 0, 0))
        }
        2 => {
            let indicator = crate::control_manager::standard_radio_button_layout(rect).indicator;
            (indicator.0, ppc_oval_rows(indicator))
        }
        _ => {
            let oval = crate::control_manager::STANDARD_BUTTON_OVAL;
            (rect.0, ppc_round_rect_rows(rect, oval, oval))
        }
    }
}

pub(super) struct PpcControlDispatchContext<'a> {
    pub(super) binding: &'a PpcImportBinding,
    pub(super) cpu: &'a mut PpcCpu,
    pub(super) memory: &'a mut PpcSectionMem,
    pub(super) window_list: &'a SharedProcessWindowList,
    pub(super) param_text: &'a SharedProcessDialogText,
    pub(super) process_memory_manager: &'a mut ProcessNativeMemoryManager,
    pub(super) heap_cursor: &'a mut u32,
    pub(super) heap_limit: u32,
    pub(super) last_mem_error: &'a mut i16,
    pub(super) handles: &'a mut Vec<PpcHandleRecord>,
    pub(super) controls: &'a mut Vec<PpcControlRecord>,
    pub(super) gworlds: &'a [PpcGWorldRecord],
    pub(super) screen_clut: &'a [[u16; 3]; 256],
    pub(super) current_gworld: u32,
    pub(super) toolbox_startup: &'a mut PpcToolboxStartupState,
    pub(super) event_queue: &'a mut EventQueue,
    pub(super) input: PpcInputSnapshot,
    pub(super) vfs_resources: &'a mut ProcessVfsResourceRecords,
    pub(super) current_resource_refnum: i16,
    pub(super) last_resource_error: &'a mut i16,
}

pub(super) fn dispatch_control_import(
    context: PpcControlDispatchContext<'_>,
) -> Option<PpcImportAction> {
    let PpcControlDispatchContext {
        binding,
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
        current_gworld,
        toolbox_startup,
        event_queue,
        input,
        vfs_resources,
        current_resource_refnum,
        last_resource_error,
    } = context;

    match binding.dispatcher_target {
        PpcImportDispatcherTarget::DrawControls => {
            let window = cpu.gpr[3];
            if memory.read_u16_be(window + PPC_CWINDOW_WINDOW_KIND_OFFSET) == Some(2) {
                // Dialog controls are represented by the live DITL, whose
                // renderer also translates dialog-local item coordinates.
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
                    window,
                );
            } else {
                let _ = ppc_draw_window_controls(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    window,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::UpdateControls => {
            let window = cpu.gpr[3];
            let update_rgn = cpu.gpr[4];
            let _ = ppc_update_window_controls(
                memory,
                handles,
                controls,
                gworlds,
                vfs_resources,
                current_resource_refnum,
                window,
                update_rgn,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::SetControlTitle => {
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            ppc_set_control_title(
                cpu,
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::SetControlValue => {
            let control_handle = cpu.gpr[3];
            if let Some(control) = memory
                .read_u32_be(control_handle)
                .filter(|control| *control != 0)
            {
                let _ = memory.write_u16_be(
                    control.wrapping_add(PPC_CONTROL_VALUE_OFFSET),
                    cpu.gpr[4] as u16,
                );
                // Popup CDEF records repurpose contrlMin for the menu ID and
                // contrlMax for the title width (MTE, pp. 5-25--5-27), so
                // applying the ordinary range clamp would turn a valid item
                // value into a menu ID/title-width value.
                let is_popup = controls.iter().any(|record| {
                    record.handle == control_handle
                        && crate::control_manager::is_popup_button_proc(record.proc_id)
                });
                if !is_popup {
                    ppc_clamp_control_value(memory, control);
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
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::HiliteControl => {
            let control_handle = cpu.gpr[3];
            if let Some(control) = memory
                .read_u32_be(control_handle)
                .filter(|control| *control != 0)
            {
                // Macintosh Toolbox Essentials (1992), p. 5-98: byte 17 of
                // ControlRecord is contrlHilite; 255 means inactive.
                let _ = memory.write_u8(control + 17, cpu.gpr[4] as u8);
                let owner = memory.read_u32_be(control + 4).unwrap_or(0);
                let dialog = if owner != 0 { owner } else { current_gworld };
                if !ppc_draw_control(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    control_handle,
                ) {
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
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LegacyControl(operation) => ppc_dispatch_legacy_control(
            operation,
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
        ),
        _ => None,
    }
}

pub(super) fn ppc_set_control_title(
    cpu: &PpcCpu,
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
) {
    let control_handle = cpu.gpr[3];
    let title_ptr = cpu.gpr[4];
    let title = ppc_read_pstring_bytes(memory, title_ptr).unwrap_or_default();
    if control_handle == 0 || title_ptr == 0 {
        *last_mem_error = PPC_PARAM_ERR;
        return;
    }
    let result = ppc_allocator_view_resize_handle(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        control_handle,
        PPC_CONTROL_RECORD_SIZE,
    );
    if result != PPC_NO_ERR {
        *last_mem_error = result;
        return;
    }
    let Some(control) = memory
        .read_u32_be(control_handle)
        .filter(|control| *control != 0)
    else {
        *last_mem_error = PPC_PARAM_ERR;
        return;
    };
    let wrote = ppc_write_pstring_bytes(
        memory,
        control.wrapping_add(PPC_CONTROL_TITLE_OFFSET),
        &title,
    );
    // Macintosh Toolbox Essentials (1992), pp. 5-73 and 5-96: a control's
    // Str255 title begins at byte 40 of its relocatable ControlRecord.
    *last_mem_error = if wrote { PPC_NO_ERR } else { PPC_PARAM_ERR };
}

/// The PopUpMenuSelect registers the pop-up CDEF passes for `control_handle`,
/// with the menu handle. TrackControl receives a window-local start point,
/// while PopUpMenuSelect is expressed in global screen coordinates; the
/// retained popup session is keyed on these registers, so callers that park
/// on an import (TrackControl, ModalDialog) find their session again on
/// re-entry. Returns `None` for non-popup controls; a popup whose menu is not
/// in the menu list yields a zero menu handle, which the caller must check.
pub(super) fn ppc_popup_control_menu_cpu(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    control_handle: u32,
) -> Option<(PpcCpu, u32)> {
    let record = controls.iter().find(|record| {
        record.handle == control_handle && crate::control_manager::is_popup_button_proc(record.proc_id)
    })?;
    let control = ppc_control_ptr(memory, control_handle)?;
    let owner = memory.read_u32_be(control + PPC_CONTROL_OWNER_OFFSET)?;
    let surface = ppc_live_quickdraw_surface(memory, gworlds, owner)?;
    let current_menu_list = ppc_current_menu_list(memory);
    let menu_handle = ppc_get_menu_handle(memory, current_menu_list, record.popup_menu_id);
    let (control_top, control_left, _, _) =
        ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET)?;
    // The menu opens over the pop-up box, which starts after the label's
    // reserved title width (Macintosh Toolbox Essentials (1992),
    // pp. 5-25--5-27), not over the label.
    let box_left = control_left.saturating_add(record.popup_title_width.unwrap_or(0).max(0));
    let (global_h, global_v) =
        surface.local_point((i32::from(box_left), i32::from(control_top)));
    let mut popup_cpu = cpu.clone();
    popup_cpu.gpr[3] = menu_handle;
    popup_cpu.gpr[4] = u32::from(ppc_i32_to_i16_saturating(global_v) as u16);
    popup_cpu.gpr[5] = u32::from(ppc_i32_to_i16_saturating(global_h) as u16);
    popup_cpu.gpr[6] = memory
        .read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)
        .unwrap_or(1) as u32;
    Some((popup_cpu, menu_handle))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_dispatch_popup_track_control(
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
    start_v: i16,
    start_h: i16,
) -> Option<PpcImportAction> {
    controls.iter().find(|record| {
        record.handle == control_handle && crate::control_manager::is_popup_button_proc(record.proc_id)
    })?;
    // TrackControl's CDEF must not begin a retained popup session for an
    // invisible, inactive, or missed control. Keep this guard in the helper
    // as well as at the dispatcher call site because direct PPC callers can
    // enter this adapter without first running FindControl. Macintosh
    // Toolbox Essentials (1992), pp. 5-67--5-69.
    ppc_control_part_at_point(memory, controls, control_handle, start_v, start_h)?;
    let control = ppc_control_ptr(memory, control_handle)?;
    let (popup_cpu, menu_handle) =
        ppc_popup_control_menu_cpu(cpu, memory, controls, gworlds, control_handle)?;
    if menu_handle == 0 {
        return Some(PpcImportAction::Return(0));
    }
    let menu_color_bytes = ppc_menu_color_table_bytes(memory, handles);
    let menu_colors = MenuColorTable::new(&menu_color_bytes);
    // The pop-up CDEF opens the menu at least as wide as the box's text
    // segment: from the end of the reserved title width to the 18-pixel
    // arrow segment drawn by `ppc_draw_control_inner` (Mac OS 8.1 reference
    // tests/toolbox-showcase/reference/sheepshaver-ppc/36-popup-lists-scrolled.png).
    let box_width = ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET)
        .map(|(_, left, _, right)| {
            let title_width = controls
                .iter()
                .find(|record| record.handle == control_handle)
                .and_then(|record| record.popup_title_width)
                .unwrap_or(0)
                .max(0);
            right.saturating_sub(18).saturating_sub(left.saturating_add(title_width))
        })
        .unwrap_or(0);
    // A popupUseWFont control opens its menu in the window font, exactly as
    // its closed box is drawn (PopupCDEF DoUseWFont stuffs SysFontFam and
    // SysFontSize around PopUpMenuSelect).
    let menu_font = controls
        .iter()
        .find(|record| record.handle == control_handle)
        .filter(|record| record.proc_id & 8 != 0)
        .and_then(|record| {
            let owner = memory.read_u32_be(control + PPC_CONTROL_OWNER_OFFSET)?;
            let (font, size, _face) = ppc_popup_control_font(memory, owner, record.proc_id);
            Some((font, size))
        })
        .filter(|font| *font != (PPC_QD_TEXT_FONT_DEFAULT, PPC_QD_TEXT_SIZE_SYSTEM));
    let action = super::menu::with_ppc_popup_menu_font(menu_font, || {
        ppc_dispatch_pop_up_menu_select_with_min_width(
            &popup_cpu,
            memory,
            gworlds,
            screen_clut,
            menu_colors,
            startup,
            input,
            vfs_resources,
            current_resource_refnum,
            box_width,
        )
    });
    Some(match action {
        PpcImportAction::Return(result) => {
            let item = result as u16 as i16;
            if item > 0 && ppc_menu_item_is_selectable(memory, menu_handle, item) {
                let _ = memory.write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, item as u16);
                let _ = ppc_draw_control_inner(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    control_handle,
                    true,
                );
                PpcImportAction::Return(ppc_i16_result(10))
            } else {
                PpcImportAction::Return(0)
            }
        }
        PpcImportAction::ReturnWithExtraCycles(result, extra_cycles) => {
            let item = result as u16 as i16;
            if item > 0 && ppc_menu_item_is_selectable(memory, menu_handle, item) {
                let _ = memory.write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, item as u16);
                let _ = ppc_draw_control(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    control_handle,
                );
                PpcImportAction::ReturnWithExtraCycles(ppc_i16_result(10), extra_cycles)
            } else {
                PpcImportAction::ReturnWithExtraCycles(0, extra_cycles)
            }
        }
        action => action,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PpcLegacyControlOperation {
    AdvanceKeyboardFocus,
    AutoEmbedControl,
    ChangeControlPropertyAttributes,
    ClearKeyboardFocus,
    CountSubControls,
    CreateRootControl,
    DisableControl,
    DisposeControl,
    DragControl,
    DrawControlInCurrentPort,
    DrawOneControl,
    EmbedControl,
    EnableControl,
    FindControl,
    FindControlUnderMouse,
    GetBestControlRect,
    GetControlAction,
    GetControlBounds,
    GetControlByID,
    GetControlClickActivation,
    GetControlColorProc,
    GetControlCommandID,
    GetControlData,
    GetControlDataSize,
    GetControlFeatures,
    GetControlFocusPart,
    GetControlHilite,
    GetControlID,
    GetControlKind,
    GetControlMaximum,
    GetControlMinimum,
    GetControlOwner,
    GetControlPopupMenuId,
    GetControlProperty,
    GetControlPropertyAttributes,
    GetControlPropertySize,
    GetControlReference,
    GetControlRegion,
    GetControlTitle,
    GetControlValue,
    GetControlVariant,
    GetIndexedSubControl,
    GetKeyboardFocus,
    GetNewControl,
    GetRootControl,
    GetSuperControl,
    HandleControlClick,
    HandleControlKey,
    HideControl,
    IdleControls,
    IsControlDragTrackingEnabled,
    IsControlEnabled,
    IsControlHilited,
    IsControlVisible,
    IsValidControlHandle,
    KillControls,
    MoveControl,
    NewControl,
    RemoveControlProperty,
    ReverseKeyboardFocus,
    ScrollControlValues,
    SendControlMessage,
    SetControlAction,
    SetControlBounds,
    SetControlColorProc,
    SetControlCommandID,
    SetControlData,
    SetControlDragTrackingEnabled,
    SetControlFocusPart,
    SetControlID,
    SetControlMaximum,
    SetControlMinimum,
    SetControlProperty,
    SetControlReference,
    SetControlSupervisor,
    SetControlVisibility,
    SetKeyboardFocus,
    SetUpControlBackground,
    ShowControl,
    SizeControl,
    TestControl,
    TrackControl,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_dispatch_legacy_control(
    operation: PpcLegacyControlOperation,
    cpu: &mut PpcCpu,
    window_list: &SharedProcessWindowList,
    param_text: &SharedProcessDialogText,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &mut Vec<PpcControlRecord>,
    gworlds: &[PpcGWorldRecord],
    screen_clut: &[[u16; 3]; 256],
    toolbox_startup: &mut PpcToolboxStartupState,
    event_queue: &mut EventQueue,
    input: PpcInputSnapshot,
    vfs_resources: &mut [PpcVfsResourceRecord],
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
) -> Option<PpcImportAction> {
    match operation {
        PpcLegacyControlOperation::NewControl => {
            let ref_con = ppc_parameter_area_slot_addr(cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
                .and_then(|address| memory.read_u32_be(address))
                .unwrap_or(0);
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let handle = ppc_new_control_values(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                controls,
                cpu.gpr[3],
                cpu.gpr[4],
                cpu.gpr[5],
                cpu.gpr[6] != 0,
                cpu.gpr[7] as u16 as i16,
                cpu.gpr[8] as u16 as i16,
                cpu.gpr[9] as u16 as i16,
                cpu.gpr[10] as u16 as i16,
                ref_con,
            );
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
                handle,
            );
            ppc_initialize_tab_control(
                memory,
                controls,
                vfs_resources,
                current_resource_refnum,
                handle,
            );
            if handle != 0 && cpu.gpr[6] != 0 {
                let _ = ppc_draw_control(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    handle,
                );
            }
            Some(PpcImportAction::Return(handle))
        }
        PpcLegacyControlOperation::GetNewControl => {
            let resource_id = cpu.gpr[3] as u16 as i16;
            let owner = cpu.gpr[4];
            let Some(index) = ppc_vfs_resource_index(
                vfs_resources,
                current_resource_refnum,
                u32::from_be_bytes(*b"CNTL"),
                resource_id,
                false,
            ) else {
                *last_resource_error = PPC_RES_NOT_FOUND_ERR;
                return Some(PpcImportAction::Return(0));
            };
            let bytes = ppc_vfs_resource_current_bytes(memory, &vfs_resources[index]);
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let Some((bounds, title_ptr)) = ppc_materialize_control_resource_parameters(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                &bytes,
            ) else {
                *last_resource_error = PPC_PARAM_ERR;
                return Some(PpcImportAction::Return(0));
            };
            let handle = ppc_new_control_values(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                controls,
                owner,
                bounds,
                title_ptr,
                bytes[10] != 0,
                i16::from_be_bytes([bytes[8], bytes[9]]),
                i16::from_be_bytes([bytes[14], bytes[15]]),
                i16::from_be_bytes([bytes[12], bytes[13]]),
                i16::from_be_bytes([bytes[16], bytes[17]]),
                u32::from_be_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]),
            );
            *last_resource_error = if handle == 0 {
                PPC_PARAM_ERR
            } else {
                PPC_NO_ERR
            };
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
                handle,
            );
            ppc_initialize_tab_control(
                memory,
                controls,
                vfs_resources,
                current_resource_refnum,
                handle,
            );
            if handle != 0 && bytes[10] != 0 {
                let _ = ppc_draw_control(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    handle,
                );
            }
            Some(PpcImportAction::Return(handle))
        }
        PpcLegacyControlOperation::EmbedControl => {
            let control = cpu.gpr[3];
            let container = cpu.gpr[4];
            let result = ppc_embed_control(controls, control, container);
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SetControlSupervisor => {
            let control = cpu.gpr[3];
            let boss = cpu.gpr[4];
            let result = ppc_embed_control(controls, control, boss);
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::AutoEmbedControl => {
            let control = cpu.gpr[3];
            let window = cpu.gpr[4];
            let root = ppc_window_root_control(memory, controls, window);
            let result = if let Some(root_handle) = root {
                ppc_embed_control(controls, control, root_handle)
            } else {
                PPC_NO_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetSuperControl => {
            let control = cpu.gpr[3];
            let out_super = cpu.gpr[4];
            let parent = ppc_control_parent(controls, control);
            let result = if parent != 0 {
                if out_super != 0 {
                    let _ = memory.write_u32_be(out_super, parent);
                }
                PPC_NO_ERR
            } else {
                if out_super != 0 {
                    let _ = memory.write_u32_be(out_super, 0);
                }
                PPC_ERR_CONTROL_IS_NOT_SUB_CONTROL
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::CountSubControls => {
            let control = cpu.gpr[3];
            let out_count = cpu.gpr[4];
            let count = ppc_count_sub_controls(controls, control);
            if out_count != 0 {
                let _ = memory.write_u16_be(out_count, count);
            }
            Some(PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR)))
        }
        PpcLegacyControlOperation::GetIndexedSubControl => {
            let control = cpu.gpr[3];
            let index = cpu.gpr[4] as u16;
            let out_sub = cpu.gpr[5];
            let sub = ppc_indexed_sub_control(controls, control, index);
            let result = if let Some(sub_handle) = sub {
                if out_sub != 0 {
                    let _ = memory.write_u32_be(out_sub, sub_handle);
                }
                PPC_NO_ERR
            } else {
                if out_sub != 0 {
                    let _ = memory.write_u32_be(out_sub, 0);
                }
                PPC_ERR_CONTROL_IS_NOT_EMBEDDER
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::CreateRootControl => {
            let window = cpu.gpr[3];
            let out_control = cpu.gpr[4];
            let existing = ppc_window_root_control(memory, controls, window);
            if let Some(existing_handle) = existing {
                if out_control != 0 {
                    let _ = memory.write_u32_be(out_control, existing_handle);
                }
                Some(PpcImportAction::Return(ppc_i16_result(PPC_ERR_ROOT_ALREADY_EXISTS)))
            } else {
                let bounds = ppc_read_rect(memory, window.wrapping_add(PPC_CWINDOW_PORT_RECT_OFFSET))
                    .unwrap_or((0, 0, 400, 600));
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
                    window,
                    bounds,
                    b"",
                    true,
                    0,
                    0,
                    0,
                    0,
                    0,
                );
                if handle != 0 {
                    if let Some(rec) = controls.iter_mut().find(|r| r.handle == handle) {
                        rec.is_root = true;
                    }
                    if out_control != 0 {
                        let _ = memory.write_u32_be(out_control, handle);
                    }
                    Some(PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR)))
                } else {
                    if out_control != 0 {
                        let _ = memory.write_u32_be(out_control, 0);
                    }
                    Some(PpcImportAction::Return(ppc_i16_result(PPC_PARAM_ERR)))
                }
            }
        }
        PpcLegacyControlOperation::GetRootControl => {
            let window = cpu.gpr[3];
            let out_control = cpu.gpr[4];
            let existing = ppc_window_root_control(memory, controls, window);
            let result = if let Some(root_handle) = existing {
                if out_control != 0 {
                    let _ = memory.write_u32_be(out_control, root_handle);
                }
                PPC_NO_ERR
            } else {
                if out_control != 0 {
                    let _ = memory.write_u32_be(out_control, 0);
                }
                PPC_ERR_NO_ROOT_CONTROL
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SetControlProperty => {
            let control = cpu.gpr[3];
            let creator = cpu.gpr[4];
            let tag = cpu.gpr[5];
            let size = cpu.gpr[6];
            let data_ptr = cpu.gpr[7];
            let data = if data_ptr != 0 && size > 0 {
                ppc_memory_read_bytes(memory, data_ptr, size).unwrap_or_default()
            } else {
                Vec::new()
            };
            ppc_set_control_property(controls, control, creator, tag, 0, data);
            Some(PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR)))
        }
        PpcLegacyControlOperation::GetControlProperty => {
            let control = cpu.gpr[3];
            let creator = cpu.gpr[4];
            let tag = cpu.gpr[5];
            let buffer_size = cpu.gpr[6] as usize;
            let actual_size_ptr = cpu.gpr[7];
            let data_ptr = cpu.gpr[8];
            let result = if let Some(prop) = ppc_get_control_property(controls, control, creator, tag) {
                if actual_size_ptr != 0 {
                    let _ = memory.write_u32_be(actual_size_ptr, prop.data.len() as u32);
                }
                if data_ptr != 0 && buffer_size > 0 {
                    let copy_len = buffer_size.min(prop.data.len());
                    let _ = memory.write_bytes(data_ptr, &prop.data[..copy_len]);
                }
                PPC_NO_ERR
            } else {
                if actual_size_ptr != 0 {
                    let _ = memory.write_u32_be(actual_size_ptr, 0);
                }
                PPC_CONTROL_PROPERTY_NOT_FOUND_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetControlPropertySize => {
            let control = cpu.gpr[3];
            let creator = cpu.gpr[4];
            let tag = cpu.gpr[5];
            let actual_size_ptr = cpu.gpr[6];
            let result = if let Some(prop) = ppc_get_control_property(controls, control, creator, tag) {
                if actual_size_ptr != 0 {
                    let _ = memory.write_u32_be(actual_size_ptr, prop.data.len() as u32);
                }
                PPC_NO_ERR
            } else {
                if actual_size_ptr != 0 {
                    let _ = memory.write_u32_be(actual_size_ptr, 0);
                }
                PPC_CONTROL_PROPERTY_NOT_FOUND_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::RemoveControlProperty => {
            let control = cpu.gpr[3];
            let creator = cpu.gpr[4];
            let tag = cpu.gpr[5];
            let removed = ppc_remove_control_property(controls, control, creator, tag);
            let result = if removed {
                PPC_NO_ERR
            } else {
                PPC_CONTROL_PROPERTY_NOT_FOUND_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetControlPropertyAttributes => {
            let control = cpu.gpr[3];
            let creator = cpu.gpr[4];
            let tag = cpu.gpr[5];
            let attributes_ptr = cpu.gpr[6];
            let result = if let Some(prop) = ppc_get_control_property(controls, control, creator, tag) {
                if attributes_ptr != 0 {
                    let _ = memory.write_u32_be(attributes_ptr, prop.attributes);
                }
                PPC_NO_ERR
            } else {
                if attributes_ptr != 0 {
                    let _ = memory.write_u32_be(attributes_ptr, 0);
                }
                PPC_CONTROL_PROPERTY_NOT_FOUND_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::ChangeControlPropertyAttributes => {
            let control = cpu.gpr[3];
            let creator = cpu.gpr[4];
            let tag = cpu.gpr[5];
            let to_set = cpu.gpr[6];
            let to_clear = cpu.gpr[7];
            let result = ppc_change_control_property_attributes(
                controls, control, creator, tag, to_set, to_clear,
            );
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::DisposeControl => {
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
                cpu.gpr[3],
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcLegacyControlOperation::KillControls => {
            let owner = cpu.gpr[3];
            let control_handles = ppc_window_control_handles(memory, owner);
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            for handle in control_handles {
                ppc_dispose_control(
                    Some(&mut allocator),
                    None,
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    controls,
                    handle,
                );
            }
            let _ = memory.write_u32_be(owner.wrapping_add(PPC_CWINDOW_CONTROL_LIST_OFFSET), 0);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcLegacyControlOperation::GetControlValue
        | PpcLegacyControlOperation::GetControlMinimum
        | PpcLegacyControlOperation::GetControlMaximum => {
            let offset = match operation {
                PpcLegacyControlOperation::GetControlMinimum => PPC_CONTROL_MIN_OFFSET,
                PpcLegacyControlOperation::GetControlMaximum => PPC_CONTROL_MAX_OFFSET,
                PpcLegacyControlOperation::GetControlValue => PPC_CONTROL_VALUE_OFFSET,
                _ => unreachable!(),
            };
            let value = ppc_control_ptr(memory, cpu.gpr[3])
                .and_then(|control| memory.read_u16_be(control.wrapping_add(offset)))
                .unwrap_or(0) as i16;
            Some(PpcImportAction::Return(ppc_i16_result(value)))
        }
        PpcLegacyControlOperation::GetControlReference => {
            let value = ppc_control_ptr(memory, cpu.gpr[3])
                .and_then(|control| {
                    memory.read_u32_be(control.wrapping_add(PPC_CONTROL_REF_CON_OFFSET))
                })
                .unwrap_or(0);
            Some(PpcImportAction::Return(value))
        }
        PpcLegacyControlOperation::GetControlTitle => {
            if let Some(control) = ppc_control_ptr(memory, cpu.gpr[3]) {
                let title =
                    ppc_read_pstring_bytes(memory, control.wrapping_add(PPC_CONTROL_TITLE_OFFSET))
                        .unwrap_or_default();
                let _ = ppc_write_pstring_bytes(memory, cpu.gpr[4], &title);
            } else if cpu.gpr[4] != 0 {
                let _ = memory.write_u8(cpu.gpr[4], 0);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcLegacyControlOperation::GetControlAction => {
            let action = ppc_control_ptr(memory, cpu.gpr[3])
                .and_then(|control| memory.read_u32_be(control + PPC_CONTROL_ACTION_OFFSET))
                .unwrap_or(0);
            Some(PpcImportAction::Return(action))
        }
        PpcLegacyControlOperation::GetControlVariant => {
            let handle = cpu.gpr[3];
            let variant = controls
                .iter()
                .find(|record| record.handle == handle)
                .map_or(0, |record| record.proc_id & 0x0F);
            Some(PpcImportAction::Return(ppc_i16_result(variant)))
        }
        PpcLegacyControlOperation::SetControlMinimum
        | PpcLegacyControlOperation::SetControlMaximum => {
            if let Some(control) = ppc_control_ptr(memory, cpu.gpr[3]) {
                let value = cpu.gpr[4] as u16 as i16;
                let offset = if operation == PpcLegacyControlOperation::SetControlMinimum {
                    PPC_CONTROL_MIN_OFFSET
                } else {
                    PPC_CONTROL_MAX_OFFSET
                };
                let _ = memory.write_u16_be(control.wrapping_add(offset), value as u16);
                ppc_clamp_control_value(memory, control);
                let _ = ppc_draw_control(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    cpu.gpr[3],
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcLegacyControlOperation::SetControlReference => {
            if let Some(control) = ppc_control_ptr(memory, cpu.gpr[3]) {
                let _ = memory
                    .write_u32_be(control.wrapping_add(PPC_CONTROL_REF_CON_OFFSET), cpu.gpr[4]);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcLegacyControlOperation::SetControlAction => {
            if let Some(control) = ppc_control_ptr(memory, cpu.gpr[3]) {
                let _ = memory.write_u32_be(control + PPC_CONTROL_ACTION_OFFSET, cpu.gpr[4]);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcLegacyControlOperation::ShowControl | PpcLegacyControlOperation::HideControl => {
            if let Some(control) = ppc_control_ptr(memory, cpu.gpr[3]) {
                let visible = operation == PpcLegacyControlOperation::ShowControl;
                let _ = memory.write_u8(
                    control.wrapping_add(PPC_CONTROL_VISIBLE_OFFSET),
                    if visible { 0xff } else { 0 },
                );
                if visible {
                    let _ = ppc_draw_control(
                        memory,
                        handles,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        cpu.gpr[3],
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcLegacyControlOperation::MoveControl | PpcLegacyControlOperation::SizeControl => {
            if let Some(control) = ppc_control_ptr(memory, cpu.gpr[3]) {
                let rect_addr = control.wrapping_add(PPC_CONTROL_RECT_OFFSET);
                if let Some((top, left, bottom, right)) = ppc_read_rect(memory, rect_addr) {
                    let width = right.saturating_sub(left);
                    let height = bottom.saturating_sub(top);
                    let result = if operation == PpcLegacyControlOperation::MoveControl {
                        let new_left = cpu.gpr[4] as u16 as i16;
                        let new_top = cpu.gpr[5] as u16 as i16;
                        ppc_write_rect(
                            memory,
                            rect_addr,
                            new_top,
                            new_left,
                            new_top.saturating_add(height),
                            new_left.saturating_add(width),
                        )
                    } else {
                        let new_width = cpu.gpr[4] as u16 as i16;
                        let new_height = cpu.gpr[5] as u16 as i16;
                        ppc_write_rect(
                            memory,
                            rect_addr,
                            top,
                            left,
                            top.saturating_add(new_height),
                            left.saturating_add(new_width),
                        )
                    };
                    if result.is_some() {
                        let _ = ppc_draw_control(
                            memory,
                            handles,
                            controls,
                            gworlds,
                            vfs_resources,
                            current_resource_refnum,
                            cpu.gpr[3],
                        );
                    }
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcLegacyControlOperation::FindControl => {
            let v = (cpu.gpr[3] >> 16) as u16 as i16;
            let h = cpu.gpr[3] as u16 as i16;
            let (handle, part) =
                ppc_find_control_at_point(memory, controls, cpu.gpr[4], v, h).unwrap_or((0, 0));
            if cpu.gpr[5] != 0 {
                memory.write_u32_be(cpu.gpr[5], handle)?;
            }
            Some(PpcImportAction::Return(ppc_i16_result(part)))
        }
        PpcLegacyControlOperation::TestControl => {
            let v = (cpu.gpr[4] >> 16) as u16 as i16;
            let h = cpu.gpr[4] as u16 as i16;
            let part = ppc_control_part_at_point(memory, controls, cpu.gpr[3], v, h).unwrap_or(0);
            if crate::trap::dispatch::trace_input_enabled() {
                eprintln!(
                    "[INPUT] PPC TestControl control=${:08X} point=({}, {}) -> {}",
                    cpu.gpr[3], v, h, part
                );
            }
            Some(PpcImportAction::Return(ppc_i16_result(part)))
        }
        PpcLegacyControlOperation::TrackControl => {
            match ppc_step_control_definition_tracking(cpu, toolbox_startup) {
                Some(PpcControlTrackingStep::Continue) => return Some(PpcImportAction::Continue),
                Some(PpcControlTrackingStep::Finished { part, .. }) => {
                    let part = part.unwrap_or(0) as i16;
                    return Some(PpcImportAction::Return(ppc_i16_result(part)));
                }
                None => {}
            }
            // Macintosh Toolbox Essentials (1992), pp. 5-79--5-80:
            // -1 selects contrlAction; a second -1 invokes the popup CDEF.
            let action_proc = if cpu.gpr[5] == u32::MAX {
                ppc_control_ptr(memory, cpu.gpr[3])
                    .and_then(|control| memory.read_u32_be(control + PPC_CONTROL_ACTION_OFFSET))
                    .unwrap_or(0)
            } else {
                cpu.gpr[5]
            };
            let mut v = (cpu.gpr[4] >> 16) as u16 as i16;
            let mut h = cpu.gpr[4] as u16 as i16;
            if action_proc == u32::MAX
                && ppc_begin_control_definition_tracking(
                    cpu,
                    memory,
                    controls,
                    vfs_resources,
                    current_resource_refnum,
                    toolbox_startup,
                    cpu.gpr[3],
                    None,
                    (v, h),
                )
            {
                return Some(PpcImportAction::Continue);
            }
            let mut part =
                ppc_control_part_at_point(memory, controls, cpu.gpr[3], v, h).unwrap_or(0);
            if part == 0 && input.mouse_button {
                if let Some(control) = ppc_control_ptr(memory, cpu.gpr[3]) {
                    let owner = memory.read_u32_be(control + PPC_CONTROL_OWNER_OFFSET)?;
                    let rect = ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET)?;
                    let proc_id = controls
                        .iter()
                        .find(|record| record.handle == cpu.gpr[3])
                        .map_or(-1, |record| record.proc_id);
                    let (proc_id, _) = crate::control_manager::standard_control_kind(proc_id);
                    if let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, owner) {
                        let (left, top) = surface.local_point((0, 0));
                        (v, h) = crate::control_manager::standard_button_tracking_start_point(
                            rect,
                            (v, h),
                            (input.mouse_v, input.mouse_h),
                            (
                                ppc_i32_to_i16_saturating(top),
                                ppc_i32_to_i16_saturating(left),
                            ),
                            input.mouse_button,
                            proc_id,
                        );
                        part = ppc_control_part_at_point(memory, controls, cpu.gpr[3], v, h)
                            .unwrap_or(0);
                    }
                }
            }
            if crate::trap::dispatch::trace_input_enabled() {
                eprintln!(
                    "[INPUT] PPC TrackControl control=${:08X} point=({}, {}) action=${:08X} -> {}",
                    cpu.gpr[3], v, h, cpu.gpr[5], part
                );
            }
            if part != 0 && action_proc == u32::MAX {
                if let Some(action) = ppc_dispatch_popup_track_control(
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
                    cpu.gpr[3],
                    v,
                    h,
                ) {
                    return Some(action);
                }
            }
            // TrackControl keeps control until the button is released; a caller that
            // resumes early sees the held button as a second click.
            let proc_id = controls
                .iter()
                .find(|record| record.handle == cpu.gpr[3])
                .map(|record| record.proc_id);
            let is_popup = proc_id.is_some_and(crate::control_manager::is_popup_button_proc);
            // Keep the start point for re-entry. Use live motion for feedback
            // and the queued release point for the final hit when available.
            let handle = cpu.gpr[3];
            let tracking = toolbox_startup.tracked_button.filter(|&(h, _)| h == handle);
            let input = if tracking.is_some() {
                ppc_button_tracking_input(event_queue, input)
            } else {
                input
            };
            // Standard push buttons return part 10, checkboxes and radios return 11.
            let kind = proc_id.map_or(-1, |id| crate::control_manager::standard_control_kind(id).0);
            let button = matches!(part, 10 | 11) && matches!(kind, 0..=2);
            // A nil-action scroll arrow or page click only succeeds when
            // released over the same part. The caller applies the step.
            let scroll_step = kind == 16 && matches!(part, 20..=23);
            if (button || scroll_step)
                && action_proc == 0
                && (input.mouse_button || tracking.is_some())
            {
                let control = ppc_control_ptr(memory, handle)?;
                let owner = memory.read_u32_be(control + PPC_CONTROL_OWNER_OFFSET)?;
                if let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, owner) {
                    let (left, top) = surface.local_point((0, 0));
                    let live_v = ppc_i32_to_i16_saturating(i32::from(input.mouse_v) - top);
                    let live_h = ppc_i32_to_i16_saturating(i32::from(input.mouse_h) - left);
                    let inside = ppc_control_part_at_point(memory, controls, handle, live_v, live_h)
                        == Some(part);
                    let pressed = input.mouse_button && inside;
                    if pressed != tracking.is_some_and(|(_, highlighted)| highlighted) {
                        if scroll_step {
                            ppc_show_scroll_part(
                                memory,
                                handles,
                                controls,
                                gworlds,
                                vfs_resources,
                                current_resource_refnum,
                                handle,
                                part,
                                pressed,
                            )?;
                        } else {
                            let rect = ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET)?;
                            let (top, rows) = ppc_button_feedback_rows(ppc_ui_theme(gworlds), rect, kind);
                            ppc_invert_rows(memory, gworlds, owner, top, rows);
                        }
                    }
                    toolbox_startup.tracked_button = input.mouse_button.then_some((handle, pressed));
                    if !input.mouse_button && !inside {
                        return Some(PpcImportAction::Return(0));
                    }
                }
            }
            if part != 0 && part != 129 && !is_popup && action_proc == 0 && input.mouse_button {
                // Re-entry after release cannot re-derive a start point from the held mouse.
                cpu.gpr[4] = (u32::from(v as u16) << 16) | u32::from(h as u16);
                return Some(PpcImportAction::Yield(u64::MAX));
            }
            // Macintosh Toolbox Essentials (1992), pp. 5-79--5-80:
            // Arrow/page value changes belong to the action procedure.
            // A nil action only returns the hit part to the caller.
            if part == 129 {
                if kind == 16 {
                    // Keep the original local grab point in r4 while
                    // TrackControl is suspended.
                    let input = ppc_button_tracking_input(event_queue, input);
                    let tracking = ppc_track_scroll_box(
                        memory,
                        handles,
                        controls,
                        gworlds,
                        vfs_resources,
                        current_resource_refnum,
                        &mut toolbox_startup.scroll_outline,
                        handle,
                        (v, h),
                        input,
                    )?;
                    return Some(match tracking {
                        PpcScrollBoxTracking::Held => PpcImportAction::Yield(u64::MAX),
                        PpcScrollBoxTracking::Dropped => PpcImportAction::Return(129),
                        PpcScrollBoxTracking::Cancelled => PpcImportAction::Return(0),
                    });
                }
                // Slider thumbs follow the mouse while the button is held and
                // settle at the release point. Re-entry keeps the original
                // start point in r4 so the part stays the thumb.
                let slider = controls.iter().any(|record| {
                    record.handle == cpu.gpr[3] && (48..=63).contains(&record.proc_id)
                });
                let input = if slider {
                    ppc_button_tracking_input(event_queue, input)
                } else {
                    input
                };
                let live = if slider {
                    ppc_control_ptr(memory, cpu.gpr[3])
                        .and_then(|control| memory.read_u32_be(control + PPC_CONTROL_OWNER_OFFSET))
                        .and_then(|owner| ppc_live_quickdraw_surface(memory, gworlds, owner))
                        .map(|surface| {
                            let (left, top) = surface.local_point((0, 0));
                            (
                                ppc_i32_to_i16_saturating(i32::from(input.mouse_v) + top),
                                ppc_i32_to_i16_saturating(i32::from(input.mouse_h) + left),
                            )
                        })
                } else {
                    None
                };
                let (track_v, track_h) = live.unwrap_or((v, h));
                let _ = ppc_track_scroll_control_value(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    cpu.gpr[3],
                    track_v,
                    track_h,
                );
                if live.is_some() && input.mouse_button {
                    return Some(PpcImportAction::Yield(u64::MAX));
                }
                return Some(PpcImportAction::Return(ppc_i16_result(part)));
            }
            if part != 0
                && controls.iter().any(|record| {
                    record.handle == cpu.gpr[3]
                        && crate::control_manager::is_north_tab_control(record.proc_id)
                })
            {
                let _ = ppc_track_scroll_control_value(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    cpu.gpr[3],
                    v,
                    h,
                );
            }
            if part == 0 || action_proc == 0 || action_proc == u32::MAX {
                return Some(PpcImportAction::Return(ppc_i16_result(part)));
            }
            let restore_rtoc = cpu.gpr[2];
            let final_pc = cpu.lr;
            let target = ppc_resolve_callback_target(memory, action_proc, restore_rtoc, None)?;
            install_powerpc_call_arguments(cpu, memory, &[cpu.gpr[3], part as u16 as u32])?;
            Some(
                GuestCallEffect::call_guest(
                    GuestCallRequest::new(GuestCallTarget {
                        isa: GuestIsa::PowerPc,
                        entry: target.entry,
                        rtoc: target.rtoc,
                    }),
                    GuestCallContinuation::to_powerpc(
                        PPC_GUEST_CALL_RETURN_PC,
                        final_pc,
                        restore_rtoc,
                        PpcNativeReturnGpr3::Set(ppc_i16_result(part)),
                    ),
                )
                .into_ppc_import_action()?,
            )
        }
        PpcLegacyControlOperation::DrawOneControl => {
            if !ppc_draw_control_into_open_picture(
                memory,
                handles,
                controls,
                gworlds,
                vfs_resources,
                current_resource_refnum,
                toolbox_startup,
                cpu.gpr[3],
            ) {
                let _ = ppc_draw_control_inner(
                    memory,
                    handles,
                    controls,
                    gworlds,
                    vfs_resources,
                    current_resource_refnum,
                    cpu.gpr[3],
                    true,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcLegacyControlOperation::IsControlVisible => {
            let control = cpu.gpr[3];
            let visible = ppc_control_visible(memory, control);
            Some(PpcImportAction::Return(u32::from(visible)))
        }
        PpcLegacyControlOperation::IsControlEnabled => {
            let control = cpu.gpr[3];
            let enabled = ppc_control_enabled(memory, control);
            Some(PpcImportAction::Return(u32::from(enabled)))
        }
        PpcLegacyControlOperation::EnableControl => {
            let control = cpu.gpr[3];
            let result = ppc_set_control_enabled(
                memory,
                handles,
                controls,
                gworlds,
                vfs_resources,
                current_resource_refnum,
                control,
                true,
            );
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::DisableControl => {
            let control = cpu.gpr[3];
            let result = ppc_set_control_enabled(
                memory,
                handles,
                controls,
                gworlds,
                vfs_resources,
                current_resource_refnum,
                control,
                false,
            );
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::IsControlHilited => {
            let control = cpu.gpr[3];
            let hilited = ppc_control_hilited(memory, control);
            Some(PpcImportAction::Return(u32::from(hilited)))
        }
        PpcLegacyControlOperation::GetControlHilite => {
            let control = cpu.gpr[3];
            let hilite = ppc_control_hilite_code(memory, control);
            Some(PpcImportAction::Return(u32::from(hilite)))
        }
        PpcLegacyControlOperation::IsValidControlHandle => {
            let control = cpu.gpr[3];
            let valid = ppc_is_valid_control_handle(memory, controls, control);
            Some(PpcImportAction::Return(u32::from(valid)))
        }
        PpcLegacyControlOperation::GetControlBounds => {
            let control = cpu.gpr[3];
            let out_rect = cpu.gpr[4];
            let result = ppc_get_control_bounds(memory, control, out_rect);
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SetControlBounds => {
            let control = cpu.gpr[3];
            let in_rect = cpu.gpr[4];
            let result = ppc_set_control_bounds(
                memory,
                handles,
                controls,
                gworlds,
                vfs_resources,
                current_resource_refnum,
                control,
                in_rect,
            );
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::IdleControls | PpcLegacyControlOperation::DragControl => {
            Some(PpcImportAction::Return(0))
        }
        PpcLegacyControlOperation::GetControlData => {
            let control = cpu.gpr[3];
            let part = cpu.gpr[4] as u16 as i16;
            let tag = cpu.gpr[5];
            let buffer_size = cpu.gpr[6] as usize;
            let buffer_ptr = cpu.gpr[7];
            let actual_size_ptr = cpu.gpr[8];
            let result = if let Some(data) =
                ppc_live_control_data(memory, handles, controls, control, part, tag)
            {
                if actual_size_ptr != 0 {
                    let _ = memory.write_u32_be(actual_size_ptr, data.len() as u32);
                }
                if buffer_ptr != 0 && buffer_size > 0 {
                    let copy_len = buffer_size.min(data.len());
                    let _ = memory.write_bytes(buffer_ptr, &data[..copy_len]);
                }
                PPC_NO_ERR
            } else {
                if actual_size_ptr != 0 {
                    let _ = memory.write_u32_be(actual_size_ptr, 0);
                }
                PPC_CONTROL_PROPERTY_NOT_FOUND_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SetControlData => {
            let control = cpu.gpr[3];
            let part = cpu.gpr[4] as u16 as i16;
            let tag = cpu.gpr[5];
            let size = cpu.gpr[6];
            let data_ptr = cpu.gpr[7];
            let data = if data_ptr != 0 && size > 0 {
                ppc_memory_read_bytes(memory, data_ptr, size).unwrap_or_default()
            } else {
                Vec::new()
            };
            let text = (tag == PPC_CONTROL_STATIC_TEXT_TEXT_TAG).then(|| data.clone());
            let result = ppc_set_control_data(controls, control, part, tag, data);
            if let Some(text) = text.filter(|_| result == PPC_NO_ERR) {
                // kControlStaticTextTextTag replaces a static text control's
                // text and redraws it. For a dialog statText item's control
                // the text lives in the item's handle, as SetDialogItemText.
                if let Some(item_handle) =
                    ppc_static_text_control_item_handle(memory, handles, controls, control)
                {
                    super::dispatch_dialog::ppc_replace_dialog_item_text(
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
                        item_handle,
                        crate::dialog_manager::prepare_set_dialog_item_text(&text).0,
                    );
                }
            }
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetControlDataSize => {
            let control = cpu.gpr[3];
            let part = cpu.gpr[4] as u16 as i16;
            let tag = cpu.gpr[5];
            let actual_size_ptr = cpu.gpr[6];
            let result = if let Some(data) =
                ppc_live_control_data(memory, handles, controls, control, part, tag)
            {
                if actual_size_ptr != 0 {
                    let _ = memory.write_u32_be(actual_size_ptr, data.len() as u32);
                }
                PPC_NO_ERR
            } else {
                if actual_size_ptr != 0 {
                    let _ = memory.write_u32_be(actual_size_ptr, 0);
                }
                PPC_CONTROL_PROPERTY_NOT_FOUND_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetControlFeatures => {
            let control = cpu.gpr[3];
            let out_features = cpu.gpr[4];
            let result = if control != 0
                && (ppc_control_ptr(memory, control).is_some()
                    || controls.iter().any(|r| r.handle == control))
            {
                if out_features != 0 {
                    let _ = memory.write_u32_be(out_features, 3);
                }
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetBestControlRect => {
            let control = cpu.gpr[3];
            let out_rect = cpu.gpr[4];
            let out_baseline_offset = cpu.gpr[5];
            let result = ppc_get_best_control_rect(memory, control, out_rect, out_baseline_offset);
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SetControlVisibility => {
            let control = cpu.gpr[3];
            let visible = cpu.gpr[4] != 0;
            let do_draw = cpu.gpr[5] != 0;
            let result = ppc_set_control_visibility(
                memory,
                handles,
                controls,
                gworlds,
                vfs_resources,
                current_resource_refnum,
                control,
                visible,
                do_draw,
            );
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SetControlColorProc => {
            let control = cpu.gpr[3];
            let proc = cpu.gpr[4];
            let result = if control != 0 {
                if let Some(record) = controls.iter_mut().find(|r| r.handle == control) {
                    record.color_proc = proc;
                } else {
                    controls.push(PpcControlRecord {
                        handle: control,
                        color_proc: proc,
                        ..Default::default()
                    });
                }
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetControlColorProc => {
            let control = cpu.gpr[3];
            let out_proc = cpu.gpr[4];
            let result = if control != 0 {
                let proc = controls
                    .iter()
                    .find(|r| r.handle == control)
                    .map_or(0, |r| r.color_proc);
                if out_proc != 0 {
                    let _ = memory.write_u32_be(out_proc, proc);
                }
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::DrawControlInCurrentPort => {
            let control = cpu.gpr[3];
            let _ = ppc_draw_control(
                memory,
                handles,
                controls,
                gworlds,
                vfs_resources,
                current_resource_refnum,
                control,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcLegacyControlOperation::SetUpControlBackground => {
            let control = cpu.gpr[3];
            let result = if control != 0
                && (ppc_control_ptr(memory, control).is_some()
                    || controls.iter().any(|r| r.handle == control))
            {
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetControlOwner => {
            let control = cpu.gpr[3];
            let owner = ppc_control_ptr(memory, control)
                .and_then(|ptr| memory.read_u32_be(ptr.wrapping_add(PPC_CONTROL_OWNER_OFFSET)))
                .unwrap_or(0);
            Some(PpcImportAction::Return(owner))
        }
        PpcLegacyControlOperation::GetControlPopupMenuId => {
            // Controls.h: GetControlPopupMenuID(ControlHandle) returns the
            // pop-up menu's ID; other controls have no pop-up menu.
            let id = controls
                .iter()
                .find(|record| {
                    record.handle == cpu.gpr[3]
                        && crate::control_manager::is_popup_button_proc(record.proc_id)
                })
                .map_or(0, |record| record.popup_menu_id);
            Some(PpcImportAction::Return(id as i32 as u32))
        }
        PpcLegacyControlOperation::GetControlRegion => {
            let control = cpu.gpr[3];
            let part = cpu.gpr[4] as u16 as i16;
            let tag = cpu.gpr[5];
            let out_rgn = cpu.gpr[6];
            let result = ppc_get_control_region(memory, control, part, tag, out_rgn);
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SetControlID => {
            let control = cpu.gpr[3];
            let in_id = cpu.gpr[4];
            let result = if control != 0 && in_id != 0 {
                let signature = memory.read_u32_be(in_id).unwrap_or(0);
                let id = memory.read_u32_be(in_id.wrapping_add(4)).unwrap_or(0) as i32;
                if let Some(record) = controls.iter_mut().find(|r| r.handle == control) {
                    record.control_id = (signature, id);
                } else {
                    controls.push(PpcControlRecord {
                        handle: control,
                        control_id: (signature, id),
                        ..Default::default()
                    });
                }
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetControlID => {
            let control = cpu.gpr[3];
            let out_id = cpu.gpr[4];
            let result = if control != 0 && out_id != 0 {
                let (signature, id) = controls
                    .iter()
                    .find(|r| r.handle == control)
                    .map_or((0, 0), |r| r.control_id);
                let _ = memory.write_u32_be(out_id, signature);
                let _ = memory.write_u32_be(out_id.wrapping_add(4), id as u32);
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SetControlCommandID => {
            let control = cpu.gpr[3];
            let command_id = cpu.gpr[4];
            let result = if control != 0 {
                if let Some(record) = controls.iter_mut().find(|r| r.handle == control) {
                    record.command_id = command_id;
                } else {
                    controls.push(PpcControlRecord {
                        handle: control,
                        command_id,
                        ..Default::default()
                    });
                }
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetControlCommandID => {
            let control = cpu.gpr[3];
            let out_command_id = cpu.gpr[4];
            let result = if control != 0 {
                let command_id = controls
                    .iter()
                    .find(|r| r.handle == control)
                    .map_or(0, |r| r.command_id);
                if out_command_id != 0 {
                    let _ = memory.write_u32_be(out_command_id, command_id);
                }
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SetKeyboardFocus => {
            let window = cpu.gpr[3];
            let control = cpu.gpr[4];
            let _part = cpu.gpr[5] as u16 as i16;
            let result = ppc_set_keyboard_focus(memory, controls, window, control);
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetKeyboardFocus => {
            let window = cpu.gpr[3];
            let out_control = cpu.gpr[4];
            let result = if window != 0 {
                let window_controls = ppc_window_control_handles(memory, window);
                let focused = controls
                    .iter()
                    .find(|r| window_controls.contains(&r.handle) && r.has_focus)
                    .map_or(0, |r| r.handle);
                if out_control != 0 {
                    let _ = memory.write_u32_be(out_control, focused);
                }
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::AdvanceKeyboardFocus
        | PpcLegacyControlOperation::ReverseKeyboardFocus => {
            let window = cpu.gpr[3];
            let advance = operation == PpcLegacyControlOperation::AdvanceKeyboardFocus;
            let result = ppc_cycle_keyboard_focus(memory, controls, window, advance);
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::ClearKeyboardFocus => {
            let window = cpu.gpr[3];
            let result = ppc_set_keyboard_focus(memory, controls, window, 0);
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetControlByID => {
            let window = cpu.gpr[3];
            let in_id = cpu.gpr[4];
            let out_control = cpu.gpr[5];
            let result = if window != 0 && in_id != 0 && out_control != 0 {
                let signature = memory.read_u32_be(in_id).unwrap_or(0);
                let id = memory.read_u32_be(in_id.wrapping_add(4)).unwrap_or(0) as i32;
                let window_controls = ppc_window_control_handles(memory, window);
                let found = window_controls.into_iter().find(|&h| {
                    controls
                        .iter()
                        .find(|r| r.handle == h)
                        .is_some_and(|r| r.control_id == (signature, id))
                });
                if let Some(h) = found {
                    let _ = memory.write_u32_be(out_control, h);
                    PPC_NO_ERR
                } else {
                    -30580
                }
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::FindControlUnderMouse => {
            let v = (cpu.gpr[3] >> 16) as u16 as i16;
            let h = cpu.gpr[3] as u16 as i16;
            let window = cpu.gpr[4];
            let out_part = cpu.gpr[5];
            let (handle, part) =
                ppc_find_control_at_point(memory, controls, window, v, h).unwrap_or((0, 0));
            if out_part != 0 {
                let _ = memory.write_u16_be(out_part, part as u16);
            }
            Some(PpcImportAction::Return(handle))
        }
        PpcLegacyControlOperation::HandleControlClick => {
            let control_handle = cpu.gpr[3];
            let v = (cpu.gpr[4] >> 16) as u16 as i16;
            let h = cpu.gpr[4] as u16 as i16;
            let part = ppc_control_part_at_point(memory, controls, control_handle, v, h).unwrap_or(0);
            Some(PpcImportAction::Return(ppc_i16_result(part)))
        }
        PpcLegacyControlOperation::HandleControlKey => {
            let control_handle = cpu.gpr[3];
            let part = if control_handle != 0 && ppc_control_enabled(memory, control_handle) {
                1i16
            } else {
                0i16
            };
            Some(PpcImportAction::Return(ppc_i16_result(part)))
        }
        PpcLegacyControlOperation::GetControlClickActivation => {
            let control_handle = cpu.gpr[3];
            let out_result = cpu.gpr[6];
            let result = if control_handle != 0 && out_result != 0 {
                let is_active = ppc_control_enabled(memory, control_handle);
                let activation = if is_active { 1u32 } else { 2u32 };
                let _ = memory.write_u32_be(out_result, activation);
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetControlKind => {
            let control_handle = cpu.gpr[3];
            let out_kind = cpu.gpr[4];
            let result = if control_handle != 0 && out_kind != 0 {
                let proc_id = controls
                    .iter()
                    .find(|r| r.handle == control_handle)
                    .map_or(0i16, |r| r.proc_id);
                let _ = memory.write_u32_be(out_kind, u32::from_be_bytes(*b"appl"));
                let _ = memory.write_u32_be(out_kind.wrapping_add(4), proc_id as u16 as u32);
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SetControlFocusPart => {
            let control_handle = cpu.gpr[3];
            let in_part = cpu.gpr[4] as i16;
            let result = if control_handle != 0 {
                if let Some(record) = controls.iter_mut().find(|r| r.handle == control_handle) {
                    record.focus_part = in_part;
                    record.has_focus = in_part != 0;
                } else {
                    controls.push(PpcControlRecord {
                        handle: control_handle,
                        focus_part: in_part,
                        has_focus: in_part != 0,
                        ..Default::default()
                    });
                }
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::GetControlFocusPart => {
            let control_handle = cpu.gpr[3];
            let out_part = cpu.gpr[4];
            let result = if control_handle != 0 && out_part != 0 {
                let part = controls
                    .iter()
                    .find(|r| r.handle == control_handle)
                    .map_or(0i16, |r| r.focus_part);
                let _ = memory.write_u16_be(out_part, part as u16);
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SendControlMessage => {
            Some(PpcImportAction::Return(0))
        }
        PpcLegacyControlOperation::ScrollControlValues => {
            let control_handle = cpu.gpr[3];
            let delta_x = cpu.gpr[4] as i16;
            let delta_y = cpu.gpr[5] as i16;
            let result = if control_handle != 0 {
                if let Some(control) = memory.read_u32_be(control_handle).filter(|&c| c != 0) {
                    let current_val = memory
                        .read_u16_be(control.wrapping_add(PPC_CONTROL_VALUE_OFFSET))
                        .unwrap_or(0) as i16;
                    let delta = if delta_y != 0 { delta_y } else { delta_x };
                    let new_val = current_val.saturating_add(delta);
                    let _ = memory.write_u16_be(
                        control.wrapping_add(PPC_CONTROL_VALUE_OFFSET),
                        new_val as u16,
                    );
                    ppc_clamp_control_value(memory, control);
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
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::IsControlDragTrackingEnabled => {
            let control_handle = cpu.gpr[3];
            let out_tracks = cpu.gpr[4];
            let result = if control_handle != 0 && out_tracks != 0 {
                let tracks = controls
                    .iter()
                    .find(|r| r.handle == control_handle)
                    .is_some_and(|r| r.drag_tracking_enabled);
                let _ = memory.write_u8(out_tracks, if tracks { 1 } else { 0 });
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcLegacyControlOperation::SetControlDragTrackingEnabled => {
            let control_handle = cpu.gpr[3];
            let tracks = cpu.gpr[4] != 0;
            let result = if control_handle != 0 {
                if let Some(record) = controls.iter_mut().find(|r| r.handle == control_handle) {
                    record.drag_tracking_enabled = tracks;
                } else {
                    controls.push(PpcControlRecord {
                        handle: control_handle,
                        drag_tracking_enabled: tracks,
                        ..Default::default()
                    });
                }
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_new_control_values(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &mut Vec<PpcControlRecord>,
    owner: u32,
    bounds_ptr: u32,
    title_ptr: u32,
    visible: bool,
    value: i16,
    min: i16,
    max: i16,
    proc_id: i16,
    ref_con: u32,
) -> u32 {
    let Some(bounds) = ppc_read_rect(memory, bounds_ptr) else {
        *last_mem_error = PPC_PARAM_ERR;
        return 0;
    };
    let title = ppc_read_pstring_bytes(memory, title_ptr).unwrap_or_default();
    ppc_new_control_record_values(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        controls,
        owner,
        bounds,
        &title,
        visible,
        value,
        min,
        max,
        proc_id,
        ref_con,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_new_control_record_values(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &mut Vec<PpcControlRecord>,
    owner: u32,
    bounds: (i16, i16, i16, i16),
    title: &[u8],
    visible: bool,
    value: i16,
    min: i16,
    max: i16,
    proc_id: i16,
    ref_con: u32,
) -> u32 {
    if owner == 0
        || memory
            .read_u32_be(owner.wrapping_add(PPC_CWINDOW_CONTROL_LIST_OFFSET))
            .is_none()
    {
        *last_mem_error = PPC_PARAM_ERR;
        return 0;
    }
    let handle = ppc_allocator_view_allocate_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        PPC_CONTROL_RECORD_SIZE,
        true,
    );
    let Some(control) = ppc_control_ptr(memory, handle) else {
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    };
    let old_head = memory
        .read_u32_be(owner.wrapping_add(PPC_CWINDOW_CONTROL_LIST_OFFSET))
        .unwrap_or(0);
    let popup = crate::control_manager::is_popup_button_proc(proc_id);
    let popup_data = if popup {
        // Inside Macintosh VI (1991), pp. 3-18--3-19: the pop-up CDEF
        // publishes a handle to popupPrivateData through contrlData.
        let data_handle = ppc_allocator_view_allocate_handle(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            8,
            true,
        );
        let Some(data) = ppc_control_ptr(memory, data_handle) else {
            *last_mem_error = PPC_MEM_FULL_ERR;
            return 0;
        };
        let menu_list = ppc_current_menu_list(memory);
        let menu = ppc_get_menu_handle(memory, menu_list, min);
        let _ = memory.write_u32_be(data, menu);
        let _ = memory.write_u16_be(data + 4, min as u16);
        // The CDEF keeps the creation value (title justification in the low
        // byte, title style in the high byte) in mPrivate; contrlValue is
        // free for the selected item (Inside Macintosh VI, pp. 3-17--3-18).
        let _ = memory.write_u16_be(data + 6, value as u16);
        data_handle
    } else {
        0
    };
    // NewControl stores the initial value, minimum and maximum exactly as
    // given; only SetControlValue and friends pin to the range (boot3
    // ControlMgr.a NewControl "init value"). Control definitions may keep
    // private data there: Blizzard's icon-button CDEF reads its icon ID from
    // contrlValue of a CNTL whose minimum and maximum are both zero.
    let wrote = memory
        .write_u32_be(control.wrapping_add(PPC_CONTROL_NEXT_OFFSET), old_head)
        .is_some()
        && memory
            .write_u32_be(control.wrapping_add(PPC_CONTROL_OWNER_OFFSET), owner)
            .is_some()
        && ppc_write_rect(
            memory,
            control + PPC_CONTROL_RECT_OFFSET,
            bounds.0,
            bounds.1,
            bounds.2,
            bounds.3,
        )
        .is_some()
        && memory
            .write_u8(
                control.wrapping_add(PPC_CONTROL_VISIBLE_OFFSET),
                if visible { 0xff } else { 0 },
            )
            .is_some()
        && memory
            .write_u8(control.wrapping_add(PPC_CONTROL_HILITE_OFFSET), 0)
            .is_some()
        && memory
            .write_u16_be(
                control.wrapping_add(PPC_CONTROL_VALUE_OFFSET),
                value as u16,
            )
            .is_some()
        && memory
            .write_u16_be(control.wrapping_add(PPC_CONTROL_MIN_OFFSET), min as u16)
            .is_some()
        && memory
            .write_u16_be(control.wrapping_add(PPC_CONTROL_MAX_OFFSET), max as u16)
            .is_some()
        && memory
            .write_u32_be(control.wrapping_add(PPC_CONTROL_DATA_OFFSET), popup_data)
            .is_some()
        && memory
            .write_u32_be(control.wrapping_add(PPC_CONTROL_REF_CON_OFFSET), ref_con)
            .is_some()
        && ppc_write_pstring_bytes(
            memory,
            control.wrapping_add(PPC_CONTROL_TITLE_OFFSET),
            title,
        )
        && memory
            .write_u32_be(owner.wrapping_add(PPC_CWINDOW_CONTROL_LIST_OFFSET), handle)
            .is_some();
    if !wrote {
        *last_mem_error = PPC_PARAM_ERR;
        return 0;
    }
    // Macintosh Toolbox Essentials (1992), pp. 5-79--5-80.
    let _ = memory.write_u32_be(control + 32, if popup { u32::MAX } else { 0 });
    controls.retain(|record| record.handle != handle);
    controls.push(PpcControlRecord {
        handle,
        pointer: control,
        proc_id,
        popup_menu_id: if popup { min } else { 0 },
        popup_title_width: popup.then_some(max),
        active: true,
        font_style: None,
        is_root: false,
        parent: 0,
        sub_controls: Vec::new(),
        properties: Vec::new(),
        color_proc: 0,
        control_id: (0, 0),
        command_id: 0,
        has_focus: false,
        focus_part: 0,
        drag_tracking_enabled: false,
        native_definition_pending_init: true,
        native_definition_draws: Default::default(),
        tab_titles: Vec::new(),
    });
    *last_mem_error = PPC_NO_ERR;
    handle
}

// GetNewControl converts popup creation parameters into the live item range.
// The resource value is title style, not the selected item; menu ID and title
// width are retained in PpcControlRecord. Macintosh Toolbox Essentials (1992),
// Creating Pop-Up Menus, pp. 5-25--5-27.
pub(super) fn ppc_initialize_popup_control(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &[PpcControlRecord],
    resources: &mut [PpcVfsResourceRecord],
    current_resource_refnum: i16,
    last_resource_error: &mut i16,
    handle: u32,
) {
    let Some(record) = controls.iter().find(|record| {
        record.handle == handle && crate::control_manager::is_popup_button_proc(record.proc_id)
    }) else {
        return;
    };
    let Some(control) = ppc_control_ptr(memory, handle) else {
        return;
    };
    let menu_list = ppc_current_menu_list(memory);
    let mut menu = ppc_get_menu_handle(memory, menu_list, record.popup_menu_id);
    if menu == 0 {
        if let Some(index) = ppc_vfs_resource_index(
            resources,
            current_resource_refnum,
            u32::from_be_bytes(*b"MENU"),
            record.popup_menu_id,
            false,
        ) {
            menu = ppc_materialize_vfs_resource_handle(
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                resources,
                index,
                true,
                last_resource_error,
            );
            // The pop-up CDEF keeps its menu in the hierarchical portion of the menu list.
            if menu != 0 {
                let mut allocator = PpcProcessAllocatorView {
                    memory_manager: process_memory_manager,
                };
                let _ = ppc_insert_menu_with_allocator(
                    Some(&mut allocator),
                    None,
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    menu,
                    -1,
                );
            }
        }
    }
    if let Some(data_handle) = memory.read_u32_be(control + PPC_CONTROL_DATA_OFFSET) {
        if let Some(data) = ppc_control_ptr(memory, data_handle) {
            let _ = memory.write_u32_be(data, menu);
        }
    }
    let count = if menu != 0 {
        usize::from(ppc_count_menu_items(memory, menu))
    } else {
        ppc_vfs_resource_index(
            resources,
            current_resource_refnum,
            u32::from_be_bytes(*b"MENU"),
            record.popup_menu_id,
            false,
        )
        .and_then(|index| ppc_decode_menu_items(&resources[index].data))
        .map_or(0, |(_, _, items)| items.len())
    };
    let count = count.min(i16::MAX as usize) as u16;
    let _ = memory.write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, u16::from(count != 0));
    let _ = memory.write_u16_be(control + PPC_CONTROL_MIN_OFFSET, 1);
    let _ = memory.write_u16_be(control + PPC_CONTROL_MAX_OFFSET, count);
}

/// Appearance tab controls take the ID of their 'tab#' resource in the
/// initial value; the CDEF reads the tab titles from it, then selects the
/// first tab and ranges the value over the tabs. Mac OS 8 Control Manager
/// Reference (1998), "Tab Controls" and "The Tab Information Resource".
pub(super) fn ppc_initialize_tab_control(
    memory: &mut PpcSectionMem,
    controls: &mut [PpcControlRecord],
    resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    handle: u32,
) {
    let Some(record) = controls.iter_mut().find(|record| {
        record.handle == handle && crate::control_manager::is_north_tab_control(record.proc_id)
    }) else {
        return;
    };
    let Some(control) = ppc_control_ptr(memory, handle) else {
        return;
    };
    let Some(resource_id) = memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET) else {
        return;
    };
    let Some(titles) = ppc_vfs_resource_index(
        resources,
        current_resource_refnum,
        u32::from_be_bytes(*b"tab#"),
        resource_id as i16,
        false,
    )
    .and_then(|index| crate::control_manager::decode_tab_titles(&resources[index].data)) else {
        return;
    };
    let count = titles.len().min(i16::MAX as usize) as u16;
    record.tab_titles = titles;
    let _ = memory.write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, u16::from(count != 0));
    let _ = memory.write_u16_be(control + PPC_CONTROL_MIN_OFFSET, 1);
    let _ = memory.write_u16_be(control + PPC_CONTROL_MAX_OFFSET, count);
}

/// Title style and tab rectangles of a north tab control.
fn ppc_tab_control_layout(
    record: &PpcControlRecord,
    bounds: (i16, i16, i16, i16),
) -> (PpcControlTitleStyle, Vec<(i16, i16, i16, i16)>) {
    let mut style = ppc_control_title_style(record.proc_id, record.font_style.as_ref());
    if record.proc_id == 129 && record.font_style.is_none() {
        // kControlTabSmallProc titles use the small system font.
        style.font = 3; // Geneva
        style.size = 10;
    }
    let widths: Vec<i16> = record
        .tab_titles
        .iter()
        .map(|title| ppc_text_width_bytes(style.font, style.size, style.face, title))
        .collect();
    let rects = crate::control_manager::tab_control_tab_rects(bounds, record.proc_id, &widths);
    (style, rects)
}

fn ppc_materialize_control_resource_parameters(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    bytes: &[u8],
) -> Option<(u32, u32)> {
    if bytes.len() < 23 {
        return None;
    }
    let title_len = usize::from(bytes[22]).min(bytes.len().saturating_sub(23));
    let scratch = ppc_allocator_view_reserve_bytes(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        u32::try_from(8 + 1 + title_len).ok()?,
        true,
    );
    if scratch == 0 {
        return None;
    }
    memory.write_bytes(scratch, &bytes[..8])?;
    memory.write_u8(scratch + 8, title_len as u8)?;
    memory.write_bytes(scratch + 9, &bytes[23..23 + title_len])?;
    Some((scratch, scratch + 8))
}

pub(super) fn ppc_control_ptr(memory: &mut PpcSectionMem, handle: u32) -> Option<u32> {
    (handle != 0)
        .then(|| memory.read_u32_be(handle))
        .flatten()
        .filter(|control| *control != 0)
}

pub(super) fn ppc_window_control_handles(memory: &mut PpcSectionMem, owner: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut handle = memory
        .read_u32_be(owner.wrapping_add(PPC_CWINDOW_CONTROL_LIST_OFFSET))
        .unwrap_or(0);
    while handle != 0 && out.len() < 4096 && !out.contains(&handle) {
        out.push(handle);
        handle = ppc_control_ptr(memory, handle)
            .and_then(|control| memory.read_u32_be(control.wrapping_add(PPC_CONTROL_NEXT_OFFSET)))
            .unwrap_or(0);
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_dispose_control(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    legacy_free_handle_blocks: Option<&mut Vec<PpcHandleRecord>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    controls: &mut Vec<PpcControlRecord>,
    handle: u32,
) {
    let Some(control) = ppc_control_ptr(memory, handle) else {
        return;
    };
    let owner = memory
        .read_u32_be(control.wrapping_add(PPC_CONTROL_OWNER_OFFSET))
        .unwrap_or(0);
    let next = memory
        .read_u32_be(control.wrapping_add(PPC_CONTROL_NEXT_OFFSET))
        .unwrap_or(0);
    let head_addr = owner.wrapping_add(PPC_CWINDOW_CONTROL_LIST_OFFSET);
    let head = memory.read_u32_be(head_addr).unwrap_or(0);
    if head == handle {
        let _ = memory.write_u32_be(head_addr, next);
    } else {
        for candidate in ppc_window_control_handles(memory, owner) {
            let Some(candidate_ptr) = ppc_control_ptr(memory, candidate) else {
                continue;
            };
            if memory.read_u32_be(candidate_ptr.wrapping_add(PPC_CONTROL_NEXT_OFFSET))
                == Some(handle)
            {
                let _ =
                    memory.write_u32_be(candidate_ptr.wrapping_add(PPC_CONTROL_NEXT_OFFSET), next);
                break;
            }
        }
    }
    if let Some(allocator) = allocator {
        let _ = allocator.dispose_handle(
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            handle,
        );
    } else if let Some(free_handle_blocks) = legacy_free_handle_blocks {
        if let Some(index) = handles.iter().position(|record| record.handle == handle) {
            let record = handles.remove(index);
            let _ = memory.write_u32_be(handle, 0);
            free_handle_blocks.push(record);
        }
    }
    let parent = controls.iter().find(|r| r.handle == handle).map_or(0, |r| r.parent);
    if parent != 0 {
        if let Some(parent_rec) = controls.iter_mut().find(|r| r.handle == parent) {
            parent_rec.sub_controls.retain(|h| *h != handle);
        }
    }
    for record in controls.iter_mut() {
        if record.parent == handle {
            record.parent = 0;
        }
        record.sub_controls.retain(|h| *h != handle);
    }
    controls.retain(|record| record.handle != handle);
}

pub(super) const PPC_ERR_NO_ROOT_CONTROL: i16 = -30586;
pub(super) const PPC_ERR_ROOT_ALREADY_EXISTS: i16 = -30587;
pub(super) const PPC_ERR_CONTROL_IS_NOT_EMBEDDER: i16 = -30590;
pub(super) const PPC_ERR_CONTROL_IS_NOT_SUB_CONTROL: i16 = -30592;
pub(super) const PPC_ERR_CANT_EMBED_INTO_SELF: i16 = -30594;
pub(super) const PPC_CONTROL_PROPERTY_NOT_FOUND_ERR: i16 = -5604;

pub(super) fn ppc_window_root_control(
    memory: &mut PpcSectionMem,
    controls: &[PpcControlRecord],
    window: u32,
) -> Option<u32> {
    if window == 0 {
        return None;
    }
    for record in controls {
        if record.is_root {
            let ptr = if record.pointer != 0 {
                Some(record.pointer)
            } else {
                ppc_control_ptr(memory, record.handle)
            };
            if let Some(ptr) = ptr {
                let owner = memory
                    .read_u32_be(ptr.wrapping_add(PPC_CONTROL_OWNER_OFFSET))
                    .unwrap_or(0);
                if owner == window {
                    return Some(record.handle);
                }
            }
        }
    }
    None
}

pub(super) fn ppc_embed_control(
    controls: &mut Vec<PpcControlRecord>,
    control: u32,
    container: u32,
) -> i16 {
    if control == 0 {
        return PPC_PARAM_ERR;
    }
    if control == container {
        return PPC_ERR_CANT_EMBED_INTO_SELF;
    }
    let mut curr = container;
    while curr != 0 {
        if curr == control {
            return PPC_ERR_CANT_EMBED_INTO_SELF;
        }
        curr = controls
            .iter()
            .find(|r| r.handle == curr)
            .map_or(0, |r| r.parent);
    }

    let old_parent = controls
        .iter()
        .find(|r| r.handle == control)
        .map_or(0, |r| r.parent);
    if old_parent != 0 {
        if let Some(old_rec) = controls.iter_mut().find(|r| r.handle == old_parent) {
            old_rec.sub_controls.retain(|h| *h != control);
        }
    }

    if let Some(rec) = controls.iter_mut().find(|r| r.handle == control) {
        rec.parent = container;
    } else {
        controls.push(PpcControlRecord {
            handle: control,
            parent: container,
            ..Default::default()
        });
    }

    if container != 0 {
        if let Some(container_rec) = controls.iter_mut().find(|r| r.handle == container) {
            if !container_rec.sub_controls.contains(&control) {
                container_rec.sub_controls.push(control);
            }
        } else {
            controls.push(PpcControlRecord {
                handle: container,
                sub_controls: vec![control],
                ..Default::default()
            });
        }
    }
    PPC_NO_ERR
}

pub(super) fn ppc_control_parent(controls: &[PpcControlRecord], control: u32) -> u32 {
    controls
        .iter()
        .find(|r| r.handle == control)
        .map_or(0, |r| r.parent)
}

pub(super) fn ppc_count_sub_controls(controls: &[PpcControlRecord], control: u32) -> u16 {
    controls
        .iter()
        .find(|r| r.handle == control)
        .map_or(0, |r| r.sub_controls.len() as u16)
}

pub(super) fn ppc_indexed_sub_control(
    controls: &[PpcControlRecord],
    control: u32,
    index: u16,
) -> Option<u32> {
    if index == 0 {
        return None;
    }
    controls
        .iter()
        .find(|r| r.handle == control)
        .and_then(|r| r.sub_controls.get((index - 1) as usize).copied())
}

pub(super) fn ppc_set_control_property(
    controls: &mut Vec<PpcControlRecord>,
    control: u32,
    creator: u32,
    tag: u32,
    attributes: u32,
    data: Vec<u8>,
) {
    if control == 0 {
        return;
    }
    let record = if let Some(rec) = controls.iter_mut().find(|r| r.handle == control) {
        rec
    } else {
        controls.push(PpcControlRecord {
            handle: control,
            ..Default::default()
        });
        controls.last_mut().unwrap()
    };

    if let Some(prop) = record
        .properties
        .iter_mut()
        .find(|p| p.creator == creator && p.tag == tag)
    {
        prop.attributes = attributes;
        prop.data = data;
    } else {
        record.properties.push(ProcessControlProperty {
            creator,
            tag,
            attributes,
            data,
        });
    }
}

pub(super) fn ppc_get_control_property(
    controls: &[PpcControlRecord],
    control: u32,
    creator: u32,
    tag: u32,
) -> Option<&ProcessControlProperty> {
    controls
        .iter()
        .find(|r| r.handle == control)
        .and_then(|r| r.properties.iter().find(|p| p.creator == creator && p.tag == tag))
}

pub(super) fn ppc_remove_control_property(
    controls: &mut Vec<PpcControlRecord>,
    control: u32,
    creator: u32,
    tag: u32,
) -> bool {
    if let Some(record) = controls.iter_mut().find(|r| r.handle == control) {
        let before = record.properties.len();
        record.properties.retain(|p| !(p.creator == creator && p.tag == tag));
        record.properties.len() < before
    } else {
        false
    }
}

pub(super) fn ppc_change_control_property_attributes(
    controls: &mut Vec<PpcControlRecord>,
    control: u32,
    creator: u32,
    tag: u32,
    to_set: u32,
    to_clear: u32,
) -> i16 {
    if let Some(record) = controls.iter_mut().find(|r| r.handle == control) {
        if let Some(prop) = record
            .properties
            .iter_mut()
            .find(|p| p.creator == creator && p.tag == tag)
        {
            prop.attributes = (prop.attributes | to_set) & !to_clear;
            return PPC_NO_ERR;
        }
    }
    PPC_CONTROL_PROPERTY_NOT_FOUND_ERR
}

pub(super) fn ppc_control_visible(memory: &mut PpcSectionMem, handle: u32) -> bool {
    ppc_control_ptr(memory, handle)
        .and_then(|ptr| memory.read_u8(ptr.wrapping_add(PPC_CONTROL_VISIBLE_OFFSET)))
        .is_some_and(|vis| vis != 0)
}

pub(super) fn ppc_control_enabled(memory: &mut PpcSectionMem, handle: u32) -> bool {
    ppc_control_ptr(memory, handle)
        .and_then(|ptr| memory.read_u8(ptr.wrapping_add(PPC_CONTROL_HILITE_OFFSET)))
        .is_some_and(|hilite| hilite != 255)
}

pub(super) fn ppc_control_hilited(memory: &mut PpcSectionMem, handle: u32) -> bool {
    ppc_control_ptr(memory, handle)
        .and_then(|ptr| memory.read_u8(ptr.wrapping_add(PPC_CONTROL_HILITE_OFFSET)))
        .is_some_and(|hilite| hilite > 0 && hilite < 255)
}

pub(super) fn ppc_control_hilite_code(memory: &mut PpcSectionMem, handle: u32) -> u8 {
    ppc_control_ptr(memory, handle)
        .and_then(|ptr| memory.read_u8(ptr.wrapping_add(PPC_CONTROL_HILITE_OFFSET)))
        .unwrap_or(0)
}

pub(super) fn ppc_is_valid_control_handle(
    memory: &mut PpcSectionMem,
    controls: &[PpcControlRecord],
    handle: u32,
) -> bool {
    handle != 0
        && controls.iter().any(|r| r.handle == handle)
        && ppc_control_ptr(memory, handle).is_some()
}

pub(super) fn ppc_get_control_bounds(
    memory: &mut PpcSectionMem,
    handle: u32,
    out_rect: u32,
) -> i16 {
    let Some(control_ptr) = ppc_control_ptr(memory, handle) else {
        return PPC_PARAM_ERR;
    };
    if out_rect == 0 {
        return PPC_PARAM_ERR;
    }
    let Some(bytes) = ppc_memory_read_bytes(memory, control_ptr.wrapping_add(PPC_CONTROL_RECT_OFFSET), 8) else {
        return PPC_PARAM_ERR;
    };
    if memory.write_bytes(out_rect, &bytes).is_none() {
        return PPC_PARAM_ERR;
    }
    PPC_NO_ERR
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_set_control_bounds(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &mut [PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    handle: u32,
    in_rect: u32,
) -> i16 {
    let Some(control_ptr) = ppc_control_ptr(memory, handle) else {
        return PPC_PARAM_ERR;
    };
    if in_rect == 0 {
        return PPC_PARAM_ERR;
    }
    let Some(bytes) = ppc_memory_read_bytes(memory, in_rect, 8) else {
        return PPC_PARAM_ERR;
    };
    if memory.write_bytes(control_ptr.wrapping_add(PPC_CONTROL_RECT_OFFSET), &bytes).is_none() {
        return PPC_PARAM_ERR;
    }
    if ppc_control_visible(memory, handle) {
        let _ = ppc_draw_control(
            memory,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            handle,
        );
    }
    PPC_NO_ERR
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_set_control_enabled(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &mut [PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    handle: u32,
    enabled: bool,
) -> i16 {
    let Some(control_ptr) = ppc_control_ptr(memory, handle) else {
        return PPC_PARAM_ERR;
    };
    let current_hilite = memory
        .read_u8(control_ptr.wrapping_add(PPC_CONTROL_HILITE_OFFSET))
        .unwrap_or(0);
    let new_hilite = if enabled {
        if current_hilite == 255 {
            0
        } else {
            current_hilite
        }
    } else {
        255
    };
    if memory.write_u8(control_ptr.wrapping_add(PPC_CONTROL_HILITE_OFFSET), new_hilite).is_none() {
        return PPC_PARAM_ERR;
    }
    if ppc_control_visible(memory, handle) {
        let _ = ppc_draw_control(
            memory,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            handle,
        );
    }
    PPC_NO_ERR
}

/// Appearance Manager 1.0, ControlDefinitions.h: kControlStaticTextProc and
/// its kControlStaticTextTextTag ('text') data tag.
pub(super) const PPC_CONTROL_STATIC_TEXT_PROC: i16 = 288;
pub(super) const PPC_CONTROL_USER_PANE_PROC: i16 = 256;
pub(super) const PPC_CONTROL_STATIC_TEXT_TEXT_TAG: u32 = u32::from_be_bytes(*b"text");

/// A control's data for `tag`. A dialog statText item's control reports the
/// item's current text for kControlStaticTextTextTag, so text set through
/// SetDialogItemText (or the DITL) reads back as the control's text.
fn ppc_live_control_data(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    control: u32,
    part: i16,
    tag: u32,
) -> Option<Vec<u8>> {
    if tag == PPC_CONTROL_STATIC_TEXT_TEXT_TAG {
        if let Some(item_handle) =
            ppc_static_text_control_item_handle(memory, handles, controls, control)
        {
            return ppc_handle_bytes(memory, handles, item_handle);
        }
    }
    ppc_get_control_data(controls, control, part, tag).map(<[u8]>::to_vec)
}

/// The statText item handle behind a dialog's static text control: the
/// owner dialog's statText item whose rectangle the control occupies.
fn ppc_static_text_control_item_handle(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    control: u32,
) -> Option<u32> {
    controls
        .iter()
        .find(|record| record.handle == control)
        .filter(|record| record.proc_id == PPC_CONTROL_STATIC_TEXT_PROC)?;
    let control_ptr = ppc_control_ptr(memory, control)?;
    let owner = memory.read_u32_be(control_ptr + PPC_CONTROL_OWNER_OFFSET)?;
    let rect = ppc_read_rect(memory, control_ptr + PPC_CONTROL_RECT_OFFSET)?;
    super::dispatch_dialog::ppc_dialog_items_for_dialog(memory, handles, owner)?
        .into_iter()
        .find(|item| {
            item.item_type & 0x7f == crate::dialog_manager::DIALOG_ITEM_STATIC_TEXT
                && item.rect == rect
                && item.handle != 0
        })
        .map(|item| item.handle)
}

pub(super) fn ppc_set_control_data(
    controls: &mut Vec<PpcControlRecord>,
    control: u32,
    _part: i16,
    tag: u32,
    data: Vec<u8>,
) -> i16 {
    if control == 0 {
        return PPC_PARAM_ERR;
    }
    let record = if let Some(rec) = controls.iter_mut().find(|r| r.handle == control) {
        rec
    } else {
        controls.push(PpcControlRecord {
            handle: control,
            ..Default::default()
        });
        controls.last_mut().unwrap()
    };

    if let Some(prop) = record.properties.iter_mut().find(|p| p.tag == tag) {
        prop.data = data;
    } else {
        record.properties.push(ProcessControlProperty {
            creator: 0,
            tag,
            attributes: 0,
            data,
        });
    }
    PPC_NO_ERR
}

pub(super) fn ppc_get_control_data(
    controls: &[PpcControlRecord],
    control: u32,
    _part: i16,
    tag: u32,
) -> Option<&[u8]> {
    controls
        .iter()
        .find(|r| r.handle == control)
        .and_then(|r| {
            r.properties
                .iter()
                .find(|p| p.creator == 0 && p.tag == tag)
                .or_else(|| r.properties.iter().find(|p| p.tag == tag))
        })
        .map(|p| p.data.as_slice())
}

pub(super) fn ppc_get_best_control_rect(
    memory: &mut PpcSectionMem,
    control: u32,
    out_rect: u32,
    out_baseline_offset: u32,
) -> i16 {
    let Some(control_ptr) = ppc_control_ptr(memory, control) else {
        return PPC_PARAM_ERR;
    };
    if out_rect != 0 {
        let Some(bytes) = ppc_memory_read_bytes(
            memory,
            control_ptr.wrapping_add(PPC_CONTROL_RECT_OFFSET),
            8,
        ) else {
            return PPC_PARAM_ERR;
        };
        if memory.write_bytes(out_rect, &bytes).is_none() {
            return PPC_PARAM_ERR;
        }
    }
    if out_baseline_offset != 0 {
        if memory.write_u16_be(out_baseline_offset, 0).is_none() {
            return PPC_PARAM_ERR;
        }
    }
    PPC_NO_ERR
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_set_control_visibility(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &mut [PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    control: u32,
    visible: bool,
    do_draw: bool,
) -> i16 {
    let Some(control_ptr) = ppc_control_ptr(memory, control) else {
        return PPC_PARAM_ERR;
    };
    let _ = memory.write_u8(
        control_ptr.wrapping_add(PPC_CONTROL_VISIBLE_OFFSET),
        if visible { 0xff } else { 0 },
    );
    if visible && do_draw {
        let _ = ppc_draw_control(
            memory,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            control,
        );
    }
    PPC_NO_ERR
}

pub(super) fn ppc_get_control_region(
    memory: &mut PpcSectionMem,
    control: u32,
    _part: i16,
    _tag: u32,
    out_rgn: u32,
) -> i16 {
    let Some(control_ptr) = ppc_control_ptr(memory, control) else {
        return PPC_PARAM_ERR;
    };
    if out_rgn == 0 {
        return PPC_PARAM_ERR;
    }
    let Some((top, left, bottom, right)) =
        ppc_read_rect(memory, control_ptr.wrapping_add(PPC_CONTROL_RECT_OFFSET))
    else {
        return PPC_PARAM_ERR;
    };
    if ppc_write_rgn_bbox(memory, out_rgn, top, left, bottom, right).is_none() {
        return PPC_PARAM_ERR;
    }
    PPC_NO_ERR
}

pub(super) fn ppc_set_keyboard_focus(
    memory: &mut PpcSectionMem,
    controls: &mut [PpcControlRecord],
    window: u32,
    control: u32,
) -> i16 {
    if window == 0 {
        return PPC_PARAM_ERR;
    }
    let window_controls = ppc_window_control_handles(memory, window);
    for handle in &window_controls {
        if let Some(record) = controls.iter_mut().find(|r| r.handle == *handle) {
            record.has_focus = false;
        }
    }
    if control != 0 && control != u32::MAX {
        if let Some(record) = controls.iter_mut().find(|r| r.handle == control) {
            record.has_focus = true;
        }
    }
    PPC_NO_ERR
}

pub(super) fn ppc_cycle_keyboard_focus(
    memory: &mut PpcSectionMem,
    controls: &mut [PpcControlRecord],
    window: u32,
    advance: bool,
) -> i16 {
    if window == 0 {
        return PPC_PARAM_ERR;
    }
    let window_controls = ppc_window_control_handles(memory, window);
    if window_controls.is_empty() {
        return PPC_NO_ERR;
    }
    let current_index = window_controls.iter().position(|handle| {
        controls
            .iter()
            .any(|r| r.handle == *handle && r.has_focus)
    });
    let next_index = match current_index {
        Some(idx) => {
            if advance {
                (idx + 1) % window_controls.len()
            } else if idx == 0 {
                window_controls.len() - 1
            } else {
                idx - 1
            }
        }
        None => {
            if advance {
                0
            } else {
                window_controls.len() - 1
            }
        }
    };
    let next_handle = window_controls[next_index];
    ppc_set_keyboard_focus(memory, controls, window, next_handle)
}

pub(super) fn ppc_clamp_control_value(memory: &mut PpcSectionMem, control: u32) {
    let value = memory
        .read_u16_be(control.wrapping_add(PPC_CONTROL_VALUE_OFFSET))
        .unwrap_or(0) as i16;
    let min = memory
        .read_u16_be(control.wrapping_add(PPC_CONTROL_MIN_OFFSET))
        .unwrap_or(0) as i16;
    let max = memory
        .read_u16_be(control.wrapping_add(PPC_CONTROL_MAX_OFFSET))
        .unwrap_or(0) as i16;
    let _ = memory.write_u16_be(
        control.wrapping_add(PPC_CONTROL_VALUE_OFFSET),
        value.clamp(min.min(max), min.max(max)) as u16,
    );
}

// XOR a gray frame through the owner's clip and visible regions.
fn ppc_toggle_scroll_outline(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    owner: u32,
    (top, left, bottom, right): (i16, i16, i16, i16),
) {
    let rows = (top..bottom)
        .map(|y| {
            (left..right)
                .filter(|&x| y == top || y == bottom - 1 || x == left || x == right - 1)
                .filter(|&x| (x ^ y) & 1 == 0)
                .flat_map(|x| [x, x + 1])
                .collect()
        })
        .collect();
    ppc_invert_rows(memory, gworlds, owner, top, rows);
}

// Match the 16-pixel box and integer placement used by scrollbar_thumb_rect.
struct PpcScrollThumb {
    value: i32,
    offset: i32,
    size: i32,
    travel: i32,
    min: i32,
    range: i32,
}

impl PpcScrollThumb {
    fn dragged_value(&self, delta: i32) -> Option<i16> {
        if delta == 0 || self.travel == 0 {
            return None;
        }
        // Preserve the fractional starting position. Mapping the floored
        // display pixel back to a value can move a grabbed edge out from
        // under the pointer and turn a return drag into a page click.
        let position = self.offset + delta;
        let next = if position <= 0 {
            self.min
        } else if position >= self.travel {
            self.min + self.range
        } else {
            let change = (delta.abs() * self.range + self.travel / 2) / self.travel;
            (self.value + delta.signum() * change).clamp(self.min, self.min + self.range)
        };
        (next != self.value).then_some(next as i16)
    }
}

fn ppc_scroll_thumb(
    memory: &mut PpcSectionMem,
    control: u32,
    track: i32,
) -> Option<PpcScrollThumb> {
    let min = i32::from(memory.read_u16_be(control + PPC_CONTROL_MIN_OFFSET)? as i16);
    let max = i32::from(memory.read_u16_be(control + PPC_CONTROL_MAX_OFFSET)? as i16);
    let value = i32::from(memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)? as i16);
    let range = max - min;
    if range <= 0 || track <= 0 {
        return None;
    }
    let size = track.min(16);
    let travel = track - size;
    let offset = (value - min).clamp(0, range) * travel / range;
    Some(PpcScrollThumb { value, offset, size, travel, min, range })
}

/// How far a drag of a standard scroll bar's box has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PpcScrollBoxTracking {
    /// The button is still down.
    Held,
    /// The box was dropped and the control has its new value.
    Dropped,
    /// The button went up too far from the scroll bar.
    Cancelled,
}

/// Whether a point in the owner's local coordinates is on the scroll box of
/// a standard scroll bar.
pub(super) fn ppc_point_in_scroll_box(
    memory: &mut PpcSectionMem,
    controls: &[PpcControlRecord],
    handle: u32,
    (v, h): (i16, i16),
) -> bool {
    controls.iter().any(|record| {
        record.handle == handle
            && crate::control_manager::standard_control_kind(record.proc_id).0 == 16
    }) && ppc_control_part_at_point(memory, controls, handle, v, h) == Some(129)
}

/// One pass of dragging a standard scroll bar's box from the local point
/// `start`. The bar keeps its value and shows an outline until the button is
/// released (Macintosh Toolbox Essentials (1992), p. 5-79).
#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_track_scroll_box(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    scroll_outline: &mut Option<(i16, i16, i16, i16)>,
    handle: u32,
    (v, h): (i16, i16),
    input: PpcInputSnapshot,
) -> Option<PpcScrollBoxTracking> {
    let control = ppc_control_ptr(memory, handle)?;
    let owner = memory.read_u32_be(control + PPC_CONTROL_OWNER_OFFSET)?;
    let surface = ppc_live_quickdraw_surface(memory, gworlds, owner)?;
    let (start_h, start_v) = surface.local_point((i32::from(h), i32::from(v)));
    let dv = i32::from(input.mouse_v) - start_v;
    let dh = i32::from(input.mouse_h) - start_h;
    let rect = ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET)?;
    let (top, left, bottom, right) = rect;
    // Match the classic scroll box's 30-pixel drag tolerance.
    let inside = (i32::from(top) - 30..i32::from(bottom) + 30).contains(&(i32::from(v) + dv))
        && (i32::from(left) - 30..i32::from(right) + 30).contains(&(i32::from(h) + dh));
    let vertical = bottom.saturating_sub(top) > right.saturating_sub(left);
    let delta = if vertical { dv } else { dh };
    let length = if vertical {
        bottom.saturating_sub(top)
    } else {
        right.saturating_sub(left)
    };
    let thumb = ppc_scroll_thumb(memory, control, i32::from(length) - 32)?;
    // Preview the pixel displacement without quantizing it to
    // a value. Erase on exit, cancellation and before commit.
    let outline = (input.mouse_button && inside).then(|| {
        let offset = 16 + (thumb.offset + delta).clamp(0, thumb.travel);
        let size = thumb.size as i16;
        if vertical {
            let y = top + offset as i16;
            (y, left, y + size, right)
        } else {
            let x = left + offset as i16;
            (top, x, bottom, x + size)
        }
    });
    if outline != *scroll_outline {
        for bounds in [*scroll_outline, outline].into_iter().flatten() {
            ppc_toggle_scroll_outline(memory, gworlds, owner, bounds);
        }
        *scroll_outline = outline;
    }
    if input.mouse_button {
        return Some(PpcScrollBoxTracking::Held);
    }
    if !inside {
        return Some(PpcScrollBoxTracking::Cancelled);
    }
    if let Some(next) = thumb.dragged_value(delta) {
        memory.write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, next as u16)?;
        let _ = ppc_draw_control(
            memory,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            handle,
        );
    }
    Some(PpcScrollBoxTracking::Dropped)
}

pub(super) fn ppc_control_part_at_point(
    memory: &mut PpcSectionMem,
    controls: &[PpcControlRecord],
    handle: u32,
    v: i16,
    h: i16,
) -> Option<i16> {
    let control = ppc_control_ptr(memory, handle)?;
    if !controls
        .iter()
        .find(|record| record.handle == handle)
        .is_some_and(|record| record.active)
    {
        return None;
    }
    if memory.read_u8(control + PPC_CONTROL_VISIBLE_OFFSET)? == 0
        || memory.read_u8(control + PPC_CONTROL_HILITE_OFFSET)? >= 0xfe
    {
        return None;
    }
    let (top, left, bottom, right) = ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET)?;
    if v < top || v >= bottom || h < left || h >= right {
        return None;
    }
    let (proc_id, _) = crate::control_manager::standard_control_kind(
        controls
            .iter()
            .find(|record| record.handle == handle)
            .map_or(0, |record| record.proc_id),
    );
    match proc_id {
        0 => Some(10),
        1 | 2 => Some(11),
        16 => {
            let vertical = bottom.saturating_sub(top) >= right.saturating_sub(left);
            let axis_start = if vertical { top } else { left };
            let axis_end = if vertical { bottom } else { right };
            let coordinate = if vertical { v } else { h };
            let arrow = (axis_end - axis_start).clamp(1, 16);
            if coordinate < axis_start.saturating_add(arrow) {
                return Some(20);
            }
            if coordinate >= axis_end.saturating_sub(arrow) {
                return Some(21);
            }
            let track_start = axis_start.saturating_add(arrow);
            let track_end = axis_end.saturating_sub(arrow);
            let track = i32::from(track_end.saturating_sub(track_start));
            let thumb = ppc_scroll_thumb(memory, control, track)?;
            let position = i32::from(coordinate) - i32::from(track_start);
            if position < thumb.offset {
                Some(22)
            } else if position < thumb.offset + thumb.size {
                Some(129)
            } else {
                Some(23)
            }
        }
        // Appearance Manager group boxes are decoration and must not swallow
        // clicks intended for the controls they enclose. The checkbox- and
        // popup-title variants keep their title hit area interactive; every
        // other part reports kControlNoPart. Appearance Manager 1.0,
        // ControlDefinitions.h kControlGroupBoxTextTitleProc (160) through
        // kControlGroupBoxSecondaryPopupButtonProc (166). Unverified: the
        // Mac OS 8 Control Manager Reference does not say which part a group
        // box reports for a click in its body.
        // kControlStaticTextProc displays text only and has no parts.
        // Appearance Manager 1.0, ControlDefinitions.h.
        PPC_CONTROL_STATIC_TEXT_PROC => Some(0),
        // Appearance sliders: the whole control tracks the thumb
        // (kControlIndicatorPart).
        48..=63 => Some(129),
        // Tab controls report the 1-based tab under the point as the part
        // code; the content pane below the tabs has no part, so clicks
        // reach the controls embedded in it. Mac OS 8 Control Manager
        // Reference (1998), "Tab Controls".
        128 | 129 => {
            let record = controls.iter().find(|record| record.handle == handle)?;
            let (_, rects) = ppc_tab_control_layout(record, (top, left, bottom, right));
            Some(crate::control_manager::tab_control_part_at(&rects, v, h))
        }
        160..=166 => {
            let title_bottom = top.saturating_add(10);
            if matches!(proc_id, 161 | 162 | 165 | 166)
                && v < title_bottom
                && h >= left.saturating_add(8)
            {
                Some(10)
            } else {
                Some(0)
            }
        }
        _ => Some(10),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_track_scroll_control_value(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    handle: u32,
    v: i16,
    h: i16,
) -> Option<i16> {
    let proc_id = controls
        .iter()
        .find(|record| record.handle == handle)?
        .proc_id;
    if crate::control_manager::is_north_tab_control(proc_id) {
        // Clicking a tab selects it. Mac OS 8 Control Manager Reference
        // (1998), "Tab Controls": the value is the selected tab.
        let part = ppc_control_part_at_point(memory, controls, handle, v, h)?;
        let control = ppc_control_ptr(memory, handle)?;
        if part > 0 && memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)? != part as u16 {
            memory.write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, part as u16)?;
            let _ = ppc_draw_control(
                memory,
                handles,
                controls,
                gworlds,
                vfs_resources,
                current_resource_refnum,
                handle,
            );
        }
        return Some(part);
    }
    if proc_id != 16 && !(48..=63).contains(&proc_id) {
        return None;
    }
    let control = ppc_control_ptr(memory, handle)?;
    let (top, left, bottom, right) = ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET)?;
    if (48..=63).contains(&proc_id) {
        // A dragged thumb keeps tracking outside the control rectangle and
        // pins to the nearest end, so no hit test applies here.
        let part = 129;
        // Move the slider thumb to the point: centre the thumb on it and
        // map the thumb position back to a value.
        let min = memory.read_u16_be(control + PPC_CONTROL_MIN_OFFSET)? as i16;
        let max = memory.read_u16_be(control + PPC_CONTROL_MAX_OFFSET)? as i16;
        let value = memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)? as i16;
        let next = ppc_slider_value_at_point(proc_id, (top, left, bottom, right), min, max, v, h);
        if next != value {
            memory.write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, next as u16)?;
            let _ = ppc_draw_control(
                memory,
                handles,
                controls,
                gworlds,
                vfs_resources,
                current_resource_refnum,
                handle,
            );
        }
        return Some(part);
    }
    let part = ppc_control_part_at_point(memory, controls, handle, v, h)?;
    let vertical = bottom.saturating_sub(top) >= right.saturating_sub(left);
    let axis_start = if vertical { top } else { left };
    let axis_end = if vertical { bottom } else { right };
    let arrow = (axis_end - axis_start).clamp(1, 16);
    let track_start = axis_start.saturating_add(arrow);
    let track_end = axis_end.saturating_sub(arrow);
    let min = memory.read_u16_be(control + PPC_CONTROL_MIN_OFFSET)? as i16;
    let max = memory.read_u16_be(control + PPC_CONTROL_MAX_OFFSET)? as i16;
    let value = memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)? as i16;
    let page = (i32::from(track_end.saturating_sub(track_start)) / 16).max(1);
    let next = match part {
        20 => i32::from(value) - 1,
        21 => i32::from(value) + 1,
        22 => i32::from(value) - page,
        23 => i32::from(value) + page,
        // A dialog hit alone supplies no drag displacement.
        129 => i32::from(value),
        _ => return None,
    };
    let next = next.clamp(i32::from(min.min(max)), i32::from(min.max(max))) as i16;
    if next != value {
        memory.write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, next as u16)?;
        let _ = ppc_draw_control(
            memory,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            handle,
        );
    }
    Some(part)
}

pub(super) fn ppc_find_control_at_point(
    memory: &mut PpcSectionMem,
    controls: &[PpcControlRecord],
    owner: u32,
    v: i16,
    h: i16,
) -> Option<(u32, i16)> {
    ppc_window_control_handles(memory, owner)
        .into_iter()
        .find_map(|handle| {
            ppc_control_part_at_point(memory, controls, handle, v, h).map(|part| (handle, part))
        })
}

/// Vertical extent of a standard pop-up box inside its control rectangle.
///
/// The System 7 pop-up CDEF (PopupCDEF.c `ResizeControl`) ignores the
/// rectangle's height when sizing the box: it uses the menu item height plus
/// `popupSlopV` (3) and centres that box on the rectangle, so a short DITL
/// rectangle still gets a full-height box instead of clipping the item text.
pub(super) fn ppc_popup_box_vertical_bounds(
    top: i16,
    bottom: i16,
    font: (i16, i16),
) -> (i16, i16) {
    const POPUP_SLOP_V: i16 = 3;
    let metrics = get_font_metrics(font.0, font.1);
    let line_height = metrics.ascent + metrics.descent + metrics.leading;
    let box_height = line_height + POPUP_SLOP_V;
    let box_top = top.saturating_add((bottom.saturating_sub(top) - box_height) >> 1);
    (box_top, box_top.saturating_add(box_height))
}

/// Text font, size and face a standard pop-up control draws with. The
/// `popupUseWFont` variant (8) draws its title, selected item and menu in the
/// owning window's font; otherwise the CDEF uses the system font named by
/// SysFontFam/SysFontSize. Apple PopupCDEF.c DoUseWFont; Macintosh Toolbox
/// Essentials (1992), p. 5-24.
pub(super) fn ppc_popup_control_font(
    memory: &mut PpcSectionMem,
    owner: u32,
    proc_id: i16,
) -> (i16, i16, u8) {
    const POPUP_USE_W_FONT: i16 = 8;
    if proc_id & POPUP_USE_W_FONT != 0 && owner != 0 {
        let font = memory
            .read_u16_be(owner + PPC_CGRAF_PORT_TX_FONT_OFFSET)
            .unwrap_or(0) as i16;
        let size = memory
            .read_u16_be(owner + PPC_CGRAF_PORT_TX_SIZE_OFFSET)
            .unwrap_or(0) as i16;
        let face = memory
            .read_u8(owner + PPC_CGRAF_PORT_TX_FACE_OFFSET)
            .unwrap_or(0);
        let (font, size) = ppc_resolve_system_font(memory, font, size);
        return (font, size, face);
    }
    let (font, size) =
        ppc_resolve_system_font(memory, PPC_QD_TEXT_FONT_DEFAULT, PPC_QD_TEXT_SIZE_SYSTEM);
    (font, size, 0)
}

pub(super) fn ppc_popup_control_selected_text(
    memory: &mut PpcSectionMem,
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    menu_id: i16,
    selected: usize,
) -> Vec<u8> {
    // A menu created by NewMenu has no MENU resource to consult. The live
    // MenuHandle is also authoritative after SetItem/AppendMenu mutate an
    // existing menu, so prefer its guest bytes and use the resource only as
    // the fallback for resource-backed menus that have not been materialized.
    let current_menu_list = ppc_current_menu_list(memory);
    let menu_handle = ppc_get_menu_handle(memory, current_menu_list, menu_id);
    if let Ok(item_number) = i16::try_from(selected) {
        if let Some((item_address, item_length)) = ppc_menu_item(memory, menu_handle, item_number) {
            return ppc_memory_read_bytes(
                memory,
                item_address.saturating_add(1),
                u32::from(item_length),
            )
            .unwrap_or_default();
        }
    }

    ppc_vfs_resource_index(
        vfs_resources,
        current_resource_refnum,
        u32::from_be_bytes(*b"MENU"),
        menu_id,
        false,
    )
    .and_then(|index| ppc_decode_menu_items(&vfs_resources[index].data))
    .and_then(|(_, _, items)| selected.checked_sub(1).and_then(|i| items.get(i).cloned()))
    .map(|item| item.text)
    .unwrap_or_default()
}

const PPC_POPUP_TITLE_INSET: i16 = 4;

/// Low byte of the popup creation value kept in popupPrivateData.mPrivate:
/// 0 left, 1 centre, anything else (popupTitleRightJust = $FF) right.
fn ppc_popup_control_title_justification(memory: &mut PpcSectionMem, control: u32) -> u8 {
    let data = memory
        .read_u32_be(control + PPC_CONTROL_DATA_OFFSET)
        .and_then(|handle| ppc_control_ptr(memory, handle));
    data.and_then(|data| memory.read_u16_be(data + 6))
        .map_or(0, |value| (value & 0xff) as u8)
}

pub(super) fn ppc_popup_control_display_title(
    title: &[u8],
    available_width: i16,
    text_font: i16,
    text_size: i16,
) -> Vec<u8> {
    if available_width <= 0 {
        return Vec::new();
    }
    if ppc_text_bytes_advance_for_font(title, text_font, text_size) <= available_width {
        return title.to_vec();
    }

    let ellipsis = b"...";
    let ellipsis_width = ppc_text_bytes_advance_for_font(ellipsis, text_font, text_size);
    if ellipsis_width > available_width {
        return Vec::new();
    }

    let mut prefix = Vec::new();
    let mut prefix_width = 0i16;
    for byte in title {
        let byte_width = ppc_text_byte_advance_for_font(*byte, text_font, text_size);
        if prefix_width
            .saturating_add(byte_width)
            .saturating_add(ellipsis_width)
            > available_width
        {
            break;
        }
        prefix.push(*byte);
        prefix_width = prefix_width.saturating_add(byte_width);
    }
    prefix.extend_from_slice(ellipsis);
    prefix
}

pub(super) fn ppc_draw_control(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    handle: u32,
) -> bool {
    ppc_draw_control_inner(
        memory,
        handles,
        controls,
        gworlds,
        vfs_resources,
        current_resource_refnum,
        handle,
        true,
    )
}

/// Draws a control into the picture open on its owner port, if any.
///
/// The Control Manager draws through QuickDraw in the owner's port, so while
/// OpenPicture is active there the control is recorded into the picture
/// instead of appearing onscreen. Inside Macintosh: Imaging With QuickDraw
/// (1994), pp. 7-5--7-6. The HLE controls bypass the recorded QuickDraw
/// imports, so render the control, record the pixels it drew as one BitsRgn
/// masked to the control's rectangle within the port's visible and clipping
/// regions, and restore the pixels it covered. A port the picture cannot
/// record from keeps the control drawn, as before. Returns false, drawing
/// nothing, when no picture records the control; controls drawn by a guest
/// CDEF record through QuickDraw itself.
#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_draw_control_into_open_picture(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    toolbox_startup: &mut PpcToolboxStartupState,
    handle: u32,
) -> bool {
    let Some(control) = ppc_control_ptr(memory, handle) else {
        return false;
    };
    let owner = memory
        .read_u32_be(control + PPC_CONTROL_OWNER_OFFSET)
        .unwrap_or(0);
    let Some((_, picture_port, _, _)) = toolbox_startup.open_picture.as_ref() else {
        return false;
    };
    if owner == 0
        || *picture_port != owner
        || memory
            .read_u8(control + PPC_CONTROL_VISIBLE_OFFSET)
            .unwrap_or(0)
            == 0
        || (!matches!(owner, PPC_MAIN_GWORLD | PPC_WMGR_PORT | PPC_DSP_BACK_GWORLD)
            && !ppc_window_is_visible(memory, owner))
        || controls
            .iter()
            .find(|record| record.handle == handle)
            .is_some_and(|record| {
                ppc_control_definition_resource(
                    memory,
                    vfs_resources,
                    current_resource_refnum,
                    record,
                )
                .is_some()
            })
    {
        return false;
    }
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, owner) else {
        return false;
    };
    let Some(control_rect) = ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET) else {
        return false;
    };
    // Bound the work by the port's pixels before allocating anything: neither
    // contrlRect nor a wide-open clipRgn limits it.
    let pixels = surface.front_buffer;
    let surface_top = i32::from(surface.top);
    let surface_left = i32::from(surface.left);
    let top = i32::from(control_rect.0).max(surface_top);
    let left = i32::from(control_rect.1).max(surface_left);
    let bottom = i32::from(control_rect.2).min(surface_top.saturating_add(pixels.height as i32));
    let right = i32::from(control_rect.3).min(surface_left.saturating_add(pixels.width as i32));
    // Both bounds lie within contrlRect's i16 coordinates once nonempty.
    let rect = (top < bottom && left < right)
        .then(|| (top as i16, left as i16, bottom as i16, right as i16));
    // The control draws only where the port's visRgn and clipRgn both admit
    // it. Record exactly those pixels, so replaying the picture leaves the
    // destination unchanged wherever the control drew nothing. A port
    // without a readable region is not limited by it. The mask is None when
    // the regions cannot be combined, and empty when nothing is visible.
    let mask = rect.map_or(Some(vec![0, 10, 0, 0, 0, 0, 0, 0, 0, 0]), |rect| {
        let mut mask = vec![0, 10];
        for word in [rect.0, rect.1, rect.2, rect.3] {
            mask.extend_from_slice(&word.to_be_bytes());
        }
        for offset in [PPC_CGRAF_PORT_VIS_RGN_OFFSET, PPC_CGRAF_PORT_CLIP_RGN_OFFSET] {
            let Some(region) = memory
                .read_u32_be(owner.wrapping_add(offset))
                .and_then(|region| ppc_region_storage(memory, region))
            else {
                continue;
            };
            mask = ppc_region_storage_boolean(&mask, &region, PpcRegionBooleanOp::Intersection)
                .ok()?;
        }
        Some(mask)
    });
    // The HLE control need not honor the port's regions, so save the whole
    // rectangle it may have drawn, not just the recorded pixels.
    let points = rect
        .into_iter()
        .flat_map(|(top, left, bottom, right)| {
            (top..bottom)
                .flat_map(move |v| (left..right).map(move |h| (i32::from(h), i32::from(v))))
        })
        .collect::<Vec<_>>();
    let covered = points
        .iter()
        .map(|point| ppc_quickdraw_read_pixel(memory, pixels, surface.local_point(*point)))
        .collect::<Vec<_>>();
    let _ = ppc_draw_control(
        memory,
        handles,
        controls,
        gworlds,
        vfs_resources,
        current_resource_refnum,
        handle,
    );
    let recorded = match (mask, toolbox_startup.open_picture.as_mut()) {
        (Some(mask), Some((_, _, _, commands))) => match ppc_region_storage_bbox(&mask) {
            Some(bounds) => ppc_record_indexed_bits(
                memory,
                gworlds,
                owner.wrapping_add(2),
                bounds,
                bounds,
                0,
                Some(&mask),
                commands,
            ),
            // Nothing visible: the control records nothing.
            None => true,
        },
        _ => false,
    };
    if !recorded {
        // The recording supports only 8-bit indexed ports so far. Elsewhere,
        // leave the control drawn in the port as DrawOneControl drew it
        // before it recorded into pictures, rather than losing it entirely.
        return true;
    }
    for (point, pixel) in points.into_iter().zip(covered) {
        if let Some(pixel) = pixel {
            let _ =
                ppc_quickdraw_write_raw_pixel(memory, pixels, surface.local_point(point), pixel);
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_draw_window_controls(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    window: u32,
) -> bool {
    // Macintosh Toolbox Essentials (1992), pp. 5-87--5-88: DrawControls
    // draws every visible control in reverse order of creation. NewControl
    // prepends to wControlList, so walking the list head-first preserves the
    // documented overlap order (the first-created control is frontmost).
    let head = memory
        .read_u32_be(window.wrapping_add(PPC_CWINDOW_CONTROL_LIST_OFFSET))
        .unwrap_or(0);
    let control_handles = crate::control_manager::control_draw_order(head, |handle| {
        ppc_control_ptr(memory, handle)
            .and_then(|control| memory.read_u32_be(control.wrapping_add(PPC_CONTROL_NEXT_OFFSET)))
    });
    let mut drew = false;
    for handle in control_handles {
        drew |= ppc_draw_control(
            memory,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            handle,
        );
    }
    drew
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_update_window_controls(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    window: u32,
    update_rgn: u32,
) -> bool {
    // Macintosh Toolbox Essentials (1992), p. 5-88: UpdateControls draws
    // those controls in theWindow whose bounding rectangles intersect updateRgn.
    if window == 0 || update_rgn == 0 {
        return false;
    }
    let Some((ut, ul, ub, ur)) = regions::ppc_read_rgn_bbox(memory, update_rgn) else {
        return false;
    };
    if ut >= ub || ul >= ur {
        return false;
    }
    let head = memory
        .read_u32_be(window.wrapping_add(PPC_CWINDOW_CONTROL_LIST_OFFSET))
        .unwrap_or(0);
    let control_handles = crate::control_manager::control_draw_order(head, |handle| {
        ppc_control_ptr(memory, handle)
            .and_then(|control| memory.read_u32_be(control.wrapping_add(PPC_CONTROL_NEXT_OFFSET)))
    });
    let mut drew = false;
    for handle in control_handles {
        let Some(ctrl_ptr) = ppc_control_ptr(memory, handle) else {
            continue;
        };
        let Some((ct, cl, cb, cr)) =
            ppc_read_rect(memory, ctrl_ptr.wrapping_add(PPC_CONTROL_RECT_OFFSET))
        else {
            continue;
        };
        if cb <= ut || cr <= ul || ct >= ub || cl >= ur {
            continue;
        }
        drew |= ppc_draw_control(
            memory,
            handles,
            controls,
            gworlds,
            vfs_resources,
            current_resource_refnum,
            handle,
        );
    }
    drew
}

pub(super) fn ppc_blit_theme_bitmap(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    port: u32,
    top: i16,
    left: i16,
    bitmap: &ThemeBitmap,
) -> bool {
    ppc_blit_theme_bitmap_masked(memory, gworlds, port, top, left, bitmap, None)
}

pub(super) fn ppc_blit_theme_bitmap_masked(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    port: u32,
    top: i16,
    left: i16,
    bitmap: &ThemeBitmap,
    transparent: Option<Rgb8>,
) -> bool {
    ppc_blit_theme_bitmap_excluding_rect(
        memory,
        gworlds,
        port,
        top,
        left,
        bitmap,
        transparent,
        None,
    )
}

#[inline]
fn ppc_for_each_region_interval(
    base_l: i32,
    base_r: i32,
    intervals: regions::PpcRegionRowIntervals<'_>,
    mut f: impl FnMut(i32, i32),
) {
    if base_l >= base_r {
        return;
    }
    match intervals {
        regions::PpcRegionRowIntervals::All => f(base_l, base_r),
        regions::PpcRegionRowIntervals::Rect(l, r) => {
            let lo = base_l.max(i32::from(l));
            let hi = base_r.min(i32::from(r));
            if lo < hi {
                f(lo, hi);
            }
        }
        regions::PpcRegionRowIntervals::Intervals(pairs) => {
            for pair in pairs.chunks_exact(2) {
                let lo = base_l.max(i32::from(pair[0]));
                let hi = base_r.min(i32::from(pair[1]));
                if lo < hi {
                    f(lo, hi);
                }
            }
        }
    }
}

#[inline]
fn ppc_cached_indexed_pixel(
    key: (u8, u8, u8),
    clut: &[[u16; 3]; 256],
    entry_count: usize,
    last: &mut Option<((u8, u8, u8), u8)>,
    cache: &mut HashMap<(u8, u8, u8), u8>,
) -> u8 {
    if let Some((last_key, last_val)) = *last {
        if last_key == key {
            return last_val;
        }
    }
    let val = *cache.entry(key).or_insert_with(|| {
        ppc_rgb_color_to_index_in_clut(
            PpcRgbColor {
                red: u16::from(key.0) * 0x0101,
                green: u16::from(key.1) * 0x0101,
                blue: u16::from(key.2) * 0x0101,
            },
            clut,
            entry_count,
        )
    });
    *last = Some((key, val));
    val
}

pub(super) struct PpcPreparedThemeBlit {
    surface: PpcQuickDrawSurface,
    vis_storage: Option<Vec<u8>>,
    clip_storage: Option<Vec<u8>>,
    top: i16,
    left: i16,
    v_start: i32,
    v_end: i32,
    h_start: i32,
    h_end: i32,
    excluded: Option<(i16, i16, i16, i16)>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_prepare_theme_bitmap_blit(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    port: u32,
    top: i16,
    left: i16,
    bitmap_width: u32,
    bitmap_height: u32,
    excluded: Option<(i16, i16, i16, i16)>,
) -> Option<PpcPreparedThemeBlit> {
    let surface = ppc_live_quickdraw_surface(memory, gworlds, port)?;
    let clip_storage = memory
        .read_u32_be(port.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
    let vis_storage = memory
        .read_u32_be(port.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));
    let frame = surface.front_buffer;
    let row_pixel_cap = match frame.depth {
        depth @ (1 | 2 | 4) => frame.row_bytes.saturating_mul(8 / depth),
        8 => frame.row_bytes,
        16 => frame.row_bytes / 2,
        32 => frame.row_bytes / 4,
        _ => return None,
    };
    let max_px_x = frame.width.min(row_pixel_cap);
    if bitmap_width == 0 || bitmap_height == 0 || max_px_x == 0 || frame.height == 0 {
        return None;
    }

    let mut v_start = i64::from(top)
        .max(i64::from(surface.top))
        .max(i64::from(i16::MIN));
    let mut v_end = (i64::from(top) + i64::from(bitmap_height))
        .min(i64::from(surface.top) + i64::from(frame.height))
        .min(i64::from(i16::MAX) + 1);
    let mut h_start = i64::from(left)
        .max(i64::from(surface.left))
        .max(i64::from(i16::MIN));
    let mut h_end = (i64::from(left) + i64::from(bitmap_width))
        .min(i64::from(surface.left) + i64::from(max_px_x))
        .min(i64::from(i16::MAX) + 1);

    for storage in [vis_storage.as_deref(), clip_storage.as_deref()] {
        if let Some(bytes) = storage {
            let (r_top, r_left, r_bottom, r_right) = regions::ppc_region_storage_bbox(bytes)?;
            v_start = v_start.max(i64::from(r_top));
            v_end = v_end.min(i64::from(r_bottom));
            h_start = h_start.max(i64::from(r_left));
            h_end = h_end.min(i64::from(r_right));
        }
    }
    if v_start >= v_end || h_start >= h_end {
        return None;
    }
    if let Some((et, el, eb, er)) = excluded {
        if i64::from(et) <= v_start
            && v_end <= i64::from(eb)
            && i64::from(el) <= h_start
            && h_end <= i64::from(er)
        {
            return None;
        }
    }

    Some(PpcPreparedThemeBlit {
        surface,
        vis_storage,
        clip_storage,
        top,
        left,
        v_start: v_start as i32,
        v_end: v_end as i32,
        h_start: h_start as i32,
        h_end: h_end as i32,
        excluded,
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_blit_theme_bitmap_excluding_rect(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    port: u32,
    top: i16,
    left: i16,
    bitmap: &ThemeBitmap,
    transparent: Option<Rgb8>,
    excluded: Option<(i16, i16, i16, i16)>,
) -> bool {
    let Some(prepared) = ppc_prepare_theme_bitmap_blit(
        memory,
        gworlds,
        port,
        top,
        left,
        bitmap.width(),
        bitmap.height(),
        excluded,
    ) else {
        return false;
    };
    ppc_blit_prepared_theme_bitmap(memory, &prepared, bitmap, transparent)
}

pub(super) fn ppc_blit_prepared_theme_bitmap(
    memory: &mut PpcSectionMem,
    prepared: &PpcPreparedThemeBlit,
    bitmap: &ThemeBitmap,
    transparent: Option<Rgb8>,
) -> bool {
    let surface = prepared.surface;
    let frame = surface.front_buffer;
    let top = prepared.top;
    let left = prepared.left;
    let v_start = prepared.v_start;
    let v_end = prepared.v_end;
    let h_start = prepared.h_start;
    let h_end = prepared.h_end;
    let excluded = prepared.excluded;

    let band_top = v_start as i16;
    let band_bottom = v_end.min(i32::from(i16::MAX)) as i16;
    let mut vis_rows = regions::PpcRegionRowCache::for_band(
        prepared.vis_storage.as_deref(),
        band_top,
        band_bottom,
    );
    let mut clip_rows = regions::PpcRegionRowCache::for_band(
        prepared.clip_storage.as_deref(),
        band_top,
        band_bottom,
    );

    let rgba = bitmap.rgba();
    let bitmap_width = bitmap.width() as usize;
    let mut indexed_clut: Option<([[u16; 3]; 256], usize)> = None;
    let mut last_indexed: Option<((u8, u8, u8), u8)> = None;
    let mut indexed_pixels: HashMap<(u8, u8, u8), u8> = HashMap::new();
    let mut row_buf: Vec<u8> = Vec::new();
    let mut wrote = false;

    for port_v in v_start..v_end {
        let mut seg_buf = [(0i32, 0i32); 2];
        let seg_count = if let Some((et, el, eb, er)) = excluded {
            if i32::from(et) <= port_v && port_v < i32::from(eb) && el < er {
                let mut count = 0usize;
                let left_hi = h_end.min(i32::from(el));
                if h_start < left_hi {
                    seg_buf[count] = (h_start, left_hi);
                    count += 1;
                }
                let right_lo = h_start.max(i32::from(er));
                if right_lo < h_end {
                    seg_buf[count] = (right_lo, h_end);
                    count += 1;
                }
                count
            } else {
                seg_buf[0] = (h_start, h_end);
                1
            }
        } else {
            seg_buf[0] = (h_start, h_end);
            1
        };
        if seg_count == 0 {
            continue;
        }

        let py = (port_v - i32::from(surface.top)) as u32;
        let Some(row_base) = py
            .checked_mul(frame.row_bytes)
            .and_then(|row| frame.base_addr.checked_add(row))
        else {
            continue;
        };
        let v_i16 = port_v as i16;
        let vis_iv = vis_rows.row_intervals(v_i16);
        let clip_iv = clip_rows.row_intervals(v_i16);
        let y = (port_v - i32::from(top)) as usize;
        let row_rgba_offset = y * bitmap_width * 4;

        for &(seg_l, seg_r) in &seg_buf[..seg_count] {
            ppc_for_each_region_interval(seg_l, seg_r, vis_iv, |vl, vr| {
                ppc_for_each_region_interval(vl, vr, clip_iv, |sl, sr| {
                    let x_start = (sl - i32::from(left)) as u32;
                    let x_end = (sr - i32::from(left)) as u32;
                    let px_base = (sl - i32::from(surface.left)) as u32;
                    let mut x = x_start;
                    while x < x_end {
                        if let Some(trans) = transparent {
                            while x < x_end {
                                let off = row_rgba_offset + (x as usize) * 4;
                                if rgba[off] != trans.r
                                    || rgba[off + 1] != trans.g
                                    || rgba[off + 2] != trans.b
                                {
                                    break;
                                }
                                x += 1;
                            }
                            if x >= x_end {
                                break;
                            }
                        }
                        let run_start = x;
                        if let Some(trans) = transparent {
                            while x < x_end {
                                let off = row_rgba_offset + (x as usize) * 4;
                                if rgba[off] == trans.r
                                    && rgba[off + 1] == trans.g
                                    && rgba[off + 2] == trans.b
                                {
                                    break;
                                }
                                x += 1;
                            }
                        } else {
                            x = x_end;
                        }
                        let run_end = x;
                        let run_px0 = px_base + (run_start - x_start);
                        let run_len = (run_end - run_start) as usize;
                        match frame.depth {
                            32 => {
                                let Some(addr) = run_px0
                                    .checked_mul(4)
                                    .and_then(|col| row_base.checked_add(col))
                                else {
                                    continue;
                                };
                                row_buf.clear();
                                row_buf.reserve(run_len * 4);
                                for rx in run_start..run_end {
                                    let off = row_rgba_offset + (rx as usize) * 4;
                                    // QuickDraw direct pixels are big-endian 0RGB, not RGB555.
                                    row_buf.extend_from_slice(&[
                                        0,
                                        rgba[off],
                                        rgba[off + 1],
                                        rgba[off + 2],
                                    ]);
                                }
                                if memory.write_bytes(addr, &row_buf).is_some() {
                                    wrote = true;
                                } else {
                                    for (i, chunk) in row_buf.chunks_exact(4).enumerate() {
                                        let Some(pixel_addr) = (run_px0 + i as u32)
                                            .checked_mul(4)
                                            .and_then(|col| row_base.checked_add(col))
                                        else {
                                            break;
                                        };
                                        let pixel = u32::from_be_bytes([
                                            chunk[0], chunk[1], chunk[2], chunk[3],
                                        ]);
                                        wrote |= memory.write_u32_be(pixel_addr, pixel).is_some();
                                    }
                                }
                            }
                            16 => {
                                let Some(addr) = run_px0
                                    .checked_mul(2)
                                    .and_then(|col| row_base.checked_add(col))
                                else {
                                    continue;
                                };
                                row_buf.clear();
                                row_buf.reserve(run_len * 2);
                                for rx in run_start..run_end {
                                    let off = row_rgba_offset + (rx as usize) * 4;
                                    let pixel = (u16::from(rgba[off] >> 3) << 10)
                                        | (u16::from(rgba[off + 1] >> 3) << 5)
                                        | u16::from(rgba[off + 2] >> 3);
                                    row_buf.extend_from_slice(&pixel.to_be_bytes());
                                }
                                if memory.write_bytes(addr, &row_buf).is_some() {
                                    wrote = true;
                                } else {
                                    for (i, chunk) in row_buf.chunks_exact(2).enumerate() {
                                        let px = (run_px0 + i as u32) as i32;
                                        let pixel = u16::from_be_bytes([chunk[0], chunk[1]]);
                                        wrote |= ppc_quickdraw_write_raw_pixel(
                                            memory,
                                            frame,
                                            (px, py as i32),
                                            pixel,
                                        );
                                    }
                                }
                            }
                            8 => {
                                let Some(addr) = row_base.checked_add(run_px0) else {
                                    continue;
                                };
                                let (clut, entry_count) = indexed_clut.get_or_insert_with(|| {
                                    (
                                        ppc_quickdraw_surface_clut(memory, surface, 8),
                                        ppc_indexed_depth_entry_count(8).unwrap_or(256),
                                    )
                                });
                                row_buf.clear();
                                row_buf.reserve(run_len);
                                for rx in run_start..run_end {
                                    let off = row_rgba_offset + (rx as usize) * 4;
                                    let idx = ppc_cached_indexed_pixel(
                                        (rgba[off], rgba[off + 1], rgba[off + 2]),
                                        clut,
                                        *entry_count,
                                        &mut last_indexed,
                                        &mut indexed_pixels,
                                    );
                                    row_buf.push(idx);
                                }
                                if memory.write_bytes(addr, &row_buf).is_some() {
                                    wrote = true;
                                } else {
                                    for (i, &idx) in row_buf.iter().enumerate() {
                                        let px = (run_px0 + i as u32) as i32;
                                        wrote |= ppc_quickdraw_write_raw_pixel(
                                            memory,
                                            frame,
                                            (px, py as i32),
                                            u16::from(idx),
                                        );
                                    }
                                }
                            }
                            depth @ (1 | 2 | 4) => {
                                let (clut, entry_count) = indexed_clut.get_or_insert_with(|| {
                                    (
                                        ppc_quickdraw_surface_clut(memory, surface, depth),
                                        ppc_indexed_depth_entry_count(depth).unwrap_or(1),
                                    )
                                });
                                for rx in run_start..run_end {
                                    let off = row_rgba_offset + (rx as usize) * 4;
                                    let idx = ppc_cached_indexed_pixel(
                                        (rgba[off], rgba[off + 1], rgba[off + 2]),
                                        clut,
                                        *entry_count,
                                        &mut last_indexed,
                                        &mut indexed_pixels,
                                    );
                                    let px = (run_px0 + (rx - run_start)) as i32;
                                    wrote |= ppc_quickdraw_write_raw_pixel(
                                        memory,
                                        frame,
                                        (px, py as i32),
                                        u16::from(idx),
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                });
            });
        }
    }
    wrote
}

/// Blend control ink halfway toward the window background for the 50% gray
/// System 7 uses to dim an inactive control.
fn ppc_dim_control_color(
    ink: crate::ui_theme::Rgb8,
    background: crate::ui_theme::Rgb8,
) -> crate::ui_theme::Rgb8 {
    let blend = |a: u8, b: u8| ((u16::from(a) + u16::from(b)) / 2) as u8;
    crate::ui_theme::Rgb8 {
        r: blend(ink.r, background.r),
        g: blend(ink.g, background.g),
        b: blend(ink.b, background.b),
    }
}

/// Font, size, face and ink for a control title after applying the control's
/// Appearance Manager ControlFontStyleRec.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PpcControlTitleStyle {
    pub(super) font: i16,
    pub(super) size: i16,
    pub(super) face: u8,
    pub(super) foreground: Option<PpcRgbColor>,
}

/// Resolve a ControlFontStyleRec against the system font the painter uses by
/// default. Negative font values (and theme font IDs under
/// kControlUseThemeFontIDMask) select the Appearance meta fonts; the small
/// and view fonts are Geneva 10, the Mac OS 8 small system font metric
/// (Mac OS 8 Human Interface Guidelines (1997), p. 69).
/// kControlAddFontSizeMask adds `size` to the resolved size, and
/// kControlUseForeColorMask applies only to static text controls (Mac OS 8
/// Control Manager Reference, Control Font Style Flag Constants). Mode,
/// justification and the back colour are retained but not drawn.
pub(super) struct PpcGroupBoxLayout {
    /// Vertical position of the frame's top edge.
    pub(super) frame_top: i16,
    /// Horizontal span of the top edge left open behind the title.
    pub(super) title_gap: Option<(i16, i16)>,
}

/// Appearance Manager group boxes (kControlGroupBoxTextTitleProc 160 and
/// its variants) keep the title text inside the control rectangle: the
/// frame's top edge is lowered to the middle of the title line and broken
/// around the title, so the title neither overlaps the frame nor rises above
/// the control bounds where the dialog's clip would cut it off.
/// Geometry of an Appearance Manager slider (kControlSliderProc 48 and its
/// variants up to 63). Variation bits: 1 live feedback, 2 tick marks,
/// 4 reverse direction (thumb points up/left), 8 non-directional thumb
/// (Appearance Manager 1.0, ControlDefinitions.h).
#[derive(Debug, PartialEq, Eq)]
pub(super) struct PpcSliderLayout {
    pub(super) vertical: bool,
    /// Track rectangle (top, left, bottom, right).
    pub(super) track: (i16, i16, i16, i16),
    /// Thumb bounding rectangle.
    pub(super) thumb: (i16, i16, i16, i16),
    /// Thumb point direction: None for non-directional, Some(true) when the
    /// point faces down (horizontal) or right (vertical).
    pub(super) points_forward: Option<bool>,
    /// Tick mark positions along the travel axis.
    pub(super) ticks: Vec<i16>,
}

pub(super) const PPC_SLIDER_THUMB_WIDTH: i16 = 11;
pub(super) const PPC_SLIDER_THUMB_LENGTH: i16 = 16;
pub(super) const PPC_SLIDER_TRACK_THICKNESS: i16 = 5;

pub(super) fn ppc_slider_layout(
    proc_id: i16,
    (top, left, bottom, right): (i16, i16, i16, i16),
    value: i16,
    min: i16,
    max: i16,
) -> PpcSliderLayout {
    let variant = proc_id & 0x0f;
    let has_ticks = variant & 2 != 0;
    let points_forward = (variant & 8 == 0).then_some(variant & 4 == 0);
    let width = right.saturating_sub(left);
    let height = bottom.saturating_sub(top);
    let vertical = height > width;
    // Work in (travel, cross) axes, then map back.
    let (travel_start, travel_end, cross_start, cross_end) = if vertical {
        (top, bottom, left, right)
    } else {
        (left, right, top, bottom)
    };
    let cross_len = cross_end.saturating_sub(cross_start);
    let thumb_len = PPC_SLIDER_THUMB_LENGTH.min(cross_len.max(0));
    // Tick marks sit on the side the thumb points to; a directional thumb
    // is flush with the opposite edge, otherwise the thumb is centred.
    let thumb_cross_start = if has_ticks && points_forward != Some(false) {
        cross_start
    } else if has_ticks {
        cross_end.saturating_sub(thumb_len)
    } else {
        cross_start.saturating_add(cross_len.saturating_sub(thumb_len) / 2)
    };
    let body_len = if points_forward.is_some() {
        thumb_len.saturating_sub(5)
    } else {
        thumb_len
    };
    let body_start = if points_forward == Some(false) {
        thumb_cross_start.saturating_add(thumb_len.saturating_sub(body_len))
    } else {
        thumb_cross_start
    };
    let track_cross_start = body_start
        .saturating_add(body_len.saturating_sub(PPC_SLIDER_TRACK_THICKNESS) / 2);
    let track_cross_end = track_cross_start.saturating_add(PPC_SLIDER_TRACK_THICKNESS);
    let half = PPC_SLIDER_THUMB_WIDTH / 2;
    let track_start = travel_start.saturating_add(half);
    let track_end = travel_end.saturating_sub(half).max(track_start);
    let travel = i32::from(
        travel_end
            .saturating_sub(travel_start)
            .saturating_sub(PPC_SLIDER_THUMB_WIDTH)
            .max(0),
    );
    let span = i32::from(max).saturating_sub(i32::from(min));
    let offset_for = |v: i32| -> i16 {
        if span <= 0 {
            return 0;
        }
        let relative = v.saturating_sub(i32::from(min)).clamp(0, span);
        // Vertical sliders put the minimum at the bottom.
        let relative = if vertical { span - relative } else { relative };
        (relative * travel / span) as i16
    };
    let thumb_travel_start = travel_start.saturating_add(offset_for(i32::from(value)));
    let thumb_travel_end = thumb_travel_start.saturating_add(PPC_SLIDER_THUMB_WIDTH);
    let thumb_cross_end = thumb_cross_start.saturating_add(thumb_len);
    // Unverified: with NewControl the Control Manager does not take a tick
    // count, so mark every value for small ranges and ten intervals
    // otherwise.
    let ticks = if has_ticks && span > 0 {
        let intervals = if span <= 20 { span } else { 10 };
        (0..=intervals)
            .map(|i| {
                let v = i32::from(min) + span * i / intervals;
                travel_start
                    .saturating_add(offset_for(v))
                    .saturating_add(half)
            })
            .collect()
    } else {
        Vec::new()
    };
    let map = |t0: i16, t1: i16, c0: i16, c1: i16| {
        if vertical {
            (t0, c0, t1, c1)
        } else {
            (c0, t0, c1, t1)
        }
    };
    PpcSliderLayout {
        vertical,
        track: map(track_start, track_end, track_cross_start, track_cross_end),
        thumb: map(
            thumb_travel_start,
            thumb_travel_end,
            thumb_cross_start,
            thumb_cross_end,
        ),
        points_forward,
        ticks,
    }
}

#[allow(clippy::too_many_arguments)]
fn ppc_draw_slider(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    owner: u32,
    control: u32,
    proc_id: i16,
    rect: (i16, i16, i16, i16),
    palette: crate::ui_theme::UiThemePalette,
) -> bool {
    let read = |memory: &mut PpcSectionMem, offset| memory.read_u16_be(control + offset).unwrap_or(0) as i16;
    let value = read(memory, PPC_CONTROL_VALUE_OFFSET);
    let min = read(memory, PPC_CONTROL_MIN_OFFSET);
    let max = read(memory, PPC_CONTROL_MAX_OFFSET);
    let layout = ppc_slider_layout(proc_id, rect, value, min, max);
    let dark = ppc_theme_rgb(palette.frame_dark);
    let groove = ppc_theme_rgb(ppc_dim_control_color(
        palette.frame_dark,
        palette.window_background,
    ));
    let light = ppc_theme_rgb(palette.frame_light);
    // Erase with the owner port's background so a value change does not
    // leave the old thumb behind (the window content colour, as the
    // Appearance CDEF does).
    let color_port = memory
        .read_u16_be(owner.wrapping_add(6))
        .is_some_and(|version| version & 0xc000 == 0xc000);
    let back = color_port
        .then(|| ppc_read_rgb_color(memory, owner + PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET))
        .flatten()
        .unwrap_or(PPC_RGB_WHITE);
    let mut wrote = ppc_paint_rect_bounds(memory, gworlds, owner, rect, back, None);
    let paint = |memory: &mut PpcSectionMem, r: (i16, i16, i16, i16), color| {
        r.0 < r.2 && r.1 < r.3 && ppc_paint_rect_bounds(memory, gworlds, owner, r, color, None)
    };
    let (t, l, b, r) = layout.track;
    wrote |= paint(memory, layout.track, dark);
    wrote |= paint(
        memory,
        (t.saturating_add(1), l.saturating_add(1), b.saturating_sub(1), r.saturating_sub(1)),
        groove,
    );
    // Tick marks on the side the thumb points to (below a plain thumb).
    let (thumb_t, thumb_l, thumb_b, thumb_r) = layout.thumb;
    let (tick_from, tick_to) = match (layout.vertical, layout.points_forward) {
        (false, Some(false)) => (rect.0.saturating_add(1), thumb_t.saturating_sub(1)),
        (false, _) => (thumb_b.saturating_add(1), rect.2.saturating_sub(1)),
        (true, Some(false)) => (rect.1.saturating_add(1), thumb_l.saturating_sub(1)),
        (true, _) => (thumb_r.saturating_add(1), rect.3.saturating_sub(1)),
    };
    let tick_to = tick_to.min(tick_from.saturating_add(4));
    for &tick in &layout.ticks {
        let tick_rect = if layout.vertical {
            (tick, tick_from, tick.saturating_add(1), tick_to)
        } else {
            (tick_from, tick, tick_to, tick.saturating_add(1))
        };
        wrote |= paint(memory, tick_rect, dark);
    }
    // Thumb: an outlined body with an optional five-row point.
    let (cross_start, travel_start, cross_len) = if layout.vertical {
        (thumb_l, thumb_t, thumb_r.saturating_sub(thumb_l))
    } else {
        (thumb_t, thumb_l, thumb_b.saturating_sub(thumb_t))
    };
    let body_len = if layout.points_forward.is_some() {
        cross_len.saturating_sub(5)
    } else {
        cross_len
    };
    for k in 0..cross_len {
        // Row index measured from the thumb's flat end.
        let (outer, inner) = if k < body_len {
            let edge = k == 0 || (layout.points_forward.is_none() && k == body_len - 1);
            ((0, PPC_SLIDER_THUMB_WIDTH), (!edge).then_some((1, PPC_SLIDER_THUMB_WIDTH - 1)))
        } else {
            let j = k - body_len;
            let inner = (j + 2, PPC_SLIDER_THUMB_WIDTH - 2 - j);
            (
                (j + 1, PPC_SLIDER_THUMB_WIDTH - 1 - j),
                (inner.0 < inner.1).then_some(inner),
            )
        };
        let row = if layout.points_forward == Some(false) {
            cross_start.saturating_add(cross_len - 1 - k)
        } else {
            cross_start.saturating_add(k)
        };
        for (span, color) in [(Some(outer), dark), (inner, light)] {
            let Some((a, z)) = span else { continue };
            let (a, z) = (travel_start.saturating_add(a), travel_start.saturating_add(z));
            let span_rect = if layout.vertical {
                (a, row, z, row.saturating_add(1))
            } else {
                (row, a, row.saturating_add(1), z)
            };
            wrote |= paint(memory, span_rect, color);
        }
    }
    wrote
}

/// Preserve the grab point on the travel axis. A track click still
/// centres the thumb under the pointer.
pub(super) fn ppc_slider_grab_offset(
    memory: &mut PpcSectionMem,
    handle: u32,
    proc_id: i16,
    point: (i16, i16),
) -> Option<(i16, i16)> {
    let control = ppc_control_ptr(memory, handle)?;
    let layout = ppc_slider_layout(
        proc_id,
        ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET)?,
        memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)? as i16,
        memory.read_u16_be(control + PPC_CONTROL_MIN_OFFSET)? as i16,
        memory.read_u16_be(control + PPC_CONTROL_MAX_OFFSET)? as i16,
    );
    if !ppc_point_in_rect(point, layout.thumb) {
        return Some((0, 0));
    }
    let half = PPC_SLIDER_THUMB_WIDTH / 2;
    Some(if layout.vertical {
        (point.0 - layout.thumb.0 - half, 0)
    } else {
        (0, point.1 - layout.thumb.1 - half)
    })
}

/// Value whose thumb is centred nearest to the point, clamped to the range.
pub(super) fn ppc_slider_value_at_point(
    proc_id: i16,
    rect: (i16, i16, i16, i16),
    min: i16,
    max: i16,
    v: i16,
    h: i16,
) -> i16 {
    let layout = ppc_slider_layout(proc_id, rect, min, min, max);
    let (travel_start, travel_end, coordinate) = if layout.vertical {
        (rect.0, rect.2, v)
    } else {
        (rect.1, rect.3, h)
    };
    let travel = i32::from(
        travel_end
            .saturating_sub(travel_start)
            .saturating_sub(PPC_SLIDER_THUMB_WIDTH)
            .max(1),
    );
    let span = i32::from(max) - i32::from(min);
    if span <= 0 {
        return min;
    }
    let offset = (i32::from(coordinate)
        - i32::from(travel_start)
        - i32::from(PPC_SLIDER_THUMB_WIDTH / 2))
    .clamp(0, travel);
    let offset = if layout.vertical { travel - offset } else { offset };
    (i32::from(min) + (offset * span + travel / 2) / travel) as i16
}

pub(super) fn ppc_group_box_layout(
    style: Option<&crate::control_manager::ControlFontStyle>,
    proc_id: i16,
    title: &[u8],
    (top, left, _bottom, right): (i16, i16, i16, i16),
) -> PpcGroupBoxLayout {
    if title.is_empty() {
        return PpcGroupBoxLayout {
            frame_top: top,
            title_gap: None,
        };
    }
    let title_style = ppc_control_title_style(proc_id, style);
    let metrics = get_font_metrics(title_style.font, title_style.size);
    let advance =
        ppc_text_width_bytes(title_style.font, title_style.size, title_style.face, title);
    let frame_top = top.saturating_add(metrics.ascent.saturating_add(metrics.descent) / 2);
    let title_left = left.saturating_add(8);
    let gap_left = title_left.saturating_sub(2).max(left);
    let gap_right = title_left
        .saturating_add(advance)
        .saturating_add(2)
        .min(right);
    PpcGroupBoxLayout {
        frame_top,
        title_gap: (gap_left < gap_right).then_some((gap_left, gap_right)),
    }
}

/// Resolve QuickDraw's system-font placeholders through the SysFontFam and
/// SysFontSize low-memory globals ($0BA6/$0BA8). Font 0 names the system
/// font and size 0 its size; applications such as the Quake demo's Options
/// dialog swap these globals so standard control titles draw in Geneva 10.
/// Inside Macintosh: Text (1993), pp. 4-11 and 4-89; Apple PopupCDEF.c
/// DoUseWFont stuffs the same globals before calling the Menu Manager.
pub(super) fn ppc_resolve_system_font(
    memory: &mut PpcSectionMem,
    font: i16,
    size: i16,
) -> (i16, i16) {
    use crate::memory::globals::{DEFAULT_SYS_FONT_SIZE, addr};
    let mut resolved = (font, size);
    if font == PPC_QD_TEXT_FONT_DEFAULT {
        let family = memory.read_u16_be(addr::SYS_FONT_FAM).unwrap_or(0) as i16;
        if family > 0 {
            resolved.0 = family;
            // A substituted family needs an explicit size: size 0 would
            // otherwise mean the default size of that family's face table.
            if size == PPC_QD_TEXT_SIZE_SYSTEM {
                resolved.1 = DEFAULT_SYS_FONT_SIZE as i16;
            }
        }
    }
    if size == PPC_QD_TEXT_SIZE_SYSTEM {
        let system_size = memory.read_u16_be(addr::SYS_FONT_SIZE).unwrap_or(0) as i16;
        if system_size > 0 && system_size != DEFAULT_SYS_FONT_SIZE as i16 {
            resolved.1 = system_size;
        }
    }
    resolved
}

pub(super) fn ppc_control_title_style(
    proc_id: i16,
    style: Option<&crate::control_manager::ControlFontStyle>,
) -> PpcControlTitleStyle {
    const USE_FONT: u16 = 0x0001;
    const USE_FACE: u16 = 0x0002;
    const USE_SIZE: u16 = 0x0004;
    const USE_FORE_COLOR: u16 = 0x0008;
    const USE_THEME_FONT_ID: u16 = 0x0080;
    const ADD_FONT_SIZE: u16 = 0x0100;
    const STATIC_TEXT_PROC: i16 = 288;
    const SYSTEM_SIZE: i16 = 12;
    const GENEVA: i16 = 3;
    const BOLD: u8 = 0x01;

    let mut resolved = PpcControlTitleStyle {
        font: PPC_QD_TEXT_FONT_DEFAULT,
        size: PPC_QD_TEXT_SIZE_SYSTEM,
        face: 0,
        foreground: None,
    };
    let Some(style) = style else {
        return resolved;
    };
    let flags = style.flags as u16;
    if flags & USE_FONT != 0 {
        // Meta font IDs are -1..-4 in the font field, or theme font IDs
        // 0..3 when kControlUseThemeFontIDMask is set.
        let meta = if flags & USE_THEME_FONT_ID != 0 {
            Some(style.font)
        } else {
            (style.font < 0).then(|| -style.font - 1)
        };
        match meta {
            Some(0) => {}
            Some(1 | 3) => (resolved.font, resolved.size) = (GENEVA, 10),
            Some(2) => (resolved.font, resolved.size, resolved.face) = (GENEVA, 10, BOLD),
            Some(_) => {}
            None => resolved.font = style.font,
        }
    }
    if flags & USE_FACE != 0 {
        resolved.face = style.style as u8;
    }
    if flags & ADD_FONT_SIZE != 0 {
        let base = if resolved.size == PPC_QD_TEXT_SIZE_SYSTEM {
            SYSTEM_SIZE
        } else {
            resolved.size
        };
        resolved.size = base.saturating_add(style.size).max(1);
    } else if flags & USE_SIZE != 0 && style.size > 0 {
        resolved.size = style.size;
    }
    if flags & USE_FORE_COLOR != 0 && proc_id == STATIC_TEXT_PROC {
        resolved.foreground = Some(PpcRgbColor {
            red: style.foreground[0],
            green: style.foreground[1],
            blue: style.foreground[2],
        });
    }
    resolved
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_draw_control_inner(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    handle: u32,
    draw_dialog_popup: bool,
) -> bool {
    // The Control Manager saves the owner's pen state around a CDEF draw and
    // the standard CDEFs draw with PenNormal, so an application's thick pen
    // (a PenSize(3,3) default-button ring, say) never leaks into controls.
    // Inside Macintosh Volume I (1985), I-328: "the control definition
    // function ... should call PenNormal"; I-170 PenNormal.
    let owner = ppc_control_ptr(memory, handle)
        .and_then(|control| memory.read_u32_be(control + PPC_CONTROL_OWNER_OFFSET))
        .filter(|&owner| owner != 0);
    let saved = owner.and_then(|owner| {
        let size = memory.read_u32_be(owner + PPC_CGRAF_PORT_PN_SIZE_OFFSET)?;
        let mode = memory.read_u16_be(owner + PPC_CGRAF_PORT_PN_MODE_OFFSET)?;
        let _ = memory.write_u32_be(owner + PPC_CGRAF_PORT_PN_SIZE_OFFSET, 0x0001_0001);
        let _ = memory.write_u16_be(owner + PPC_CGRAF_PORT_PN_MODE_OFFSET, 8); // patCopy
        Some((owner, size, mode))
    });
    let drew = ppc_draw_control_with_pen_normal(
        memory,
        handles,
        controls,
        gworlds,
        vfs_resources,
        current_resource_refnum,
        handle,
        draw_dialog_popup,
    );
    if let Some((owner, size, mode)) = saved {
        let _ = memory.write_u32_be(owner + PPC_CGRAF_PORT_PN_SIZE_OFFSET, size);
        let _ = memory.write_u16_be(owner + PPC_CGRAF_PORT_PN_MODE_OFFSET, mode);
    }
    drew
}

#[allow(clippy::too_many_arguments)]
fn ppc_draw_control_with_pen_normal(
    memory: &mut PpcSectionMem,
    _handles: &[PpcHandleRecord],
    controls: &[PpcControlRecord],
    gworlds: &[PpcGWorldRecord],
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    handle: u32,
    draw_dialog_popup: bool,
) -> bool {
    let Some(control) = ppc_control_ptr(memory, handle) else {
        return false;
    };
    if memory
        .read_u8(control + PPC_CONTROL_VISIBLE_OFFSET)
        .unwrap_or(0)
        == 0
    {
        return true;
    }
    let owner = memory
        .read_u32_be(control + PPC_CONTROL_OWNER_OFFSET)
        .unwrap_or(0);
    // The screen ports are not windows and have no visibility flag.
    if owner != 0
        && !matches!(owner, PPC_MAIN_GWORLD | PPC_WMGR_PORT | PPC_DSP_BACK_GWORLD)
        && !ppc_window_is_visible(memory, owner)
    {
        // Controls in an invisible window draw nothing onscreen; ShowWindow
        // then generates an update event so the application draws the
        // content region, controls included. Inside Macintosh: Macintosh
        // Toolbox Essentials (1992), pp. 4-88 and 5-25. PPC drawing targets
        // the shared front buffer, so Control Manager calls made before
        // ShowWindow would otherwise paint onto the desktop.
        return true;
    }
    let Some((top, left, bottom, right)) = ppc_read_rect(memory, control + PPC_CONTROL_RECT_OFFSET)
    else {
        return false;
    };
    let palette = ppc_ui_theme(gworlds).provider().palette();
    let record = controls.iter().find(|record| record.handle == handle);
    if let Some(record) = record.filter(|record| {
        ppc_control_definition_resource(memory, vfs_resources, current_resource_refnum, record)
            .is_some()
    }) {
        // Preserve actual drawing requests, including repeated requests for the
        // same control. The import continuation executes guest code after HLE
        // has released its process-manager borrows.
        let sequence = controls
            .iter()
            .flat_map(|record| record.native_definition_draws.borrow().last().copied())
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        record.native_definition_draws.borrow_mut().push(sequence);
        return true;
    }
    let (proc_id, use_window_font) =
        crate::control_manager::standard_control_kind(record.map_or(0, |record| record.proc_id));
    // Appearance Manager DeactivateControl dims a control without touching
    // contrlHilite. Draw its frame and title with the same 50% blend the 68K
    // control manager uses for an inactive title, so a non-hittable control
    // also looks non-hittable. HiliteControl(255) makes a standard button,
    // checkbox or radio button inactive the same way (Macintosh Toolbox
    // Essentials, p. 5-13: inactive controls are dimmed).
    let active = record.is_none_or(|record| record.active)
        && !(matches!(proc_id, 0..=2)
            && memory.read_u8(control + PPC_CONTROL_HILITE_OFFSET) == Some(255));
    let palette = if active {
        palette
    } else {
        crate::ui_theme::UiThemePalette {
            frame_dark: ppc_dim_control_color(palette.frame_dark, palette.window_background),
            ..palette
        }
    };
    let mut frame_cpu = PpcCpu::new();
    frame_cpu.gpr[3] = control + PPC_CONTROL_RECT_OFFSET;
    let is_default = ppc_ui_theme(gworlds) != UiThemeId::ClassicSystem7
        && proc_id == 0
        && memory.read_u16_be(owner + PPC_CWINDOW_WINDOW_KIND_OFFSET) == Some(2)
        && ppc_dialog_items_for_dialog(memory, _handles, owner).is_some_and(|items| {
            let index = memory
                .read_u16_be(owner + crate::dialog_manager::DIALOG_DEFAULT_ITEM_OFFSET)
                .unwrap_or(1);
            items
                .get(usize::from(index.saturating_sub(1)))
                .is_some_and(|item| memory.read_u32_be(item.handle) == Some(control))
        });
    let themed = ppc_draw_themed_control(
        memory,
        gworlds,
        owner,
        control,
        proc_id,
        is_default,
        active,
        (top, left, bottom, right),
    );
    let framed = if let Some(drawn) = themed {
        drawn
    } else {
        match proc_id {
            0 => {
                let slot = memory.presentation();
                let detail =
                    ppc_live_quickdraw_surface(memory, gworlds, owner).and_then(|surface| {
                        if !matches!(surface.front_buffer.depth, 8 | 16) {
                            return None;
                        }
                        let foreground = ppc_quickdraw_surface_fore_pixel(
                            memory,
                            surface,
                            ppc_theme_rgb(palette.frame_dark),
                            None,
                        )? as u32;
                        let background = ppc_quickdraw_surface_fore_pixel(
                            memory,
                            surface,
                            ppc_theme_rgb(palette.window_background),
                            None,
                        )? as u32;
                        let clip = memory
                            .read_u32_be(owner + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
                            .and_then(|rgn| ppc_region_storage(memory, rgn));
                        let vis = memory
                            .read_u32_be(owner + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
                            .and_then(|rgn| ppc_region_storage(memory, rgn));
                        let fb = surface.front_buffer;
                        slot.rounded_control_corners(
                            surface.local_rect((top, left, bottom, right)),
                            crate::control_manager::STANDARD_BUTTON_OVAL.into(),
                            1,
                            fb.depth as u16,
                            Some(background),
                            foreground,
                            |x, y, lane| {
                                if x < 0
                                    || y < 0
                                    || x >= fb.width as i32
                                    || y >= fb.height as i32
                                    || !ppc_local_point_in_port_regions(
                                        surface,
                                        (x, y),
                                        vis.as_deref(),
                                        clip.as_deref(),
                                    )
                                {
                                    return None;
                                }
                                let address = fb.base_addr
                                    + y as u32 * fb.row_bytes
                                    + x as u32 * (fb.depth / 8)
                                    + lane;
                                Some((address, memory.read_u8(address)?))
                            },
                        )
                    });
                frame_cpu.gpr[4] = crate::control_manager::STANDARD_BUTTON_OVAL as u32;
                frame_cpu.gpr[5] = crate::control_manager::STANDARD_BUTTON_OVAL as u32;
                let _ = ppc_paint_round_rect(
                    &frame_cpu,
                    memory,
                    gworlds,
                    owner,
                    ppc_theme_rgb(palette.window_background),
                    None,
                );
                let framed = ppc_frame_round_rect(
                    &frame_cpu,
                    memory,
                    gworlds,
                    owner,
                    ppc_theme_rgb(palette.frame_dark),
                    None,
                    None,
                );
                slot.finish_rounded_control(detail, |address| memory.read_u8(address).unwrap_or(0));
                framed
            }
            1 => {
                // Macintosh Toolbox Essentials (1992), pp. 5-15--5-16: the
                // standard checkbox CDEF draws a compact indicator at the left
                // of the control title and marks it when contrlValue is nonzero.
                let layout =
                    crate::control_manager::standard_checkbox_layout((top, left, bottom, right));
                let (box_top, box_left, box_bottom, box_right) = layout.indicator;
                let indicator_size = box_bottom.saturating_sub(box_top);
                let mut wrote = ppc_paint_rect_bounds(
                    memory,
                    gworlds,
                    owner,
                    layout.indicator,
                    ppc_theme_rgb(palette.window_background),
                    None,
                );
                wrote |= ppc_line_to(
                    memory,
                    gworlds,
                    owner,
                    (box_left, box_top),
                    (box_right.saturating_sub(1), box_top),
                    ppc_theme_rgb(palette.frame_dark),
                    None,
                );
                wrote |= ppc_line_to(
                    memory,
                    gworlds,
                    owner,
                    (box_right.saturating_sub(1), box_top),
                    (box_right.saturating_sub(1), box_bottom.saturating_sub(1)),
                    ppc_theme_rgb(palette.frame_dark),
                    None,
                );
                wrote |= ppc_line_to(
                    memory,
                    gworlds,
                    owner,
                    (box_right.saturating_sub(1), box_bottom.saturating_sub(1)),
                    (box_left, box_bottom.saturating_sub(1)),
                    ppc_theme_rgb(palette.frame_dark),
                    None,
                );
                wrote |= ppc_line_to(
                    memory,
                    gworlds,
                    owner,
                    (box_left, box_bottom.saturating_sub(1)),
                    (box_left, box_top),
                    ppc_theme_rgb(palette.frame_dark),
                    None,
                );
                if memory
                    .read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)
                    .unwrap_or(0)
                    != 0
                {
                    crate::control_manager::for_each_standard_checkbox_mark_pixel(
                        indicator_size,
                        |x, y| {
                            wrote |= ppc_line_to(
                                memory,
                                gworlds,
                                owner,
                                (box_left.saturating_add(x), box_top.saturating_add(y)),
                                (box_left.saturating_add(x), box_top.saturating_add(y)),
                                ppc_theme_rgb(palette.frame_dark),
                                None,
                            );
                        },
                    );
                }
                wrote
            }
            2 => {
                // Inside Macintosh Volume I (1985), p. I-322: radioButProc is a
                // round indicator whose on state is a small filled black circle.
                let layout = crate::control_manager::standard_radio_button_layout((
                    top, left, bottom, right,
                ));
                let indicator = layout.indicator;
                let mut wrote = ppc_draw_oval_bounds(
                    memory,
                    gworlds,
                    owner,
                    indicator,
                    ppc_theme_rgb(palette.window_background),
                    None,
                    false,
                    None,
                );
                wrote |= ppc_draw_oval_bounds(
                    memory,
                    gworlds,
                    owner,
                    indicator,
                    ppc_theme_rgb(palette.frame_dark),
                    None,
                    true,
                    None,
                );
                if memory
                    .read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)
                    .unwrap_or(0)
                    != 0
                {
                    let (dot_top, dot_left, dot_bottom, dot_right) = indicator;
                    wrote |= ppc_draw_oval_bounds(
                        memory,
                        gworlds,
                        owner,
                        (
                            dot_top.saturating_add(3),
                            dot_left.saturating_add(3),
                            dot_bottom.saturating_sub(3),
                            dot_right.saturating_sub(3),
                        ),
                        ppc_theme_rgb(palette.frame_dark),
                        None,
                        false,
                        None,
                    );
                }
                wrote
            }
            16 => {
                // Both CPU adapters submit the same ControlRecord state to the
                // architecture-neutral presentation provider. Only this final
                // guest-framebuffer blit remains adapter-specific.
                let value = memory
                    .read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)
                    .unwrap_or(0) as i16;
                let min = memory
                    .read_u16_be(control + PPC_CONTROL_MIN_OFFSET)
                    .unwrap_or(0) as i16;
                let max = memory
                    .read_u16_be(control + PPC_CONTROL_MAX_OFFSET)
                    .unwrap_or(0) as i16;
                let hilite = memory
                    .read_u8(control + PPC_CONTROL_HILITE_OFFSET)
                    .unwrap_or(0);
                let bitmap = render_scrollbar_bitmap(
                    ppc_ui_theme(gworlds),
                    right.saturating_sub(left),
                    bottom.saturating_sub(top),
                    value,
                    min,
                    max,
                    hilite,
                );
                ppc_blit_theme_bitmap(memory, gworlds, owner, top, left, &bitmap)
            }
            400..=415 | 1008..=1023 => {
                // The standard pop-up CDEF is resource ID 63, whose proc IDs
                // occupy 63 << 4 through 63 << 4 | 15. Its contrlMin field is
                // the MENU resource ID and contrlValue is the one-based item.
                let dialog_bounds = memory
                    .read_u16_be(owner + PPC_CWINDOW_WINDOW_KIND_OFFSET)
                    .filter(|kind| *kind == 2)
                    .and_then(|_| ppc_dialog_global_bounds(memory, gworlds, owner));
                if dialog_bounds.is_some() && !draw_dialog_popup {
                    return true;
                }
                // Draw in the owning port so its visible and clipping regions
                // also apply to controls outside or partly outside a dialog.
                // Macintosh Toolbox Essentials (1992), Display Rectangles, ch. 6.
                let (draw_owner, (draw_top, draw_left, draw_bottom, draw_right)) =
                    (owner, (top, left, bottom, right));
                // popupMenuProc reserves `contrlMax` pixels for the label before
                // the button. A fixed-width popup uses the rest of the control
                // rect as its stable button width; omitting this offset makes
                // the PPC renderer paint the button over its label and gives its
                // selected title an incorrectly large content area. Macintosh
                // Toolbox Essentials (1992), pp. 5-25--5-27.
                let title_width = record
                    .and_then(|record| record.popup_title_width)
                    .unwrap_or(0)
                    .max(0);
                let draw_left = draw_left.saturating_add(title_width);
                let popup_font = ppc_popup_control_font(memory, owner, proc_id);
                let (draw_top, draw_bottom) = ppc_popup_box_vertical_bounds(
                    draw_top,
                    draw_bottom,
                    (popup_font.0, popup_font.1),
                );
                let draw_right = draw_right.saturating_sub(1);
                let mut wrote;
                let enabled = memory
                    .read_u8(control + PPC_CONTROL_HILITE_OFFSET)
                    .unwrap_or(0)
                    != 255;
                if ppc_draw_themed_control_rect(
                    memory,
                    gworlds,
                    draw_owner,
                    (draw_top, draw_left, draw_bottom, draw_right),
                    crate::ui_theme::ControlKind::PopupButton,
                    enabled,
                    false,
                ) {
                    wrote = true;
                } else {
                    wrote = ppc_paint_rect_bounds(
                        memory,
                        gworlds,
                        draw_owner,
                        (draw_top, draw_left, draw_bottom, draw_right),
                        ppc_theme_rgb(palette.window_background),
                        None,
                    );
                    for (start, end) in [
                        (
                            (draw_left, draw_top),
                            (draw_right.saturating_sub(1), draw_top),
                        ),
                        (
                            (draw_right.saturating_sub(1), draw_top),
                            (draw_right.saturating_sub(1), draw_bottom.saturating_sub(1)),
                        ),
                        (
                            (draw_right.saturating_sub(1), draw_bottom.saturating_sub(1)),
                            (draw_left, draw_bottom.saturating_sub(1)),
                        ),
                        (
                            (draw_left, draw_bottom.saturating_sub(1)),
                            (draw_left, draw_top),
                        ),
                    ] {
                        wrote |= ppc_line_to(
                            memory,
                            gworlds,
                            draw_owner,
                            start,
                            end,
                            ppc_theme_rgb(palette.frame_dark),
                            None,
                        );
                    }
                    let arrow_left = draw_right.saturating_sub(18).max(draw_left);
                    wrote |= ppc_line_to(
                        memory,
                        gworlds,
                        draw_owner,
                        (arrow_left, draw_top),
                        (arrow_left, draw_bottom.saturating_sub(1)),
                        ppc_theme_rgb(palette.frame_dark),
                        None,
                    );
                    let arrow_h = draw_right.saturating_sub(9);
                    let center_v =
                        draw_top.saturating_add(draw_bottom.saturating_sub(draw_top) / 2);
                    for offset in 0..3i16 {
                        wrote |= ppc_line_to(
                            memory,
                            gworlds,
                            draw_owner,
                            (
                                arrow_h.saturating_sub(offset),
                                center_v.saturating_sub(3 - offset),
                            ),
                            (
                                arrow_h.saturating_add(offset),
                                center_v.saturating_sub(3 - offset),
                            ),
                            ppc_theme_rgb(palette.frame_dark),
                            None,
                        );
                        wrote |= ppc_line_to(
                            memory,
                            gworlds,
                            draw_owner,
                            (
                                arrow_h.saturating_sub(offset),
                                center_v.saturating_add(3 - offset),
                            ),
                            (
                                arrow_h.saturating_add(offset),
                                center_v.saturating_add(3 - offset),
                            ),
                            ppc_theme_rgb(palette.frame_dark),
                            None,
                        );
                    }
                }
                let selected = memory
                    .read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)
                    .unwrap_or(0) as usize;
                let menu_id = record.map_or(0, |record| record.popup_menu_id);
                let selected_text = ppc_popup_control_selected_text(
                    memory,
                    vfs_resources,
                    current_resource_refnum,
                    menu_id,
                    selected,
                );
                let text_left = draw_left.saturating_add(5);
                let text_right = draw_right.saturating_sub(19).max(text_left);
                let display_title = ppc_popup_control_display_title(
                    &selected_text,
                    text_right.saturating_sub(text_left),
                    popup_font.0,
                    popup_font.1,
                );
                if !display_title.is_empty() {
                    let _ = ppc_draw_text_bytes(
                        memory,
                        gworlds,
                        draw_owner,
                        (
                            text_left,
                            draw_top
                                .saturating_add(1)
                                .saturating_add(get_font_metrics(popup_font.0, popup_font.1).ascent),
                        ),
                        popup_font.0,
                        popup_font.1,
                        PPC_QD_TEXT_MODE_SRC_OR,
                        ppc_theme_rgb(palette.frame_dark),
                        None,
                        &display_title,
                    );
                }
                wrote
            }
            // A dialog statText item's control (GetDialogItemAsControl in a
            // control-hierarchy dialog) is drawn by the Dialog Manager from
            // the item's text handle.
            PPC_CONTROL_STATIC_TEXT_PROC => true,
            // A User Pane (kControlUserPaneProc) has no appearance of its
            // own: it draws only through an application draw procedure
            // (Appearance Manager 1.0 docs, "User Pane Control"). Without
            // one, framing its rectangle paints a box over the controls it
            // contains.
            PPC_CONTROL_USER_PANE_PROC => true,
            48..=63 => ppc_draw_slider(
                memory,
                gworlds,
                owner,
                control,
                proc_id,
                (top, left, bottom, right),
                palette,
            ),
            128 | 129 if record.is_some_and(|record| !record.tab_titles.is_empty()) => {
                ppc_draw_tab_control(
                    memory,
                    gworlds,
                    owner,
                    control,
                    record.expect("guarded tab control record"),
                    (top, left, bottom, right),
                    palette,
                    active,
                )
            }
            160..=166 => {
                let title = ppc_read_pstring_bytes(memory, control + PPC_CONTROL_TITLE_OFFSET)
                    .unwrap_or_default();
                let layout = ppc_group_box_layout(
                    record.and_then(|record| record.font_style.as_ref()),
                    proc_id,
                    &title,
                    (top, left, bottom, right),
                );
                let color = ppc_theme_rgb(palette.frame_dark);
                let frame_top = layout.frame_top;
                let mut edges = vec![
                    (frame_top, left, bottom, left.saturating_add(1)),
                    (frame_top, right.saturating_sub(1), bottom, right),
                    (bottom.saturating_sub(1), left, bottom, right),
                ];
                match layout.title_gap {
                    Some((gap_left, gap_right)) => {
                        edges.push((frame_top, left, frame_top.saturating_add(1), gap_left));
                        edges.push((frame_top, gap_right, frame_top.saturating_add(1), right));
                    }
                    None => edges.push((frame_top, left, frame_top.saturating_add(1), right)),
                }
                let mut wrote = false;
                for edge in edges {
                    if edge.0 < edge.2 && edge.1 < edge.3 {
                        wrote |= ppc_paint_rect_bounds(memory, gworlds, owner, edge, color, None);
                    }
                }
                wrote
            }
            _ => ppc_frame_rect(
                &frame_cpu,
                memory,
                gworlds,
                owner,
                ppc_theme_rgb(palette.frame_dark),
                None,
            ),
        }
    };
    let title =
        ppc_read_pstring_bytes(memory, control + PPC_CONTROL_TITLE_OFFSET).unwrap_or_default();
    // Sliders do not display their title.
    // Sliders and tab controls do not display their control title.
    if !title.is_empty() && !(48..=63).contains(&proc_id) && !matches!(proc_id, 128 | 129) {
        // A compact custom CDEF may store a descriptive title while drawing
        // its own icon. When its native drawing code is unavailable, use a
        // bounded placeholder instead of painting that title over adjacent
        // controls. Standard control kinds retain their normal titles.
        let compact_custom = !matches!(proc_id, 0 | 1 | 2 | 16 | 160..=166 | 400..=415 | 1008..=1023)
            && right.saturating_sub(left) <= 20
            && bottom.saturating_sub(top) <= 20;
        let title = if compact_custom { b"?".to_vec() } else { title };
        let title = title
            .into_iter()
            .flat_map(|byte| {
                if byte == 0xc9 {
                    vec![b'.', b'.', b'.']
                } else {
                    vec![byte]
                }
            })
            .collect::<Vec<_>>();
        let font_style = record.and_then(|record| record.font_style.as_ref());
        let mut title_style = ppc_control_title_style(proc_id, font_style);
        if crate::control_manager::is_popup_button_proc(proc_id) && font_style.is_none() {
            let (font, size, face) = ppc_popup_control_font(memory, owner, proc_id);
            title_style.font = font;
            title_style.size = size;
            title_style.face = face | title_style.face;
        } else if use_window_font && font_style.is_none() {
            // useWFont titles use the owning port's text font, size and
            // face at draw time (PowerPlant sets them from a Txtr first).
            title_style.font = memory
                .read_u16_be(owner + PPC_CGRAF_PORT_TX_FONT_OFFSET)
                .unwrap_or(0) as i16;
            title_style.face = memory
                .read_u8(owner + PPC_CGRAF_PORT_TX_FACE_OFFSET)
                .unwrap_or(0);
            let size = memory
                .read_u16_be(owner + PPC_CGRAF_PORT_TX_SIZE_OFFSET)
                .unwrap_or(0) as i16;
            if size > 0 {
                title_style.size = size;
            }
        }
        if matches!(proc_id, 0..=2) {
            (title_style.font, title_style.size) =
                ppc_resolve_system_font(memory, title_style.font, title_style.size);
        }
        let advance =
            ppc_text_width_bytes(title_style.font, title_style.size, title_style.face, &title);
        let metrics = get_font_metrics(title_style.font, title_style.size);
        let (centered_h, centered_v) = crate::control_manager::centered_control_label_origin(
            (top, left, bottom, right),
            advance,
            metrics.ascent,
            metrics.descent,
        );
        let popup = crate::control_manager::is_popup_button_proc(proc_id);
        let mut title_clip_right = right;
        let (title_h, title) = if compact_custom {
            (centered_h, title)
        } else if popup {
            // The popup CDEF draws its label inside the reserved title-width
            // region, justified by the creation value (popupTitleLeftJust 0,
            // CenterJust 1, RightJust -1) and clipped to that region with no
            // ellipsis: Mac OS 8.1 draws "Loadout:" in a 60-pixel title area
            // as "Loadout" (sheepshaver-ppc/34-popup-lists.png), cutting the
            // text at the title area's inset right edge.
            let title_width = record
                .and_then(|record| record.popup_title_width)
                .unwrap_or(0)
                .max(0);
            let popup_left = left.saturating_add(title_width);
            let text_left = left.saturating_add(PPC_POPUP_TITLE_INSET);
            let text_right = popup_left
                .saturating_sub(PPC_POPUP_TITLE_INSET)
                .max(text_left);
            title_clip_right = text_right;
            // The CDEF erases the whole title area (one text line high,
            // centred like the title) to the port background before drawing
            // the label: Mac OS 8.1 shows a white strip behind "Loadout" and
            // "Theme:" on the grey group box (sheepshaver-ppc/34-popup-lists.png).
            if title_width > 0 {
                let color_port = memory
                    .read_u16_be(owner.wrapping_add(6))
                    .is_some_and(|version| version & 0xc000 == 0xc000);
                let back = color_port
                    .then(|| ppc_read_rgb_color(memory, owner + PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET))
                    .flatten()
                    .unwrap_or(PPC_RGB_WHITE);
                let erase_top = centered_v.saturating_sub(metrics.ascent).max(top);
                let erase_bottom = centered_v.saturating_add(metrics.descent).min(bottom);
                if erase_top < erase_bottom {
                    let _ = ppc_paint_rect_bounds(
                        memory,
                        gworlds,
                        owner,
                        (erase_top, left, erase_bottom, popup_left.min(right)),
                        back,
                        None,
                    );
                }
            }
            let slack = text_right.saturating_sub(text_left).saturating_sub(advance).max(0);
            let title_h = match ppc_popup_control_title_justification(memory, control) {
                0 => text_left,
                1 => text_left.saturating_add(slack / 2),
                _ => text_left.saturating_add(slack),
            };
            (title_h, title)
        } else {
            let title_h = match proc_id {
                0 => centered_h,
                1 => {
                    crate::control_manager::standard_checkbox_layout((top, left, bottom, right))
                        .label_left
                }
                2 => {
                    crate::control_manager::standard_radio_button_layout((top, left, bottom, right))
                        .label_left
                }
                160..=166 => left.saturating_add(8),
                _ => left.saturating_add(16),
            };
            (title_h, title)
        };
        let title_v = if (160..=166).contains(&proc_id) {
            // The group box title sits inside the top of the control
            // rectangle; the frame's top edge runs through its middle and
            // breaks around it (ppc_group_box_layout).
            top.saturating_add(metrics.ascent)
        } else {
            centered_v.min(bottom.saturating_sub(1))
        };
        // An inactive control keeps the dimmed palette ink over its own
        // foreground colour, so it still reads as disabled.
        let title_color = title_style
            .foreground
            .filter(|_| active)
            .unwrap_or_else(|| ppc_theme_rgb(palette.frame_dark));
        // Control titles are confined to the control rectangle. This matters
        // for compact custom CDEFs whose title is metadata rather than text
        // intended to be painted beside the control.
        let title_clip = Some((top, left, bottom, title_clip_right));
        if matches!(proc_id, 0 | 1 | 2) && title.contains(&b'\r') {
            let lines: Vec<_> = title.split(|byte| *byte == b'\r').collect();
            let widths: Vec<_> = lines
                .iter()
                .map(|line| {
                    ppc_text_width_bytes(title_style.font, title_style.size, title_style.face, line)
                })
                .collect();
            let origins = crate::control_manager::control_title_line_origins(
                (
                    top,
                    if proc_id == 0 { left } else { title_h },
                    bottom,
                    right,
                ),
                &widths,
                metrics.ascent,
                metrics.descent,
                metrics.leading,
                proc_id == 0,
            );
            for (line, origin) in lines.into_iter().zip(origins) {
                let _ = ppc_draw_text_bytes_styled_clipped(
                    memory,
                    gworlds,
                    owner,
                    origin,
                    title_style.font,
                    title_style.size,
                    PPC_QD_TEXT_MODE_SRC_OR,
                    title_color,
                    None,
                    title_style.face,
                    title_clip,
                    line,
                );
            }
        } else {
            let _ = ppc_draw_text_bytes_styled_clipped(
                memory,
                gworlds,
                owner,
                (title_h, title_v),
                title_style.font,
                title_style.size,
                PPC_QD_TEXT_MODE_SRC_OR,
                title_color,
                None,
                title_style.face,
                title_clip,
                &title,
            );
        }

    }
    framed
}

/// Draw a north tab control: a row of tabs across the top of the control
/// rectangle with the selected tab joined to the framed content pane below.
/// Only the tab strip is erased; the pane belongs to the embedded controls.
/// Mac OS 8 Control Manager Reference (1998), "Tab Controls". Unverified:
/// the platinum tab shading is approximated with the theme frame and
/// background colours.
#[allow(clippy::too_many_arguments)]
fn ppc_draw_tab_control(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    owner: u32,
    control: u32,
    record: &PpcControlRecord,
    bounds: (i16, i16, i16, i16),
    palette: crate::ui_theme::UiThemePalette,
    active: bool,
) -> bool {
    let (top, left, bottom, right) = bounds;
    let strip_bottom = top
        .saturating_add(crate::control_manager::tab_strip_height(record.proc_id))
        .min(bottom);
    let selected = memory
        .read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)
        .unwrap_or(0) as usize;
    let frame = ppc_theme_rgb(palette.frame_dark);
    let background = ppc_theme_rgb(palette.window_background);
    let shade = ppc_theme_rgb(ppc_dim_control_color(
        ppc_dim_control_color(palette.frame_dark, palette.window_background),
        palette.window_background,
    ));
    let (style, rects) = ppc_tab_control_layout(record, bounds);
    let mut wrote = ppc_paint_rect_bounds(
        memory,
        gworlds,
        owner,
        (top, left, strip_bottom, right),
        background,
        None,
    );
    // Content pane frame; its top edge is the tab strip's baseline.
    let pane_top = strip_bottom.saturating_sub(1);
    for edge in [
        (pane_top, left, strip_bottom, right),
        (pane_top, left, bottom, left.saturating_add(1)),
        (pane_top, right.saturating_sub(1), bottom, right),
        (bottom.saturating_sub(1), left, bottom, right),
    ] {
        if edge.0 < edge.2 && edge.1 < edge.3 {
            wrote |= ppc_paint_rect_bounds(memory, gworlds, owner, edge, frame, None);
        }
    }
    let metrics = get_font_metrics(style.font, style.size);
    let title_color = style
        .foreground
        .filter(|_| active)
        .unwrap_or(frame);
    for (index, &(tab_top, tab_left, tab_bottom, tab_right)) in rects.iter().enumerate() {
        if tab_right.saturating_sub(tab_left) < 6 {
            continue;
        }
        let is_selected = index + 1 == selected;
        // The selected tab opens into the pane by covering the baseline.
        let fill_bottom = if is_selected { tab_bottom } else { tab_bottom.saturating_sub(1) };
        let fill = if is_selected { background } else { shade };
        wrote |= ppc_paint_rect_bounds(
            memory,
            gworlds,
            owner,
            (tab_top.saturating_add(1), tab_left.saturating_add(1), fill_bottom, tab_right.saturating_sub(1)),
            fill,
            None,
        );
        for edge in [
            (tab_top, tab_left.saturating_add(2), tab_top.saturating_add(1), tab_right.saturating_sub(2)),
            (tab_top.saturating_add(1), tab_left.saturating_add(1), tab_top.saturating_add(2), tab_left.saturating_add(2)),
            (tab_top.saturating_add(1), tab_right.saturating_sub(2), tab_top.saturating_add(2), tab_right.saturating_sub(1)),
            (tab_top.saturating_add(2), tab_left, fill_bottom, tab_left.saturating_add(1)),
            (tab_top.saturating_add(2), tab_right.saturating_sub(1), fill_bottom, tab_right),
        ] {
            wrote |= ppc_paint_rect_bounds(memory, gworlds, owner, edge, frame, None);
        }
        let title = &record.tab_titles[index];
        let width = ppc_text_width_bytes(style.font, style.size, style.face, title);
        let (h, v) = crate::control_manager::centered_control_label_origin(
            (tab_top, tab_left, tab_bottom, tab_right),
            width,
            metrics.ascent,
            metrics.descent,
        );
        let _ = ppc_draw_text_bytes_styled_clipped(
            memory,
            gworlds,
            owner,
            (h, v),
            style.font,
            style.size,
            PPC_QD_TEXT_MODE_SRC_OR,
            title_color,
            None,
            style.face,
            Some((tab_top, tab_left, tab_bottom, tab_right)),
            title,
        );
    }
    wrote
}

#[cfg(test)]
mod theme_clip_row_tests {
    use super::*;

    #[test]
    fn cached_rows_match_point_queries_for_rectangular_and_complex_regions() {
        let rect = vec![0, 10, 0, 1, 0, 2, 0, 5, 0, 9];
        let complex = regions::ppc_region_storage_from_rows(
            1,
            &[vec![2, 4, 6, 9], vec![2, 4, 6, 9], vec![3, 8], vec![]],
        )
        .unwrap();
        for storage in [&rect, &complex] {
            let mut cache = regions::PpcRegionRowCache::new(Some(storage));
            for v in -1..8 {
                for h in -1..12 {
                    assert_eq!(
                        cache.contains(v, h),
                        regions::ppc_point_in_region_storage(storage, v, h),
                        "point ({h}, {v})"
                    );
                }
            }
        }
        assert!(regions::PpcRegionRowCache::new(None).contains(-20, 30));
        assert!(!regions::PpcRegionRowCache::new(Some(&[0, 1])).contains(0, 0));
    }

    #[test]
    fn predecoded_band_matches_lazy_queries_inside_and_outside_band() {
        let complex = regions::ppc_region_storage_from_rows(
            -2,
            &[vec![-4, -1, 2, 6], vec![-4, -1, 2, 6], vec![-3, 4], vec![], vec![0, 2]],
        )
        .unwrap();
        let rect = vec![0, 10, 0xff, 0xfe, 0xff, 0xfc, 0, 3, 0, 6];
        let malformed = vec![0, 12, 0xff, 0xfe, 0xff, 0xfc, 0, 3, 0, 6, 0, 0];
        for storage in [&complex, &rect, &malformed] {
            for (top, bottom) in [(-1, 2), (-5, 6), (0, 0), (i16::MIN, i16::MAX)] {
                let mut cache = regions::PpcRegionRowCache::for_band(Some(storage), top, bottom);
                for v in -5..8 {
                    for h in -7..9 {
                        assert_eq!(
                            cache.contains(v, h),
                            regions::ppc_point_in_region_storage(storage, v, h),
                            "point ({h}, {v}), band ({top}, {bottom})"
                        );
                    }
                }
            }
        }
        assert!(regions::PpcRegionRowCache::for_band(None, -1, 1).contains(0, 0));
    }

    fn write_test_region_handle(memory: &mut PpcSectionMem, handle: u32, body: u32, storage: &[u8]) {
        memory.write_u32_be(handle, body).unwrap();
        memory.write_bytes(body, storage).unwrap();
    }

    fn make_test_surface(
        depth: u32,
        width: u32,
        height: u32,
        surf_top: i16,
        surf_left: i16,
        fb_mapped_bytes: Option<usize>,
        vis_storage: Option<&[u8]>,
        clip_storage: Option<&[u8]>,
    ) -> (PpcSectionMem, Vec<PpcGWorldRecord>, u32, u32, u32) {
        const PORT: u32 = PPC_MAIN_GWORLD;
        const PIXMAP_HANDLE: u32 = 0x0020_0000;
        const PIXMAP: u32 = 0x0020_0100;
        const VIS_HANDLE: u32 = 0x0020_0200;
        const VIS_BODY: u32 = 0x0020_0300;
        const CLIP_HANDLE: u32 = 0x0020_0400;
        const CLIP_BODY: u32 = 0x0020_0500;
        const FB_BASE: u32 = 0x0030_0000;

        let row_bytes = match depth {
            1 | 2 | 4 => width.div_ceil(8 / depth),
            8 => width,
            16 => width * 2,
            32 => width * 4,
            _ => unreachable!(),
        };
        let fb_len = (row_bytes * height) as usize;
        let mapped_len = fb_mapped_bytes.unwrap_or(fb_len);

        let mut memory = PpcSectionMem::new();
        memory.add_region(PORT, vec![0u8; 0x100]);
        memory.add_region(PIXMAP_HANDLE, vec![0u8; 0x1000]);
        memory.add_region(FB_BASE, vec![0x5Au8; mapped_len]);

        // CGrafPort header: portPixMap handle at +2, portVersion (0xC000) at +6.
        memory.write_u32_be(PORT + 2, PIXMAP_HANDLE).unwrap();
        memory.write_u16_be(PORT + 6, 0xC000).unwrap();
        memory.write_u32_be(PIXMAP_HANDLE, PIXMAP).unwrap();

        // PixMap fields: baseAddr(+0), rowBytes(+4, high bit set), bounds(+6..+14), pixelSize(+32).
        memory.write_u32_be(PIXMAP, FB_BASE).unwrap();
        memory
            .write_u16_be(PIXMAP + 4, 0x8000 | (row_bytes as u16))
            .unwrap();
        memory.write_u16_be(PIXMAP + 6, surf_top as u16).unwrap();
        memory.write_u16_be(PIXMAP + 8, surf_left as u16).unwrap();
        memory
            .write_u16_be(PIXMAP + 10, (surf_top + height as i16) as u16)
            .unwrap();
        memory
            .write_u16_be(PIXMAP + 12, (surf_left + width as i16) as u16)
            .unwrap();
        memory.write_u16_be(PIXMAP + 32, depth as u16).unwrap();

        if let Some(vis) = vis_storage {
            write_test_region_handle(&mut memory, VIS_HANDLE, VIS_BODY, vis);
            memory
                .write_u32_be(PORT + PPC_CGRAF_PORT_VIS_RGN_OFFSET, VIS_HANDLE)
                .unwrap();
        }
        if let Some(clip) = clip_storage {
            write_test_region_handle(&mut memory, CLIP_HANDLE, CLIP_BODY, clip);
            memory
                .write_u32_be(PORT + PPC_CGRAF_PORT_CLIP_RGN_OFFSET, CLIP_HANDLE)
                .unwrap();
        }

        let gworlds = vec![PpcGWorldRecord {
            ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
            port: PORT,
            pixmap_handle: PIXMAP_HANDLE,
            pixmap: PIXMAP,
            base_addr: FB_BASE,
            gdevice: 0,
            width,
            height,
            depth,
            row_bytes,
            pixels_locked: true,
            pixels_no_purge: false,
            private_gdevice: false,
        }];
        (memory, gworlds, PORT, FB_BASE, mapped_len as u32)
    }

    #[allow(clippy::too_many_arguments)]
    fn reference_blit_theme_bitmap_excluding_rect(
        memory: &mut PpcSectionMem,
        gworlds: &[PpcGWorldRecord],
        port: u32,
        top: i16,
        left: i16,
        bitmap: &ThemeBitmap,
        transparent: Option<Rgb8>,
        excluded: Option<(i16, i16, i16, i16)>,
    ) -> bool {
        let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, port) else {
            return false;
        };
        let clip_storage = memory
            .read_u32_be(port.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
            .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
        let vis_storage = memory
            .read_u32_be(port.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
            .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));
        let band_bottom = i32::from(top)
            .saturating_add(i32::try_from(bitmap.height()).unwrap_or(i32::MAX))
            .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        let mut vis_rows =
            regions::PpcRegionRowCache::for_band(vis_storage.as_deref(), top, band_bottom);
        let mut clip_rows =
            regions::PpcRegionRowCache::for_band(clip_storage.as_deref(), top, band_bottom);
        let mut pixels = HashMap::new();
        let rgba = bitmap.rgba();
        let mut wrote = false;
        for y in 0..bitmap.height() {
            for x in 0..bitmap.width() {
                let offset = ((y * bitmap.width() + x) * 4) as usize;
                let rgb = Rgb8 {
                    r: rgba[offset],
                    g: rgba[offset + 1],
                    b: rgba[offset + 2],
                };
                if transparent == Some(rgb) {
                    continue;
                }
                let port_h = i32::from(left) + x as i32;
                let port_v = i32::from(top) + y as i32;
                if excluded.is_some_and(|(t, l, b, r)| {
                    i32::from(t) <= port_v
                        && port_v < i32::from(b)
                        && i32::from(l) <= port_h
                        && port_h < i32::from(r)
                }) {
                    continue;
                }
                let point = surface.local_point((port_h, port_v));
                let port_h = point.0 + i32::from(surface.left);
                let port_v = point.1 + i32::from(surface.top);
                if i16::try_from(port_h)
                    .ok()
                    .zip(i16::try_from(port_v).ok())
                    .is_some_and(|(h, v)| vis_rows.contains(v, h) && clip_rows.contains(v, h))
                {
                    if surface.front_buffer.depth == 32 {
                        let frame = surface.front_buffer;
                        let (Ok(px), Ok(py)) = (u32::try_from(point.0), u32::try_from(point.1))
                        else {
                            continue;
                        };
                        if px >= frame.width || py >= frame.height {
                            continue;
                        }
                        let Some(column) = px.checked_mul(4).filter(|column| {
                            column
                                .checked_add(4)
                                .is_some_and(|end| end <= frame.row_bytes)
                        }) else {
                            continue;
                        };
                        let Some(address) = py
                            .checked_mul(frame.row_bytes)
                            .and_then(|row| row.checked_add(column))
                            .and_then(|offset| frame.base_addr.checked_add(offset))
                        else {
                            continue;
                        };
                        let pixel =
                            (u32::from(rgb.r) << 16) | (u32::from(rgb.g) << 8) | u32::from(rgb.b);
                        wrote |= memory.write_u32_be(address, pixel).is_some();
                    } else {
                        let pixel = *pixels.entry((rgb.r, rgb.g, rgb.b)).or_insert_with(|| {
                            ppc_quickdraw_surface_color_pixel(
                                memory,
                                surface,
                                PpcRgbColor {
                                    red: u16::from(rgb.r) * 0x0101,
                                    green: u16::from(rgb.g) * 0x0101,
                                    blue: u16::from(rgb.b) * 0x0101,
                                },
                            )
                            .unwrap_or(0)
                        });
                        wrote |= ppc_quickdraw_write_raw_pixel(
                            memory,
                            surface.front_buffer,
                            point,
                            pixel,
                        );
                    }
                }
            }
        }
        wrote
    }

    #[test]
    fn span_blit_matches_pixel_reference_across_depths_regions_transparency_and_exclusion() {
        let mut bitmap = ThemeBitmap::new(20, 14, Rgb8 { r: 220, g: 220, b: 220 });
        let palette = [
            Rgb8 { r: 0, g: 0, b: 0 },
            Rgb8 { r: 255, g: 255, b: 255 },
            Rgb8 { r: 255, g: 0, b: 255 }, // transparent key
            Rgb8 { r: 30, g: 120, b: 240 },
            Rgb8 { r: 240, g: 80, b: 20 },
        ];
        {
            let mut ctx = crate::ui_theme::ThemeDrawCtx::new(&mut bitmap);
            for y in 0..14i16 {
                for x in 0..20i16 {
                    let c = palette[((x as usize * 3 + y as usize * 5)) % palette.len()];
                    ctx.fill_rect(
                        crate::ui_theme::ThemeRect {
                            top: y,
                            left: x,
                            bottom: y + 1,
                            right: x + 1,
                        },
                        c,
                    );
                }
            }
        }
        let complex_vis = regions::ppc_region_storage_from_rows(
            -3,
            &[
                vec![-4, 2, 5, 14],
                vec![-4, 2, 5, 14],
                vec![-2, 12],
                vec![],
                vec![-5, 1, 3, 7, 9, 15],
                vec![-5, 1, 3, 7, 9, 15],
                vec![-1, 13],
                vec![-3, 16],
                vec![0, 4, 8, 12],
                vec![-2, 14],
            ],
        )
        .unwrap();
        let rect_clip = vec![0, 10, 0xff, 0xfd, 0xff, 0xfd, 0, 10, 0, 13];
        let trans_key = Some(Rgb8 { r: 255, g: 0, b: 255 });

        for depth in [1u32, 2, 4, 8, 16, 32] {
            for &(transparent, excluded) in &[
                (None, None),
                (trans_key, Some((-1, 1, 6, 9))),
                (None, Some((0, 10, 8, 5))), // empty excluded rect (l >= r)
            ] {
                let (mut fast_mem, gworlds, port, fb_base, fb_len) = make_test_surface(
                    depth,
                    16,
                    12,
                    -2,
                    -3,
                    None,
                    Some(&complex_vis),
                    Some(&rect_clip),
                );
                let (mut ref_mem, _, _, _, _) = make_test_surface(
                    depth,
                    16,
                    12,
                    -2,
                    -3,
                    None,
                    Some(&complex_vis),
                    Some(&rect_clip),
                );
                let fast_wrote = ppc_blit_theme_bitmap_excluding_rect(
                    &mut fast_mem,
                    &gworlds,
                    port,
                    -4,
                    -5,
                    &bitmap,
                    transparent,
                    excluded,
                );
                let ref_wrote = reference_blit_theme_bitmap_excluding_rect(
                    &mut ref_mem,
                    &gworlds,
                    port,
                    -4,
                    -5,
                    &bitmap,
                    transparent,
                    excluded,
                );
                assert_eq!(fast_wrote, ref_wrote, "depth={depth} excluded={excluded:?}");
                let mut fast_bytes = vec![0u8; fb_len as usize];
                let mut ref_bytes = vec![0u8; fb_len as usize];
                fast_mem.read_bytes_into(fb_base, &mut fast_bytes).unwrap();
                ref_mem.read_bytes_into(fb_base, &mut ref_bytes).unwrap();
                assert_eq!(
                    fast_bytes, ref_bytes,
                    "framebuffer mismatch at depth={depth} transparent={transparent:?} excluded={excluded:?}"
                );
            }
        }
    }

    #[test]
    fn span_blit_falls_back_cleanly_across_partial_unmapped_row_tail() {
        let mut bitmap = ThemeBitmap::new(12, 4, Rgb8 { r: 100, g: 150, b: 200 });
        {
            let mut ctx = crate::ui_theme::ThemeDrawCtx::new(&mut bitmap);
            for x in 0..12i16 {
                ctx.fill_rect(
                    crate::ui_theme::ThemeRect {
                        top: 1,
                        left: x,
                        bottom: 2,
                        right: x + 1,
                    },
                    Rgb8 {
                        r: (x * 20) as u8,
                        g: 80,
                        b: 210,
                    },
                );
            }
        }
        for (depth, mapped_bytes) in [(8u32, 18usize), (16, 36), (32, 72)] {
            let (mut fast_mem, gworlds, port, fb_base, fb_len) =
                make_test_surface(depth, 12, 4, 0, 0, Some(mapped_bytes), None, None);
            let (mut ref_mem, _, _, _, _) =
                make_test_surface(depth, 12, 4, 0, 0, Some(mapped_bytes), None, None);
            let fast_wrote = ppc_blit_theme_bitmap_excluding_rect(
                &mut fast_mem,
                &gworlds,
                port,
                0,
                0,
                &bitmap,
                None,
                None,
            );
            let ref_wrote = reference_blit_theme_bitmap_excluding_rect(
                &mut ref_mem,
                &gworlds,
                port,
                0,
                0,
                &bitmap,
                None,
                None,
            );
            assert!(fast_wrote);
            assert_eq!(fast_wrote, ref_wrote);
            let mut fast_bytes = vec![0u8; fb_len as usize];
            let mut ref_bytes = vec![0u8; fb_len as usize];
            fast_mem.read_bytes_into(fb_base, &mut fast_bytes).unwrap();
            ref_mem.read_bytes_into(fb_base, &mut ref_bytes).unwrap();
            assert_eq!(fast_bytes, ref_bytes, "partial-row fallback mismatch at depth={depth}");
        }
    }

    #[test]
    fn retained_dialog_frame_chrome_skips_excluded_interior_and_batches_spans() {
        use crate::memory::write_log;

        // Fullscreen plainDBox whose 1-px frame lies outside the 64x32 surface:
        // excluding content=(0, 0, 32, 64) leaves zero writable pixels, so the
        // pre-check must decline before allocating/drawing a ThemeBitmap.
        let (mut mem, gworlds, _, _, _) = make_test_surface(16, 64, 32, 0, 0, None, None, None);
        assert!(
            ppc_prepare_theme_bitmap_blit(
                &mut mem,
                &gworlds,
                PPC_MAIN_GWORLD,
                -1,
                -1,
                66,
                34,
                Some((0, 0, 32, 64)),
            )
            .is_none(),
            "excluded rect covering the entire clipped surface must short-circuit before allocation"
        );
        // When any edge of the chrome is visible (e.g. top border at y=0),
        // preparation succeeds and only that visible border is written.
        assert!(
            ppc_prepare_theme_bitmap_blit(
                &mut mem,
                &gworlds,
                PPC_MAIN_GWORLD,
                0,
                -1,
                66,
                33,
                Some((1, 0, 32, 64)),
            )
            .is_some(),
            "partially visible chrome must still prepare a blit"
        );
        write_log::start();
        assert!(theme::ppc_draw_retained_dialog_frame_chrome(
            &mut mem,
            &gworlds,
            (0, 0, 32, 64),
            (-1, -1, 33, 65),
            2,
        ));
        let offscreen_writes = write_log::take();
        assert!(
            offscreen_writes.is_empty(),
            "excluded fullscreen interior must issue zero writes, got {}",
            offscreen_writes.len()
        );

        // Partially visible chrome (top border at y=0, content starting at y=1):
        // must write exactly one 128-byte span for row 0 and leave rows 1..32 untouched.
        write_log::start();
        assert!(theme::ppc_draw_retained_dialog_frame_chrome(
            &mut mem,
            &gworlds,
            (1, 0, 32, 64),
            (0, -1, 33, 65),
            2,
        ));
        let top_edge_writes = write_log::take();
        assert_eq!(
            top_edge_writes.len(),
            1,
            "expected exactly one row span for the visible top border, got {top_edge_writes:?}"
        );
        assert_eq!(top_edge_writes[0].1, 128);

        // On-screen plainDBox with fill_content=true (20x10): each row must be
        // written as a single 40-byte span (10 writes total, not 200 scalar writes).
        write_log::start();
        assert!(theme::ppc_draw_retained_dialog_frame(
            &mut mem,
            &gworlds,
            (5, 10, 13, 28),
            (4, 9, 14, 29),
            2,
        ));
        let span_writes = write_log::take();
        assert_eq!(
            span_writes.len(),
            10,
            "expected one batched span write per row (10), got {}",
            span_writes.len()
        );
        assert!(
            span_writes.iter().all(|&(_, len)| len == 40),
            "expected 40-byte (20x16bpp) spans, got {span_writes:?}"
        );
    }
}
