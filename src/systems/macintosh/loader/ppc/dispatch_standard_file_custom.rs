//! Standard File dialogs built from an application's own dialog template.
//!
//! SFPGetFile, SFPPutFile, CustomGetFile and CustomPutFile take the resource
//! ID of a dialog the application supplies, a dialog hook that sees every
//! item the user hits, and a modal-dialog filter that sees every event
//! (Inside Macintosh: Files (1992), chapter 3, "Customizing Your Interface").
//! Such a call builds a real Dialog Manager dialog from the application's
//! 'DLOG' and 'DITL', so the hook can use GetDialogItem and friends on it,
//! and runs it with ModalDialog. A call that names no dialog of its own keeps
//! the host-drawn dialog in `dispatch_standard_file`.

use super::*;
use crate::dialog_manager::{
    evaluate_get_new_dialog_parameters, is_dialog_cancel_key, is_dialog_default_key,
    is_dialog_tab_key, SelectDialogItemTextParameters, DIALOG_ALERT_HIT_OFFSET,
    DIALOG_EDIT_FIELD_OFFSET,
};
use std::collections::{HashSet, VecDeque};

/// Pseudo-items a dialog hook receives and returns. Inside Macintosh: Files
/// (1992), chapter 3, "Writing a Dialog Hook Function".
const PPC_SF_HOOK_FIRST_CALL: i16 = -1;
const PPC_SF_HOOK_LAST_CALL: i16 = -2;
const PPC_SF_HOOK_NULL_EVENT: i16 = 100;
const PPC_SF_HOOK_REBUILD_LIST: i16 = 101;
const PPC_SF_HOOK_OPEN_FOLDER: i16 = 103;
const PPC_SF_HOOK_GO_TO_DESKTOP: i16 = 105;
const PPC_SF_HOOK_GO_TO_PARENT: i16 = 107;
const PPC_SF_HOOK_CHANGE_SELECTION: i16 = 110;
const PPC_SF_HOOK_CHAR_OFFSET: i16 = 0x1000;
/// sfMainDialogRefCon: the reference constant of the main dialog's window,
/// which hooks test before acting on an item.
const PPC_SF_MAIN_DIALOG_REF_CON: u32 = u32::from_be_bytes(*b"stdf");

/// Item numbers shared by every layout: the default button and the list.
const PPC_SF_ITEM_OPEN: i16 = 1;
const PPC_SF_ITEM_EJECT: i16 = 5;
const PPC_SF_ITEM_DESKTOP: i16 = 6;

/// Linkage area and eight parameter words for a callback, rounded up.
const PPC_SF_CALLBACK_FRAME_SIZE: u32 = 64;

pub(super) struct PpcStandardFileCustomContext<'a> {
    pub(super) dialog: PpcDialogDispatchContext<'a>,
    pub(super) operation: PpcStandardFileOperation,
    pub(super) vfs_directories: &'a [PpcVfsDirectory],
    pub(super) vfs_files: &'a [PpcVfsFileRecord],
    pub(super) vfs_resource_files: &'a [PpcVfsResourceFileRecord],
    pub(super) vfs_volumes: &'a [PpcVfsVolumeRecord],
    pub(super) default_dir_id: u32,
    pub(super) working_directories: &'a mut HashMap<i16, ProcessWorkingDirectory>,
    pub(super) next_working_directory_ref_num: &'a mut i16,
}

/// A step the dialog still has to take before it reads the next event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PpcSfCustomStep {
    /// Offer entries from `next` on to the file filter.
    Filter {
        next: usize,
    },
    /// Report `item` to the dialog hook and act on its answer. `key` is the
    /// keystroke a character item stands for.
    Hook {
        item: i16,
        key: Option<PpcQueuedEvent>,
    },
    /// Tell the activation procedure that `item` gained or lost the keyboard.
    Activate {
        item: i16,
        activating: bool,
    },
    Show,
    Draw,
    Finish {
        accepted: bool,
    },
}

/// The guest callback the import is waiting on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PpcSfCustomPending {
    None,
    Hook {
        item: i16,
        key: Option<PpcQueuedEvent>,
    },
    FileFilter {
        next: usize,
    },
    Activate,
}

/// The open folder menu: the screen under it and the row last highlighted.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PpcSfCustomMenu {
    saved_pixels: crate::memory::SavedPixels<(i32, i32, u16)>,
    hover: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PpcStandardFileCustomState {
    pub(super) call: PpcStandardFileCall,
    import_pc: u32,
    caller_sp: u32,
    pub(super) dialog: u32,
    hook: Option<PpcCallbackTarget>,
    /// The application's ModalDialog filter, or zero.
    modal_filter: u32,
    /// CustomGetFile and CustomPutFile pass yourDataPtr to every callback.
    with_data: bool,
    your_data: u32,
    /// The items that can be the keyboard target, in the order Tab activates
    /// them, and the one that is: the caller's list, or CustomPutFile's name
    /// field and file list. Without either the Dialog Manager's active text
    /// field decides who gets a keystroke.
    active_items: Vec<i16>,
    /// The caller passed that list, so its other text fields stay inactive.
    lists_fields: bool,
    active_item: Option<i16>,
    activate: Option<PpcCallbackTarget>,
    file_filter: Option<PpcCallbackTarget>,
    filter_directories: bool,
    filter_pb: u32,
    file_types: Option<Vec<u32>>,
    pub(super) entries: Vec<PpcStandardFileEntry>,
    pub(super) current_dir_id: u32,
    pub(super) selected: Option<usize>,
    /// Current folder first, then each enclosing folder up to the volume.
    folder_chain: Vec<(u32, Vec<u8>)>,
    last_list_click: Option<(u32, usize)>,
    type_select: (Vec<u8>, u32),
    menu: Option<PpcSfCustomMenu>,
    steps: VecDeque<PpcSfCustomStep>,
    pending: PpcSfCustomPending,
    /// CurDirStore and the port as the caller left them.
    saved_cur_dir_store: Option<u32>,
    saved_port: u32,
}

/// Dialog-local rectangles of the items Standard File draws itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct PpcSfCustomRects {
    pub(super) list: Option<(i16, i16, i16, i16)>,
    pub(super) scroll: Option<(i16, i16, i16, i16)>,
    popup: Option<(i16, i16, i16, i16)>,
    volume: Option<(i16, i16, i16, i16)>,
}

fn ppc_sf_custom_is_put(mode: PpcStandardFileMode) -> bool {
    matches!(
        mode,
        PpcStandardFileMode::PutModern | PpcStandardFileMode::PutLegacy
    )
}

fn ppc_sf_custom_is_modern(mode: PpcStandardFileMode) -> bool {
    matches!(
        mode,
        PpcStandardFileMode::GetModern | PpcStandardFileMode::PutModern
    )
}

/// The file list's item number: sfItemFileListUser in the System 7 layouts
/// and getNmList in the original get dialog. The original put dialog names
/// no list item; a dialog that draws one puts it in the user item after the
/// name field.
fn ppc_sf_custom_list_item(mode: PpcStandardFileMode) -> usize {
    if mode == PpcStandardFileMode::PutLegacy {
        8
    } else {
        7
    }
}

/// The name field of a put dialog: sfItemFileNameTextEdit or putName.
fn ppc_sf_custom_name_item(mode: PpcStandardFileMode) -> Option<usize> {
    match mode {
        PpcStandardFileMode::PutModern => Some(10),
        PpcStandardFileMode::PutLegacy => Some(7),
        _ => None,
    }
}

/// The prompt of a put dialog: sfItemPromptStaticText or the original
/// dialog's third item.
fn ppc_sf_custom_prompt_item(mode: PpcStandardFileMode) -> Option<usize> {
    match mode {
        PpcStandardFileMode::PutModern => Some(11),
        PpcStandardFileMode::PutLegacy => Some(3),
        _ => None,
    }
}

/// Whether a hook result dismisses the dialog as cancelled. The System 7
/// layouts and the original put dialog cancel with item 2; the original get
/// dialog's Cancel button is item 3 (getCancel), and its hooks also return 2
/// to cancel.
fn ppc_sf_custom_is_cancel_item(mode: PpcStandardFileMode, item: i16) -> bool {
    item == 2 || (mode == PpcStandardFileMode::GetLegacy && item == 3)
}

/// The item a Cancel keystroke reports.
fn ppc_sf_custom_cancel_item(mode: PpcStandardFileMode) -> i16 {
    if mode == PpcStandardFileMode::GetLegacy {
        3
    } else {
        2
    }
}

/// Whether Standard File can draw in a rectangle of an application's item
/// list: not empty, no wider or taller than a coordinate can express, and far
/// enough from the coordinate limits for the folder menu beside it.
fn ppc_sf_custom_rect_is_usable(rect: &(i16, i16, i16, i16)) -> bool {
    const LIMIT: i16 = 30_000;
    let (top, left, bottom, right) = *rect;
    [top, left, bottom, right]
        .iter()
        .all(|edge| (-LIMIT..=LIMIT).contains(edge))
        && bottom.checked_sub(top).is_some_and(|height| height > 0)
        && right.checked_sub(left).is_some_and(|width| width > 0)
}

pub(super) fn ppc_sf_custom_rects(
    items: &[PpcDialogItemView],
    mode: PpcStandardFileMode,
    folder_chain: &[(u32, Vec<u8>)],
) -> PpcSfCustomRects {
    let user_rect = |number: usize| {
        items
            .get(number - 1)
            .filter(|item| item.is_user_item())
            .map(|item| item.rect)
            .filter(ppc_sf_custom_rect_is_usable)
    };
    let row_height = PPC_STANDARD_FILE_GET_ROW_HEIGHT;
    let tall_enough = |rect: &(i16, i16, i16, i16)| rect.2 - rect.0 >= row_height * 2 + 4;
    let list_item = user_rect(ppc_sf_custom_list_item(mode)).filter(tall_enough);
    // The original get dialog has a separate scroll bar item (getScroll).
    // The other layouts, and an original one whose scroll bar item is empty,
    // keep the scroll bar inside the list item.
    let (list, scroll) = match (mode, list_item) {
        (_, None) => (None, None),
        (PpcStandardFileMode::GetLegacy, Some(list)) if user_rect(8).is_some() => {
            (Some(list), user_rect(8))
        }
        (_, Some((top, left, bottom, right))) if right - left > 32 => (
            Some((top, left, bottom, right - 15)),
            Some((top, right - 16, bottom, right)),
        ),
        (_, Some(list)) => (Some(list), None),
    };
    let whole_list = list
        .map(|list| (list.0, list.1, list.2, scroll.map_or(list.3, |s| s.3)))
        .filter(ppc_sf_custom_rect_is_usable);
    // The System 7 layouts give the folder popup its own item; older
    // layouts get it centred above the list, where System 7 draws it.
    let popup_base = if ppc_sf_custom_is_modern(mode) {
        user_rect(8)
    } else {
        whole_list
            .filter(|list| list.0 >= 24)
            .map(|list| (list.0 - 24, list.1, list.0 - 5, list.1 + 74))
    };
    let popup = popup_base
        .zip(whole_list)
        .map(|(base, list)| ppc_standard_file_folder_popup_rect(base, list, folder_chain));
    PpcSfCustomRects {
        list,
        scroll,
        popup,
        volume: user_rect(4),
    }
}

fn ppc_sf_custom_rows(list: (i16, i16, i16, i16)) -> usize {
    ((list.2 - list.0 - 4) / PPC_STANDARD_FILE_GET_ROW_HEIGHT).max(1) as usize
}

/// The arguments of the four calls that can name a dialog of their own.
struct PpcSfCustomArguments {
    dialog_id: i16,
    hook: u32,
    modal_filter: u32,
    file_filter: u32,
    active_list: u32,
    activate: u32,
    your_data: Option<u32>,
    num_types: i16,
    type_list: u32,
    prompt: u32,
    default_name: u32,
}

fn ppc_sf_custom_arguments(
    operation: PpcStandardFileOperation,
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
) -> Option<PpcSfCustomArguments> {
    let gpr = &cpu.gpr;
    let stack = |memory: &mut PpcSectionMem, index: usize| {
        ppc_parameter_area_slot_addr(gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT + index)
            .and_then(|address| memory.read_u32_be(address))
            .unwrap_or(0)
    };
    Some(match operation {
        // SFPGetFile(where, prompt, fileFilter, numTypes, typeList, dlgHook,
        // reply, dlgID, filterProc).
        PpcStandardFileOperation::SfpGetFile => PpcSfCustomArguments {
            dialog_id: gpr[10] as u16 as i16,
            hook: gpr[8],
            modal_filter: stack(memory, 0),
            file_filter: gpr[5],
            active_list: 0,
            activate: 0,
            your_data: None,
            num_types: gpr[6] as u16 as i16,
            type_list: gpr[7],
            prompt: 0,
            default_name: 0,
        },
        // CustomGetFile(fileFilter, numTypes, typeList, reply, dlgID, where,
        // dlgHook, filterProc, activeList, activate, yourDataPtr).
        PpcStandardFileOperation::CustomGetFile => PpcSfCustomArguments {
            dialog_id: gpr[7] as u16 as i16,
            hook: gpr[9],
            modal_filter: gpr[10],
            file_filter: gpr[3],
            active_list: stack(memory, 0),
            activate: stack(memory, 1),
            your_data: Some(stack(memory, 2)),
            num_types: gpr[4] as u16 as i16,
            type_list: gpr[5],
            prompt: 0,
            default_name: 0,
        },
        // SFPPutFile(where, prompt, origName, dlgHook, reply, dlgID,
        // filterProc).
        PpcStandardFileOperation::SfpPutFile => PpcSfCustomArguments {
            dialog_id: gpr[8] as u16 as i16,
            hook: gpr[6],
            modal_filter: gpr[9],
            file_filter: 0,
            active_list: 0,
            activate: 0,
            your_data: None,
            num_types: -1,
            type_list: 0,
            prompt: gpr[4],
            default_name: gpr[5],
        },
        // CustomPutFile(prompt, defaultName, reply, dlgID, where, dlgHook,
        // filterProc, activeList, activate, yourDataPtr).
        PpcStandardFileOperation::CustomPutFile => PpcSfCustomArguments {
            dialog_id: gpr[6] as u16 as i16,
            hook: gpr[8],
            modal_filter: gpr[9],
            file_filter: 0,
            active_list: gpr[10],
            activate: stack(memory, 0),
            your_data: Some(stack(memory, 1)),
            num_types: -1,
            type_list: 0,
            prompt: gpr[3],
            default_name: gpr[4],
        },
        _ => return None,
    })
}

/// The open resource file whose 'DLOG' a Standard File call names: the
/// first in the search path from the current resource file, as GetResource
/// finds it, or else any other open file that has one.
fn ppc_sf_custom_template_refnum(
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    dialog_id: i16,
) -> Option<i16> {
    let dlog = u32::from_be_bytes(*b"DLOG");
    if ppc_vfs_resource_index(
        vfs_resources,
        current_resource_refnum,
        dlog,
        dialog_id,
        false,
    )
    .is_some()
    {
        return Some(current_resource_refnum);
    }
    vfs_resources
        .iter()
        .filter(|record| {
            record.res_type == dlog
                && record.res_id == dialog_id
                && record.ref_num != PPC_CLOSED_RESOURCE_REF_NUM
        })
        .map(|record| record.ref_num)
        .max()
}

fn ppc_sf_custom_resolve(
    memory: &mut PpcSectionMem,
    proc_ptr: u32,
    rtoc: u32,
) -> Option<PpcCallbackTarget> {
    (proc_ptr != 0)
        .then(|| ppc_resolve_callback_target(memory, proc_ptr, rtoc, None))
        .flatten()
        .filter(|target| memory.read_u32_be(target.entry).is_some())
}

/// Read an activeList: a signed 16-bit count, then that many item numbers.
/// Numbers that cannot name an item, and repeated ones, are left out. A NIL,
/// empty or unreadable list gives no items.
/// Inside Macintosh: Files (1992), pp. 3-46 and 3-51.
fn ppc_sf_custom_active_items(memory: &mut PpcSectionMem, list: u32) -> Vec<i16> {
    let count = (list != 0)
        .then(|| memory.read_u16_be(list))
        .flatten()
        .map_or(0, |count| (count as i16).max(0) as u32);
    if count == 0 || !ppc_memory_can_read_bytes(memory, list, 2 + count * 2) {
        return Vec::new();
    }
    let mut seen = HashSet::new();
    (1..=count)
        .filter_map(|index| memory.read_u16_be(list + index * 2))
        .map(|item| item as i16)
        .filter(|item| *item > 0 && seen.insert(*item))
        .collect()
}

/// The size of the caller's StandardFileReply or SFReply record.
/// Inside Macintosh: Files (1992), chapter 3, "Reply Records".
fn ppc_sf_custom_reply_size(mode: PpcStandardFileMode) -> u32 {
    if ppc_sf_custom_is_modern(mode) {
        88
    } else {
        74
    }
}

/// Build the application's dialog for a call that names one. Returns `None`,
/// leaving the call to the standard dialog, when it names none or the
/// template cannot be used, and an error when the call cannot be answered
/// because its reply record does not lie in writable memory.
fn ppc_sf_custom_start(
    ctx: &mut PpcStandardFileCustomContext<'_>,
) -> Option<Result<PpcStandardFileCustomState, PpcImportAction>> {
    let operation = ctx.operation;
    let mode = operation.mode();
    let arguments = ppc_sf_custom_arguments(operation, ctx.dialog.cpu, ctx.dialog.memory)?;
    if arguments.dialog_id == 0 {
        return None;
    }
    let refnum = ppc_sf_custom_template_refnum(
        ctx.dialog.vfs_resources,
        ctx.dialog.current_resource_refnum,
        arguments.dialog_id,
    )?;
    let dlog_index = ppc_vfs_resource_index(
        ctx.dialog.vfs_resources,
        refnum,
        u32::from_be_bytes(*b"DLOG"),
        arguments.dialog_id,
        false,
    )?;
    let dlog_bytes =
        ppc_vfs_resource_current_bytes(ctx.dialog.memory, &ctx.dialog.vfs_resources[dlog_index]);
    let template = ppc_parse_dialog_template(&dlog_bytes)?;
    let ditl_index = ppc_vfs_resource_index(
        ctx.dialog.vfs_resources,
        refnum,
        u32::from_be_bytes(*b"DITL"),
        template.items_id,
        false,
    )?;
    let ditl_bytes = ctx.dialog.vfs_resources[ditl_index].data.to_vec();
    let template_items = ppc_parse_dialog_items(&ditl_bytes)?;
    let is_put = ppc_sf_custom_is_put(mode);
    // A get dialog is unusable without its list, a put dialog without its
    // name field.
    if is_put {
        let name_item = ppc_sf_custom_name_item(mode)?;
        template_items
            .get(name_item - 1)
            .filter(|item| item.is_edit_text())?;
    } else {
        ppc_sf_custom_rects(&template_items, mode, &[]).list?;
    }
    let file_types = if is_put {
        None
    } else {
        ppc_standard_file_get_type_list(
            ctx.dialog.memory,
            arguments.num_types,
            arguments.type_list,
        )?
    };
    let front = ppc_front_buffer_for_gworld(ctx.dialog.gworlds, PPC_MAIN_GWORLD)?;
    let reply = ppc_standard_file_reply_ptr(mode, ctx.dialog.cpu);
    if reply == 0
        || !ppc_memory_can_write_bytes(ctx.dialog.memory, reply, ppc_sf_custom_reply_size(mode))
    {
        return Some(Err(PpcImportAction::ReturnPreserve));
    }
    let requested_origin = operation.requested_origin(ctx.dialog.cpu, ctx.dialog.memory);
    let bounds = ppc_standard_file_centered_bounds(
        front,
        template.bounds.3.saturating_sub(template.bounds.1),
        template.bounds.2.saturating_sub(template.bounds.0),
        requested_origin,
    );
    let origin = (bounds.0, bounds.1);
    let prompt = (arguments.prompt != 0)
        .then(|| ppc_standard_file_string(ctx.dialog.memory, arguments.prompt, false))
        .filter(|prompt| !prompt.is_empty());
    let mut default_name = if arguments.default_name != 0 {
        ppc_standard_file_string(ctx.dialog.memory, arguments.default_name, false)
    } else {
        Vec::new()
    };
    default_name.truncate(63);
    let rtoc = ctx.dialog.cpu.gpr[2];
    let hook = ppc_sf_custom_resolve(ctx.dialog.memory, arguments.hook, rtoc);
    let file_filter = ppc_sf_custom_resolve(ctx.dialog.memory, arguments.file_filter, rtoc);
    let active_items = ppc_sf_custom_active_items(ctx.dialog.memory, arguments.active_list);
    let activate = ppc_sf_custom_resolve(ctx.dialog.memory, arguments.activate, rtoc);
    let modal_filter = ppc_sf_custom_resolve(ctx.dialog.memory, arguments.modal_filter, rtoc)
        .map_or(0, |_| arguments.modal_filter);
    let saved_port = *ctx.dialog.current_gworld;
    let dialog = ppc_get_new_dialog(
        ctx.dialog.cpu,
        ctx.dialog.process_memory_manager,
        ctx.dialog.memory,
        ctx.dialog.heap_cursor,
        ctx.dialog.heap_limit,
        ctx.dialog.last_mem_error,
        ctx.dialog.handles,
        ctx.dialog.controls,
        ctx.dialog.gworlds,
        ctx.dialog.window_list,
        ctx.dialog.vfs_resources,
        refnum,
        ctx.dialog.last_resource_error,
        ctx.dialog.param_text,
        evaluate_get_new_dialog_parameters(arguments.dialog_id, 0, u32::MAX),
        Some(PpcDialogPlacement {
            origin,
            visible: false,
        }),
    );
    if dialog == 0 {
        return None;
    }
    let _ = ctx.dialog.memory.write_u32_be(
        dialog.wrapping_add(PPC_CGRAF_PORT_WINDOW_REF_CON_OFFSET),
        PPC_SF_MAIN_DIALOG_REF_CON,
    );
    let items = ppc_dialog_items_for_dialog(ctx.dialog.memory, ctx.dialog.handles, dialog)
        .unwrap_or_default();
    let set_text = |ctx: &mut PpcStandardFileCustomContext<'_>, item: usize, text: &[u8]| {
        let Some(item) = items
            .get(item - 1)
            .filter(|item| item.is_text() && item.handle != 0)
        else {
            return;
        };
        ppc_replace_dialog_item_text(
            ctx.dialog.window_list,
            ctx.dialog.param_text,
            ctx.dialog.process_memory_manager,
            ctx.dialog.memory,
            ctx.dialog.heap_cursor,
            ctx.dialog.heap_limit,
            ctx.dialog.last_mem_error,
            ctx.dialog.handles,
            ctx.dialog.controls,
            ctx.dialog.gworlds,
            ctx.dialog.screen_clut,
            ctx.dialog.vfs_resources,
            refnum,
            item.handle,
            text,
        );
    };
    if let (Some(item), Some(prompt)) = (ppc_sf_custom_prompt_item(mode), prompt.as_ref()) {
        set_text(ctx, item, prompt);
    }
    if let Some(item) = ppc_sf_custom_name_item(mode) {
        set_text(ctx, item, &default_name);
        ppc_sf_custom_select_text(ctx, dialog, item);
    }
    let current_dir_id = ppc_standard_file_initial_dir(
        ctx.dialog.memory,
        ctx.dialog.toolbox_startup,
        ctx.vfs_directories,
        ctx.default_dir_id,
    );
    let mut state = PpcStandardFileCustomState {
        call: PpcStandardFileCall {
            mode,
            reply,
            return_address: ctx.dialog.cpu.lr,
            c_strings: false,
        },
        import_pc: ctx.dialog.cpu.pc,
        caller_sp: ctx.dialog.cpu.gpr[1],
        dialog,
        hook,
        modal_filter,
        with_data: arguments.your_data.is_some(),
        your_data: arguments.your_data.unwrap_or(0),
        lists_fields: !active_items.is_empty(),
        active_items,
        active_item: None,
        activate,
        file_filter,
        // CustomGetFile offers folders to the file filter when it lists
        // every type. Inside Macintosh: Files (1992), chapter 3, "Writing a
        // File Filter Function".
        filter_directories: operation == PpcStandardFileOperation::CustomGetFile
            && arguments.num_types == -1,
        filter_pb: 0,
        file_types,
        entries: Vec::new(),
        current_dir_id,
        selected: None,
        folder_chain: Vec::new(),
        last_list_click: None,
        type_select: (Vec::new(), 0),
        menu: None,
        steps: VecDeque::new(),
        pending: PpcSfCustomPending::None,
        saved_cur_dir_store: ctx
            .dialog
            .memory
            .read_u32_be(crate::memory::globals::addr::CUR_DIR_STORE),
        saved_port,
    };
    ppc_sf_custom_show_folder(ctx, &mut state, current_dir_id);
    // With a NIL list CustomPutFile uses the default targets, the name field
    // and the file list. Inside Macintosh: Files (1992), p. 3-46.
    if mode == PpcStandardFileMode::PutModern
        && arguments.active_list == 0
        && ppc_sf_custom_geometry(ctx, &state).is_some_and(|(_, rects)| rects.list.is_some())
    {
        state.active_items = ppc_sf_custom_name_item(mode)
            .into_iter()
            .chain([ppc_sf_custom_list_item(mode)])
            .map(|item| item as i16)
            .collect();
    }
    // Typing starts in the name field of a put dialog and in the list of a
    // get dialog, or in the first listed item if that one is not listed.
    let default_target =
        ppc_sf_custom_name_item(mode).unwrap_or_else(|| ppc_sf_custom_list_item(mode)) as i16;
    let target = if state.active_items.contains(&default_target) {
        Some(default_target)
    } else {
        ppc_sf_custom_next_active_item(ctx, &state)
    };
    if let Some(item) = target {
        ppc_sf_custom_set_target(ctx, &mut state, item);
    }
    state.steps.clear();
    // The hook's first call comes before the dialog is shown.
    state.steps.extend([
        PpcSfCustomStep::Filter { next: 0 },
        PpcSfCustomStep::Hook {
            item: PPC_SF_HOOK_FIRST_CALL,
            key: None,
        },
        PpcSfCustomStep::Show,
    ]);
    if ppc_hle_trace_enabled() {
        eprintln!(
            "[PPC-TRACE] Standard File custom dialog id={} dialog=${dialog:08X} hook=${:08X} filter=${:08X}",
            arguments.dialog_id, arguments.hook, arguments.modal_filter
        );
    }
    Some(Ok(state))
}

/// Open the text field `item` of `dialog` with its whole text selected.
fn ppc_sf_custom_select_text(ctx: &mut PpcStandardFileCustomContext<'_>, dialog: u32, item: usize) {
    let mut allocator = PpcProcessAllocatorView {
        memory_manager: ctx.dialog.process_memory_manager,
    };
    ppc_select_dialog_item_text(
        Some(&mut allocator),
        None,
        ctx.dialog.memory,
        ctx.dialog.heap_cursor,
        ctx.dialog.heap_limit,
        ctx.dialog.last_mem_error,
        ctx.dialog.handles,
        SelectDialogItemTextParameters::new(dialog, item, 0, i16::MAX),
        ctx.dialog.tick_count,
        PPC_QD_TEXT_MODE_SRC_OR,
        PPC_QD_TEXT_SIZE_SYSTEM,
        *ctx.dialog.quickdraw_fore_color,
    );
}

/// The item number of the dialog's open text field.
fn ppc_sf_custom_edit_item(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
) -> Option<i16> {
    ctx.dialog
        .memory
        .read_u16_be(state.dialog + DIALOG_EDIT_FIELD_OFFSET)
        .and_then(|field| (field as i16).checked_add(1))
        .filter(|item| *item > 0)
}

/// The item Tab activates: the next one listed that the dialog has, going
/// back to the first after the last.
fn ppc_sf_custom_next_active_item(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
) -> Option<i16> {
    let count = ppc_dialog_items_for_dialog(ctx.dialog.memory, ctx.dialog.handles, state.dialog)
        .map_or(0, |items| items.len());
    let start = state
        .active_items
        .iter()
        .position(|item| Some(*item) == state.active_item)
        .map_or(0, |index| index + 1);
    let (before, after) = state.active_items.split_at(start);
    after
        .iter()
        .chain(before)
        .copied()
        .find(|item| *item as usize <= count)
}

/// Direct the keyboard to `item`: open it if it is a text field, or else
/// leave the dialog without an open one.
fn ppc_sf_custom_set_target(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
    item: i16,
) {
    state.active_item = Some(item);
    let mode = state.call.mode;
    if ppc_sf_custom_is_put(mode) && item as usize != ppc_sf_custom_list_item(mode) {
        // The default button saves under the typed name again rather than
        // opening the folder selected in the list.
        state.selected = None;
    }
    if ppc_sf_custom_edit_item(ctx, state) == Some(item) {
        return;
    }
    ctx.dialog.toolbox_startup.modal_shift_selection = None;
    let is_edit_text =
        ppc_dialog_items_for_dialog(ctx.dialog.memory, ctx.dialog.handles, state.dialog)
            .and_then(|items| items.get(item as usize - 1).map(|item| item.is_edit_text()))
            .unwrap_or(false);
    if is_edit_text {
        ppc_sf_custom_select_text(ctx, state.dialog, item as usize);
    } else {
        let _ = ctx
            .dialog
            .memory
            .write_u16_be(state.dialog + DIALOG_EDIT_FIELD_OFFSET, u16::MAX);
    }
}

/// Make a listed item the keyboard target, and queue the two calls that tell
/// the activation procedure which item lost the keyboard and which gained it.
/// Inside Macintosh: Files (1992), pp. 3-30 to 3-31, "Writing an Activation
/// Procedure".
fn ppc_sf_custom_activate(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
    item: i16,
) {
    let previous = state.active_item;
    // A text field the application adds without listing it can still be
    // clicked while the default targets apply.
    let can_activate = state.active_items.contains(&item)
        || (!state.lists_fields
            && previous.is_some()
            && ppc_sf_custom_edit_item(ctx, state) == Some(item));
    if previous == Some(item) || !can_activate {
        return;
    }
    ppc_sf_custom_set_target(ctx, state, item);
    ppc_sf_custom_draw_dialog_items(ctx, state);
    state.steps.push_back(PpcSfCustomStep::Draw);
    if let Some(item) = previous {
        state.steps.push_back(PpcSfCustomStep::Activate {
            item,
            activating: false,
        });
    }
    state.steps.push_back(PpcSfCustomStep::Activate {
        item,
        activating: true,
    });
}

/// List `dir_id`, then filter and redraw it.
fn ppc_sf_custom_show_folder(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
    dir_id: u32,
) {
    let is_put = ppc_sf_custom_is_put(state.call.mode);
    state.current_dir_id = dir_id;
    state.entries = ppc_standard_file_get_entries(
        ctx.vfs_directories,
        ctx.vfs_files,
        ctx.vfs_resource_files,
        dir_id,
        state.file_types.as_deref(),
    );
    state.selected = (!is_put && !state.entries.is_empty()).then_some(0);
    state.folder_chain = ppc_standard_file_folder_chain(ctx.vfs_directories, dir_id);
    state.last_list_click = None;
    state
        .steps
        .retain(|step| !matches!(step, PpcSfCustomStep::Filter { .. } | PpcSfCustomStep::Draw));
    state
        .steps
        .extend([PpcSfCustomStep::Filter { next: 0 }, PpcSfCustomStep::Draw]);
}

fn ppc_sf_custom_selected_entry(
    state: &PpcStandardFileCustomState,
) -> Option<&PpcStandardFileEntry> {
    state.selected.and_then(|index| state.entries.get(index))
}

/// The text of the put dialog's name field.
fn ppc_sf_custom_name(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
) -> Vec<u8> {
    let Some(item) = ppc_sf_custom_name_item(state.call.mode) else {
        return Vec::new();
    };
    let handle = ppc_dialog_items_for_dialog(ctx.dialog.memory, ctx.dialog.handles, state.dialog)
        .and_then(|items| items.get(item - 1).map(|item| item.handle))
        .unwrap_or(0);
    let mut name =
        ppc_handle_bytes(ctx.dialog.memory, ctx.dialog.handles, handle).unwrap_or_default();
    name.truncate(63);
    name
}

/// Keep the reply record and the low-memory globals describing the current
/// selection, as a hook finds them on a real system: the hook reads the
/// reply and CurDirStore to learn what the user has selected.
/// Inside Macintosh: Files (1992), chapter 3, "Writing a Dialog Hook
/// Function" and "The Standard File Package low-memory globals".
fn ppc_sf_custom_write_selection(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
) {
    let _ = ctx.dialog.memory.write_u32_be(
        crate::memory::globals::addr::CUR_DIR_STORE,
        state.current_dir_id,
    );
    let reply = state.call.reply;
    let name = if ppc_sf_custom_is_put(state.call.mode) {
        ppc_sf_custom_name(ctx, state)
    } else {
        ppc_sf_custom_selected_entry(state).map_or_else(Vec::new, |entry| entry.name.clone())
    };
    let entry = ppc_sf_custom_selected_entry(state);
    let file_type = entry.map_or(0, |entry| entry.file_type);
    let memory = &mut *ctx.dialog.memory;
    if ppc_sf_custom_is_modern(state.call.mode) {
        // StandardFileReply: sfType, sfFile, sfFlags, sfIsFolder.
        let _ = memory.write_u32_be(reply + 2, file_type);
        let _ = ppc_write_fsspec(
            memory,
            reply + 6,
            PPC_BOOT_VOLUME_REF_NUM,
            state.current_dir_id,
            &name,
        );
        let _ = memory.write_u16_be(reply + 78, entry.map_or(0, |entry| entry.finder_flags));
        let _ = memory.write_u8(
            reply + 80,
            u8::from(entry.is_some_and(|entry| entry.is_directory)),
        );
        let _ = memory.write_u8(reply + 81, 0);
    } else {
        // SFReply: fType, vRefNum, version, fName.
        let _ = memory.write_u32_be(reply + 2, file_type);
        let _ = memory.write_u16_be(reply + 6, PPC_BOOT_VOLUME_REF_NUM as u16);
        let _ = memory.write_u16_be(reply + 8, 0);
        let _ = ppc_write_pstring_bytes(memory, reply + 10, &name);
    }
}

/// Set sfGood and, for an accepted CustomPutFile, sfReplacing.
fn ppc_sf_custom_write_outcome(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
    accepted: bool,
) {
    let reply = state.call.reply;
    let _ = ctx.dialog.memory.write_u8(reply, u8::from(accepted));
    if accepted && state.call.mode == PpcStandardFileMode::PutModern {
        let name = ppc_sf_custom_name(ctx, state);
        let replacing = ppc_fsspec_target_exists(
            ctx.vfs_directories,
            ctx.vfs_files,
            ctx.vfs_resource_files,
            state.current_dir_id,
            &name,
        );
        let _ = ctx.dialog.memory.write_u8(reply + 1, u8::from(replacing));
    }
}

/// The stack pointer the dialog's hook and file filter are entered with.
fn ppc_sf_custom_callback_sp(state: &PpcStandardFileCustomState) -> Option<u32> {
    Some(state.caller_sp.checked_sub(PPC_SF_CALLBACK_FRAME_SIZE)? & !0xF)
}

/// Whether the import was entered from inside one of the dialog's callbacks.
/// A callback returns with the stack pointer it was entered with; a call it
/// makes itself comes from a frame below that.
fn ppc_sf_custom_call_is_nested(
    ctx: &PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
) -> bool {
    let callback_sp = if state.pending == PpcSfCustomPending::None {
        ppc_dialog_callback_sp(
            ctx.dialog.dialog_callback_stack,
            state.dialog,
            state.caller_sp,
        )
    } else {
        ppc_sf_custom_callback_sp(state)
    };
    callback_sp.is_some_and(|callback_sp| ctx.dialog.cpu.gpr[1] < callback_sp)
}

/// Enter a guest callback in a frame below the caller's, so the callee's
/// register saves leave the caller's parameter area alone.
fn ppc_sf_custom_call(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
    target: PpcCallbackTarget,
    arguments: &[u32],
    result: PpcNativeReturnGpr3,
) -> Option<PpcImportAction> {
    let cpu = &mut *ctx.dialog.cpu;
    let memory = &mut *ctx.dialog.memory;
    let frame_sp = ppc_sf_custom_callback_sp(state)?;
    if !memory.preflight_writable_range(frame_sp, state.caller_sp - frame_sp) {
        return None;
    }
    memory.write_u32_be(frame_sp, state.caller_sp)?;
    cpu.gpr[1] = frame_sp;
    let action = install_powerpc_call_arguments(cpu, memory, arguments).and_then(|()| {
        GuestCallEffect::call_guest(
            GuestCallRequest::new(GuestCallTarget {
                isa: GuestIsa::PowerPc,
                entry: target.entry,
                rtoc: target.rtoc,
            }),
            GuestCallContinuation::to_powerpc(
                PPC_GUEST_CALL_RETURN_PC,
                state.import_pc,
                cpu.gpr[2],
                result,
            ),
        )
        .into_ppc_import_action()
    });
    if action.is_none() {
        cpu.gpr[1] = state.caller_sp;
    }
    action
}

/// Restore what a returned callback left changed in the caller's registers.
fn ppc_sf_custom_finish_call(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
) {
    ctx.dialog.cpu.gpr[1] = state.caller_sp;
    ctx.dialog.cpu.lr = state.call.return_address;
}

fn ppc_sf_custom_select_port(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
) {
    *ctx.dialog.current_gworld = state.dialog;
    *ctx.dialog.current_gdevice =
        ppc_gworld_device(ctx.dialog.gworlds, state.dialog).unwrap_or(*ctx.dialog.current_gdevice);
}

/// Call dlgHook(item, theDialog) or, for the System 7 calls,
/// dlgHook(item, theDialog, yourDataPtr).
fn ppc_sf_custom_call_hook(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
    item: i16,
    key: Option<PpcQueuedEvent>,
) -> Option<PpcImportAction> {
    let hook = state.hook?;
    ppc_sf_custom_write_selection(ctx, state);
    ppc_sf_custom_select_port(ctx, state);
    let item_word = item as i32 as u32;
    let action = if state.with_data {
        ppc_sf_custom_call(
            ctx,
            state,
            hook,
            &[item_word, state.dialog, state.your_data],
            PpcNativeReturnGpr3::Mask(0xffff),
        )
    } else {
        ppc_sf_custom_call(
            ctx,
            state,
            hook,
            &[item_word, state.dialog],
            PpcNativeReturnGpr3::Mask(0xffff),
        )
    }?;
    state.pending = PpcSfCustomPending::Hook { item, key };
    Some(action)
}

/// Call activateProc(theDialog, item, activating, yourDataPtr).
fn ppc_sf_custom_call_activate(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
    item: i16,
    activating: bool,
) -> Option<PpcImportAction> {
    let activate = state.activate?;
    ppc_sf_custom_select_port(ctx, state);
    let action = ppc_sf_custom_call(
        ctx,
        state,
        activate,
        &[
            state.dialog,
            item as i32 as u32,
            u32::from(activating),
            state.your_data,
        ],
        PpcNativeReturnGpr3::Preserve,
    )?;
    state.pending = PpcSfCustomPending::Activate;
    Some(action)
}

/// Offer the next listed entry to the file filter, which returns TRUE for
/// an entry the list must not show.
fn ppc_sf_custom_call_file_filter(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
    mut next: usize,
) -> Option<PpcImportAction> {
    let filter = state.file_filter?;
    while !state.filter_directories
        && state
            .entries
            .get(next)
            .is_some_and(|entry| entry.is_directory)
    {
        next += 1;
    }
    let entry = state.entries.get(next)?;
    if state.filter_pb == 0 {
        state.filter_pb = ctx.dialog.process_memory_manager.new_native_ptr(
            ctx.dialog.memory,
            PPC_STANDARD_FILE_FILTER_PB_SIZE,
            true,
        );
        ppc_apply_process_native_allocator(
            ctx.dialog.process_memory_manager,
            ctx.dialog.memory,
            ctx.dialog.heap_cursor,
            ctx.dialog.last_mem_error,
        );
    }
    if state.filter_pb == 0
        || !ppc_standard_file_write_filter_pb(ctx.dialog.memory, state.filter_pb, entry)
    {
        return None;
    }
    let action = if state.with_data {
        ppc_sf_custom_call(
            ctx,
            state,
            filter,
            &[state.filter_pb, state.your_data],
            PpcNativeReturnGpr3::Mask(0xff),
        )
    } else {
        ppc_sf_custom_call(
            ctx,
            state,
            filter,
            &[state.filter_pb],
            PpcNativeReturnGpr3::Mask(0xff),
        )
    }?;
    state.pending = PpcSfCustomPending::FileFilter { next };
    Some(action)
}

fn ppc_sf_custom_geometry(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
) -> Option<((i16, i16, i16, i16), PpcSfCustomRects)> {
    let bounds = ppc_dialog_global_bounds(ctx.dialog.memory, ctx.dialog.gworlds, state.dialog)?;
    let items = ppc_dialog_items_for_dialog(ctx.dialog.memory, ctx.dialog.handles, state.dialog)?;
    Some((
        bounds,
        ppc_sf_custom_rects(&items, state.call.mode, &state.folder_chain),
    ))
}

/// Draw the items Standard File owns: the list, its scroll bar, the folder
/// popup and the volume name. The Dialog Manager draws the rest.
fn ppc_sf_custom_draw(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
) {
    if !ppc_window_is_visible(ctx.dialog.memory, state.dialog) {
        return;
    }
    let Some((bounds, rects)) = ppc_sf_custom_geometry(ctx, state) else {
        return;
    };
    let Some(front) = ppc_front_buffer_for_gworld(ctx.dialog.gworlds, PPC_MAIN_GWORLD) else {
        return;
    };
    let memory = &mut *ctx.dialog.memory;
    let gworlds = &*ctx.dialog.gworlds;
    if let Some(list) = rects.list {
        let rows = ppc_sf_custom_rows(list);
        ppc_standard_file_draw_list_rows(
            memory,
            gworlds,
            front,
            bounds,
            list,
            &state.entries,
            state.selected,
            ppc_sf_custom_is_put(state.call.mode),
            rows,
        );
        if let Some(scroll) = rects.scroll {
            ppc_standard_file_draw_scrollbar_rows(
                memory,
                gworlds,
                bounds,
                scroll,
                state.entries.len(),
                state.selected,
                rows,
            );
        }
    }
    if let Some(volume) = rects.volume {
        ppc_standard_file_draw_volume_label(memory, gworlds, bounds, volume);
    }
    if let Some(popup) = rects.popup {
        ppc_standard_file_draw_folder_popup_button(
            memory,
            gworlds,
            bounds,
            popup,
            &state.folder_chain,
        );
        if state.menu.is_some() {
            ppc_standard_file_draw_folder_menu(
                memory,
                gworlds,
                front,
                bounds,
                popup,
                &state.folder_chain,
            );
        }
    }
}

fn ppc_sf_custom_close_menu(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
) {
    if let Some(menu) = state.menu.take() {
        if let Some(front) = ppc_front_buffer_for_gworld(ctx.dialog.gworlds, PPC_MAIN_GWORLD) {
            ppc_standard_file_restore_pixels(ctx.dialog.memory, &menu.saved_pixels, front);
        }
    }
}

/// Have the Dialog Manager draw the items it owns.
fn ppc_sf_custom_draw_dialog_items(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
) {
    let _ = ppc_draw_dialog(
        ctx.dialog.window_list,
        ctx.dialog.param_text,
        ctx.dialog.memory,
        ctx.dialog.handles,
        ctx.dialog.controls,
        ctx.dialog.gworlds,
        ctx.dialog.screen_clut,
        ctx.dialog.vfs_resources,
        ctx.dialog.current_resource_refnum,
        state.dialog,
    );
}

/// Show the dialog once the hook's first call has returned.
fn ppc_sf_custom_show(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
) {
    let dialog = state.dialog;
    let previous_front =
        ppc_front_visible_process_window(ctx.dialog.memory, ctx.dialog.window_list);
    let was_visible = ppc_window_is_visible(ctx.dialog.memory, dialog);
    let _ = ppc_set_window_visible(ctx.dialog.memory, dialog, true);
    super::dispatch_window::ppc_finalize_window_visibility_transition(
        ctx.dialog.process_memory_manager,
        ctx.dialog.memory,
        ctx.dialog.heap_cursor,
        ctx.dialog.heap_limit,
        ctx.dialog.last_mem_error,
        ctx.dialog.handles,
        ctx.dialog.gworlds,
        ctx.dialog.window_list,
        *ctx.dialog.current_gdevice,
        ctx.dialog.screen_clut,
        ctx.dialog.color_manager_clut,
        ctx.dialog.toolbox_startup,
        ctx.dialog.event_queue,
        ctx.dialog.tick_count,
        ctx.dialog.input,
        dialog,
        was_visible,
        true,
        None,
        previous_front,
    );
    ppc_sf_custom_select_port(ctx, state);
    ppc_sf_custom_draw_dialog_items(ctx, state);
    ppc_sf_custom_draw(ctx, state);
}

/// Dismiss the dialog. The System 7 calls give the hook a last call first.
fn ppc_sf_custom_queue_finish(state: &mut PpcStandardFileCustomState, accepted: bool) {
    state.steps.clear();
    if state.with_data && state.hook.is_some() {
        state.steps.push_back(PpcSfCustomStep::Hook {
            item: PPC_SF_HOOK_LAST_CALL,
            key: None,
        });
    }
    state.steps.push_back(PpcSfCustomStep::Finish { accepted });
}

/// The default button: open the selected folder, or accept the selected
/// file or the typed name.
fn ppc_sf_custom_open(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
) {
    match ppc_sf_custom_selected_entry(state).map(|entry| (entry.is_directory, entry.dir_id)) {
        Some((true, dir_id)) => ppc_sf_custom_show_folder(ctx, state, dir_id),
        Some((false, _)) if !ppc_sf_custom_is_put(state.call.mode) => {
            ppc_sf_custom_queue_finish(state, true);
        }
        _ if ppc_sf_custom_is_put(state.call.mode) => {
            if !ppc_sf_custom_name(ctx, state).is_empty() {
                ppc_sf_custom_queue_finish(state, true);
            }
        }
        _ => {}
    }
}

fn ppc_sf_custom_go_to_parent(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
) {
    if let Some(&(parent, _)) = state.folder_chain.get(1) {
        ppc_sf_custom_show_folder(ctx, state, parent);
    }
}

/// A keystroke directed to the file list: the arrows move the selection,
/// Command-up and Command-down move through folders, and other characters
/// select by name. Inside Macintosh: Files (1992), chapter 3, "Keyboard Equivalents".
fn ppc_sf_custom_key(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
    event: PpcQueuedEvent,
) {
    let character = event.message as u8;
    let key_code = (event.message >> 8) as u8;
    let command = event.modifiers & 0x0100 != 0;
    // A put dialog's list shows files, but only its folders can be selected.
    let is_put = ppc_sf_custom_is_put(state.call.mode);
    let selectable =
        |entries: &[PpcStandardFileEntry], index: usize| !is_put || entries[index].is_directory;
    let count = state.entries.len();
    let up = key_code == 0x7e || character == 0x1e;
    let down = key_code == 0x7d || character == 0x1f;
    state.last_list_click = None;
    if up && command {
        ppc_sf_custom_go_to_parent(ctx, state);
    } else if down && command {
        if ppc_sf_custom_selected_entry(state).is_some_and(|entry| entry.is_directory) {
            ppc_sf_custom_open(ctx, state);
        }
    } else if up {
        let above = 0..state.selected.unwrap_or(0).min(count);
        state.selected = above
            .rev()
            .find(|index| selectable(&state.entries, *index))
            .or(state.selected);
        state.steps.push_back(PpcSfCustomStep::Draw);
    } else if down {
        let mut below = state.selected.map_or(0, |index| index + 1)..count;
        state.selected = below
            .find(|index| selectable(&state.entries, *index))
            .or(state.selected);
        state.steps.push_back(PpcSfCustomStep::Draw);
    } else if character >= 0x20 && character != 0x7f && !command {
        let key_thresh = ctx
            .dialog
            .memory
            .read_u16_be(crate::memory::globals::addr::KEY_THRESH)
            .filter(|&ticks| ticks != 0)
            .unwrap_or(crate::memory::globals::DEFAULT_AUTO_KEY_THRESHOLD_TICKS);
        if let Some(index) = ppc_standard_file_type_select(
            &mut state.type_select,
            &state.entries,
            character,
            event.when,
            u32::from(key_thresh) * 2,
        )
        .and_then(|index| {
            // Past the last name the last entry is selected.
            (index..count)
                .chain((0..index).rev())
                .find(|index| selectable(&state.entries, *index))
        }) {
            state.selected = Some(index);
            state.steps.push_back(PpcSfCustomStep::Draw);
        }
    }
}

/// Act on the item the hook returned for `sent`. A hook returns the item it
/// was given to let Standard File handle it, another item to have that one
/// handled instead, or sfHookNullEvent to have nothing done.
fn ppc_sf_custom_apply(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
    sent: i16,
    result: i16,
    key: Option<PpcQueuedEvent>,
) {
    if ppc_hle_trace_enabled() && sent != PPC_SF_HOOK_NULL_EVENT {
        eprintln!(
            "[PPC-TRACE] Standard File dialog=${:08X} hook item {sent} -> {result}",
            state.dialog
        );
    }
    if matches!(sent, PPC_SF_HOOK_FIRST_CALL | PPC_SF_HOOK_LAST_CALL) {
        return;
    }
    let mode = state.call.mode;
    match result {
        PPC_SF_ITEM_OPEN => ppc_sf_custom_open(ctx, state),
        item if ppc_sf_custom_is_cancel_item(mode, item) => {
            ppc_sf_custom_queue_finish(state, false);
        }
        PPC_SF_ITEM_EJECT | PPC_SF_HOOK_NULL_EVENT => {}
        PPC_SF_ITEM_DESKTOP | PPC_SF_HOOK_GO_TO_DESKTOP => {
            ppc_sf_custom_show_folder(ctx, state, PPC_ROOT_DIR_ID);
        }
        PPC_SF_HOOK_REBUILD_LIST => {
            let dir_id = state.current_dir_id;
            ppc_sf_custom_show_folder(ctx, state, dir_id);
        }
        PPC_SF_HOOK_OPEN_FOLDER => {
            if ppc_sf_custom_selected_entry(state).is_some_and(|entry| entry.is_directory) {
                ppc_sf_custom_open(ctx, state);
            }
        }
        PPC_SF_HOOK_GO_TO_PARENT => ppc_sf_custom_go_to_parent(ctx, state),
        PPC_SF_HOOK_CHANGE_SELECTION if ppc_sf_custom_is_modern(mode) => {
            // The hook has put the item to select in the reply's sfFile.
            let name = ppc_read_pstring_bytes(ctx.dialog.memory, state.call.reply + 12)
                .unwrap_or_default();
            if let Some(index) = state
                .entries
                .iter()
                .position(|entry| entry.name.eq_ignore_ascii_case(&name))
            {
                state.selected = Some(index);
                state.steps.push_back(PpcSfCustomStep::Draw);
            }
        }
        item if item == sent && item >= PPC_SF_HOOK_CHAR_OFFSET => {
            if let Some(event) = key {
                ppc_sf_custom_key(ctx, state, event);
            }
        }
        _ => {}
    }
}

/// Whether `local` is in a text field that the active list leaves out.
fn ppc_sf_custom_unlisted_field_at(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
    local: (i16, i16),
) -> bool {
    ppc_dialog_items_for_dialog(ctx.dialog.memory, ctx.dialog.handles, state.dialog)
        .unwrap_or_default()
        .iter()
        .enumerate()
        .any(|(index, item)| {
            item.is_edit_text()
                && ppc_standard_file_point_in_rect(local, item.rect)
                && !i16::try_from(index + 1)
                    .is_ok_and(|number| state.active_items.contains(&number))
        })
}

/// Whether Standard File rather than the Dialog Manager handles `event`:
/// presses in the items it draws, the default and cancel keys, and the keys
/// that select in the file list. A text field with the keyboard focus gets
/// every other key. With an active list, Standard File also has Tab, the
/// keys typed while no text field is active, and presses in text fields the
/// list leaves out.
fn ppc_sf_custom_owns_event(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &PpcStandardFileCustomState,
    event: &PpcQueuedEvent,
) -> bool {
    match event.what {
        1 => ppc_sf_custom_geometry(ctx, state).is_some_and(|(bounds, rects)| {
            let local = (
                event.where_v.saturating_sub(bounds.0),
                event.where_h.saturating_sub(bounds.1),
            );
            [rects.list, rects.scroll, rects.popup]
                .into_iter()
                .flatten()
                .any(|rect| ppc_standard_file_point_in_rect(local, rect))
                || (state.lists_fields
                    && state.active_item.is_some()
                    && ppc_sf_custom_unlisted_field_at(ctx, state, local))
        }),
        3 | 5 => {
            let character = event.message as u8;
            let key_code = (event.message >> 8) as u8;
            let editing = ppc_sf_custom_edit_item(ctx, state).is_some();
            let selects = if editing {
                matches!(character, 0x1e | 0x1f)
            } else {
                true
            };
            (selects && !ppc_sf_custom_is_put(state.call.mode))
                || (state.active_item.is_some()
                    && (!editing || is_dialog_tab_key(character, key_code)))
                || is_dialog_default_key(character, key_code)
                || is_dialog_cancel_key(character, key_code, event.modifiers)
        }
        _ => false,
    }
}

/// Handle an event `ppc_sf_custom_owns_event` claimed, queueing the hook
/// call for the item it amounts to.
fn ppc_sf_custom_handle_event(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
    event: PpcQueuedEvent,
) {
    let mode = state.call.mode;
    let hook = |item: i16, key: Option<PpcQueuedEvent>| PpcSfCustomStep::Hook { item, key };
    if event.what != 1 {
        let character = event.message as u8;
        let key_code = (event.message >> 8) as u8;
        if is_dialog_default_key(character, key_code) {
            state.steps.push_back(hook(PPC_SF_ITEM_OPEN, None));
        } else if is_dialog_cancel_key(character, key_code, event.modifiers) {
            state
                .steps
                .push_back(hook(ppc_sf_custom_cancel_item(mode), None));
        } else if state.active_item.is_some() && is_dialog_tab_key(character, key_code) {
            if let Some(item) = ppc_sf_custom_next_active_item(ctx, state) {
                ppc_sf_custom_activate(ctx, state, item);
            }
        } else if state
            .active_item
            .is_some_and(|item| item as usize != ppc_sf_custom_list_item(mode))
            && ppc_sf_custom_edit_item(ctx, state).is_none()
        {
            // The keyboard target is an item of the application's own, whose
            // keystrokes its modal-dialog filter handles.
        } else if ppc_sf_custom_is_modern(mode) {
            // The System 7 calls report a keystroke to the hook as
            // sfHookCharOffset plus its character.
            state.steps.push_back(hook(
                PPC_SF_HOOK_CHAR_OFFSET + i16::from(character),
                Some(event),
            ));
        } else {
            ppc_sf_custom_key(ctx, state, event);
        }
        return;
    }
    let Some((bounds, rects)) = ppc_sf_custom_geometry(ctx, state) else {
        return;
    };
    let local = (
        event.where_v.saturating_sub(bounds.0),
        event.where_h.saturating_sub(bounds.1),
    );
    let inside = |rect: Option<(i16, i16, i16, i16)>| {
        rect.is_some_and(|rect| ppc_standard_file_point_in_rect(local, rect))
    };
    let last_list_click = state.last_list_click.take();
    let rows = rects.list.map_or(1, ppc_sf_custom_rows);
    if inside(rects.popup) {
        let popup = rects.popup.unwrap();
        if let Some(front) = ppc_front_buffer_for_gworld(ctx.dialog.gworlds, PPC_MAIN_GWORLD) {
            let menu =
                ppc_standard_file_global_rect(bounds, ppc_standard_file_folder_menu_rect(popup));
            state.menu = Some(PpcSfCustomMenu {
                saved_pixels: ppc_standard_file_save_pixels(ctx.dialog.memory, front, menu),
                hover: None,
            });
            ppc_standard_file_draw_folder_menu(
                ctx.dialog.memory,
                ctx.dialog.gworlds,
                front,
                bounds,
                popup,
                &state.folder_chain,
            );
        }
    } else if inside(rects.list) {
        let list = rects.list.unwrap();
        ppc_sf_custom_activate(ctx, state, ppc_sf_custom_list_item(mode) as i16);
        if state.entries.is_empty() {
            return;
        }
        let row = ((local.0 - list.0 - 2) / PPC_STANDARD_FILE_GET_ROW_HEIGHT).max(0) as usize;
        let index = ppc_standard_file_first_visible_row(state.selected, rows).saturating_add(row);
        let double_time = ctx
            .dialog
            .memory
            .read_u32_be(crate::memory::globals::addr::DOUBLE_TIME)
            .unwrap_or(PPC_DEFAULT_DOUBLE_TIME_TICKS);
        // The first click can scroll the list, so the second opens its selection.
        let double_click = last_list_click.is_some_and(|(when, last_row)| {
            last_row == row && event.when.wrapping_sub(when) <= double_time
        });
        if double_click {
            state.steps.push_back(hook(PPC_SF_ITEM_OPEN, None));
        } else if index < state.entries.len() {
            // A put dialog lists files only to show what a name would
            // replace; its folders alone can be selected.
            let selectable = !ppc_sf_custom_is_put(mode) || state.entries[index].is_directory;
            state.selected = selectable.then_some(index);
            state.last_list_click = Some((event.when, row));
            state.steps.push_back(PpcSfCustomStep::Draw);
            state
                .steps
                .push_back(hook(ppc_sf_custom_list_item(mode) as i16, None));
        }
    } else if inside(rects.scroll) && !state.entries.is_empty() {
        let scroll = rects.scroll.unwrap();
        let relative_v = local.0 - scroll.0;
        let height = scroll.2 - scroll.0;
        let last = state.entries.len() - 1;
        let selected = state.selected.unwrap_or(0);
        state.selected = Some(if relative_v < 16 {
            selected.saturating_sub(1)
        } else if relative_v >= height - 16 {
            (selected + 1).min(last)
        } else if relative_v < height / 2 {
            selected.saturating_sub(rows)
        } else {
            (selected + rows).min(last)
        });
        state.steps.push_back(PpcSfCustomStep::Draw);
    }
}

/// One pass while the folder menu is open: a press or release on a row
/// shows that folder, one elsewhere closes the menu.
fn ppc_sf_custom_track_menu(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
) {
    let Some((bounds, rects)) = ppc_sf_custom_geometry(ctx, state) else {
        ppc_sf_custom_close_menu(ctx, state);
        return;
    };
    let Some(popup) = rects.popup else {
        ppc_sf_custom_close_menu(ctx, state);
        return;
    };
    let event = ctx
        .dialog
        .event_queue
        .iter()
        .position(|event| matches!(event.what, 1 | 2))
        .and_then(|index| ctx.dialog.event_queue.remove(index));
    if let Some(event) = event {
        let local = (
            event.where_v.saturating_sub(bounds.0),
            event.where_h.saturating_sub(bounds.1),
        );
        if let Some(row) = ppc_standard_file_folder_menu_row(&state.folder_chain, popup, local) {
            ppc_sf_custom_close_menu(ctx, state);
            let dir_id = state.folder_chain[row].0;
            if dir_id != state.current_dir_id {
                ppc_sf_custom_show_folder(ctx, state, dir_id);
            }
        } else if !(event.what == 2 && ppc_standard_file_point_in_rect(local, popup)) {
            // Releasing on the popup button leaves the menu open for a second click.
            ppc_sf_custom_close_menu(ctx, state);
        }
    }
    let hover =
        ppc_standard_file_folder_menu_hover(ctx.dialog.memory, bounds, &state.folder_chain, popup);
    if let Some(menu) = state.menu.as_mut().filter(|menu| menu.hover != hover) {
        menu.hover = hover;
        if let Some(front) = ppc_front_buffer_for_gworld(ctx.dialog.gworlds, PPC_MAIN_GWORLD) {
            ppc_standard_file_draw_folder_menu(
                ctx.dialog.memory,
                ctx.dialog.gworlds,
                front,
                bounds,
                popup,
                &state.folder_chain,
            );
        }
    }
}

/// Read and handle one event. Returns the action that ends this dispatch,
/// or `None` once steps are queued for the dispatch to carry on with.
fn ppc_sf_custom_modal_pass(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    state: &mut PpcStandardFileCustomState,
) -> Option<PpcImportAction> {
    let idle = || PpcImportAction::Yield(u64::MAX);
    ppc_sf_custom_select_port(ctx, state);
    let resumed = ctx.dialog.cpu.lr == ctx.dialog.cpu.pc;
    if state.menu.is_some() && !resumed {
        ppc_sf_custom_track_menu(ctx, state);
        return state.steps.is_empty().then(idle);
    }
    if !resumed {
        // The hook may have opened another text field.
        if let Some(item) = ppc_sf_custom_edit_item(ctx, state) {
            ppc_sf_custom_activate(ctx, state, item);
            if !state.steps.is_empty() {
                return None;
            }
        }
    }
    let mut filter_result = ppc_finish_modal_filter(
        ctx.dialog.cpu,
        ctx.dialog.memory,
        ctx.dialog.dialog_callback_stack,
    );
    // The application's filter sees each event first; what it declines goes
    // to Standard File's own items before the Dialog Manager's.
    let owned = match filter_result.as_mut() {
        Some(result) if !result.handled => match result.event {
            Some(event) if ppc_sf_custom_owns_event(ctx, state, &event) => {
                result.event = None;
                Some(event)
            }
            _ => None,
        },
        Some(_) => None,
        None if state.modal_filter == 0 && !resumed => {
            let index = ppc_matching_event_index(
                ctx.dialog.event_queue,
                PPC_MODAL_DIALOG_EVENT_MASK,
                false,
            );
            let event = index.and_then(|index| ctx.dialog.event_queue.get(index).copied());
            match (index, event) {
                (Some(index), Some(event)) if ppc_sf_custom_owns_event(ctx, state, &event) => {
                    ctx.dialog.event_queue.remove(index)
                }
                _ => None,
            }
        }
        None => None,
    };
    let update = filter_result
        .as_ref()
        .and_then(|result| result.event)
        .or_else(|| {
            ppc_matching_event_index(ctx.dialog.event_queue, PPC_MODAL_DIALOG_EVENT_MASK, false)
                .and_then(|index| ctx.dialog.event_queue.get(index).copied())
        })
        .is_some_and(|event| event.what == 6 && event.message == state.dialog);
    if let Some(event) = owned {
        ppc_sf_custom_handle_event(ctx, state, event);
        if filter_result.is_none() {
            return state.steps.is_empty().then(idle);
        }
    }
    let item_hit_ptr = ctx
        .dialog
        .window_list
        .dialog_private_address(state.dialog, DIALOG_ALERT_HIT_OFFSET);
    ctx.dialog.cpu.gpr[3] = state.modal_filter;
    ctx.dialog.cpu.gpr[4] = item_hit_ptr;
    let pass = ppc_modal_dialog(
        ctx.dialog.window_list,
        ctx.dialog.param_text,
        ctx.dialog.cpu,
        ctx.dialog.process_memory_manager,
        ctx.dialog.memory,
        ctx.dialog.heap_cursor,
        ctx.dialog.heap_limit,
        ctx.dialog.last_mem_error,
        ctx.dialog.handles,
        ctx.dialog.controls,
        ctx.dialog.gworlds,
        ctx.dialog.current_gworld,
        ctx.dialog.current_gdevice,
        ctx.dialog.screen_clut,
        *ctx.dialog.quickdraw_fore_color,
        ctx.dialog.input,
        ctx.dialog.tick_count,
        ctx.dialog.event_queue,
        ctx.dialog.dialog_callback_stack,
        ctx.dialog.vfs_resources,
        ctx.dialog.current_resource_refnum,
        filter_result,
        ctx.dialog.toolbox_startup,
    );
    let action = match pass {
        PpcModalDialogPass::CallFilter(launch) => {
            let action = ppc_call_modal_filter(
                ctx.dialog.cpu,
                ctx.dialog.memory,
                ctx.dialog.dialog_callback_stack,
                launch,
            );
            if state.with_data {
                // The System 7 calls' filters take yourDataPtr as a fourth
                // argument.
                ctx.dialog.cpu.gpr[6] = state.your_data;
            }
            return Some(action);
        }
        PpcModalDialogPass::Done(action) => action,
    };
    if matches!(action, PpcImportAction::Yield(_)) {
        // The Dialog Manager opens the text field the user clicks.
        if let Some(item) = ppc_sf_custom_edit_item(ctx, state) {
            ppc_sf_custom_activate(ctx, state, item);
        }
    }
    if update {
        // The Dialog Manager has just redrawn its items for the update.
        ppc_sf_custom_draw(ctx, state);
    }
    match action {
        PpcImportAction::ReturnPreserve => {
            let item = ctx.dialog.memory.read_u16_be(item_hit_ptr).unwrap_or(0) as i16;
            let _ = ctx.dialog.memory.write_u16_be(item_hit_ptr, 0);
            if item <= 0 {
                return state.steps.is_empty().then(idle);
            }
            ppc_sf_custom_activate(ctx, state, item);
            state
                .steps
                .push_back(PpcSfCustomStep::Hook { item, key: None });
            None
        }
        PpcImportAction::Yield(_) if state.steps.is_empty() => {
            // Hooks get a null event whenever nothing else happened.
            if state.hook.is_none() {
                return Some(action);
            }
            state.steps.push_back(PpcSfCustomStep::Hook {
                item: PPC_SF_HOOK_NULL_EVENT,
                key: None,
            });
            None
        }
        PpcImportAction::Yield(_) => None,
        action => Some(action),
    }
}

/// Close the dialog and fill in the reply record.
fn ppc_sf_custom_finish(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    mut state: PpcStandardFileCustomState,
    accepted: bool,
) -> PpcImportAction {
    let mode = state.call.mode;
    let reply = state.call.reply;
    let name = ppc_sf_custom_name(ctx, &state);
    ppc_sf_custom_close_menu(ctx, &mut state);
    ppc_standard_file_dispose_filter_pb(
        ctx.dialog.process_memory_manager,
        ctx.dialog.memory,
        ctx.dialog.heap_cursor,
        ctx.dialog.last_mem_error,
        state.filter_pb,
    );
    ppc_teardown_dialog(&mut ctx.dialog, state.dialog, true);
    if ctx
        .dialog
        .gworlds
        .iter()
        .any(|record| record.port == state.saved_port)
    {
        *ctx.dialog.current_gworld = state.saved_port;
        *ctx.dialog.current_gdevice = ppc_gworld_device(ctx.dialog.gworlds, state.saved_port)
            .unwrap_or(*ctx.dialog.current_gdevice);
    }
    // CurDirStore doubles as the File Manager's default directory here, so
    // it goes back to the caller's value; the folder is remembered apart.
    if let Some(cur_dir_store) = state.saved_cur_dir_store {
        let _ = ctx
            .dialog
            .memory
            .write_u32_be(crate::memory::globals::addr::CUR_DIR_STORE, cur_dir_store);
    }
    ppc_standard_file_remember_folder(
        ctx.dialog.memory,
        ctx.dialog.toolbox_startup,
        state.current_dir_id,
    );
    let selected = ppc_sf_custom_selected_entry(&state).filter(|entry| !entry.is_directory);
    if accepted && ppc_sf_custom_is_put(mode) && !name.is_empty() {
        let replacing = ppc_fsspec_target_exists(
            ctx.vfs_directories,
            ctx.vfs_files,
            ctx.vfs_resource_files,
            state.current_dir_id,
            &name,
        );
        let vref = if mode == PpcStandardFileMode::PutLegacy {
            ppc_standard_file_working_directory_ref(
                PPC_BOOT_VOLUME_REF_NUM,
                state.current_dir_id,
                ctx.vfs_volumes,
                ctx.working_directories,
                ctx.next_working_directory_ref_num,
            )
        } else {
            PPC_BOOT_VOLUME_REF_NUM
        };
        ppc_standard_file_write_put_reply(
            ctx.dialog.memory,
            mode,
            reply,
            vref,
            state.current_dir_id,
            &name,
            replacing,
            false,
        );
    } else if let Some(entry) = selected.filter(|_| accepted && !ppc_sf_custom_is_put(mode)) {
        let legacy_wd_ref = if mode == PpcStandardFileMode::GetLegacy {
            ppc_standard_file_working_directory_ref(
                PPC_BOOT_VOLUME_REF_NUM,
                entry.dir_id,
                ctx.vfs_volumes,
                ctx.working_directories,
                ctx.next_working_directory_ref_num,
            )
        } else {
            PPC_BOOT_VOLUME_REF_NUM
        };
        ppc_standard_file_write_get_reply(ctx.dialog.memory, mode, reply, entry, legacy_wd_ref);
    } else {
        ppc_standard_file_write_cancel_reply(ctx.dialog.memory, mode, reply);
    }
    if ppc_hle_trace_enabled() {
        eprintln!(
            "[PPC-TRACE] Standard File dialog=${:08X} closed accepted={accepted}",
            state.dialog
        );
    }
    PpcImportAction::ReturnPreserve
}

fn ppc_sf_custom_run(
    ctx: &mut PpcStandardFileCustomContext<'_>,
    mut state: PpcStandardFileCustomState,
) -> PpcImportAction {
    let resumed = ctx.dialog.cpu.lr == ctx.dialog.cpu.pc;
    match std::mem::replace(&mut state.pending, PpcSfCustomPending::None) {
        PpcSfCustomPending::None => {
            // A different caller means the call that owned the dialog is
            // gone; close its dialog as cancelled.
            if !resumed && ctx.dialog.cpu.lr != state.call.return_address {
                return ppc_sf_custom_finish(ctx, state, false);
            }
        }
        PpcSfCustomPending::Hook { item, key } => {
            if !resumed {
                return ppc_sf_custom_finish(ctx, state, false);
            }
            let result = ctx.dialog.cpu.gpr[3] as u16 as i16;
            ppc_sf_custom_finish_call(ctx, &state);
            ppc_sf_custom_apply(ctx, &mut state, item, result, key);
            if state.steps.is_empty() {
                // Let the host run before the next event is read.
                ctx.dialog.toolbox_startup.standard_file_custom = Some(state);
                return PpcImportAction::Yield(u64::MAX);
            }
        }
        PpcSfCustomPending::Activate => {
            if !resumed {
                return ppc_sf_custom_finish(ctx, state, false);
            }
            ppc_sf_custom_finish_call(ctx, &state);
        }
        PpcSfCustomPending::FileFilter { next } => {
            if !resumed {
                return ppc_sf_custom_finish(ctx, state, false);
            }
            let excluded = ctx.dialog.cpu.gpr[3] & 0xff != 0;
            ppc_sf_custom_finish_call(ctx, &state);
            let next = if excluded && next < state.entries.len() {
                state.entries.remove(next);
                next
            } else {
                next.saturating_add(1)
            };
            state.steps.push_front(PpcSfCustomStep::Filter { next });
        }
    }
    loop {
        let action = match state.steps.pop_front() {
            Some(PpcSfCustomStep::Filter { next }) => {
                let action = ppc_sf_custom_call_file_filter(ctx, &mut state, next);
                if action.is_none() {
                    let is_put = ppc_sf_custom_is_put(state.call.mode);
                    state.selected = (!is_put && !state.entries.is_empty()).then_some(0);
                }
                action
            }
            Some(PpcSfCustomStep::Hook { item, key }) => {
                // The hook's last call can read the outcome in the reply.
                if let Some(&PpcSfCustomStep::Finish { accepted }) = state.steps.front() {
                    if item == PPC_SF_HOOK_LAST_CALL {
                        ppc_sf_custom_write_outcome(ctx, &state, accepted);
                    }
                }
                let action = ppc_sf_custom_call_hook(ctx, &mut state, item, key);
                if action.is_none() {
                    ppc_sf_custom_apply(ctx, &mut state, item, item, key);
                }
                // A null event that reaches no hook still ends the pass.
                action.or_else(|| {
                    (item == PPC_SF_HOOK_NULL_EVENT).then_some(PpcImportAction::Yield(u64::MAX))
                })
            }
            Some(PpcSfCustomStep::Activate { item, activating }) => {
                ppc_sf_custom_call_activate(ctx, &mut state, item, activating)
            }
            Some(PpcSfCustomStep::Show) => {
                ppc_sf_custom_show(ctx, &state);
                None
            }
            Some(PpcSfCustomStep::Draw) => {
                ppc_sf_custom_draw(ctx, &state);
                None
            }
            Some(PpcSfCustomStep::Finish { accepted }) => {
                return ppc_sf_custom_finish(ctx, state, accepted);
            }
            None => ppc_sf_custom_modal_pass(ctx, &mut state),
        };
        if let Some(action) = action {
            ctx.dialog.toolbox_startup.standard_file_custom = Some(state);
            return action;
        }
    }
}

/// Run a Standard File call that names a dialog of its own. Returns `None`
/// for a call the standard dialog handles.
pub(super) fn dispatch_standard_file_custom(
    mut ctx: PpcStandardFileCustomContext<'_>,
) -> Option<PpcImportAction> {
    let state = match ctx.dialog.toolbox_startup.standard_file_custom.take() {
        Some(state)
            if state.import_pc == ctx.dialog.cpu.pc
                && !ppc_sf_custom_call_is_nested(&ctx, &state) =>
        {
            state
        }
        outer => {
            // Keep the outer hook and its selection intact if the nested call
            // falls back to a standard dialog or fails before opening.
            let standard_active = ctx.dialog.toolbox_startup.standard_file_active();
            ctx.dialog.toolbox_startup.standard_file_custom = outer;
            if standard_active {
                return None;
            }
            let inner = match ppc_sf_custom_start(&mut ctx)? {
                Ok(state) => state,
                Err(action) => return Some(action),
            };
            let startup = &mut ctx.dialog.toolbox_startup;
            if let Some(parent) = startup.standard_file_custom.take() {
                startup.suspended_file_dialogs.push(parent);
            }
            inner
        }
    };
    let action = ppc_sf_custom_run(&mut ctx, state);
    let startup = &mut ctx.dialog.toolbox_startup;
    if startup.standard_file_custom.is_none() {
        startup.standard_file_custom = startup.suspended_file_dialogs.pop();
    }
    Some(action)
}
