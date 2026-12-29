//! Application control and window definitions entered through the process
//! Mixed Mode gateway.

use super::*;
use crate::systems::macintosh::window_definition::{self, WindowDefinitionEvent};

/// The record a queued definition message is sent for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PpcDefinitionTarget {
    /// A control, by its ControlHandle ('CDEF').
    Control(u32),
    /// A window, by its WindowPtr ('WDEF').
    Window(u32),
    /// A list, by its ListHandle ('LDEF'); the message parameter is the
    /// cell, row in the high word.
    List(u32),
}

/// A port, its own clip region handle and the clip region lent to it.
type PpcLentClip = (u32, u32, u32);

/// testCntl and autoTrack. Macintosh Toolbox Essentials (1992), p. 5-109.
const PPC_CONTROL_TEST_MSG: u16 = 1;
const PPC_CONTROL_AUTO_TRACK_MSG: u16 = 8;

/// A control tracked by its application definition on behalf of an import
/// that runs again after each message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PpcControlDefinitionTracking {
    /// The import's first two arguments, stack pointer and link register.
    call: (u32, u32, u32, u32),
    control: u32,
    /// The dialog item and the mouse-down on it, `None` outside a dialog.
    item: Option<(u16, PpcQueuedEvent)>,
    /// The part testCntl reported, once autoTrack has been queued.
    part: Option<u16>,
    /// The definition's answer to the last message, `None` until it returns.
    answer: Option<u32>,
}

/// The state of a tracked control when its import runs again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PpcControlTrackingStep {
    /// Another message is queued; the import must run again.
    Continue,
    /// Tracking ended in `part`: zero when testCntl reported no part, `None`
    /// when the definition could not be called.
    Finished {
        item: Option<(u16, PpcQueuedEvent)>,
        part: Option<u16>,
    },
}

fn ppc_control_tracking_call(cpu: &PpcCpu) -> (u32, u32, u32, u32) {
    (cpu.gpr[3], cpu.gpr[4], cpu.gpr[1], cpu.lr)
}

/// Starts tracking `handle` through its application definition when the
/// control's action procedure is -1, which asks for the definition's own
/// (autoTrack). `point` is local to the control's window. Returns false, with
/// nothing queued, for every other control. Macintosh Toolbox Essentials
/// (1992), pp. 5-79--5-80 and 5-109.
#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_begin_control_definition_tracking(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    controls: &[PpcControlRecord],
    resources: &[PpcVfsResourceRecord],
    resource_file: i16,
    startup: &mut PpcToolboxStartupState,
    handle: u32,
    item: Option<(u16, PpcQueuedEvent)>,
    point: (i16, i16),
) -> bool {
    let Some(record) = controls.iter().find(|record| record.handle == handle) else {
        return false;
    };
    let action = ppc_control_ptr(memory, handle)
        .and_then(|control| memory.read_u32_be(control + PPC_CONTROL_ACTION_OFFSET));
    if action != Some(u32::MAX)
        || ppc_control_part_at_point(memory, controls, handle, point.0, point.1).is_none()
        || ppc_control_definition_resource(memory, resources, resource_file, record).is_none()
    {
        return false;
    }
    let call = ppc_control_tracking_call(cpu);
    startup
        .control_definition_tracking
        .push(PpcControlDefinitionTracking {
            call,
            control: handle,
            item,
            part: None,
            answer: None,
        });
    startup.control_definition_messages.push_back((
        handle,
        PPC_CONTROL_TEST_MSG,
        (u32::from(point.0 as u16) << 16) | u32::from(point.1 as u16),
    ));
    true
}

/// Advances the tracking this import started, or returns `None` when it
/// started none.
pub(super) fn ppc_step_control_definition_tracking(
    cpu: &PpcCpu,
    startup: &mut PpcToolboxStartupState,
) -> Option<PpcControlTrackingStep> {
    let call = ppc_control_tracking_call(cpu);
    let index = startup
        .control_definition_tracking
        .iter()
        .rposition(|tracking| tracking.call == call)?;
    let mut tracking = startup.control_definition_tracking.remove(index);
    let item = tracking.item;
    // An unanswered message means the definition could not be called.
    let Some(answer) = tracking.answer.take() else {
        return Some(PpcControlTrackingStep::Finished { item, part: None });
    };
    // No result is defined for autoTrack, so the part testCntl reported stands.
    if let Some(part) = tracking.part {
        return Some(PpcControlTrackingStep::Finished {
            item,
            part: Some(part),
        });
    }
    let part = answer as u16;
    if part == 0 {
        return Some(PpcControlTrackingStep::Finished {
            item,
            part: Some(0),
        });
    }
    tracking.part = Some(part);
    startup.control_definition_messages.push_back((
        tracking.control,
        PPC_CONTROL_AUTO_TRACK_MSG,
        u32::from(part),
    ));
    startup.control_definition_tracking.push(tracking);
    Some(PpcControlTrackingStep::Continue)
}

/// The List Manager's lDrawMsg. More Macintosh Toolbox (1993), p. 4-102.
pub(super) const PPC_LIST_DRAW_MSG: u16 = 1;
/// The List Manager's lInitMsg, sent when LNew creates the list.
pub(super) const PPC_LIST_INIT_MSG: u16 = 0;
/// uppListDefProcInfo: Pascal (short lMessage, Boolean lSelect, Rect *lRect,
/// Cell lCell, short lDataOffset, short lDataLen, ListHandle lHandle).
const PPC_LIST_DEF_PROC_INFO: u32 = 0x000E_BD80;
/// ListRec.listDefProc, the handle of the definition the List Manager calls.
const PPC_LIST_DEF_PROC_OFFSET: u32 = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PpcDefinitionFrame {
    import_pc: u32,
    gpr: [u32; 32],
    fpr: [u64; 32],
    cr: u32,
    lr: u32,
    ctr: u32,
    xer: u32,
    fpscr: u32,
    port: u32,
    device: u32,
    completion: Option<PpcImportAction>,
    pending: VecDeque<(PpcDefinitionTarget, u16, u32)>,
    /// The color window whose classic port fields hold its pixel map's
    /// bounds while its definition runs, with the fields to write back.
    lent_bounds: Option<(u32, [u32; 2])>,
    /// The definition and message running while this frame waits for it.
    in_flight: Option<(PpcDefinitionTarget, u16)>,
    /// The definition fragment whose initialization routine is running.
    preparing: Option<super::dispatch_mixed_mode::PpcDefinitionFragmentInit>,
    /// The port whose clip region handle a window definition borrows, the
    /// handle to put back, and the lent handle to return to the pool.
    lent_clip: Option<(u32, u32, u32)>,
    /// Windows whose wDraw repaints a frame another window uncovered.
    clip_above: Vec<u32>,
    /// The window whose definition last calculated its regions in this frame.
    calculated: Option<u32>,
}

impl PpcDefinitionFrame {
    fn return_lent_bounds(&mut self, memory: &mut PpcSectionMem, free_clips: &mut Vec<u32>) {
        if let Some((window, saved)) = self.lent_bounds.take() {
            let _ = memory.write_u32_be(window.wrapping_add(8), saved[0]);
            let _ = memory.write_u32_be(window.wrapping_add(12), saved[1]);
        }
        if let Some((port, own, lent)) = self.lent_clip.take() {
            let _ = memory.write_u32_be(port.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET), own);
            if let Some(clip_field) = ppc_window_manager_port_clip_field(memory, port, lent) {
                let _ = memory.write_u32_be(clip_field, own);
            }
            free_clips.push(lent);
        }
    }
}

/// The clipRgn field of the classic Window Manager port (WMgrPort, low
/// memory $09DE) when it is a different port from `port` that holds the
/// same clip region handle `clip`: a basic Window Manager port shares the
/// color port's clipRgn, so it borrows and returns a lent clip with it.
fn ppc_window_manager_port_clip_field(
    memory: &mut PpcSectionMem,
    port: u32,
    clip: u32,
) -> Option<u32> {
    let wmgr_port = memory.read_u32_be(0x09DE)?;
    if wmgr_port == 0 || wmgr_port == port {
        return None;
    }
    let clip_field = wmgr_port.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET);
    (memory.read_u32_be(clip_field)? == clip).then_some(clip_field)
}

/// The part of the desktop where `window` shows: GrayRgn less the structure
/// regions of the visible windows in front of it (the Window Manager's
/// ClipAbove, Inside Macintosh Volume I, p. I-294).
fn ppc_clip_above(
    memory: &mut PpcSectionMem,
    window_list: &SharedProcessWindowList,
    window: u32,
) -> Option<Vec<u8>> {
    let mut clip = ppc_region_storage(memory, PPC_GRAY_RGN_HANDLE)?;
    for front in window_list.windows() {
        if front == window {
            return Some(clip);
        }
        if !ppc_window_is_visible(memory, front) {
            continue;
        }
        let structure = memory
            .read_u32_be(front.wrapping_add(PPC_CWINDOW_STRUCTURE_RGN_OFFSET))
            .and_then(|region| ppc_region_storage(memory, region))?;
        clip =
            ppc_region_storage_boolean(&clip, &structure, PpcRegionBooleanOp::Difference).ok()?;
    }
    None
}

/// Lend `port` a clip region holding `storage` for a definition call,
/// returning the port's own clip region handle and the lent one.
fn ppc_lend_definition_clip(
    manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    last_mem_error: &mut i16,
    startup: &mut PpcToolboxStartupState,
    port: u32,
    storage: &[u8],
) -> Option<(u32, u32)> {
    let size = u32::try_from(storage.len()).ok()?;
    // Keep the handle in the pool until the port actually borrows it.
    let clip = if let Some(&clip) = startup.definition_clips_free.last() {
        let result = manager.set_native_handle_size(memory, clip, size);
        ppc_apply_process_native_allocator(manager, memory, heap_cursor, last_mem_error);
        if result != PPC_NO_ERR {
            return None;
        }
        clip
    } else {
        let clip = manager.new_native_handle(memory, size, false);
        ppc_apply_process_native_allocator(manager, memory, heap_cursor, last_mem_error);
        if clip == 0 {
            return None;
        }
        startup.definition_clips_free.push(clip);
        clip
    };
    let data = memory.read_u32_be(clip)?;
    memory.write_bytes(data, storage)?;
    let clip_field = port.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET);
    let own = memory.read_u32_be(clip_field)?;
    let shared_field = ppc_window_manager_port_clip_field(memory, port, own);
    memory.write_u32_be(clip_field, clip)?;
    if let Some(shared_field) = shared_field {
        memory.write_u32_be(shared_field, clip)?;
    }
    startup.definition_clips_free.pop();
    Some((own, clip))
}

/// Queued after the messages that show a window, in place of a definition
/// message: PaintOne erases the content region the definition calculated once
/// its frame is drawn (Macintosh Toolbox Essentials (1992), p. 4-115).
const PPC_WINDOW_ERASE_CONTENT: i16 = -1;

/// Queue the messages the Window Manager sends an application window
/// definition for `event`; the definition continuation sends them once the
/// import that queued them completes. Standard definitions are drawn natively.
pub(super) fn ppc_queue_window_definition(
    window_list: &SharedProcessWindowList,
    startup: &mut PpcToolboxStartupState,
    window: u32,
    event: WindowDefinitionEvent,
) {
    let proc_id = ppc_window_proc_id(window_list, window);
    if window == 0 || !window_definition::is_application_definition(proc_id) {
        return;
    }
    let messages = window_definition::messages(event);
    if messages
        .iter()
        .any(|&(message, _)| message == window_definition::WCALC_RGNS)
    {
        // The event recalculates the window's regions and then draws its
        // frame, so a draw queued earlier because the same change uncovered
        // part of the window would only draw it at its old regions first.
        let uncovered = (window, window_definition::WDRAW, 0);
        startup
            .window_definition_messages
            .retain(|&queued| queued != uncovered);
    }
    startup.window_definition_messages.extend(
        messages
            .iter()
            .map(|&(message, parameter)| (window, message, parameter)),
    );
    if matches!(
        event,
        WindowDefinitionEvent::Create { draws_frame: true } | WindowDefinitionEvent::Reveal
    ) {
        startup
            .window_definition_messages
            .push_back((window, PPC_WINDOW_ERASE_CONTENT, 0));
    }
}

/// The VFS resource of an application window definition the guest can call.
fn ppc_application_window_definition(
    memory: &mut PpcSectionMem,
    resources: &[PpcVfsResourceRecord],
    resource_file: i16,
    proc_id: i16,
) -> Option<usize> {
    if !window_definition::is_application_definition(proc_id) {
        return None;
    }
    let index = ppc_vfs_resource_index(
        resources,
        resource_file,
        u32::from_be_bytes(*b"WDEF"),
        window_definition::resource_id(proc_id),
        false,
    )?;
    ppc_definition_resource_is_callable(memory, &resources[index]).then_some(index)
}

pub(super) fn ppc_application_control_definition(
    memory: &mut PpcSectionMem,
    resources: &[PpcVfsResourceRecord],
    resource_file: i16,
    proc_id: i16,
) -> Option<usize> {
    if matches!(proc_id, 0 | 1 | 2 | 16) || (1008..=1023).contains(&proc_id) {
        return None;
    }
    // The entire unsigned procID identifies the resource; only its low four
    // bits are the variant. Inside Macintosh: Toolbox Essentials, Control
    // Manager, "Defining Your Own Control Definition Function".
    let index = ppc_vfs_resource_index(
        resources,
        resource_file,
        u32::from_be_bytes(*b"CDEF"),
        ((proc_id as u16) >> 4) as i16,
        false,
    )?;
    ppc_definition_resource_is_callable(memory, &resources[index]).then_some(index)
}

/// The VFS resource of an application list definition the guest can call.
/// procID 0 is the standard text LDEF, which the host draws.
pub(super) fn ppc_application_list_definition(
    memory: &mut PpcSectionMem,
    resources: &[PpcVfsResourceRecord],
    resource_file: i16,
    proc_id: i16,
) -> Option<usize> {
    if proc_id == 0 {
        return None;
    }
    let index = ppc_vfs_resource_index(
        resources,
        resource_file,
        u32::from_be_bytes(*b"LDEF"),
        proc_id,
        false,
    )?;
    ppc_definition_resource_is_callable(memory, &resources[index]).then_some(index)
}

/// Whether an application definition draws the cells of `record`: the one LNew
/// loaded, or one the application stored in listDefProc afterwards. Native
/// applications store a 68K jump to a universal procedure pointer there.
pub(super) fn ppc_list_has_application_definition(
    memory: &mut PpcSectionMem,
    record: &PpcListRecord,
) -> bool {
    const JMP_ABSOLUTE_LONG: u16 = 0x4EF9;
    if record.definition != 0 {
        return true;
    }
    let mut follow = |address: u32| memory.read_u32_be(address).filter(|&next| next != 0);
    let Some(mut entry) = follow(record.handle)
        .and_then(|list_ptr| follow(list_ptr.wrapping_add(PPC_LIST_DEF_PROC_OFFSET)))
        .and_then(&mut follow)
    else {
        return false;
    };
    if memory.read_u16_be(entry) == Some(JMP_ABSOLUTE_LONG) {
        entry = memory.read_u32_be(entry.wrapping_add(2)).unwrap_or(0);
    }
    memory.read_u16_be(entry).is_some_and(|word| {
        word == PPC_MIXED_MODE_TRAP
            || crate::guest_procedure::m68k_definition_entry_is_callable(word)
    })
}

fn ppc_definition_resource_is_callable(
    memory: &mut PpcSectionMem,
    resource: &PpcVfsResourceRecord,
) -> bool {
    // A loaded definition's handle holds the bytes the Control Manager calls;
    // applications may patch a stub there after GetResource.
    let loaded = (resource.handle != 0)
        .then(|| memory.read_u32_be(resource.handle))
        .flatten()
        .filter(|ptr| *ptr != 0)
        .and_then(|ptr| memory.read_u16_be(ptr));
    let Some(word) = loaded.or_else(|| {
        let bytes = resource.data.get(..2)?;
        Some(u16::from_be_bytes([bytes[0], bytes[1]]))
    }) else {
        return false;
    };
    word == PPC_MIXED_MODE_TRAP || crate::guest_procedure::m68k_definition_entry_is_callable(word)
}

pub(super) fn ppc_control_definition_resource(
    memory: &mut PpcSectionMem,
    resources: &[PpcVfsResourceRecord],
    resource_file: i16,
    record: &PpcControlRecord,
) -> Option<usize> {
    let (kind, _) = crate::control_manager::standard_control_kind(record.proc_id);
    if matches!(kind, 0 | 1 | 2 | 16) || (1008..=1023).contains(&record.proc_id) {
        return None;
    }
    let handle = memory.read_u32_be(record.pointer + 24).unwrap_or(0);
    resources
        .iter()
        .position(|resource| handle != 0 && resource.handle == handle)
        .filter(|&index| ppc_definition_resource_is_callable(memory, &resources[index]))
        .or_else(|| {
            ppc_application_control_definition(memory, resources, resource_file, record.proc_id)
        })
}

/// Whether this import entry is a guest control or window definition
/// returning to the import that queued it, so the remaining queued messages
/// must be resumed before the import itself is dispatched again.
pub(super) fn ppc_definition_resume_pending(
    startup: &PpcToolboxStartupState,
    cpu: &PpcCpu,
) -> bool {
    startup
        .definition_stack
        .last()
        .is_some_and(|frame| frame.import_pc == cpu.pc && cpu.lr == cpu.pc)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_definition_continuation(
    binding: &PpcImportBinding,
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    manager: &mut ProcessNativeMemoryManager,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    controls: &mut Vec<PpcControlRecord>,
    gworlds: &[PpcGWorldRecord],
    window_list: &SharedProcessWindowList,
    resources: &mut ProcessVfsResourceRecords,
    resource_file: i16,
    last_resource_error: &mut i16,
    startup: &mut PpcToolboxStartupState,
    lists: &crate::list_manager::ProcessListManagerState,
    port: &mut u32,
    device: &mut u32,
    connections: &mut Vec<PpcCfmConnection>,
    next_connection_id: &mut u32,
    import_run_state: &mut PpcImportRunState,
    completion: Option<PpcImportAction>,
) -> Option<PpcImportAction> {
    let resumed = ppc_definition_resume_pending(startup, cpu);
    let mut frame = if resumed && completion.is_none() {
        let mut frame = startup.definition_stack.pop().unwrap();
        // A fragment's RoutineDescriptor becomes callable once its
        // initialization routine has returned noErr.
        if let Some(init) = frame.preparing.take() {
            manager.release_native_scratch(init.block);
            let record = init.operation.preparation.record;
            let result = u32::from(cpu.gpr[3] as u16);
            if init
                .operation
                .complete(result, connections, memory)
                .is_err()
            {
                manager.note_unprepared_fragment(record);
            }
        }
        // A definition returns its wHit or testCntl answer in r3. autoTrack
        // has no result; its return is recorded to show that it ran.
        match frame.in_flight.take() {
            Some((PpcDefinitionTarget::Window(window), message))
                if message == window_definition::WHIT as u16 =>
            {
                if let Some(hit) = startup
                    .window_hits
                    .last_mut()
                    .filter(|hit| hit.window == window && hit.answer.is_none())
                {
                    hit.answer = Some(cpu.gpr[3]);
                }
            }
            Some((PpcDefinitionTarget::Window(window), message))
                if message == window_definition::WCALC_RGNS as u16 =>
            {
                frame.calculated = Some(window);
            }
            Some((
                PpcDefinitionTarget::Control(control),
                PPC_CONTROL_TEST_MSG | PPC_CONTROL_AUTO_TRACK_MSG,
            )) => {
                if let Some(tracking) = startup
                    .control_definition_tracking
                    .last_mut()
                    .filter(|tracking| tracking.control == control && tracking.answer.is_none())
                {
                    tracking.answer = Some(cpu.gpr[3]);
                }
            }
            _ => {}
        }
        frame
    } else if let Some(completion) = completion {
        if startup.window_definition_messages.is_empty()
            && startup.control_definition_messages.is_empty()
            && !lists.has_definition_messages()
            && !controls.iter().any(|control| {
                control.native_definition_pending_init
                    || !control.native_definition_draws.borrow().is_empty()
            })
        {
            return Some(completion);
        }
        let clip_above = std::mem::take(&mut startup.clip_above_frames);
        let mut handles = manager.native_handle_records().to_vec();
        // A window's frame comes before the controls drawn in it.
        let mut pending: VecDeque<_> = startup
            .window_definition_messages
            .drain(..)
            .map(|(window, message, parameter)| {
                (
                    PpcDefinitionTarget::Window(window),
                    message as u16,
                    parameter,
                )
            })
            .collect();
        let mut draws = Vec::new();
        for control in controls.iter_mut() {
            let index = ppc_control_definition_resource(memory, resources, resource_file, control);
            let initializing = control.native_definition_pending_init;
            control.native_definition_pending_init = false;
            let tracking = startup
                .control_definition_messages
                .iter()
                .any(|&(handle, ..)| handle == control.handle);
            if initializing || tracking || !control.native_definition_draws.borrow().is_empty() {
                if let Some(index) = index {
                    let handle = ppc_materialize_vfs_resource_handle(
                        manager,
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        &mut handles,
                        resources,
                        index,
                        true,
                        last_resource_error,
                    );
                    if handle != 0 {
                        let _ = memory.write_u32_be(control.pointer + 24, handle);
                        if initializing {
                            pending.push_back((PpcDefinitionTarget::Control(control.handle), 3, 0));
                        }
                    }
                }
            }
            for sequence in control.native_definition_draws.borrow_mut().drain(..) {
                draws.push((sequence, control.handle));
            }
        }
        draws.sort_by_key(|&(sequence, _)| sequence);
        pending.extend(
            draws
                .into_iter()
                .map(|(_, handle)| (PpcDefinitionTarget::Control(handle), 0, 0)),
        );
        pending.extend(startup.control_definition_messages.drain(..).map(
            |(control, message, parameter)| {
                (PpcDefinitionTarget::Control(control), message, parameter)
            },
        ));
        pending.extend(lists.take_definition_messages().into_iter().map(
            |(list, message, (row, column))| {
                (
                    PpcDefinitionTarget::List(list),
                    message,
                    (u32::from(row as u16) << 16) | u32::from(column as u16),
                )
            },
        ));
        if pending.is_empty() {
            return Some(completion);
        }
        PpcDefinitionFrame {
            import_pc: cpu.pc,
            gpr: cpu.gpr,
            fpr: cpu.fpr,
            cr: cpu.cr,
            lr: cpu.lr,
            ctr: cpu.ctr,
            xer: cpu.xer,
            fpscr: cpu.fpscr,
            port: *port,
            device: *device,
            completion: Some(completion),
            pending,
            lent_bounds: None,
            in_flight: None,
            preparing: None,
            lent_clip: None,
            clip_above,
            calculated: None,
        }
    } else {
        let closes_window = matches!(
            binding.dispatcher_target,
            PpcImportDispatcherTarget::CloseWindow
                | PpcImportDispatcherTarget::CloseDialog
                | PpcImportDispatcherTarget::DisposeDialog
                | PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DisposeWindow)
        );
        if !closes_window
            && binding.dispatcher_target
                != PpcImportDispatcherTarget::LegacyControl(PpcLegacyControlOperation::DisposeControl)
        {
            return None;
        }
        let mut pending = VecDeque::new();
        for control in controls.iter() {
            let disposing = match binding.dispatcher_target {
                PpcImportDispatcherTarget::LegacyControl(
                    PpcLegacyControlOperation::DisposeControl,
                ) => control.handle == cpu.gpr[3],
                PpcImportDispatcherTarget::CloseWindow
                | PpcImportDispatcherTarget::CloseDialog
                | PpcImportDispatcherTarget::DisposeDialog
                | PpcImportDispatcherTarget::LegacyWindow(
                    PpcLegacyWindowOperation::DisposeWindow,
                ) => {
                    memory.read_u32_be(control.pointer + PPC_CONTROL_OWNER_OFFSET)
                        == Some(cpu.gpr[3])
                }
                _ => false,
            };
            if disposing
                && ppc_control_definition_resource(memory, resources, resource_file, control)
                    .is_some()
                && memory.read_u32_be(control.pointer + 24).unwrap_or(0) != 0
            {
                pending.push_back((PpcDefinitionTarget::Control(control.handle), 4, 0));
            }
        }
        // After its controls' definitions, a window being closed sends its
        // own definition wDispose while the window record is still whole
        // (System 7 WindowMgr.a CloseWindow: KillControls, then WDisposeMsg).
        let window = cpu.gpr[3];
        if closes_window
            && window != 0
            && window_definition::is_application_definition(ppc_window_proc_id(window_list, window))
        {
            pending.push_back((
                PpcDefinitionTarget::Window(window),
                window_definition::WDISPOSE as u16,
                0,
            ));
        }
        if pending.is_empty() {
            return None;
        }
        PpcDefinitionFrame {
            import_pc: cpu.pc,
            gpr: cpu.gpr,
            fpr: cpu.fpr,
            cr: cpu.cr,
            lr: cpu.lr,
            ctr: cpu.ctr,
            xer: cpu.xer,
            fpscr: cpu.fpscr,
            port: *port,
            device: *device,
            completion: None,
            pending,
            lent_bounds: None,
            in_flight: None,
            preparing: None,
            lent_clip: None,
            clip_above: Vec::new(),
            calculated: None,
        }
    };

    frame.return_lent_bounds(memory, &mut startup.definition_clips_free);
    while let Some((definition, message, parameter)) = frame.pending.pop_front() {
        // The definition handle, the record argument, the variation code and
        // the port the definition draws in.
        let (definition_handle, record, variation, definition_port) = match definition {
            PpcDefinitionTarget::Control(handle) => {
                let Some(control) = controls.iter().find(|control| control.handle == handle) else {
                    continue;
                };
                (
                    memory.read_u32_be(control.pointer + 24).unwrap_or(0),
                    handle,
                    control.proc_id as u16 & 15,
                    memory
                        .read_u32_be(control.pointer + PPC_CONTROL_OWNER_OFFSET)
                        .unwrap_or(frame.port),
                )
            }
            PpcDefinitionTarget::Window(window) => {
                if message == PPC_WINDOW_ERASE_CONTENT as u16 {
                    // Without a definition to calculate it, the content
                    // region is unknown.
                    if frame.calculated == Some(window) {
                        let handles = manager.native_handle_records().to_vec();
                        ppc_erase_calculated_window_content(
                            memory,
                            gworlds,
                            window_list,
                            &handles,
                            window,
                            None,
                        );
                    }
                    continue;
                }
                if message == window_definition::WDISPOSE as u16 {
                    let mut handles = manager.native_handle_records().to_vec();
                    let mut allocator = PpcProcessAllocatorView { memory_manager: manager };
                    for control in ppc_window_control_handles(memory, window) {
                        ppc_dispose_control(Some(&mut allocator), None, memory, heap_cursor,
                            heap_limit, last_mem_error, &mut handles, controls, control);
                    }
                }
                let proc_id = ppc_window_proc_id(window_list, window);
                if !window_definition::is_application_definition(proc_id) {
                    continue;
                }
                // The Window Manager calls whatever definition windowDefProc
                // holds. The first call loads the WDEF resource and stores
                // its handle there (Macintosh Toolbox Essentials (1992),
                // p. 4-120).
                let def_proc_field = window.wrapping_add(PPC_CWINDOW_DEF_PROC_OFFSET);
                let mut handle = memory.read_u32_be(def_proc_field).unwrap_or(0);
                let resource = if handle == 0 {
                    ppc_application_window_definition(memory, resources, resource_file, proc_id)
                } else if memory.read_u32_be(handle) == Some(0) {
                    // A purged WDEF resource is read back in, as
                    // LoadResource would.
                    resources.iter().position(|record| record.handle == handle)
                } else {
                    None
                };
                if let Some(index) = resource {
                    let mut handles = manager.native_handle_records().to_vec();
                    handle = ppc_materialize_vfs_resource_handle(
                        manager,
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        &mut handles,
                        resources,
                        index,
                        true,
                        last_resource_error,
                    );
                    if handle != 0 {
                        let _ = memory.write_u32_be(def_proc_field, handle);
                    }
                }
                // Definitions draw in the Window Manager port, in global
                // coordinates (Toolbox Essentials (1992), p. 4-121).
                (
                    handle,
                    window,
                    window_definition::variation(proc_id) as u16,
                    PPC_MAIN_GWORLD,
                )
            }
            PpcDefinitionTarget::List(list) => {
                let Some(proc_id) = lists.with_record_ref(list, |record| record.definition) else {
                    continue;
                };
                let Some(list_ptr) = memory.read_u32_be(list).filter(|ptr| *ptr != 0) else {
                    continue;
                };
                // The List Manager calls the definition listDefProc holds,
                // loading the LDEF resource there first (More Macintosh
                // Toolbox (1993), p. 4-70).
                let mut handle = memory
                    .read_u32_be(list_ptr + PPC_LIST_DEF_PROC_OFFSET)
                    .unwrap_or(0);
                let resource = if handle == 0 {
                    ppc_application_list_definition(memory, resources, resource_file, proc_id)
                } else if memory.read_u32_be(handle) == Some(0) {
                    resources.iter().position(|record| record.handle == handle)
                } else {
                    None
                };
                if let Some(index) = resource {
                    let mut handles = manager.native_handle_records().to_vec();
                    handle = ppc_materialize_vfs_resource_handle(
                        manager,
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        &mut handles,
                        resources,
                        index,
                        true,
                        last_resource_error,
                    );
                    // Loading the resource can move the list record.
                    if let Some(list_ptr) = memory.read_u32_be(list).filter(|ptr| *ptr != 0) {
                        if handle != 0 {
                            let _ = memory
                                .write_u32_be(list_ptr + PPC_LIST_DEF_PROC_OFFSET, handle);
                        }
                    }
                }
                let list_port = memory
                    .read_u32_be(list)
                    .and_then(|ptr| {
                        memory.read_u32_be(ptr + super::dispatch_list::PPC_LIST_PORT_OFFSET)
                    })
                    .unwrap_or(frame.port);
                (handle, list, 0, list_port)
            }
        };
        // Materializing a definition resource can fail and return a nil
        // handle; never read through it.
        if definition_handle == 0 {
            continue;
        }
        let entry = memory.read_u32_be(definition_handle).unwrap_or(0);
        if entry == 0 {
            continue;
        }
        // A definition resource can hold its native code as a fragment that
        // is prepared on its first call.
        if let Some(crate::guest_procedure::GuestProcedureResolution::Prepare(request)) =
            crate::guest_procedure::inspect_guest_procedure(
                memory,
                entry,
                frame.gpr[2],
                None,
                GuestIsa::PowerPc,
                GuestIsa::M68k,
            )
        {
            // The initialization routine can call the Toolbox, which can
            // reach this definition again. Its messages have no code to run
            // until the routine returns.
            let initializing = startup.definition_stack.iter().any(|waiting| {
                waiting
                    .preparing
                    .is_some_and(|init| init.operation.preparation.record == request.record)
            });
            if initializing || manager.is_unprepared_fragment(request.record) {
                continue;
            }
            let prepared = super::dispatch_mixed_mode::ppc_prepare_definition_fragment(
                memory,
                manager,
                startup.execution.calls(),
                heap_cursor,
                heap_limit,
                connections,
                next_connection_id,
                import_run_state,
                request,
            );
            match prepared {
                Ok(None) => {}
                Ok(Some(init)) => {
                    // Run the initialization routine, then send this message
                    // again.
                    let action = crate::cfm::initialization_invocation(
                        memory,
                        init.operation.task,
                        init.init_addr,
                        init.block,
                    )
                    .ok()
                    .filter(|_| {
                        install_powerpc_call_arguments(cpu, memory, &[init.block]).is_some()
                    })
                    .and_then(|invocation| {
                        GuestCallEffect::call_guest(
                            GuestCallRequest::new(GuestCallTarget {
                                isa: invocation.procedure.isa,
                                entry: invocation.procedure.entry,
                                rtoc: invocation.procedure.rtoc,
                            }),
                            GuestCallContinuation::to_powerpc(
                                PPC_GUEST_CALL_RETURN_PC,
                                frame.import_pc,
                                frame.gpr[2],
                                PpcNativeReturnGpr3::Preserve,
                            ),
                        )
                        .into_ppc_import_action()
                    });
                    let Some(action) = action else {
                        manager.release_native_scratch(init.block);
                        connections.retain(|connection| connection.id != init.operation.id.0);
                        manager.note_unprepared_fragment(request.record);
                        continue;
                    };
                    frame.pending.push_front((definition, message, parameter));
                    frame.preparing = Some(init);
                    cpu.lr = frame.import_pc;
                    startup.definition_stack.push(frame);
                    return Some(action);
                }
                Err(_) => {
                    manager.note_unprepared_fragment(request.record);
                    continue;
                }
            }
        }
        let Some(target) = resolve_guest_procedure(
            memory,
            entry,
            frame.gpr[2],
            None,
            GuestIsa::PowerPc,
            GuestIsa::M68k,
        ) else {
            continue;
        };
        *port = definition_port;
        if startup.init_graf_global_ptr != 0 {
            let _ = memory.write_u32_be(startup.init_graf_global_ptr, *port);
        }
        if let PpcDefinitionTarget::Window(window) = definition {
            // A frame another window uncovered is drawn only where no window
            // in front covers it.
            if message == window_definition::WDRAW as u16 && frame.clip_above.contains(&window) {
                frame.clip_above.retain(|&uncovered| uncovered != window);
                let Some((original, lent)) = ppc_clip_above(memory, window_list, window).and_then(|clip| {
                    ppc_lend_definition_clip(
                        manager,
                        memory,
                        heap_cursor,
                        last_mem_error,
                        startup,
                        definition_port,
                        &clip,
                    )
                }) else {
                    continue;
                };
                frame.lent_clip = Some((definition_port, original, lent));
            }
            if let Some(bounds) = window_definition::legacy_port_bounds(memory, window) {
                let _ = memory.write_u32_be(window + 8, bounds.lent[0]);
                let _ = memory.write_u32_be(window + 12, bounds.lent[1]);
                frame.lent_bounds = Some((window, bounds.saved));
            }
        }
        let (arguments, proc_info) = match definition {
            PpcDefinitionTarget::List(list) => {
                let Some((arguments, lent_clip)) = ppc_list_definition_arguments(
                    manager,
                    memory,
                    heap_cursor,
                    last_mem_error,
                    startup,
                    lists,
                    list,
                    message,
                    parameter,
                    definition_port,
                ) else {
                    continue;
                };
                frame.lent_clip = lent_clip;
                if ppc_hle_trace_enabled() {
                    eprintln!(
                        "[PPC-TRACE] LDEF list=${list:08X} entry=${:08X} isa={:?} \
                         port=${definition_port:08X} args={arguments:08X?}",
                        target.entry, target.isa
                    );
                }
                (arguments, PPC_LIST_DEF_PROC_INFO)
            }
            // uppControlDefProcInfo and uppWindowDefProcInfo describe the
            // same Pascal signature.
            PpcDefinitionTarget::Control(_) => (
                vec![u32::from(variation), record, u32::from(message), parameter],
                0x3bb0,
            ),
            PpcDefinitionTarget::Window(_) => (
                vec![u32::from(variation), record, u32::from(message), parameter],
                window_definition::PROC_INFO,
            ),
        };
        cpu.lr = frame.import_pc;
        let action = match target.isa {
            GuestIsa::M68k => {
                // A native application's data section is not a classic A5
                // world. Give resource code a real QDGlobals pointer chain,
                // without overwriting any application data.
                if startup.definition_globals == 0 {
                    let globals = manager.new_native_ptr(memory, 134, true);
                    ppc_apply_process_native_allocator(
                        manager,
                        memory,
                        heap_cursor,
                        last_mem_error,
                    );
                    if globals == 0 {
                        break;
                    }
                    startup.definition_globals = globals;
                    let _ = ppc_init_graf(memory, gworlds, globals + 126);
                }
                let globals = startup.definition_globals;
                let the_port = if startup.init_graf_global_ptr != 0 {
                    startup.init_graf_global_ptr
                } else {
                    globals + 126
                };
                let _ = memory.write_u32_be(the_port, *port);
                let _ = memory.write_u32_be(globals + 130, the_port);
                dispatch_mixed_mode::ppc_begin_m68k_universal_proc_with_a5(
                    cpu,
                    Some(manager),
                    memory,
                    heap_cursor,
                    heap_limit,
                    startup,
                    target,
                    proc_info,
                    arguments,
                    frame.import_pc,
                    globals + 130,
                )
            }
            GuestIsa::PowerPc => {
                // Without room for the parameter area, skip the remaining
                // messages. The epilogue below still restores the caller's
                // port, its QDGlobals word and registers, and delivers the
                // completion.
                if install_powerpc_call_arguments(cpu, memory, &arguments).is_none() {
                    break;
                }
                GuestCallEffect::call_guest(
                    GuestCallRequest::new(GuestCallTarget {
                        isa: target.isa,
                        entry: target.entry,
                        rtoc: target.rtoc,
                    }),
                    GuestCallContinuation::to_powerpc(
                        PPC_GUEST_CALL_RETURN_PC,
                        frame.import_pc,
                        frame.gpr[2],
                        PpcNativeReturnGpr3::Preserve,
                    ),
                )
                .into_ppc_import_action()
            }
        };
        if let Some(action) = action {
            frame.in_flight = Some((definition, message));
            startup.definition_stack.push(frame);
            return Some(action);
        }
        frame.return_lent_bounds(memory, &mut startup.definition_clips_free);
    }
    frame.return_lent_bounds(memory, &mut startup.definition_clips_free);
    cpu.gpr = frame.gpr;
    cpu.fpr = frame.fpr;
    cpu.cr = frame.cr;
    cpu.lr = frame.lr;
    cpu.ctr = frame.ctr;
    cpu.xer = frame.xer;
    cpu.fpscr = frame.fpscr;
    *port = frame.port;
    *device = frame.device;
    if startup.init_graf_global_ptr != 0 {
        let _ = memory.write_u32_be(startup.init_graf_global_ptr, *port);
    }
    frame.completion
}

/// The arguments of an application LDEF message for `list`, with the cell
/// rectangle written to the shared parameter rectangle. A draw message also
/// clips the list's port to the cell within the list's view, as the List
/// Manager does before sending lDrawMsg (More Macintosh Toolbox (1993),
/// pp. 4-102--4-104); the frame puts the port's own clip region back.
#[allow(clippy::too_many_arguments)]
fn ppc_list_definition_arguments(
    manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    last_mem_error: &mut i16,
    startup: &mut PpcToolboxStartupState,
    lists: &crate::list_manager::ProcessListManagerState,
    list: u32,
    message: u16,
    parameter: u32,
    port: u32,
) -> Option<(Vec<u32>, Option<PpcLentClip>)> {
    let mut lent_clip = None;
    let cell = ((parameter >> 16) as u16 as i16, parameter as u16 as i16);
    let (view, visible, cell_size, active, selected, index) =
        lists.with_record_ref(list, |record| {
            (
                record.view_rect,
                record.visible,
                record.cell_size,
                record.active,
                record.selected.contains(&cell),
                super::dispatch_list::ppc_list_cell_index(record, cell.0, cell.1),
            )
        })?;
    let top =
        i32::from(view.0) + (i32::from(cell.0) - i32::from(visible.0)) * i32::from(cell_size.0);
    let left =
        i32::from(view.1) + (i32::from(cell.1) - i32::from(visible.1)) * i32::from(cell_size.1);
    let clamp = |value: i32| value.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    let rect = if message == PPC_LIST_DRAW_MSG {
        (
            clamp(top),
            clamp(left),
            clamp(top + i32::from(cell_size.0)),
            clamp(left + i32::from(cell_size.1)),
        )
    } else {
        view
    };
    if startup.list_definition_rect == 0 {
        let rect_ptr = manager.new_native_ptr(memory, 8, true);
        ppc_apply_process_native_allocator(manager, memory, heap_cursor, last_mem_error);
        if rect_ptr == 0 {
            return None;
        }
        startup.list_definition_rect = rect_ptr;
    }
    let rect_ptr = startup.list_definition_rect;
    ppc_write_rect(memory, rect_ptr, rect.0, rect.1, rect.2, rect.3)?;
    let (data_offset, data_len) = index
        .and_then(|index| {
            let list_ptr = memory.read_u32_be(list).filter(|ptr| *ptr != 0)?;
            let array = list_ptr + super::dispatch_list::PPC_LIST_CELL_ARRAY_OFFSET;
            let start = memory.read_u16_be(array + index as u32 * 2)? & 0x7fff;
            let end = memory.read_u16_be(array + index as u32 * 2 + 2)? & 0x7fff;
            Some((start, end.saturating_sub(start)))
        })
        .unwrap_or((0, 0));
    if message == PPC_LIST_DRAW_MSG {
        let clip = (
            rect.0.max(view.0),
            rect.1.max(view.1),
            rect.2.min(view.2),
            rect.3.min(view.3),
        );
        let mut storage = vec![0, 10];
        for value in [clip.0, clip.1, clip.2.max(clip.0), clip.3.max(clip.1)] {
            storage.extend_from_slice(&value.to_be_bytes());
        }
        let (own, lent) = ppc_lend_definition_clip(
            manager,
            memory,
            heap_cursor,
            last_mem_error,
            startup,
            port,
            &storage,
        )?;
        lent_clip = Some((port, own, lent));
    }
    let arguments = vec![
        u32::from(message),
        u32::from(active && selected),
        rect_ptr,
        (u32::from(cell.0 as u16) << 16) | u32::from(cell.1 as u16),
        u32::from(data_offset),
        u32::from(data_len),
        list,
    ];
    Some((arguments, lent_clip))
}
