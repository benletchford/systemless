//! PowerPC Toolbox startup and runtime state.

use super::dispatch_event::{PpcCarbonEventDispatchRecord, PpcCarbonEventHandlerRecord, PpcCarbonEventRecord, PpcEventLoopTimerRecord};
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ModalEditDrag {
    pub dialog: u32,
    pub item: usize,
    pub handle: u32,
    pub anchor: (u16, u16),
    pub extend: bool,
    pub last_scroll_tick: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PpcToolboxStartupState {
    pub(super) default_aux_window_handle: u32,
    pub(super) descriptors: dispatch_descriptor::PpcDescriptorState,
    pub(super) theme_buttons: dispatch_theme_button::PpcThemeButtonState,
    pub(super) input_sprocket_drivers: inputsprocket_drivers::PpcInputSprocketDriverState,
    pub(crate) gestalt_values: HashMap<u32, u32>,
    /// Installed physical memory of the process's machine.
    pub(crate) physical_ram_size: u32,
    pub init_graf_count: u32,
    pub init_graf_global_ptr: u32,
    pub fonts_initialized: bool,
    pub(crate) preserve_glyph: bool,
    pub(crate) outline_preferred: bool,
    pub windows_initialized: bool,
    pub menus_initialized: bool,
    pub(crate) menu_item_commands: crate::menu_manager::MenuItemU32Values,
    pub(crate) menu_item_refcons: crate::menu_manager::MenuItemU32Values,
    pub(crate) help_balloons_enabled: bool,
    pub menu_bar_draw_count: u32,
    pub host_menu_bar_hidden: bool,
    /// The menu bar height HideMenuBar saved, while the bar is hidden.
    pub(crate) hidden_menu_bar_height: Option<u16>,
    pub(super) fullscreen: Option<dispatch_window::PpcFullScreenState>,
    pub(crate) pending_native_menu_selection: SharedNativeMenuSelection,
    pub(crate) execution: ExecutionMenuViews,
    /// Process-owned 68k switch marker/gateway and compatibility stack used
    /// whenever native PowerPC enters classic code through Mixed Mode.
    pub(crate) mixed_mode_m68k: SharedProcessMixedModeM68kState,
    pub(super) system_allocations: PpcSystemAllocationPool,
    pub(super) definition_stack: Vec<PpcDefinitionFrame>,
    pub(super) definition_globals: u32,
    /// The rectangle an application LDEF message points lRect at.
    pub(super) list_definition_rect: u32,
    /// Tracked button or scroll bar handle and whether the pressed part is highlighted during TrackControl.
    pub(super) tracked_button: Option<(u32, bool)>,
    /// Port-local outline currently inverted during a scroll box drag.
    pub(super) scroll_outline: Option<(i16, i16, i16, i16)>,
    /// The LClick call that is tracking the mouse in a list's scroll bar.
    pub(super) list_scroll_tracking: Option<dispatch_list::PpcListScrollTracking>,
    pub(super) modal_edit_drag: Option<ModalEditDrag>,
    /// TextEdit handle, fixed anchor and moving end of a Shift-arrow selection.
    pub(super) modal_shift_selection: Option<(u32, u16, u16)>,
    /// Dialog, DITL item number and current pressed appearance.
    pub(super) modal_dialog_button: Option<(u32, u16, bool)>,
    /// A ModalDialog slider drag still in progress: the dialog, the item
    /// number, control handle and pointer offset from the thumb centre.
    pub(super) modal_dialog_slider: Option<(u32, u16, u32, (i16, i16))>,
    /// The scroll box ModalDialog is dragging: dialog, item, control and the
    /// dialog-local point it was grabbed at.
    pub(super) modal_dialog_scroll_box: Option<(u32, u16, u32, (i16, i16))>,
    /// Clip region handles not lent to a window definition's wDraw. Each
    /// active draw has its own, because a definition may cause another
    /// exposure before it returns.
    pub(super) definition_clips_free: Vec<u32>,
    /// Application window definition messages queued by the import being
    /// dispatched: window, message, param.
    pub(super) window_definition_messages: VecDeque<(u32, i16, u32)>,
    /// Application control definition messages queued by the import being
    /// dispatched: control, message, param.
    pub(super) control_definition_messages: VecDeque<(u32, u16, u32)>,
    /// Controls whose application definition is tracking the mouse.
    pub(super) control_definition_tracking: Vec<PpcControlDefinitionTracking>,
    /// Windows whose queued wDraw repaints a frame another window uncovered,
    /// drawn through ClipAbove.
    pub(super) clip_above_frames: Vec<u32>,
    pub(super) kchr_cache_ptr: u32,
    /// SetFrontProcess brought the virtual Finder forward: the application
    /// was sent a suspend event and waits for the matching resume.
    pub(super) suspended_for_finder: bool,
    pub(crate) pending_launch: Option<dispatch_launch::PpcPendingLaunch>,
    /// Bounded USB Expert diagnostic log: device, status, Pascal-string bytes, value.
    pub(super) usb_expert_log: Vec<(u32, i32, Vec<u8>, u32)>,
    /// Owned notification tokens and copied 36-byte guest registration records.
    pub(super) usb_notifications: Vec<(u32, Vec<u8>)>,
    pub(super) usb_next_notification_token: u32,
    pub(super) internet_config: dispatch_internet_config::PpcInternetConfigState,
    pub(super) text_encoding: dispatch_text_encoding::PpcTecState,
    pub(super) cf_strings: dispatch_core_foundation::PpcCfStringState,
    pub(super) icon_refs: dispatch_icon_services::PpcIconRefState,
    pub(super) align_window_frames: Vec<dispatch_window::alignment::AlignWindowFrame>,
    pub(crate) go_away_tracking: Option<PpcGoAwayTrackingState>,
    /// TrackGoAway for an application window definition's close box.
    pub(crate) definition_go_away: Option<dispatch_window::PpcDefinitionGoAway>,
    /// The wHit message last queued for an application window definition,
    /// with its answer once the definition returns.
    pub(crate) window_hits: Vec<dispatch_window::PpcWindowHit>,
    pub(crate) drag_window_tracking: Option<PpcDragWindowTrackingState>,
    pub(crate) drag_hilite: Option<PpcDragHilite>,
    pub(crate) grow_window_tracking: Option<PpcGrowWindowTrackingState>,
    /// Retained native Standard File calls are resumed at the same import
    /// frame after the host supplies a mouse or keyboard event.
    pub(super) standard_file_get_filtering: Option<PpcStandardFileFilteringState>,
    pub(super) standard_file_get_tracking: Option<PpcStandardFileGetTrackingState>,
    pub(super) standard_file_put_tracking: Option<PpcStandardFilePutTrackingState>,
    /// A Standard File call running a dialog built from the application's
    /// own template.
    pub(super) suspended_file_dialogs: Vec<PpcStandardFileCustomState>,
    pub(super) standard_file_custom: Option<PpcStandardFileCustomState>,
    /// Folder the last Standard File dialog closed in, with the CurDirStore
    /// value seen at that moment. The next dialog reopens there unless the
    /// application has since changed CurDirStore itself.
    pub(super) standard_file_last_folder: Option<(u32, u32)>,
    pub text_edit_initialized: bool,
    pub(crate) printing_error: i16,
    /// SetWindowContentColor colours, keyed by window.
    pub(crate) window_content_colors: std::collections::BTreeMap<u32, [u16; 3]>,
    /// Nesting depth of Carbon Printing Manager PMBegin calls.
    pub(crate) carbon_printing_depth: u32,
    pub dialogs_initialized: bool,
    pub dialog_resume_proc: u32,
    pub flush_events_count: u32,
    pub last_flush_event_mask: u16,
    pub last_flush_stop_mask: u16,
    /// Power Manager nesting level for AutoSleepControl(false).
    pub(crate) auto_sleep_disable_level: u32,
    pub dispose_dialog_count: u32,
    pub last_disposed_dialog: u32,
    /// Most recent EventRecord exposed through the native event imports.
    pub(crate) last_event_record: Option<EventRecordSnapshot>,
    pub(crate) event_queue_probe: EventQueueProbeSnapshot,
    /// Empty event polls seen in the current tick, kept across execution slices.
    pub(super) event_idle_poll: PpcEventIdlePollState,
    /// Counts `EventAvail` / `OSEventAvail` calls that returned an event,
    /// performed side-effecting queue/menu work, or wrote a changed
    /// `EventRecord` destination/contents.
    pub(super) event_avail_work_epoch: u64,
    /// Last destination address and 16-byte `EventRecord` written by
    /// `EventAvail` / `OSEventAvail`, used to invalidate `TickCount` idle
    /// waits whenever the destination or written bytes change.
    pub(super) last_idle_event_avail_record: Option<(u32, [u8; 16])>,
    /// Unvalidated `updateEvt` polls seen in the current tick, kept across slices.
    pub(super) recurring_update_poll: PpcRecurringUpdatePollState,
    /// Saved `visRgn` storage for active `BeginUpdate`/`EndUpdate` pairs, keyed by window.
    pub(super) saved_vis_regions: std::collections::BTreeMap<u32, Vec<u8>>,
    pub(super) event_loop_timers: Vec<PpcEventLoopTimerRecord>,
    pub(super) next_event_loop_timer_ref: u32,
    pub(super) carbon_event_handlers: Vec<PpcCarbonEventHandlerRecord>,
    pub(super) next_carbon_event_handler_ref: u32,
    pub(super) carbon_events: Vec<PpcCarbonEventRecord>,
    pub(super) next_carbon_event_ref: u32,
    pub(super) carbon_event_queue: VecDeque<(u32, i16)>,
    /// Caller return PC, previous tick, and remaining finite wait ticks.
    pub(super) receive_next_event_deadline: Option<(u32, u32, u64)>,
    pub(super) carbon_event_dispatch_stack: Vec<PpcCarbonEventDispatchRecord>,
    pub(super) next_carbon_event_call_ref: u32,
    pub(super) application_event_loop_context: Option<(u32, u32)>,
    pub(super) application_event_loop_quit_requested: bool,
    /// Last tick through which a Carbon or classic event-loop wait is active.
    pub(super) event_loop_poll_until_tick: Option<u32>,
    pub(crate) last_button_result: Option<bool>,
    pub(crate) last_still_down_result: Option<bool>,
    pub(crate) last_wait_mouse_up_result: Option<bool>,
    pub(crate) activation_event_seen: bool,
    pub(crate) update_event_seen: bool,
    pub delay_deadline: Option<u32>,
    pub next_ct_seed: u32,
    pub(crate) last_quickdraw_error: SharedProcessQuickDrawError,
    pub open_region_port: u32,
    pub open_region_save_handle: u32,
    pub open_region_bounds: Option<(i16, i16, i16, i16)>,
    /// Exact collected scanlines for framed shapes in an open region.
    pub open_region_rows: Option<(i16, Vec<Vec<i16>>)>,
    /// PicHandle, recording port, frame, and PICT v2 command stream.
    pub(crate) open_picture: Option<(u32, u32, (i16, i16, i16, i16), Vec<u8>)>,
    pub(crate) application_palette: u32,
    pub(crate) application_palette_updates: u16,
    pub(crate) palette_update_modes: HashMap<u32, u16>,
    /// Palette associations keyed by port. A CWindowRecord ends at offset
    /// 156, where a DialogRecord keeps its DITL handle and applications keep
    /// their own fields, so the association stays outside guest memory.
    pub(crate) port_palettes: HashMap<u32, (u32, u16)>,
    pub(crate) palette_allocations: Vec<PpcPaletteAllocation>,
    pub(crate) active_device_palettes: HashMap<u32, u32>,
    pub(crate) known_gdevices: Vec<u32>,
    pub(crate) indexed_screen_ctables: HashMap<u32, u32>,
    pub(crate) indexed_screen_mode: Option<(u32, bool)>,
    pub(crate) gworld_allocations: HashMap<u32, PpcGWorldAllocationRecord>,
    pub(crate) quickdraw_back_indices: HashMap<u32, u8>,
    pub clut_protected: [bool; 256],
    pub clut_reserved: [bool; 256],
    pub(crate) clut_protected_by_device: HashMap<u32, [bool; 256]>,
    pub(crate) clut_reserved_by_device: HashMap<u32, [bool; 256]>,
    /// The PixPat each colour port's PenPat installed, by port
    /// (`ppc_install_port_pen_pattern`).
    pub(crate) quickdraw_pen_pixpats: HashMap<u32, u32>,
    /// The main port's Color QuickDraw background pattern. A set bit selects
    /// the foreground color and a clear bit selects the background color, as
    /// in the classic `Pattern` record used by BackPat.
    pub quickdraw_back_pattern: [u8; 8],
    /// The background pattern of every other port, by port; a port without
    /// one has a white pattern.
    port_back_patterns: HashMap<u32, [u8; 8]>,
    pub ae_interaction_allowed: u8,
    pub(crate) stdc_signal_state: PpcStdSignalState,
    pub(crate) stdc_jmpbufs: HashMap<u32, dispatch_stdc::PpcStdJmpContext>,
    pub(super) mp_semaphores: dispatch_threads::PpcMpSemaphoreState,
    pub(crate) window_default_buttons: HashMap<u32, u32>,
    pub(crate) window_cancel_buttons: HashMap<u32, u32>,
    pub(crate) user_focus_window: u32,
    pub(crate) window_modified: HashMap<u32, bool>,
    pub(crate) window_proxy_icons: HashMap<u32, u32>,
    pub(crate) window_modality: HashMap<u32, (u32, u32)>,
    pub(crate) windows_without_updates: HashSet<u32>,
    pub(crate) window_properties: HashMap<u32, Vec<crate::window_manager::ProcessWindowProperty>>,
    pub(crate) window_attributes: HashMap<u32, u32>,
}

impl PpcToolboxStartupState {
    /// The background pattern BackPat or BackPixPat last set in `port`.
    pub(crate) fn port_back_pattern(&self, port: u32) -> [u8; 8] {
        if port == PPC_MAIN_GWORLD {
            return self.quickdraw_back_pattern;
        }
        self.port_back_patterns
            .get(&port)
            .copied()
            .unwrap_or_default()
    }

    /// Set the background pattern of `port`. The all-zero pattern is white,
    /// which a new port starts with.
    pub(crate) fn set_port_back_pattern(&mut self, port: u32, pattern: [u8; 8]) {
        if port == PPC_MAIN_GWORLD {
            self.quickdraw_back_pattern = pattern;
        } else if pattern == [0; 8] {
            self.port_back_patterns.remove(&port);
        } else {
            self.port_back_patterns.insert(port, pattern);
        }
    }
}

impl Default for PpcToolboxStartupState {
    fn default() -> Self {
        // A new process starts with no Standard File dialog open.
        super::menu::set_ppc_modal_menu_bar_dimmed(false);
        Self {
            default_aux_window_handle: 0,
            descriptors: Default::default(),
            theme_buttons: Default::default(),
            input_sprocket_drivers: Default::default(),
            gestalt_values: HashMap::new(),
            physical_ram_size: REFERENCE_MACHINE_PROFILE.ram_size_bytes,
            init_graf_count: 0,
            init_graf_global_ptr: 0,
            fonts_initialized: false,
            preserve_glyph: false,
            outline_preferred: false,
            windows_initialized: false,
            menus_initialized: false,
            menu_item_commands: crate::menu_manager::MenuItemU32Values::default(),
            menu_item_refcons: crate::menu_manager::MenuItemU32Values::default(),
            help_balloons_enabled: false,
            menu_bar_draw_count: 0,
            host_menu_bar_hidden: false,
            hidden_menu_bar_height: None,
            fullscreen: None,
            pending_native_menu_selection: SharedNativeMenuSelection::default(),
            execution: ExecutionMenuViews::detached(),
            mixed_mode_m68k: SharedProcessMixedModeM68kState::default(),
            system_allocations: PpcSystemAllocationPool::default(),
            definition_stack: Vec::new(),
            definition_globals: 0,
            list_definition_rect: 0,
            tracked_button: None,
            scroll_outline: None,
            list_scroll_tracking: None,
            modal_edit_drag: None,
            modal_shift_selection: None,
            modal_dialog_button: None,
            modal_dialog_slider: None,
            modal_dialog_scroll_box: None,
            definition_clips_free: Vec::new(),
            window_definition_messages: VecDeque::new(),
            control_definition_messages: VecDeque::new(),
            control_definition_tracking: Vec::new(),
            clip_above_frames: Vec::new(),
            kchr_cache_ptr: 0,
            suspended_for_finder: false,
            pending_launch: None,
            usb_expert_log: Vec::new(),
            usb_notifications: Vec::new(),
            usb_next_notification_token: 1,
            internet_config: dispatch_internet_config::PpcInternetConfigState::default(),
            text_encoding: dispatch_text_encoding::PpcTecState::default(),
            cf_strings: dispatch_core_foundation::PpcCfStringState::default(),
            icon_refs: dispatch_icon_services::PpcIconRefState::default(),
            align_window_frames: Vec::new(),
            go_away_tracking: None,
            definition_go_away: None,
            window_hits: Vec::new(),
            drag_window_tracking: None,
            drag_hilite: None,
            grow_window_tracking: None,
            standard_file_get_filtering: None,
            standard_file_get_tracking: None,
            standard_file_put_tracking: None,
            suspended_file_dialogs: Vec::new(),
            standard_file_custom: None,
            standard_file_last_folder: None,
            text_edit_initialized: false,
            printing_error: 0,
            window_content_colors: std::collections::BTreeMap::new(),
            carbon_printing_depth: 0,
            dialogs_initialized: false,
            dialog_resume_proc: 0,
            flush_events_count: 0,
            last_flush_event_mask: 0,
            last_flush_stop_mask: 0,
            auto_sleep_disable_level: 0,
            dispose_dialog_count: 0,
            last_disposed_dialog: 0,
            last_event_record: None,
            event_queue_probe: EventQueueProbeSnapshot::default(),
            event_idle_poll: PpcEventIdlePollState::default(),
            event_avail_work_epoch: 0,
            last_idle_event_avail_record: None,
            recurring_update_poll: PpcRecurringUpdatePollState::default(),
            saved_vis_regions: std::collections::BTreeMap::new(),
            event_loop_timers: Vec::new(),
            next_event_loop_timer_ref: 0x100,
            carbon_event_handlers: Vec::new(),
            next_carbon_event_handler_ref: 0x4000_0000,
            carbon_events: Vec::new(),
            next_carbon_event_ref: 0x5000_0000,
            carbon_event_queue: VecDeque::new(),
            receive_next_event_deadline: None,
            carbon_event_dispatch_stack: Vec::new(),
            next_carbon_event_call_ref: 0x6000_0000,
            application_event_loop_context: None,
            application_event_loop_quit_requested: false,
            event_loop_poll_until_tick: None,
            last_button_result: None,
            last_still_down_result: None,
            last_wait_mouse_up_result: None,
            activation_event_seen: false,
            update_event_seen: false,
            delay_deadline: None,
            next_ct_seed: 0,
            last_quickdraw_error: SharedProcessQuickDrawError::default(),
            open_region_port: 0,
            open_region_save_handle: 0,
            open_region_bounds: None,
            open_region_rows: None,
            open_picture: None,
            application_palette: 0,
            application_palette_updates: 0,
            palette_update_modes: HashMap::new(),
            port_palettes: HashMap::new(),
            palette_allocations: Vec::new(),
            active_device_palettes: HashMap::new(),
            known_gdevices: vec![PPC_MAIN_GDEVICE],
            indexed_screen_ctables: HashMap::new(),
            indexed_screen_mode: Some((PPC_MAIN_PIXEL_DEPTH, true)),
            gworld_allocations: HashMap::new(),
            quickdraw_back_indices: HashMap::new(),
            clut_protected: [false; 256],
            clut_reserved: [false; 256],
            clut_protected_by_device: HashMap::new(),
            clut_reserved_by_device: HashMap::new(),
            quickdraw_pen_pixpats: HashMap::new(),
            quickdraw_back_pattern: [0x00; 8],
            port_back_patterns: HashMap::new(),
            ae_interaction_allowed: 1,
            stdc_signal_state: PpcStdSignalState::default(),
            stdc_jmpbufs: HashMap::new(),
            mp_semaphores: dispatch_threads::PpcMpSemaphoreState::default(),
            window_default_buttons: HashMap::new(),
            window_cancel_buttons: HashMap::new(),
            user_focus_window: 0,
            window_modified: HashMap::new(),
            window_proxy_icons: HashMap::new(),
            window_modality: HashMap::new(),
            windows_without_updates: HashSet::new(),
            window_properties: HashMap::new(),
            window_attributes: HashMap::new(),
        }
    }
}

impl PpcToolboxStartupState {
    /// A Standard File get or put dialog is open, including while its file
    /// filter runs.
    pub(super) fn standard_file_active(&self) -> bool {
        self.standard_file_get_tracking.is_some()
            || self.standard_file_put_tracking.is_some()
            || self.standard_file_get_filtering.is_some()
            || self.standard_file_custom.is_some()
    }

    pub(crate) fn window_default_button(&self, window: u32) -> u32 {
        self.window_default_buttons.get(&window).copied().unwrap_or(0)
    }

    pub(crate) fn set_window_default_button(&mut self, window: u32, button: u32) {
        if button != 0 {
            self.window_default_buttons.insert(window, button);
        } else {
            self.window_default_buttons.remove(&window);
        }
    }

    pub(crate) fn window_cancel_button(&self, window: u32) -> u32 {
        self.window_cancel_buttons.get(&window).copied().unwrap_or(0)
    }

    pub(crate) fn set_window_cancel_button(&mut self, window: u32, button: u32) {
        if button != 0 {
            self.window_cancel_buttons.insert(window, button);
        } else {
            self.window_cancel_buttons.remove(&window);
        }
    }

    pub(crate) fn user_focus_window(&self) -> u32 {
        self.user_focus_window
    }

    pub(crate) fn set_user_focus_window(&mut self, window: u32) {
        self.user_focus_window = window;
    }

    pub(crate) fn is_window_modified(&self, window: u32) -> bool {
        self.window_modified.get(&window).copied().unwrap_or(false)
    }

    pub(crate) fn set_window_modified(&mut self, window: u32, modified: bool) {
        if modified {
            self.window_modified.insert(window, true);
        } else {
            self.window_modified.remove(&window);
        }
    }

    pub(crate) fn window_proxy_icon(&self, window: u32) -> u32 {
        self.window_proxy_icons.get(&window).copied().unwrap_or(0)
    }

    pub(crate) fn set_window_proxy_icon(&mut self, window: u32, icon: u32) {
        if icon != 0 {
            self.window_proxy_icons.insert(window, icon);
        } else {
            self.window_proxy_icons.remove(&window);
        }
    }

    pub(crate) fn remove_window_proxy_icon(&mut self, window: u32) {
        self.window_proxy_icons.remove(&window);
    }

    pub(crate) fn window_attributes(&self, window: u32) -> u32 {
        self.window_attributes
            .get(&window)
            .copied()
            .unwrap_or(crate::window_manager::WINDOW_ATTRIBUTES_STANDARD)
    }

    pub(crate) fn set_window_attributes(&mut self, window: u32, attrs: u32) {
        self.window_attributes.insert(window, attrs);
    }

    pub(crate) fn retained_host_overlay_rects(&self) -> Vec<(i16, i16, i16, i16)> {
        self.standard_file_get_tracking
            .iter()
            .map(|tracking| tracking.bounds)
            .chain(
                self.standard_file_put_tracking
                    .iter()
                    .map(|tracking| tracking.bounds),
            )
            .chain(self.open_menu_pane_rects())
            .collect()
    }

    /// Screen rectangles of the menu panes MenuSelect or PopUpMenuSelect
    /// currently has open on a native framebuffer, including any open
    /// submenus. A pulled-down menu is drawn above every window and the
    /// desktop until tracking ends (Macintosh Toolbox Essentials (1992),
    /// pp. 3-6--3-7 and 3-122), so host composition must not repaint the
    /// desktop or window frames over these pixels while tracking is active.
    fn open_menu_pane_rects(&self) -> Vec<(i16, i16, i16, i16)> {
        let menu = self.execution.menu();
        let Some(state) = menu.as_ref() else {
            return Vec::new();
        };
        let pane = |surface: bool, top: i16, left: i16, height: i16, width: i16| {
            (surface && height > 0 && width > 0).then(|| {
                (
                    top,
                    left,
                    top.saturating_add(height),
                    left.saturating_add(width),
                )
            })
        };
        std::iter::once(pane(
            state.front_buffer.is_some(),
            state.popup_top,
            state.popup_left,
            state.saved_height,
            state.saved_width,
        ))
        .chain(state.submenus.iter().map(|submenu| {
            pane(
                submenu.front_buffer.is_some(),
                submenu.popup_top,
                submenu.popup_left,
                submenu.saved_height,
                submenu.saved_width,
            )
        }))
        .flatten()
        .collect()
    }

    pub(crate) fn active_menu_definition(&self) -> Option<&MenuDefinitionTracking> {
        self.execution
            .menu()
            .as_ref()
            .and_then(PpcMenuTracking::active_definition)
            .or(self.execution.menu().context().definition.as_ref())
    }

    pub(crate) fn with_active_menu_definition_mut<R>(
        &self,
        update: impl FnOnce(&mut MenuDefinitionTracking) -> R,
    ) -> Option<R> {
        if self
            .execution
            .menu()
            .as_ref()
            .and_then(PpcMenuTracking::active_definition)
            .is_some()
        {
            return self
                .execution
                .with_menu_state_mut(|tracking| tracking.active_definition_mut().map(update))
                .flatten();
        }
        self.execution
            .with_existing_menu_context_mut(|context| context.definition.as_mut().map(update))
            .flatten()
    }

    pub(crate) fn clear_active_menu_definition(&mut self) {
        if self
            .execution
            .with_menu_state_mut(|tracking| tracking.take_active_definition().is_some())
            .unwrap_or(false)
        {
            return;
        }
        self.execution
            .with_existing_menu_context_mut(|context| context.definition = None);
    }
}

/// Where the Window Manager queues the frames of application-definition
/// windows that removing or moving another window uncovered.
pub(super) struct PpcUncoveredFrames<'a> {
    messages: &'a mut VecDeque<(u32, i16, u32)>,
    clip_above: &'a mut Vec<u32>,
}

impl PpcUncoveredFrames<'_> {
    /// Queue wDraw for `window`, drawn only where no window in front of it
    /// covers it.
    pub(super) fn queue(&mut self, window: u32) {
        let draw = (
            window,
            crate::systems::macintosh::window_definition::WDRAW,
            0,
        );
        if !self.messages.contains(&draw) {
            self.messages.push_back(draw);
        }
        if !self.clip_above.contains(&window) {
            self.clip_above.push(window);
        }
    }
}

impl PpcToolboxStartupState {
    pub(super) fn uncovered_frames(&mut self) -> PpcUncoveredFrames<'_> {
        PpcUncoveredFrames {
            messages: &mut self.window_definition_messages,
            clip_above: &mut self.clip_above_frames,
        }
    }
}
