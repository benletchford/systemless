use super::*;

#[test]
fn select_window_preserves_classic_visible_region() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SelectWindow")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let window = create_test_cwindow(&mut loaded, scratch, (40, 50, 140, 250), 0, false, u32::MAX);
    loaded
        .memory
        .write_u8(window + PPC_CWINDOW_VISIBLE_OFFSET, 0xFF)
        .unwrap();

    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SelectWindow);

    assert!(ppc_window_is_visible(&mut loaded.memory, window));
    let vis_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((0, 0, 100, 200))
    );
}

#[test]
fn select_window_erases_and_invalidates_content_the_front_window_covered() {
    // Angband's main terminal sits partly under its Choice window. When the
    // back window is selected, the formerly covered strip must be erased and
    // reported in an update event (PaintOne of the clobbered region).
    for target in [
        PpcImportDispatcherTarget::SelectWindow,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::BringToFront),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SelectWindow")).unwrap();
        let scratch = PPC_DATA_BASE + 0x1400;
        loaded.memory.add_region(scratch, vec![0; 0x100]);
        let back = create_test_cwindow(&mut loaded, scratch, (100, 300, 300, 600), 0, true, u32::MAX);
        let front_window =
            create_test_cwindow(&mut loaded, scratch, (100, 0, 300, 320), 0, true, u32::MAX);
        let front = ppc_live_front_buffer_for_gworld(
            &mut loaded.memory,
            &loaded.gworlds,
            PPC_MAIN_GWORLD,
        )
        .unwrap();
        let surface =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, back).unwrap();
        let white =
            ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_WHITE)
                .unwrap();
        let back_update = loaded
            .memory
            .read_u32_be(back + PPC_CWINDOW_UPDATE_RGN_OFFSET)
            .unwrap();
        ppc_set_empty_rgn(&mut loaded.memory, back_update).unwrap();
        // Pixels the front window drew over the back window's left edge.
        let covered = (310, 200);
        let uncovered = (500, 200);
        let marker = white ^ 0x5;
        assert!(ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, covered, marker));
        assert!(ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, uncovered, marker));

        loaded.cpu.gpr[3] = back;
        run_test_import(&mut loaded, target);

        assert_eq!(loaded.window_list.front_window(), Some(back), "{target:?}");
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, covered),
            Some(white),
            "{target:?} did not erase the formerly covered content",
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, uncovered),
            Some(marker),
            "{target:?} erased content that was already visible",
        );
        let update = ppc_read_rgn_bbox(&mut loaded.memory, back_update).unwrap();
        assert!(
            update.0 <= 100 && update.1 <= 300 && update.2 >= 300 && update.3 >= 321,
            "{target:?} update region {update:?} misses the covered strip",
        );
        assert!(update.3 < 600, "{target:?} invalidated the whole window: {update:?}");
        assert!(
            loaded
                .event_queue()
                .iter()
                .any(|event| event.what == 6 && event.message == back),
            "{target:?} queued no update event",
        );
        let _ = front_window;
    }
}

#[test]
fn bring_to_front_leaves_the_front_window_regions_alone() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"BringToFront")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let window = create_test_cwindow(&mut loaded, scratch, (40, 50, 140, 250), 0, false, u32::MAX);
    loaded
        .memory
        .write_u8(window + PPC_CWINDOW_VISIBLE_OFFSET, 0xFF)
        .unwrap();
    let vis_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, vis_rgn, 1, 2, 3, 4);

    loaded.cpu.gpr[3] = window;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::BringToFront),
    );

    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((1, 2, 3, 4))
    );
}

#[test]
fn bring_to_front_on_the_front_window_still_raises_its_gworld() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"BringToFront")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let back = create_test_cwindow(&mut loaded, scratch, (40, 50, 140, 250), 0, true, u32::MAX);
    let front = create_test_cwindow(&mut loaded, scratch, (60, 70, 160, 270), 0, true, u32::MAX);
    // The window list already has `back` in front, but the GWorld stack lags.
    loaded.window_list.reorder(back, 0, true);
    assert_eq!(loaded.gworlds.last().map(|record| record.port), Some(front));

    loaded.cpu.gpr[3] = back;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::BringToFront),
    );

    assert_eq!(loaded.gworlds.last().map(|record| record.port), Some(back));
}

pub(crate) fn create_test_cwindow(
    loaded: &mut PpcLoadedApp,
    bounds_ptr: u32,
    bounds: (i16, i16, i16, i16),
    proc_id: i16,
    visible: bool,
    behind: u32,
) -> u32 {
    ppc_write_rect(&mut loaded.memory, bounds_ptr, bounds.0, bounds.1, bounds.2, bounds.3)
        .unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = u32::from(visible);
    loaded.cpu.gpr[7] = proc_id as u16 as u32;
    loaded.cpu.gpr[8] = behind;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0;
    run_test_import(loaded, PpcImportDispatcherTarget::NewCWindow);
    let window = loaded.cpu.gpr[3];
    assert_ne!(window, 0, "test NewCWindow must succeed");
    window
}

#[test]
fn window_visibility_recalculation_keeps_set_origin_coordinates() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SizeWindow")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let window = create_test_cwindow(&mut loaded, scratch, (40, 50, 140, 250), 0, true, u32::MAX);
    ppc_set_port_origin(&mut loaded.memory, window, 0, -360).unwrap();
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = 200;
    loaded.cpu.gpr[5] = 100;
    loaded.cpu.gpr[6] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SizeWindow);
    let vis_rgn = loaded.memory.read_u32_be(window + PPC_CGRAF_PORT_VIS_RGN_OFFSET).unwrap();
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn), Some((-360, 0, -260, 200)));
}

#[test]
fn size_window_erases_newly_added_content_before_the_update() {
    // Incredible Machine 3 grows its 350x250 plainDBox splash window to
    // cover the screen; PaintOne must erase the added content so the old
    // desktop and the smaller window's frame do not show through.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SizeWindow")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let window = create_test_cwindow(&mut loaded, scratch, (100, 100, 200, 300), 2, true, u32::MAX);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    // Application drawing inside the old content, and stale pixels where the
    // content will grow.
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (150, 150), PPC_RGB_BLACK);
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (350, 250), PPC_RGB_BLACK);
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (150, 250), PPC_RGB_BLACK);
    let kept = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (150, 150));
    loaded.set_event_queue(std::iter::empty());

    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = 400;
    loaded.cpu.gpr[5] = 300;
    loaded.cpu.gpr[6] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SizeWindow);

    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (150, 150)),
        kept,
        "SizeWindow must not erase content the window already had",
    );
    for point in [(350, 250), (150, 250)] {
        assert_ne!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, point),
            kept,
            "newly added content at {point:?} must be erased to the content color",
        );
    }
}

#[test]
fn move_window_carries_visible_content_bits_to_the_new_location() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"MoveWindow")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let window = create_test_cwindow(&mut loaded, scratch, (100, 100, 200, 300), 2, true, u32::MAX);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (150, 150), PPC_RGB_BLACK);
    let drawn = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (150, 150));
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (151, 150), PPC_RGB_WHITE);
    let plain = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (151, 150));
    assert_ne!(drawn, plain);
    // Stale screen pixel where the moved content will land.
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (251, 200), PPC_RGB_BLACK);
    loaded.set_event_queue(std::iter::empty());

    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = 200;
    loaded.cpu.gpr[5] = 150;
    loaded.cpu.gpr[6] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveWindow);

    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (250, 200)), drawn);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (251, 200)), plain);
}

#[test]
fn drag_window_carries_visible_content_bits_to_the_new_location() {
    check_drag_window_content(false);
}

#[test]
fn drag_window_uses_queued_release_before_later_motion() {
    check_drag_window_content(true);
}

fn check_drag_window_content(move_after_release: bool) {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewCWindow")).unwrap();
    loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = 1;
    loaded.cpu.gpr[6] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let window = create_test_cwindow(&mut loaded, scratch, (100, 100, 200, 300), 0, true, u32::MAX);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (150, 150), PPC_RGB_BLACK);
    let drawn = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (150, 150));
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (151, 150), PPC_RGB_WHITE);
    let plain = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (151, 150));
    assert_ne!(drawn, plain);
    // Stale screen pixel where the dragged content will land.
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (251, 200), PPC_RGB_BLACK);
    let bounds = scratch + 0x80;
    ppc_write_rect(&mut loaded.memory, bounds, 20, 0, 480, 640).unwrap();
    loaded.set_event_queue(std::iter::empty());

    loaded.imports[0].dispatcher_target =
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DragWindow);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = (90u32 << 16) | 150;
    loaded.cpu.gpr[5] = bounds;
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_button: true,
        mouse_v: 90,
        mouse_h: 150,
        ..PpcInputSnapshot::default()
    });
    let probe = loaded.run_with_hle_imports(64);
    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    if move_after_release {
        let release = PpcQueuedEvent {
            what: 2,
            message: 0,
            when: 77,
            where_v: 140,
            where_h: 250,
            modifiers: 0,
        };
        loaded.set_event_queue([release, PpcQueuedEvent { what: 1, when: 78, ..release }]);
    }
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_button: false,
        mouse_v: if move_after_release { 80 } else { 140 },
        mouse_h: if move_after_release { 150 } else { 250 },
        ..PpcInputSnapshot::default()
    });
    let probe = loaded.run_with_hle_imports(64);
    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, window),
        Some((150, 200, 250, 400)),
    );

    if move_after_release {
        assert!(!loaded.event_queue().iter().any(|event| event.what == 2));
        assert!(loaded.event_queue().iter().any(|event| event.what == 1 && event.when == 78));
    }
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (250, 200)), drawn);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (251, 200)), plain);
}

#[test]
fn carbon_get_port_bounds_copies_window_local_rect() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"GetPortBounds");
    let mut loaded = load_pef_application(&pef).unwrap();
    assert_eq!(loaded.imports[0].dispatcher_target, PpcImportDispatcherTarget::GetPortBounds);
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let window = create_test_cwindow(&mut loaded, scratch, (40, 50, 140, 250), 0, true, u32::MAX);
    let out_rect = scratch + 16;
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = out_rect;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPortBounds);

    assert_eq!(loaded.cpu.gpr[3], out_rect);
    assert_eq!(ppc_read_rect(&mut loaded.memory, out_rect), Some((0, 0, 100, 200)));

    ppc_write_rect(&mut loaded.memory, out_rect, 1, 2, 3, 4).unwrap();
    loaded.cpu.gpr[3] = scratch + 64; // mapped memory, but not a graphics port
    loaded.cpu.gpr[4] = out_rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPortBounds);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(ppc_read_rect(&mut loaded.memory, out_rect), Some((1, 2, 3, 4)));
}

pub(crate) fn test_wind_resource(
    bounds: (i16, i16, i16, i16),
    proc_id: i16,
    visible: bool,
    go_away: bool,
    ref_con: u32,
    title: &[u8],
) -> Vec<u8> {
    let mut wind = Vec::with_capacity(19 + title.len());
    for coordinate in [bounds.0, bounds.1, bounds.2, bounds.3] {
        wind.extend_from_slice(&coordinate.to_be_bytes());
    }
    wind.extend_from_slice(&proc_id.to_be_bytes());
    wind.extend_from_slice(&u16::from(visible).to_be_bytes());
    wind.extend_from_slice(&u16::from(go_away).to_be_bytes());
    wind.extend_from_slice(&ref_con.to_be_bytes());
    wind.push(u8::try_from(title.len()).unwrap());
    wind.extend_from_slice(title);
    wind
}

#[test]
fn lm_set_cur_activate_updates_pending_activation_global() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMSetCurActivate"),
        PpcImportDispatcherTarget::LMSetCurActivate
    );
    let pef = synthetic_pef_with_import(b"LMSetCurActivate");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 0x0123_4568;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMSetCurActivate);

    assert_eq!(
        loaded.memory.read_u32_be(crate::memory::globals::addr::CUR_ACTIVATE),
        Some(0x0123_4568)
    );
    assert_eq!(loaded.cpu.gpr[3], 0x0123_4568);

    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMSetCurActivate);
    assert_eq!(
        loaded.memory.read_u32_be(crate::memory::globals::addr::CUR_ACTIVATE),
        Some(0)
    );
}

#[test]
fn front_window_transition_coalesces_pending_activation_pair() {
    let mut memory = PpcSectionMem::new();
    memory.add_region(0, vec![0; 0x1000]);
    let mut queue = VecDeque::new();

    ppc_enqueue_window_activation_transition(
        &mut memory,
        &mut queue,
        Some(0x1000),
        Some(0x2000),
        41,
    );
    ppc_enqueue_window_activation_transition(
        &mut memory,
        &mut queue,
        Some(0x2000),
        Some(0x3000),
        42,
    );

    assert_eq!(queue.len(), 2);
    assert_eq!(queue[0].what, 8);
    assert_eq!(queue[0].message, 0x2000);
    assert_eq!(queue[0].when, 42);
    assert_eq!(queue[0].modifiers & 1, 0);
    assert_eq!(queue[1].what, 8);
    assert_eq!(queue[1].message, 0x3000);
    assert_eq!(queue[1].when, 42);
    assert_eq!(queue[1].modifiers & 1, 1);
    assert_eq!(memory.read_u32_be(0x0A68), Some(0x2000));
    assert_eq!(memory.read_u32_be(0x0A64), Some(0x3000));
}

#[test]
fn find_window_distinguishes_the_menu_bar_from_the_desktop() {
    let pef = synthetic_pef_with_import(b"FindWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window_out = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(window_out, vec![0xff; 4]);
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = PPC_MAIN_GWORLD);
    loaded
        .memory
        .write_u16_be(PPC_MBAR_HEIGHT_ADDR, 12)
        .unwrap();
    loaded.cpu.gpr[3] = (11 << 16) | 72;
    loaded.cpu.gpr[4] = window_out;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u32_be(window_out), Some(0));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = (12 << 16) | 72;
    loaded.cpu.gpr[4] = window_out;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u32_be(window_out), Some(0));
}

#[test]
fn find_window_routes_active_draw_sprocket_display_clicks_to_content() {
    let pef = synthetic_pef_with_import(b"FindWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window_out = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(window_out, vec![0xff; 4]);
    loaded.draw_sprocket.active_context = Some(PPC_DSP_CONTEXT);
    loaded.cpu.gpr[3] = (120 << 16) | 220;
    loaded.cpu.gpr[4] = window_out;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::FindWindow);

    assert_eq!(loaded.cpu.gpr[3], 3);
    assert_eq!(loaded.memory.read_u32_be(window_out), Some(0));

    loaded.draw_sprocket.active_context = None;
    loaded.cpu.gpr[3] = (120 << 16) | 220;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FindWindow);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn find_window_uses_global_content_region_after_window_pixmap_rebind() {
    let pef = synthetic_pef_with_import(b"FindWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(scratch, vec![0; 32]);
    let window = create_test_cwindow(
        &mut loaded,
        scratch,
        (178, 253, 421, 547),
        1,
        true,
        u32::MAX,
    );
    let pixmap_handle = loaded.memory.read_u32_be(window + 2).unwrap();
    let pixmap = loaded.memory.read_u32_be(pixmap_handle).unwrap();
    ppc_write_rect(&mut loaded.memory, pixmap + 6, 0, 0, 600, 800).unwrap();
    let mut size_cpu = loaded.cpu.clone();
    size_cpu.gpr[3] = window;
    size_cpu.gpr[4] = 294;
    size_cpu.gpr[5] = 243;
    assert_eq!(
        ppc_size_window(
            &size_cpu,
            &loaded.window_list,
            &mut loaded.memory,
            &mut loaded.gworlds
        ),
        Some(())
    );
    loaded.draw_sprocket.active_context = Some(PPC_DSP_CONTEXT);
    loaded.cpu.gpr[3] = (307 << 16) | 412;
    loaded.cpu.gpr[4] = scratch + 16;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::FindWindow);

    assert_eq!(loaded.cpu.gpr[3], 3);
    assert_eq!(loaded.memory.read_u32_be(scratch + 16), Some(window));
}

#[test]
fn find_window_uses_visible_front_to_back_window_geometry_not_the_current_port() {
    let pef = synthetic_pef_with_import(b"FindWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1100;
    let bounds = scratch;
    let window_out = scratch + 16;
    loaded.memory.add_region(scratch, vec![0; 32]);

    ppc_write_rect(&mut loaded.memory, bounds, 40, 40, 140, 180).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    let back_window = loaded.cpu.gpr[3];
    assert_ne!(back_window, 0);

    ppc_write_rect(&mut loaded.memory, bounds, 60, 60, 160, 200).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    let front_window = loaded.cpu.gpr[3];
    assert_ne!(front_window, 0);

    // The current graphics port is not the Window Manager's z-order.
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = PPC_MAIN_GWORLD);
    loaded.cpu.gpr[3] = (80 << 16) | 80;
    loaded.cpu.gpr[4] = window_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FindWindow);
    assert_eq!(loaded.cpu.gpr[3], 3);
    assert_eq!(loaded.memory.read_u32_be(window_out), Some(front_window));

    loaded.cpu.gpr[3] = (50 << 16) | 50;
    loaded.cpu.gpr[4] = window_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FindWindow);
    assert_eq!(loaded.cpu.gpr[3], 3);
    assert_eq!(loaded.memory.read_u32_be(window_out), Some(back_window));

    loaded.cpu.gpr[3] = (300 << 16) | 300;
    loaded.cpu.gpr[4] = window_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FindWindow);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u32_be(window_out), Some(0));
}

#[test]
fn dispose_dialog_removes_it_from_the_window_list_and_restores_the_previous_window() {
    let pef = synthetic_pef_with_import(b"DisposeDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let application_window = PPC_DATA_BASE + 0x1000;
    let dialog = PPC_DATA_BASE + 0x2000;

    for window in [application_window, dialog] {
        loaded
            .memory
            .add_region(window, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
        loaded
            .memory
            .write_u8(window + PPC_CWINDOW_VISIBLE_OFFSET, 1)
            .unwrap();
        loaded.gworlds.push(PpcGWorldRecord {
            ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
            port: window,
            pixmap_handle: 0,
            pixmap: 0,
            base_addr: 0,
            gdevice: PPC_MAIN_GDEVICE,
            width: 100,
            height: 100,
            depth: 8,
            row_bytes: 100,
            pixels_locked: false,
            pixels_no_purge: false,
            private_gdevice: false,
        });
    }
    loaded.window_list.extend([dialog, application_window]);
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = dialog);
    loaded.cpu.gpr[3] = dialog;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeDialog);

    assert_eq!(loaded.toolbox_startup.dispose_dialog_count, 1);
    assert_eq!(loaded.toolbox_startup.last_disposed_dialog, dialog);
    assert!(!loaded.gworlds.iter().any(|record| record.port == dialog));
    assert_eq!(*loaded.current_gworld, application_window);
    assert_eq!(
        ppc_front_visible_window(&mut loaded.memory, &loaded.gworlds, &loaded.window_list),
        Some(application_window)
    );
}

#[test]
fn hle_import_runner_creates_window_title_and_zoom_state() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewWindow")).unwrap();
    let scratch = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        64,
        true,
    );
    ppc_write_rect(&mut loaded.memory, scratch, 40, 50, 240, 350).unwrap();
    write_ppc_pstring(&mut loaded.memory, scratch + 8, b"Document");
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0x4455_6677;

    let probe = loaded.run_with_hle_imports(128);

    assert_eq!(probe.unsupported_import_index, None);
    let window = loaded.cpu.gpr[3];
    assert_ne!(window, 0);
    let title_handle = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_TITLE_HANDLE_OFFSET)
        .unwrap();
    let title = loaded.memory.read_u32_be(title_handle).unwrap();
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, title),
        Some(b"Document".to_vec())
    );
    let state_handle = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_STATE_HANDLE_OFFSET)
        .unwrap();
    let state = loaded.memory.read_u32_be(state_handle).unwrap();
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, state),
        Some((40, 50, 240, 350))
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, state + 8),
        Some((
            20,
            0,
            ppc_main_screen_height() as i16,
            ppc_main_screen_width() as i16,
        ))
    );

    let mut zoom_cpu = loaded.cpu.clone();
    zoom_cpu.gpr[3] = window;
    zoom_cpu.gpr[4] = 8;
    let _ = ppc_zoom_window(
        &zoom_cpu,
        &loaded.window_list,
        &mut loaded.memory,
        &mut loaded.gworlds,
    );
    assert_eq!(
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, window),
        Some((
            20,
            0,
            ppc_main_screen_height() as i16,
            ppc_main_screen_width() as i16,
        ))
    );
}

#[test]
fn carbon_create_new_window_returns_hidden_document_window() {
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "CreateNewWindow"),
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::CreateNewWindow)
    );

    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewWindow")).unwrap();
    let scratch = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        16,
        true,
    );
    ppc_write_rect(&mut loaded.memory, scratch, 40, 50, 240, 350).unwrap();
    loaded.cpu.gpr[3] = 6; // kDocumentWindowClass
    loaded.cpu.gpr[4] = 8; // kWindowCollapseBoxAttribute
    loaded.cpu.gpr[5] = scratch;
    loaded.cpu.gpr[6] = scratch + 8;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::CreateNewWindow),
    );

    assert_eq!(loaded.cpu.gpr[3], 0);
    let window = loaded.memory.read_u32_be(scratch + 8).unwrap();
    assert_ne!(window, 0);
    assert_eq!(loaded.memory.read_u8(window + PPC_CWINDOW_VISIBLE_OFFSET), Some(0));
    assert_eq!(loaded.memory.read_u8(window + PPC_CWINDOW_GO_AWAY_OFFSET), Some(0));
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, window + 16),
        Some((0, 0, 200, 300))
    );

    let window_count = loaded.gworlds.len();
    loaded.cpu.gpr[3] = 6;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = scratch;
    loaded.cpu.gpr[6] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::CreateNewWindow),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.gworlds.len(), window_count);
}

#[test]
fn carbon_reposition_window_centers_hidden_window_on_main_screen() {
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "RepositionWindow"),
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::RepositionWindow)
    );
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewWindow")).unwrap();
    let scratch = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        16,
        true,
    );
    let window = create_test_cwindow(
        &mut loaded,
        scratch,
        (40, 50, 240, 350),
        0,
        false,
        u32::MAX,
    );
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 1; // kWindowCenterOnMainScreen
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::RepositionWindow),
    );

    assert_eq!(loaded.cpu.gpr[3], 0);
    let structure = ppc_window_global_structure_bounds(
        &mut loaded.memory,
        &loaded.window_list,
        &loaded.gworlds,
        window,
    )
    .unwrap();
    let menu_height = i32::from(loaded.memory.read_u16_be(PPC_MBAR_HEIGHT_ADDR).unwrap());
    assert!(
        (i32::from(structure.1) + i32::from(structure.3) - ppc_main_screen_width() as i32).abs()
            <= 1
    );
    assert!(
        (i32::from(structure.0) + i32::from(structure.2)
            - menu_height
            - ppc_main_screen_height() as i32)
            .abs()
            <= 1
    );
    assert_eq!(
        loaded.memory.read_u8(window + PPC_CWINDOW_VISIBLE_OFFSET),
        Some(0)
    );

    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[5] = u32::MAX;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::RepositionWindow),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(
        ppc_window_global_structure_bounds(
            &mut loaded.memory,
            &loaded.window_list,
            &loaded.gworlds,
            window
        ),
        Some(structure)
    );
}

#[test]
fn window_resource_parameters_preserve_compiled_bounds_and_title() {
    let mut loaded = load_pef_application(&synthetic_pef()).unwrap();
    let mut wind = Vec::new();
    wind.extend_from_slice(&10i16.to_be_bytes());
    wind.extend_from_slice(&20i16.to_be_bytes());
    wind.extend_from_slice(&210i16.to_be_bytes());
    wind.extend_from_slice(&420i16.to_be_bytes());
    wind.extend_from_slice(&0u16.to_be_bytes());
    wind.extend_from_slice(&1u16.to_be_bytes());
    wind.extend_from_slice(&1u16.to_be_bytes());
    wind.extend_from_slice(&0x1234_5678u32.to_be_bytes());
    wind.push(4);
    wind.extend_from_slice(b"Game");

    let (bounds, title) = ppc_materialize_window_resource_parameters(
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &wind,
    )
    .unwrap();

    assert_eq!(
        ppc_read_rect(&mut loaded.memory, bounds),
        Some((10, 20, 210, 420))
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, title),
        Some(b"Game".to_vec())
    );
}

#[test]
fn front_window_uses_the_process_order_without_native_gworld_metadata() {
    let pef = synthetic_pef_with_import(b"FrontWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let back = PPC_DATA_BASE + 0x1000;
    let front = back + 0x200;
    loaded.memory.add_region(back, vec![0; 0x400]);
    loaded
        .memory
        .write_u8(back + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u8(front + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded.window_list.extend([front, back]);

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], front);
    loaded.window_list.swap(0, 1);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], back);
}

#[test]
fn close_window_removes_process_membership_without_native_gworld_metadata() {
    let pef = synthetic_pef_with_import(b"CloseWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(window, vec![0; 0x200]);
    loaded
        .memory
        .write_u8(window + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded.window_list.push(window);
    loaded.cpu.gpr[3] = window;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert!(loaded.window_list.is_empty());
    assert_eq!(loaded.memory.read_u32_be(0x09D6), Some(0));
}


#[test]
fn hle_import_runner_handles_new_cwindow_allocation() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let bounds_ptr = scratch;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 20, 10, 260, 330).unwrap();
    ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Document");
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0x1234_5678;
    let gworld_count = loaded.gworlds.len();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let window = loaded.cpu.gpr[3];
    assert_ne!(window, 0);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    assert_eq!(*loaded.current_gworld, window);
    assert_eq!(*loaded.current_gdevice, PPC_MAIN_GDEVICE);
    assert_eq!(loaded.gworlds.len(), gworld_count + 1);
    let record = loaded
        .gworlds
        .iter()
        .find(|record| record.port == window)
        .unwrap();
    assert_eq!(record.width, 320);
    assert_eq!(record.height, 240);
    assert_eq!(record.depth, PPC_MAIN_PIXEL_DEPTH);
    assert_eq!(record.base_addr, PPC_MAIN_SCREEN_BASE);
    assert_eq!(record.row_bytes, ppc_main_screen_row_bytes());
    assert_eq!(
        loaded.memory.read_u32_be(PPC_MAIN_PIXMAP + 42),
        Some(PPC_MAIN_CTABLE_HANDLE)
    );
    assert_eq!(
        loaded.memory.read_u32_be(record.pixmap + 42),
        Some(PPC_MAIN_CTABLE_HANDLE)
    );
    assert_eq!(
        loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE),
        Some(PPC_MAIN_CTABLE)
    );
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_CTABLE + 4), Some(0x8000));
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_CTABLE + 6), Some(255));
    assert_eq!(
        loaded.memory.read_u32_be(window + 2),
        Some(record.pixmap_handle)
    );
    assert_eq!(loaded.memory.read_u16_be(window + 6), Some(0xc000));
    assert_eq!(
        loaded
            .memory
            .read_u16_be(window + PPC_CWINDOW_WINDOW_KIND_OFFSET),
        Some(8)
    );
    assert_eq!(
        loaded.memory.read_u8(window + PPC_CWINDOW_VISIBLE_OFFSET),
        Some(1)
    );
    assert_eq!(
        loaded.memory.read_u8(window + PPC_CWINDOW_GO_AWAY_OFFSET),
        Some(1)
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, record.pixmap + 6),
        Some((-20, -10, 580, 790))
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, window + 16),
        Some((0, 0, 240, 320))
    );
    let vis_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    let clip_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
        .unwrap();
    let update_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    let structure_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_STRUCTURE_RGN_OFFSET)
        .unwrap();
    let content_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_CONTENT_RGN_OFFSET)
        .unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((0, 0, 240, 320))
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, clip_rgn),
        Some((i16::MIN, i16::MIN, i16::MAX, i16::MAX))
    );
    // Inside Macintosh Volume I (1985), pp. I-281 to I-283: a window created
    // visible has its whole content pending update.
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((20, 10, 260, 330))
    );
    assert!(
        loaded
            .event_queue()
            .iter()
            .any(|event| event.what == 6 && event.message == window),
        "a visible new window must receive an update event",
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, structure_rgn),
        Some((1, 9, 262, 332))
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, content_rgn),
        Some((20, 10, 260, 330))
    );
    let def_proc_handle = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_DEF_PROC_OFFSET)
        .unwrap();
    let def_proc = loaded.memory.read_u32_be(def_proc_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(def_proc), Some(0x205F));
    let title_handle = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_TITLE_HANDLE_OFFSET)
        .unwrap();
    let title = loaded.memory.read_u32_be(title_handle).unwrap();
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, title),
        Some(b"Document".to_vec())
    );
    assert_ne!(
        loaded
            .memory
            .read_u32_be(window + PPC_CWINDOW_STATE_HANDLE_OFFSET),
        Some(0)
    );
    assert_eq!(loaded.memory.read_u32_be(window + 152), Some(0x1234_5678));
    assert_eq!(
        loaded.current_front_buffer(),
        Some(PpcFrontBuffer {
            base_addr: record.base_addr,
            row_bytes: record.row_bytes,
            width: record.width,
            height: record.height,
            depth: record.depth,
        })
    );
}

#[test]
fn native_toolbox_theme_changes_chrome_without_changing_guest_geometry() {
    for depth in [1, 8, 16] {
        let pef = synthetic_pef_with_import(b"NewCWindow");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[4] = depth;
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = u32::from(depth != 1);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);
        loaded.set_ui_theme(UiThemeId::SystemlessDefault);
        let front = ppc_live_front_buffer_for_gworld(
            &mut loaded.memory,
            &loaded.gworlds,
            PPC_MAIN_GWORLD,
        )
        .unwrap();
        let mut palette = if depth == 1 {
            UiThemeId::ClassicSystem7
        } else {
            UiThemeId::SystemlessDefault
        }
        .provider()
        .palette();
        if depth == 1 {
            palette.desktop_dark = Rgb8 { r: 0, g: 0, b: 0 };
            palette.desktop_light = Rgb8 {
                r: 255,
                g: 255,
                b: 255,
            };
        }
        for (point, color) in [
            ((700, 400), palette.desktop_dark),
            ((701, 400), palette.desktop_light),
        ] {
            let expected =
                ppc_physical_screen_color_pixel(front, ppc_theme_rgb(color), &loaded.screen_clut)
                    .unwrap();
            assert_eq!(
                ppc_quickdraw_read_pixel(&mut loaded.memory, front, point),
                Some(expected)
            );
        }
        let bounds_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(bounds_ptr, vec![0; 32]);
        let window = create_test_cwindow(
            &mut loaded,
            bounds_ptr,
            (100, 100, 260, 300),
            0,
            true,
            u32::MAX,
        );
        let content = loaded
            .memory
            .read_u32_be(window + PPC_CWINDOW_CONTENT_RGN_OFFSET)
            .unwrap();
        let geometry = ppc_read_rgn_bbox(&mut loaded.memory, content);
        let expected = ppc_physical_screen_color_pixel(
            front,
            ppc_theme_rgb(palette.frame_light),
            &loaded.screen_clut,
        )
        .unwrap();
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (150, 84)),
            Some(expected)
        );
        assert_eq!(geometry, Some((100, 100, 260, 300)));
        ppc_standard_file_draw_button(
            &mut loaded.memory,
            front,
            &loaded.gworlds,
            (0, 0, 600, 800),
            (320, 100, 340, 180),
            b"Open",
            true,
            true,
        );
        let expected_button = ppc_physical_screen_color_pixel(
            front,
            ppc_theme_rgb(palette.frame_light),
            &loaded.screen_clut,
        )
        .unwrap();
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (160, 325)),
            Some(expected_button)
        );
        let marker =
            ppc_physical_screen_color_pixel(front, PPC_RGB_BLACK, &loaded.screen_clut).unwrap();
        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (150, 150), marker);
        loaded.set_ui_theme(UiThemeId::ClassicSystem7);
        ppc_draw_existing_window_frame(
            &mut loaded.memory,
            &loaded.gworlds,
            &loaded.window_list,
            window,
            false,
        );
        assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, content), geometry);
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (150, 150)),
            Some(marker)
        );
    }
}

#[test]
fn copy_bits_does_not_overwrite_a_front_window() {
    // ClipAbove removes every front structure region before the Window
    // Manager asks a rear WDEF to draw. Macintosh Toolbox Essentials
    // (1992), pp. 4-106 and 4-118--4-119.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let back = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 100, 260, 300),
        0,
        true,
        u32::MAX,
    );
    let _front = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (120, 250, 280, 450),
        0,
        true,
        u32::MAX,
    );
    let front_buffer =
        ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let bitmap = PPC_DATA_BASE + 0x2000;
    let pixels = bitmap + 64;
    loaded.memory.add_region(bitmap, vec![0; 128]);
    loaded.memory.write_u32_be(bitmap, pixels).unwrap();
    loaded.memory.write_u16_be(bitmap + 4, 8).unwrap();
    ppc_write_rect(&mut loaded.memory, bitmap + 6, 0, 0, 8, 64).unwrap();
    ppc_write_rect(&mut loaded.memory, bitmap + 20, 0, 0, 8, 64).unwrap();
    ppc_write_rect(&mut loaded.memory, bitmap + 28, 50, 100, 58, 183).unwrap();
    loaded.cpu.gpr[3] = back;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    for point in [(275, 150), (210, 150)] {
        assert!(ppc_quickdraw_write_raw_pixel(
            &mut loaded.memory, front_buffer, point, 0x7b,
        ));
    }
    loaded.cpu.gpr[3] = bitmap;
    loaded.cpu.gpr[4] = back + 2;
    loaded.cpu.gpr[5] = bitmap + 20;
    loaded.cpu.gpr[6] = bitmap + 28;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CopyBits);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front_buffer, (275, 150)),
        Some(0x7b),
        "CopyBits painted a back window through the front window"
    );
    assert_ne!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front_buffer, (210, 150)),
        Some(0x7b),
        "CopyBits must still update the unobscured back window"
    );
}

#[test]
fn copy_bits_restores_front_window_pixels_its_destination_covers() {
    // The same copy with the back port's visRgn reaching into the front
    // window, so only the saved front-window pixels keep it intact. The
    // copy's dstRect and the port clip are local and must be moved to global
    // coordinates to find them.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let back = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 100, 260, 300),
        0,
        true,
        u32::MAX,
    );
    let _front = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (120, 250, 280, 450),
        0,
        true,
        u32::MAX,
    );
    let front_buffer = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let bitmap = PPC_DATA_BASE + 0x2000;
    let pixels = bitmap + 64;
    loaded.memory.add_region(bitmap, vec![0; 128]);
    loaded.memory.write_u32_be(bitmap, pixels).unwrap();
    loaded.memory.write_u16_be(bitmap + 4, 8).unwrap();
    ppc_write_rect(&mut loaded.memory, bitmap + 6, 0, 0, 8, 64).unwrap();
    ppc_write_rect(&mut loaded.memory, bitmap + 20, 0, 0, 8, 64).unwrap();
    ppc_write_rect(&mut loaded.memory, bitmap + 28, 50, 100, 58, 183).unwrap();
    loaded.cpu.gpr[3] = back;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    let vis_rgn = loaded
        .memory
        .read_u32_be(back + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    // Port-local (40, 100)-(60, 190): global (140, 200)-(160, 290), over
    // both checked pixels and into the front window.
    ppc_set_rect_rgn(&mut loaded.memory, vis_rgn, 100, 40, 190, 60).unwrap();
    for point in [(275, 150), (210, 150)] {
        assert!(ppc_quickdraw_write_raw_pixel(
            &mut loaded.memory,
            front_buffer,
            point,
            0x7b,
        ));
    }
    loaded.cpu.gpr[3] = bitmap;
    loaded.cpu.gpr[4] = back + 2;
    loaded.cpu.gpr[5] = bitmap + 20;
    loaded.cpu.gpr[6] = bitmap + 28;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CopyBits);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front_buffer, (275, 150)),
        Some(0x7b),
        "CopyBits painted a back window through the front window"
    );
    assert_ne!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front_buffer, (210, 150)),
        Some(0x7b),
        "CopyBits must still update the unobscured back window"
    );
}

#[test]
fn copy_bits_occlusion_save_covers_only_the_destination_rectangle() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let back = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 100, 260, 300),
        0,
        true,
        u32::MAX,
    );
    let _front = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (120, 250, 280, 450),
        0,
        true,
        u32::MAX,
    );
    // A second front window over the first: the overlap is saved once.
    let _frontmost = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (140, 240, 200, 330),
        0,
        true,
        u32::MAX,
    );
    let save = |loaded: &mut PpcLoadedApp, limit| {
        ppc_front_window_occlusion_pixels_within(
            &mut loaded.memory,
            &loaded.gworlds,
            &loaded.window_list,
            back,
            limit,
            |_, rect| Some(rect),
        )
    };
    let whole = save(&mut loaded, None).expect("the windows overlap");
    let mut points = whole
        .pixels
        .iter()
        .map(|&(x, y, _)| (x, y))
        .collect::<Vec<_>>();
    let count = points.len();
    points.sort_unstable();
    points.dedup();
    assert_eq!(points.len(), count, "each covered pixel is saved once");
    let limit = (150, 240, 152, 260);
    let within = save(&mut loaded, Some(limit)).expect("the limit meets the overlap");
    assert!(!within.pixels.is_empty());
    assert!(within.pixels.len() < whole.pixels.len());
    assert!(within.pixels.iter().all(|&(x, y, _)| {
        (i32::from(limit.0)..i32::from(limit.2)).contains(&y)
            && (i32::from(limit.1)..i32::from(limit.3)).contains(&x)
    }));
    assert!(
        whole
            .pixels
            .iter()
            .filter(|&&(x, y, _)| (150..152).contains(&y) && (240..260).contains(&x))
            .count()
            == within.pixels.len(),
        "the limited save keeps every overlap pixel inside the limit"
    );
    assert!(
        save(&mut loaded, Some((150, 110, 160, 200))).is_none(),
        "a destination clear of every front window saves nothing"
    );
}

#[test]
fn ppc_direct_chrome_redraw_does_not_paint_back_window_through_front_content() {
    // ClipAbove removes every front structure region before the Window
    // Manager asks a rear WDEF to draw. Macintosh Toolbox Essentials
    // (1992), pp. 4-106 and 4-118--4-119.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let back = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 100, 260, 300),
        0,
        true,
        u32::MAX,
    );
    let _front = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (120, 250, 280, 450),
        0,
        true,
        u32::MAX,
    );
    let front_buffer =
        ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let protected = (300, 150);
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front_buffer,
        protected,
        0x7b,
    ));

    ppc_draw_existing_window_frame(
        &mut loaded.memory,
        &loaded.gworlds,
        &loaded.window_list,
        back,
        false,
    );

    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front_buffer, protected),
        Some(0x7b),
        "back-window chrome must be clipped by the front window's content",
    );
}

#[test]
fn hle_import_runner_new_cwindow_draws_rdocproc_close_box() {
    // SCS Mines creates its board with NewCWindow(procID 16 rDocProc,
    // goAwayFlag true); the close box must draw just like the 68K frame.
    for depth in [8, 16] {
        let pef = synthetic_pef_with_import(b"NewCWindow");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[4] = depth;
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = 1;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);
        let front = ppc_live_front_buffer_for_gworld(
            &mut loaded.memory,
            &loaded.gworlds,
            PPC_MAIN_GWORLD,
        )
        .unwrap();

        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0; 32]);
        ppc_write_rect(&mut loaded.memory, scratch, 100, 100, 200, 300).unwrap();
        ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"SCS Mines");
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::NewCWindow;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = scratch + 8;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = 16;
        loaded.cpu.gpr[8] = u32::MAX;
        loaded.cpu.gpr[9] = 1;
        loaded.cpu.gpr[10] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        let window = loaded.cpu.gpr[3];
        let surface =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, window).unwrap();
        let black =
            ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK)
                .unwrap();
        let white =
            ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_WHITE)
                .unwrap();
        // Close box outline (top/left edges and inset shadow edges); its interior
        // (12,-10) is cleared of title stripes.
        for point in [(8, -15), (18, -15), (8, -5), (17, -6)] {
            assert_eq!(
                ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point(point)),
                Some(black),
                "{depth}bpp rDocProc close box outline missing at {point:?}",
            );
        }
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point((12, -11))),
            Some(white),
            "{depth}bpp rDocProc close box interior kept title stripes",
        );
    }
}

#[test]
fn hle_import_runner_new_cwindow_clips_title_to_offscreen_title_bar() {
    // Return of the Incredible Machine: Contraptions hides the menu bar and
    // moves its documentProc window's content to (0,0), so the title bar
    // lies above the screen. Its title must not spill into the content.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = 1;
    loaded.cpu.gpr[6] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);
    loaded.memory.write_u16_be(PPC_MBAR_HEIGHT_ADDR, 0).unwrap();
    let front =
        ppc_live_front_buffer_for_gworld(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
            .unwrap();

    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, scratch, 60, 40, 260, 340).unwrap();
    ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Contraptions Demo");
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::NewCWindow;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    let window = loaded.cpu.gpr[3];
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveWindow);
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, window).unwrap();
    let black =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK).unwrap();
    for v in 1..16 {
        for h in 1..299 {
            assert_ne!(
                ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point((h, v))),
                Some(black),
                "title glyph spilled into window content at ({h}, {v})",
            );
        }
    }
}

#[test]
fn hle_import_runner_new_cwindow_draws_document_frame_at_supported_depths() {
    for depth in [1, 2, 4, 8, 16] {
        let pef = synthetic_pef_with_import(b"NewCWindow");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[4] = depth;
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = u32::from(depth != 1);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

        let front = ppc_live_front_buffer_for_gworld(
            &mut loaded.memory,
            &loaded.gworlds,
            PPC_MAIN_GWORLD,
        )
        .unwrap();
        let framebuffer_len = front.row_bytes * front.height;
        let pattern = (0..usize::try_from(framebuffer_len).unwrap())
            .map(|index| (index as u8).wrapping_mul(37).wrapping_add(depth as u8) ^ 0xa9)
            .collect::<Vec<_>>();
        loaded
            .memory
            .write_bytes(front.base_addr, &pattern)
            .unwrap();
        let outside = (98, 81);
        let outside_before =
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, outside).unwrap();

        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0; 32]);
        ppc_write_rect(&mut loaded.memory, scratch, 100, 100, 200, 300).unwrap();
        ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Document");
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::NewCWindow;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = scratch + 8;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = u32::MAX;
        loaded.cpu.gpr[9] = 1;
        loaded.cpu.gpr[10] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        let window = loaded.cpu.gpr[3];
        let surface =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, window).unwrap();
        let black =
            ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK)
                .unwrap();
        let white =
            ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_WHITE)
                .unwrap();
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point((-1, -18)),),
            Some(black),
            "{depth}bpp document top frame did not draw",
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point((30, -18)),),
            Some(white),
            "{depth}bpp title bar did not draw",
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point((30, -17)),),
            Some(black),
            "{depth}bpp active title stripes did not draw",
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point((8, -15)),),
            Some(black),
            "{depth}bpp close box did not draw",
        );
        let title_ink = (-12..-4)
            .flat_map(|v| (100..200).map(move |h| (h, v)))
            .filter(|&point| {
                ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point(point))
                    == Some(black)
            })
            .count();
        assert!(title_ink > 0, "{depth}bpp title text did not draw");
        assert_eq!(
            loaded.memory.read_u8(window + PPC_CWINDOW_HILITED_OFFSET),
            Some(1),
            "{depth}bpp front window was not activated",
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, outside),
            Some(outside_before),
            "{depth}bpp frame changed a pixel outside the structure region",
        );

        let frame_before_title =
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len)
                .unwrap();
        ppc_write_pstring_bytes(&mut loaded.memory, scratch + 20, b"X");
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = scratch + 20;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowTitle),
        );
        let frame_after_title =
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len)
                .unwrap();
        assert_ne!(
            frame_after_title, frame_before_title,
            "{depth}bpp SetWTitle did not redraw visible chrome",
        );
        let title_handle = loaded
            .memory
            .read_u32_be(window + PPC_CWINDOW_TITLE_HANDLE_OFFSET)
            .unwrap();
        let title_ptr = loaded.memory.read_u32_be(title_handle).unwrap();
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, title_ptr),
            Some(b"X".to_vec()),
        );

        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = 0;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::HighlightWindow),
        );
        assert_eq!(
            loaded.memory.read_u8(window + PPC_CWINDOW_HILITED_OFFSET),
            Some(0),
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point((30, -17)),),
            Some(white),
            "{depth}bpp inactive title retained stripes",
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point((8, -15)),),
            Some(white),
            "{depth}bpp inactive title retained its close box",
        );

        loaded.cpu.gpr[4] = 1;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::HighlightWindow),
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point((30, -17)),),
            Some(black),
            "{depth}bpp reactivated title did not restore stripes",
        );

        loaded.cpu.gpr[3] = window;
        if depth == 16 {
            assert!(ppc_quickdraw_write_raw_pixel(
                &mut loaded.memory,
                front,
                (150, 150),
                0x1234,
            ));
        }
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HideWindow);
        if depth == 16 {
            assert_ne!(
                ppc_quickdraw_read_pixel(&mut loaded.memory, front, (150, 150)),
                Some(0x1234),
                "HideWindow left the hidden window's content on screen",
            );
        }
        let hidden_frame =
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len)
                .unwrap();
        ppc_write_pstring_bytes(&mut loaded.memory, scratch + 20, b"Hidden");
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = scratch + 20;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowTitle),
        );
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(hidden_frame.clone()),
            "{depth}bpp SetWTitle repainted a hidden window",
        );
        loaded.cpu.gpr[3] = window;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::ShowWindow);
        assert_ne!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(hidden_frame),
            "{depth}bpp ShowWindow did not paint the deferred title",
        );

        ppc_write_rect(&mut loaded.memory, scratch, 250, 350, 350, 550).unwrap();
        ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Second");
        loaded.imports[0].symbol_name = "NewCWindow".to_string();
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = scratch + 8;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = u32::MAX;
        loaded.cpu.gpr[9] = 1;
        loaded.cpu.gpr[10] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
        let second = loaded.cpu.gpr[3];
        let second_surface =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, second).unwrap();
        assert_eq!(
            loaded.memory.read_u8(window + PPC_CWINDOW_HILITED_OFFSET),
            Some(0),
            "{depth}bpp previous front window stayed active",
        );
        assert_eq!(
            loaded.memory.read_u8(second + PPC_CWINDOW_HILITED_OFFSET),
            Some(1),
            "{depth}bpp new front window was not activated",
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point((30, -17)),),
            Some(white),
            "{depth}bpp previous title was not visibly deactivated",
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(
                &mut loaded.memory,
                front,
                second_surface.local_point((30, -17)),
            ),
            Some(black),
            "{depth}bpp new title was not visibly activated",
        );

        loaded.cpu.gpr[3] = window;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SelectWindow);
        assert_eq!(
            loaded.memory.read_u8(window + PPC_CWINDOW_HILITED_OFFSET),
            Some(1),
        );
        assert_eq!(
            loaded.memory.read_u8(second + PPC_CWINDOW_HILITED_OFFSET),
            Some(0),
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, surface.local_point((30, -17)),),
            Some(black),
            "{depth}bpp selected title was not visibly activated",
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(
                &mut loaded.memory,
                front,
                second_surface.local_point((30, -17)),
            ),
            Some(white),
            "{depth}bpp prior title was not visibly deactivated by SelectWindow",
        );
    }
}

#[test]
fn hle_import_runner_kiosk_suppresses_document_chrome_but_keeps_dialog_frames() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = 1;
    loaded.cpu.gpr[6] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);
    loaded.toolbox_startup.host_menu_bar_hidden = true;

    let front =
        ppc_live_front_buffer_for_gworld(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
            .unwrap();
    let framebuffer_len = front.row_bytes * front.height;
    let pattern = (0..usize::try_from(framebuffer_len).unwrap())
        .map(|index| (index as u8).wrapping_mul(37).wrapping_add(8) ^ 0xa9)
        .collect::<Vec<_>>();
    loaded
        .memory
        .write_bytes(front.base_addr, &pattern)
        .unwrap();

    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, scratch, 100, 100, 200, 300).unwrap();
    ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Game Window");
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0;

    let document_frame_point = (82, 99);
    let document_frame_before =
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, document_frame_point);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    let document = loaded.cpu.gpr[3];

    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, document_frame_point),
        document_frame_before,
    );
    assert_eq!(
        loaded.memory.read_u8(document + PPC_CWINDOW_HILITED_OFFSET),
        Some(1),
    );

    ppc_write_rect(&mut loaded.memory, scratch, 300, 300, 400, 500).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 1;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    let dialog_frame_point = (299, 300);
    let dialog_frame_before =
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, dialog_frame_point);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);

    assert_ne!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, dialog_frame_point),
        dialog_frame_before,
    );
}

#[test]
fn ppc_paint_behind_hidden_menu_uses_classic_desktop_pattern() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.toolbox_startup.host_menu_bar_hidden = true;
    let front = ppc_live_front_buffer_for_gworld(
        &mut loaded.memory,
        &loaded.gworlds,
        PPC_MAIN_GWORLD,
    )
    .unwrap();
    ppc_write_rgn_bbox(
        &mut loaded.memory,
        PPC_GRAY_RGN_HANDLE,
        0,
        0,
        40,
        40,
    )
    .unwrap();
    let mut heap_cursor = loaded.heap_cursor();
    let heap_limit = loaded.heap_limit();
    let mut last_mem_error = loaded.last_mem_error();
    let mut handles = Vec::new();
    ppc_paint_behind(
        None,
        &loaded.window_list,
        &mut loaded.memory,
        &loaded.gworlds,
        0,
        PPC_GRAY_RGN_HANDLE,
        true,
        &mut heap_cursor,
        heap_limit,
        &mut last_mem_error,
        &mut handles,
    );
    let black = ppc_physical_screen_color_pixel(
        front,
        ppc_standard_desktop_color(&loaded.gworlds, 0, 0),
        &loaded.screen_clut,
    )
    .unwrap();
    let white = ppc_physical_screen_color_pixel(
        front,
        ppc_standard_desktop_color(&loaded.gworlds, 1, 0),
        &loaded.screen_clut,
    )
    .unwrap();
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 0)),
        Some(black),
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 0)),
        Some(white),
        "host menu suppression must not turn PaintBehind's desktop solid black",
    );
}

#[test]
fn ppc_window_removal_exposure_uses_pattern_when_host_hides_menu_bar() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let front = ppc_live_front_buffer_for_gworld(
        &mut loaded.memory,
        &loaded.gworlds,
        PPC_MAIN_GWORLD,
    )
    .unwrap();
    let mut event_queue = VecDeque::new();

    ppc_restore_window_removal_exposure(
        &mut loaded.memory,
        &loaded.gworlds,
        &loaded.window_list,
        None,
        Some((0, 0, 2, 2)),
        true,
        &mut event_queue,
        0,
        PpcInputSnapshot::default(),
        None,
    );

    let black = ppc_physical_screen_color_pixel(
        front,
        ppc_standard_desktop_color(&loaded.gworlds, 0, 0),
        &loaded.screen_clut,
    )
    .unwrap();
    let white = ppc_physical_screen_color_pixel(
        front,
        ppc_standard_desktop_color(&loaded.gworlds, 1, 0),
        &loaded.screen_clut,
    )
    .unwrap();
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 0)),
        Some(black),
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 0)),
        Some(white),
        "moving or closing a window must restore GrayRgn even when its menu bar is hidden",
    );
}

#[test]
fn ppc_window_geometry_exposure_preserves_newly_covered_pixels() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, scratch, 20, 20, 80, 80).unwrap();
    ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Window");
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    assert_ne!(loaded.cpu.gpr[3], 0);

    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (40, 40),
        17,
    ));
    let mut event_queue = VecDeque::new();
    ppc_restore_window_removal_exposure(
        &mut loaded.memory,
        &loaded.gworlds,
        &loaded.window_list,
        None,
        Some((0, 0, 100, 100)),
        true,
        &mut event_queue,
        0,
        PpcInputSnapshot::default(),
        None,
    );

    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (40, 40)),
        Some(17),
    );
    let desktop = ppc_physical_screen_color_pixel(
        front,
        ppc_standard_desktop_color(&loaded.gworlds, 0, 0),
        &loaded.screen_clut,
    )
    .unwrap();
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 0)),
        Some(desktop),
    );
}

#[test]
fn ppc_window_frame_only_exposure_posts_no_update_event() {
    // The Incredible Machine 3: shrinking Playfield uncovered only the edge
    // of the Goal window's title bar; the update event that followed made
    // the app repaint Goal and lose its white text box. PaintBehind adds
    // only exposed content to updateRgn, so a frame-only exposure is silent.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, scratch, 60, 20, 120, 80).unwrap();
    ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Goal");
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    let window = loaded.cpu.gpr[3];
    assert_ne!(window, 0);

    // Exposed band ends inside the title bar, above content top 60.
    let mut event_queue = VecDeque::new();
    ppc_restore_window_removal_exposure(
        &mut loaded.memory,
        &loaded.gworlds,
        &loaded.window_list,
        None,
        Some((0, 0, 50, 200)),
        true,
        &mut event_queue,
        0,
        PpcInputSnapshot::default(),
        None,
    );
    assert!(
        event_queue.is_empty(),
        "frame-only exposure must not post an updateEvt"
    );

    // Uncovering content still posts one.
    ppc_restore_window_removal_exposure(
        &mut loaded.memory,
        &loaded.gworlds,
        &loaded.window_list,
        None,
        Some((0, 0, 70, 200)),
        true,
        &mut event_queue,
        0,
        PpcInputSnapshot::default(),
        None,
    );
    assert_eq!(event_queue.len(), 1);
}

/// Creates a visible `proc_id` window at (20,20)-(80,80), marks its content
/// pixel (40,40) with index 17 and repaints the area a removed window
/// exposed over it. Returns the content pixel afterwards.
fn content_pixel_after_removal_exposure(proc_id: u32) -> Option<u16> {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, scratch, 20, 20, 80, 80).unwrap();
    ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Panel");
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = proc_id;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    assert_ne!(loaded.cpu.gpr[3], 0);

    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (40, 40),
        17,
    ));
    let mut event_queue = VecDeque::new();
    ppc_restore_window_removal_exposure(
        &mut loaded.memory,
        &loaded.gworlds,
        &loaded.window_list,
        Some(&[]),
        Some((30, 30, 60, 60)),
        true,
        &mut event_queue,
        0,
        PpcInputSnapshot::default(),
        None,
    );
    ppc_quickdraw_read_pixel(&mut loaded.memory, front, (40, 40))
}

#[test]
fn ppc_window_removal_exposure_erases_exposed_content_of_system_windows() {
    // Macintosh Toolbox Essentials (1992), p. 4-115: PaintBehind calls
    // PaintOne for the windows behind a removed window, erasing their newly
    // exposed content with the content color (white without a WCTab).
    // Bubbles hides its New Game dialog over its floating side panel
    // (kWindowFloatGrowProc, 1987); the panel kept the dialog's pixels.
    let white = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)));
    assert_eq!(content_pixel_after_removal_exposure(0), white);
    assert_eq!(content_pixel_after_removal_exposure(1987), white);
    // An application WDEF computes its own content region; leave it alone.
    assert_eq!(content_pixel_after_removal_exposure(2048), Some(17));
}

/// Creates a visible noGrowDocProc window at (20,20)-(80,80) in 200 bytes
/// of caller-owned storage whose bytes past the 156-byte CWindowRecord hold
/// a handle to a black WCTab, marks content pixel (40,40) with index 17 and
/// returns the loaded app, window and WCTab handle.
fn caller_storage_window_with_black_wctab_tail() -> (PpcLoadedApp, u32, u32) {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    let storage = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(storage, vec![0; 200]);
    let table = [
        0, 0, 0, 1, // seed
        0, 0, // flags
        0, 0, // one entry
        0, 0, // wContentColor
        0, 0, 0, 0, 0, 0, // black
    ];
    let table_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &table,
    );
    loaded.memory.write_u32_be(storage + 164, table_handle).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch, 20, 20, 80, 80).unwrap();
    ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Board");
    loaded.cpu.gpr[3] = storage;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 4;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    let window = loaded.cpu.gpr[3];
    assert_eq!(window, storage);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (40, 40),
        17,
    ));
    (loaded, window, table_handle)
}

fn content_pixel_after_caller_storage_exposure(loaded: &mut PpcLoadedApp) -> Option<u16> {
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let mut event_queue = VecDeque::new();
    ppc_restore_window_removal_exposure(
        &mut loaded.memory,
        &loaded.gworlds,
        &loaded.window_list,
        Some(&[]),
        Some((30, 30, 60, 60)),
        true,
        &mut event_queue,
        0,
        PpcInputSnapshot::default(),
        None,
    );
    ppc_quickdraw_read_pixel(&mut loaded.memory, front, (40, 40))
}

#[test]
fn ppc_window_removal_exposure_ignores_caller_storage_past_the_window_record() {
    // A CWindowRecord is 156 bytes (Inside Macintosh Volume V, p. V-200);
    // its WCTab lives in the AuxWinRec list, not in the record. Super
    // Othello passes its own window storage to GetNewCWindow and keeps
    // other data after it, which read as a black WCTab: the area its
    // disposed "Enter code" dialog exposed was erased black, not white.
    let (mut loaded, _, _) = caller_storage_window_with_black_wctab_tail();
    let white = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)));
    assert_eq!(content_pixel_after_caller_storage_exposure(&mut loaded), white);
}

#[test]
fn ppc_set_win_color_keeps_caller_window_storage_and_erases_with_its_wctab() {
    let (mut loaded, window, table_handle) = caller_storage_window_with_black_wctab_tail();
    loaded.memory.write_u32_be(window + 164, 0xA5A5_A5A5).unwrap();
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = table_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetWinColor);
    assert_eq!(loaded.memory.read_u32_be(window + 164), Some(0xA5A5_A5A5));
    let black = Some(u16::from(ppc_rgb_color_to_8bpp_index(PpcRgbColor {
        red: 0,
        green: 0,
        blue: 0,
    })));
    assert_eq!(content_pixel_after_caller_storage_exposure(&mut loaded), black);
}

#[test]
fn hle_import_runner_track_go_away_retains_restores_and_uses_release_point() {
    for depth in [1, 2, 4, 8, 16] {
        let pef = synthetic_pef_with_import(b"NewCWindow");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[4] = depth;
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = u32::from(depth != 1);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);

        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0; 32]);
        ppc_write_rect(&mut loaded.memory, scratch, 100, 100, 200, 300).unwrap();
        ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Document");
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = scratch + 8;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = u32::MAX;
        loaded.cpu.gpr[9] = 1;
        loaded.cpu.gpr[10] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
        let window = loaded.cpu.gpr[3];
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        let framebuffer_len = front.row_bytes * front.height;
        let baseline =
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len)
                .unwrap();

        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LegacyWindow(
            PpcLegacyWindowOperation::TrackGoAway,
        );
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = (90u32 << 16) | 108;
        let original_sp = loaded.cpu.gpr[1];
        let original_start = loaded.cpu.gpr[4];
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 90,
            mouse_h: 108,
            ..PpcInputSnapshot::default()
        });

        let probe = loaded.run_with_hle_imports(64);

        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(loaded.cpu.pc, loaded.import_trap_base);
        assert_eq!(loaded.cpu.gpr[1], original_sp);
        assert_eq!(loaded.cpu.gpr[3], window);
        assert_eq!(loaded.cpu.gpr[4], original_start);
        assert!(loaded.toolbox_startup.go_away_tracking.is_some());
        assert_ne!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(baseline.clone()),
            "{depth}bpp close-box feedback did not draw",
        );

        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 120,
            mouse_h: 140,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(baseline.clone()),
            "{depth}bpp moving outside did not restore the close box",
        );

        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 90,
            mouse_h: 108,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        loaded.event_queue.push_back(PpcQueuedEvent {
            what: 2,
            message: 0,
            when: 0,
            where_v: 90,
            where_h: 108,
            modifiers: 0,
        });
        // The pointer moved outside between mouse-up and the next guest slice.
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: false,
            mouse_v: 120,
            mouse_h: 140,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.cpu.gpr[3], 1, "{depth}bpp inside release");
        assert!(loaded.toolbox_startup.go_away_tracking.is_none());
        assert!(!loaded.event_queue.iter().any(|event| event.what == 2));
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(baseline.clone()),
            "{depth}bpp accepted tracking did not restore pixels",
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = original_start;
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 90,
            mouse_h: 108,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: false,
            mouse_v: 120,
            mouse_h: 140,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.cpu.gpr[3], 0, "{depth}bpp outside release");
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(baseline.clone()),
            "{depth}bpp cancelled tracking did not restore pixels",
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = (120u32 << 16) | 140;
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 90,
            mouse_h: 108,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.cpu.gpr[3], 0, "{depth}bpp invalid start");
        assert!(loaded.toolbox_startup.go_away_tracking.is_none());
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(baseline.clone()),
            "{depth}bpp invalid start changed pixels",
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = original_start;
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 90,
            mouse_h: 108,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert!(loaded
            .memory
            .write_u8(window + PPC_CWINDOW_VISIBLE_OFFSET, 0)
            .is_some());
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.cpu.gpr[3], 0, "{depth}bpp hidden cancellation");
        assert!(loaded.toolbox_startup.go_away_tracking.is_none());
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(baseline),
            "{depth}bpp hidden cancellation did not restore pixels",
        );
    }
}

#[test]
fn hle_import_runner_drag_window_retains_outline_and_moves_on_valid_release() {
    for depth in [1, 2, 4, 8, 16] {
        let pef = synthetic_pef_with_import(b"NewCWindow");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[4] = depth;
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = u32::from(depth != 1);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);

        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0; 40]);
        ppc_write_rect(&mut loaded.memory, scratch, 100, 100, 200, 300).unwrap();
        ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Document");
        ppc_write_rect(&mut loaded.memory, scratch + 24, 20, 0, 480, 640).unwrap();
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = scratch + 8;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = u32::MAX;
        loaded.cpu.gpr[9] = 1;
        loaded.cpu.gpr[10] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
        let window = loaded.cpu.gpr[3];
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        let framebuffer_len = front.row_bytes * front.height;
        let pattern = (0..framebuffer_len)
            .map(|index| (index as u8).wrapping_mul(37).wrapping_add(depth as u8))
            .collect::<Vec<_>>();
        loaded
            .memory
            .write_bytes(front.base_addr, &pattern)
            .unwrap();
        let baseline =
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len)
                .unwrap();

        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LegacyWindow(
            PpcLegacyWindowOperation::DragWindow,
        );
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = (90u32 << 16) | 150;
        loaded.cpu.gpr[5] = scratch + 24;
        let original_sp = loaded.cpu.gpr[1];
        let original_args = [loaded.cpu.gpr[3], loaded.cpu.gpr[4], loaded.cpu.gpr[5]];
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 90,
            mouse_h: 150,
            ..PpcInputSnapshot::default()
        });

        let probe = loaded.run_with_hle_imports(64);

        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(loaded.cpu.pc, loaded.import_trap_base);
        assert_eq!(loaded.cpu.gpr[1], original_sp);
        assert_eq!(
            [loaded.cpu.gpr[3], loaded.cpu.gpr[4], loaded.cpu.gpr[5]],
            original_args,
        );
        assert!(loaded.toolbox_startup.drag_window_tracking.is_some());
        assert_ne!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(baseline.clone()),
            "{depth}bpp initial drag outline did not draw",
        );

        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 120,
            mouse_h: 180,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(
            loaded
                .toolbox_startup
                .drag_window_tracking
                .as_ref()
                .unwrap()
                .outline,
            (111, 129, 232, 332),
        );
        loaded.event_queue.push_back(PpcQueuedEvent {
            what: 2,
            message: 0,
            when: 0,
            where_v: 130,
            where_h: 190,
            modifiers: 0,
        });
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: false,
            mouse_v: 130,
            mouse_h: 190,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert!(loaded.toolbox_startup.drag_window_tracking.is_none());
        assert!(!loaded.event_queue.iter().any(|event| event.what == 2));
        assert_eq!(
            ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, window),
            Some((140, 140, 240, 340)),
            "{depth}bpp valid release did not apply the final delta",
        );
        assert_eq!(*loaded.current_gworld, window);
        let moved_frame =
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len)
                .unwrap();
        assert_ne!(
            moved_frame, baseline,
            "{depth}bpp accepted drag did not repaint the moved window",
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = (130u32 << 16) | 190;
        loaded.cpu.gpr[5] = scratch + 24;
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 150,
            mouse_h: 210,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: false,
            mouse_v: 10,
            mouse_h: 10,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(
            ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, window),
            Some((140, 140, 240, 340)),
            "{depth}bpp out-of-bounds release moved the window",
        );
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(moved_frame.clone()),
            "{depth}bpp cancelled drag did not restore the framebuffer",
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = (130u32 << 16) | 190;
        loaded.cpu.gpr[5] = scratch + 24;
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 130,
            mouse_h: 190,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert!(loaded
            .memory
            .write_u8(window + PPC_CWINDOW_VISIBLE_OFFSET, 0)
            .is_some());
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert!(loaded.toolbox_startup.drag_window_tracking.is_none());
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(moved_frame),
            "{depth}bpp hidden cancellation did not restore the framebuffer",
        );
    }
}

#[test]
fn draw_grow_icon_has_an_application_definition_draw_the_size_box() {
    // DrawGrowIcon asks the window's definition to draw the size box with
    // wDrawGIcon (Macintosh Toolbox Essentials (1992), pp. 4-86 and 4-123).
    use window_definition::WDRAW_GICON;
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window = new_logging_wdef_window(&mut loaded, (60, 60, 100, 160));
    let before = logging_wdef_call_count(&mut loaded);

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DrawGrowIcon;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = window;
    let probe = loaded.run_with_hle_imports(512);

    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(
        logging_wdef_calls(&mut loaded, before),
        vec![(WDRAW_GICON as u32, 0)]
    );
}

#[test]
fn hle_import_runner_grow_window_retains_clamps_and_uses_release_size() {
    for depth in [1, 2, 4, 8, 16] {
        let pef = synthetic_pef_with_import(b"NewCWindow");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[4] = depth;
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = u32::from(depth != 1);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);

        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0; 40]);
        ppc_write_rect(&mut loaded.memory, scratch, 100, 100, 200, 300).unwrap();
        ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Document");
        ppc_write_rect(&mut loaded.memory, scratch + 24, 50, 80, 180, 260).unwrap();
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = scratch + 8;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = u32::MAX;
        loaded.cpu.gpr[9] = 1;
        loaded.cpu.gpr[10] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
        let window = loaded.cpu.gpr[3];
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        let framebuffer_len = front.row_bytes * front.height;
        let pattern = (0..framebuffer_len)
            .map(|index| (index as u8).wrapping_mul(29).wrapping_add(depth as u8))
            .collect::<Vec<_>>();
        loaded
            .memory
            .write_bytes(front.base_addr, &pattern)
            .unwrap();
        let baseline =
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len)
                .unwrap();

        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LegacyWindow(
            PpcLegacyWindowOperation::GrowWindow,
        );
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        // Retain the event point even when the live cursor has moved.
        loaded.cpu.gpr[4] = (195u32 << 16) | 290;
        loaded.cpu.gpr[5] = scratch + 24;
        let original_sp = loaded.cpu.gpr[1];
        let original_args = [loaded.cpu.gpr[3], loaded.cpu.gpr[4], loaded.cpu.gpr[5]];
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 200,
            mouse_h: 300,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(loaded.cpu.gpr[1], original_sp);
        assert_eq!(
            [loaded.cpu.gpr[3], loaded.cpu.gpr[4], loaded.cpu.gpr[5]],
            original_args,
        );

        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 350,
            mouse_h: 500,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(
            loaded
                .toolbox_startup
                .grow_window_tracking
                .as_ref()
                .unwrap()
                .outline,
            (81, 99, 282, 362),
            "{depth}bpp held size did not clamp to maximums",
        );
        loaded.event_queue.push_back(PpcQueuedEvent {
            what: 2,
            message: 0,
            when: 0,
            where_v: 250,
            where_h: 380,
            modifiers: 0,
        });
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: false,
            // The pointer moved again before GrowWindow resumed.
            mouse_v: 195,
            mouse_h: 290,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.cpu.gpr[3], (155u32 << 16) | 260);
        assert!(loaded.toolbox_startup.grow_window_tracking.is_none());
        assert!(!loaded.event_queue.iter().any(|event| event.what == 2));
        assert_eq!(
            ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, window),
            Some((100, 100, 200, 300)),
            "{depth}bpp GrowWindow resized instead of returning a proposal",
        );
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(baseline.clone()),
            "{depth}bpp accepted grow did not restore the framebuffer",
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        // Retain the event point even when the live cursor has moved.
        loaded.cpu.gpr[4] = (195u32 << 16) | 290;
        loaded.cpu.gpr[5] = scratch + 24;
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 220,
            mouse_h: 320,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: false,
            mouse_v: 195,
            mouse_h: 290,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.cpu.gpr[3], 0, "{depth}bpp unchanged size sentinel");
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, framebuffer_len),
            Some(baseline),
            "{depth}bpp unchanged grow did not restore the framebuffer",
        );
    }
}

#[test]
fn new_cwindow_manager_regions_follow_move_and_size() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, scratch, 20, 10, 260, 330).unwrap();
    ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Document");
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    let window = loaded.cpu.gpr[3];
    let structure_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_STRUCTURE_RGN_OFFSET)
        .unwrap();
    let content_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_CONTENT_RGN_OFFSET)
        .unwrap();

    let mut move_cpu = loaded.cpu.clone();
    move_cpu.gpr[3] = window;
    move_cpu.gpr[4] = 30;
    move_cpu.gpr[5] = 40;
    assert_eq!(
        ppc_move_window(
            &move_cpu,
            &loaded.window_list,
            &mut loaded.memory,
            &mut loaded.gworlds
        ),
        Some(())
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, content_rgn),
        Some((40, 30, 280, 350))
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, structure_rgn),
        Some((21, 29, 282, 352))
    );

    let mut size_cpu = loaded.cpu.clone();
    size_cpu.gpr[3] = window;
    size_cpu.gpr[4] = 200;
    size_cpu.gpr[5] = 100;
    assert_eq!(
        ppc_size_window(
            &size_cpu,
            &loaded.window_list,
            &mut loaded.memory,
            &mut loaded.gworlds
        ),
        Some(())
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, content_rgn),
        Some((40, 30, 140, 230))
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, structure_rgn),
        Some((21, 29, 142, 232))
    );
}

#[test]
fn hidden_ppc_geometry_changes_do_not_repaint_visible_pixels() {
    let pef = synthetic_pef_with_import(b"MoveWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let visible = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 100, 260, 300),
        0,
        true,
        u32::MAX,
    );
    let hidden = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (120, 120, 220, 220),
        0,
        false,
        u32::MAX,
    );
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (160, 160), PPC_RGB_BLACK);
    let before = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (160, 160));
    loaded.set_event_queue(std::iter::empty());

    loaded.cpu.gpr[3] = hidden;
    loaded.cpu.gpr[4] = 140;
    loaded.cpu.gpr[5] = 140;
    loaded.cpu.gpr[6] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SizeWindow);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (160, 160)),
        before,
        "resizing a hidden window must not erase a visible window's content",
    );
    assert!(loaded.event_queue().is_empty());

    loaded.cpu.gpr[3] = hidden;
    loaded.cpu.gpr[4] = 300;
    loaded.cpu.gpr[5] = 300;
    loaded.cpu.gpr[6] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveWindow);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (160, 160)),
        before,
        "moving a hidden window must not erase a visible window's content",
    );
    assert!(loaded.event_queue().is_empty());
    assert_eq!(ppc_front_visible_process_window(&mut loaded.memory, &loaded.window_list), Some(visible));
}

#[test]
fn moving_window_with_guest_modified_port_rect_preserves_backing_dimensions() {
    let pef = synthetic_pef_with_import(b"MoveWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let window = create_test_cwindow(
        &mut loaded, bounds_ptr, (40, 30, 520, 670), 0, false, u32::MAX,
    );
    let pixmap_handle = loaded.memory.read_u32_be(window + 2).unwrap();
    let pixmap = loaded.memory.read_u32_be(pixmap_handle).unwrap();
    let before_pixel_bounds = ppc_read_rect(&mut loaded.memory, pixmap + 6).unwrap();
    // portRect is guest-writable and need not describe the allocated PixMap.
    ppc_write_rect(&mut loaded.memory, window + 16, 0, 0, 1600, 1800).unwrap();
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = 100;
    loaded.cpu.gpr[5] = 80;
    loaded.cpu.gpr[6] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveWindow);
    assert_eq!(ppc_read_rect(&mut loaded.memory, window + 16), Some((0, 0, 1600, 1800)));
    let record = loaded.gworlds.iter().find(|record| record.port == window).unwrap();
    assert_eq!((record.width, record.height), (640, 480));
    let after = ppc_read_rect(&mut loaded.memory, pixmap + 6).unwrap();
    assert_eq!(after.2 - after.0, before_pixel_bounds.2 - before_pixel_bounds.0);
    assert_eq!(after.3 - after.1, before_pixel_bounds.3 - before_pixel_bounds.1);
    assert_eq!((after.0, after.1), (-80, -100));
}

#[test]
fn disposing_hidden_ppc_window_does_not_repaint_exposed_pixels() {
    let pef = synthetic_pef_with_import(b"DisposeWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let visible = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 100, 260, 300),
        0,
        true,
        u32::MAX,
    );
    let hidden = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (120, 120, 220, 220),
        0,
        false,
        u32::MAX,
    );
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (160, 160), PPC_RGB_BLACK);
    let before = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (160, 160));
    loaded.set_event_queue([
        PpcQueuedEvent { what: 6, message: hidden, when: 0, where_v: 0, where_h: 0, modifiers: 0 },
        PpcQueuedEvent { what: 8, message: hidden, when: 0, where_v: 0, where_h: 0, modifiers: 0 },
        PpcQueuedEvent { what: 8, message: visible, when: 0, where_v: 0, where_h: 0, modifiers: 1 },
        PpcQueuedEvent { what: 3, message: hidden, when: 0, where_v: 0, where_h: 0, modifiers: 0 },
    ]);

    loaded.memory.write_u32_be(0x0A64, visible).unwrap();
    loaded.memory.write_u32_be(0x0A68, hidden).unwrap();
    loaded.cpu.gpr[3] = hidden;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DisposeWindow),
    );

    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (160, 160)),
        before,
        "disposing a hidden window must not repaint its former structure",
    );
    assert!(!loaded
        .event_queue()
        .iter()
        .any(|event| matches!(event.what, 6 | 8) && event.message == hidden));
    assert!(loaded.event_queue().iter().any(|event| event.what == 8 && event.message == visible));
    assert!(loaded.event_queue().iter().any(|event| event.what == 3 && event.message == hidden));
    assert!(!loaded.window_list.contains(&hidden));
    assert_eq!(loaded.memory.read_u32_be(0x0A64), Some(visible));
    assert_eq!(loaded.memory.read_u32_be(0x0A68), Some(0));
}

#[test]
fn ppc_move_window_front_true_reorders_and_activates_window() {
    let pef = synthetic_pef_with_import(b"MoveWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let back = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 100, 260, 300),
        0,
        true,
        u32::MAX,
    );
    let front = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (120, 120, 280, 320),
        0,
        true,
        u32::MAX,
    );
    loaded.set_event_queue(std::iter::empty());
    assert_eq!(loaded.window_list.first(), Some(front));

    loaded.cpu.gpr[3] = back;
    loaded.cpu.gpr[4] = 100;
    loaded.cpu.gpr[5] = 100;
    loaded.cpu.gpr[6] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveWindow);

    assert_eq!(loaded.window_list.first(), Some(back));
    assert_eq!(
        ppc_front_visible_process_window(&mut loaded.memory, &loaded.window_list),
        Some(back)
    );
    assert_eq!(*loaded.current_gworld, back);
    assert_eq!(
        loaded.memory.read_u8(back + PPC_CWINDOW_HILITED_OFFSET),
        Some(1)
    );
    assert_eq!(
        loaded.memory.read_u8(front + PPC_CWINDOW_HILITED_OFFSET),
        Some(0)
    );
    assert_eq!(
        ppc_find_window_at_point(
            &mut loaded.memory,
            &loaded.gworlds,
            &loaded.window_list,
            180,
            180,
            20,
        ),
        (3, back),
        "front=true must update hit testing as well as the list",
    );
}

#[test]
fn track_box_waits_for_release_and_uses_queued_point() {
    for (part, release_h, live_h, expected) in [(7, 200, 290, 0), (8, 290, 200, 1)] {
        let pef = synthetic_pef_with_import(b"TrackBox");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0; 32]);
        let window = create_test_cwindow(
            &mut loaded,
            scratch,
            (100, 100, 240, 300),
            8,
            true,
            u32::MAX,
        );
        loaded.set_event_queue(std::iter::empty());
        loaded.imports[0].dispatcher_target =
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::TrackBox);
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = (90 << 16) | 290;
        loaded.cpu.gpr[5] = part;
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 90,
            mouse_h: 290,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));

        loaded.event_queue.push_back(PpcQueuedEvent {
            what: 2,
            message: 0,
            when: 0,
            where_v: 90,
            where_h: release_h,
            modifiers: 0,
        });
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_v: 90,
            mouse_h: live_h,
            ..PpcInputSnapshot::default()
        });
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.cpu.gpr[3], expected);
        assert!(loaded.event_queue.is_empty());
    }
}

#[test]
fn ppc_zoom_window_recalculates_visibility_and_queues_redraw() {
    let pef = synthetic_pef_with_import(b"ZoomWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let window = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 100, 240, 300),
        8,
        true,
        u32::MAX,
    );
    let vis_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    let old_vis = ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn).unwrap();
    let update_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    ppc_set_empty_rgn(&mut loaded.memory, update_rgn);
    loaded.set_event_queue(std::iter::empty());

    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ZoomWindow),
    );

    assert_eq!(
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, window),
        Some((20, 0, ppc_main_screen_height() as i16, ppc_main_screen_width() as i16)),
    );
    assert_ne!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some(old_vis),
        "ZoomWindow must recalculate the visible region",
    );
    let update = ppc_read_rgn_bbox(&mut loaded.memory, update_rgn).unwrap();
    assert!(update.0 < update.2 && update.1 < update.3);
    assert!(loaded
        .event_queue()
        .iter()
        .any(|event| event.what == 6 && event.message == window));
    assert_eq!(*loaded.current_gworld, window);
}

#[test]
fn ppc_zoom_front_promotion_preserves_promoted_window_pixels() {
    let pef = synthetic_pef_with_import(b"ZoomWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let _formerly_front = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 100, 260, 300),
        1,
        true,
        u32::MAX,
    );
    let _middle = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (120, 120, 280, 320),
        1,
        true,
        0,
    );
    let promoted = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (150, 150, 300, 350),
        1,
        true,
        0,
    );
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let black = ppc_physical_screen_color_pixel(front, PPC_RGB_BLACK, &loaded.screen_clut)
        .unwrap();
    // The promoted dialog's top structure edge lies inside both older
    // windows' content rectangles. A back-to-front repaint must leave
    // this edge owned by the promoted window.
    let promoted_edge = (200, 142);
    loaded.set_event_queue(std::iter::empty());
    loaded.cpu.gpr[3] = promoted;
    loaded.cpu.gpr[4] = 4;
    loaded.cpu.gpr[5] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ZoomWindow),
    );

    assert_eq!(loaded.window_list.first(), Some(promoted));
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, promoted_edge),
        Some(black),
        "front-promoted ZoomWindow frame must remain above older overlapping windows",
    );
}

#[test]
fn hle_import_runner_set_win_color_applies_content_color_and_queues_update() {
    let pef = synthetic_pef_with_import(b"SetWinColor");
    let mut loaded = load_pef_application(&pef).unwrap();
    let table = [
        0, 0, 0, 1, // reserved seed
        0, 0, // reserved flags
        0, 0, // one entry
        0, 0, // wContentColor
        0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc,
    ];
    let table_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &table,
    );
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = table_handle;
    loaded
        .memory
        .write_u8(PPC_MAIN_GWORLD + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded.memory.write_u16_be(PPC_MAIN_SCREEN_BASE, 0).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.window_list.window_color_table(PPC_MAIN_GWORLD),
        Some(table_handle)
    );
    assert_eq!(
        loaded.quickdraw_back_color,
        PpcRgbColor {
            red: 0x1234,
            green: 0x5678,
            blue: 0x9abc,
        }
    );
    let surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
            .unwrap();
    let expected = ppc_quickdraw_surface_color_pixel(
        &mut loaded.memory,
        surface,
        loaded.quickdraw_back_color,
    )
    .unwrap();
    match surface.front_buffer.depth {
        8 => assert_eq!(
            loaded.memory.read_u8(PPC_MAIN_SCREEN_BASE),
            Some(expected as u8)
        ),
        16 => assert_eq!(
            loaded.memory.read_u16_be(PPC_MAIN_SCREEN_BASE),
            Some(expected)
        ),
        depth => panic!("unexpected synthetic screen depth {depth}"),
    }
    assert!(loaded
        .event_queue
        .iter()
        .any(|event| event.what == 6 && event.message == PPC_MAIN_GWORLD));
}

#[test]
fn hle_import_runner_new_cwindow_draws_dbox_structure_region() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 100, 100, 200, 300).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 1;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let window = loaded.cpu.gpr[3];
    let surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, window).unwrap();
    let black =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK).unwrap();
    let white =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_WHITE).unwrap();
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (92, 92)),
        Some(black)
    );
    assert_ne!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (94, 94)),
        Some(black)
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (95, 95)),
        Some(black)
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (150, 150)),
        Some(white)
    );
}

#[test]
fn hle_import_runner_updates_guest_window_visibility() {
    let window = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_import(b"HideWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded
        .memory
        .add_region(window, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    loaded
        .memory
        .write_u8(window + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u8(window + PPC_CWINDOW_HILITED_OFFSET, 1)
        .unwrap();
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = window);
    loaded.cpu.gpr[3] = window;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u8(window + PPC_CWINDOW_VISIBLE_OFFSET),
        Some(0)
    );
    assert_eq!(
        loaded.memory.read_u8(window + PPC_CWINDOW_HILITED_OFFSET),
        Some(0)
    );
    assert_eq!(*loaded.current_gworld, window);

    let pef = synthetic_pef_with_import(b"ShowHide");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded
        .memory
        .add_region(window, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = 1;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u8(window + PPC_CWINDOW_VISIBLE_OFFSET),
        Some(1)
    );
}

#[test]
fn hle_import_runner_new_cwindow_uses_current_screen_depth() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut depth_cpu = loaded.cpu.clone();
    depth_cpu.gpr[3] = PPC_MAIN_GDEVICE;
    depth_cpu.gpr[4] = 8;
    let mut last_mem_error = PPC_NO_ERR;
    assert_eq!(
        with_test_display_cluts!(loaded, |screen_clut, color_manager_clut| ppc_set_depth(
            &depth_cpu,
            None,
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            &mut last_mem_error,
            test_handles!(loaded),
            &mut loaded.gworlds,
            &mut loaded.toolbox_startup,
            screen_clut,
            color_manager_clut,
        )),
        PPC_NO_ERR
    );

    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 240, 320).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    let window = loaded.cpu.gpr[3];
    let record = loaded
        .gworlds
        .iter()
        .find(|record| record.port == window)
        .unwrap();
    assert_eq!(record.depth, 8);
    assert_eq!(record.base_addr, PPC_MAIN_SCREEN_BASE);
    assert_eq!(record.row_bytes, ppc_main_screen_width() + 16);
    assert_eq!(loaded.memory.read_u16_be(record.pixmap + 32), Some(8));
}

#[test]
fn hle_import_runner_handles_new_cwindow_caller_storage() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let bounds_ptr = scratch;
    let storage_ptr = scratch + 0x100;
    loaded.memory.add_region(scratch, vec![0; 32]);
    loaded
        .memory
        .add_region(storage_ptr, vec![0xaa; PPC_CGRAF_PORT_SIZE as usize]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 20, 10, 260, 330).unwrap();
    let heap_cursor = loaded.heap_cursor();
    let required = ppc_heap_allocation_sequence_size(&[
        PPC_PIXMAP_SIZE,
        4,
        4,
        10,
        4,
        10,
        4,
        10,
        4,
        10,
        4,
        10,
        4,
        4,
        4,
        1,
        4,
        16,
    ])
    .unwrap();
    loaded.cpu.gpr[3] = storage_ptr;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 2;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0x1234_5678;
    let gworld_count = loaded.gworlds.len();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], storage_ptr);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    assert_eq!(*loaded.current_gworld, storage_ptr);
    assert_eq!(*loaded.current_gdevice, PPC_MAIN_GDEVICE);
    assert_eq!(loaded.heap_cursor(), heap_cursor + required);
    assert_eq!(loaded.gworlds.len(), gworld_count + 1);
    let record = loaded
        .gworlds
        .iter()
        .find(|record| record.port == storage_ptr)
        .unwrap();
    assert_eq!(record.width, 320);
    assert_eq!(record.height, 240);
    assert_eq!(loaded.memory.read_u16_be(storage_ptr), Some(0));
    assert_eq!(
        loaded.memory.read_u32_be(storage_ptr + 2),
        Some(record.pixmap_handle)
    );
    assert_eq!(
        loaded.memory.read_u32_be(storage_ptr + 152),
        Some(0x1234_5678)
    );
}

#[test]
fn new_cwindow_leaves_bytes_after_caller_cwindow_record_untouched() {
    // Super Othello passes a 156-byte CWindowRecord to GetNewCWindow; the
    // WIND title scratch that followed it was zeroed by a DialogRecord-sized
    // clear, so the window lost its "Super Othello" title.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let bounds_ptr = scratch;
    let storage_ptr = scratch + 0x100;
    loaded.memory.add_region(scratch, vec![0; 32]);
    loaded
        .memory
        .add_region(storage_ptr, vec![0xaa; PPC_CGRAF_PORT_SIZE as usize]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 60, 40, 260, 340).unwrap();
    loaded.cpu.gpr[3] = storage_ptr;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 4;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0x1234_5678;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], storage_ptr);
    assert_eq!(
        loaded.memory.read_u32_be(storage_ptr + 152),
        Some(0x1234_5678)
    );
    let trailing: Vec<u8> = (PPC_CWINDOW_RECORD_SIZE..PPC_CGRAF_PORT_SIZE)
        .map(|offset| loaded.memory.read_u8(storage_ptr + offset).unwrap())
        .collect();
    assert_eq!(
        trailing,
        vec![0xaa; (PPC_CGRAF_PORT_SIZE - PPC_CWINDOW_RECORD_SIZE) as usize],
        "NewCWindow wrote past the caller's CWindowRecord",
    );
}

#[test]
fn get_new_cwindow_installs_the_matching_wctb_as_the_window_color_table() {
    // Chaos Overlords' WIND 128 has a wctb 128 whose content color is
    // black; its 800x600 window must erase black, not the default white.
    let pef = synthetic_pef_with_import(b"GetNewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let storage_ptr = PPC_DATA_BASE + 0x1000;
    loaded
        .memory
        .add_region(storage_ptr, vec![0; PPC_CWINDOW_RECORD_SIZE as usize]);
    let wind = test_wind_resource((40, 40, 240, 340), 2, true, false, 0, b"Chaos");
    let wctb = [
        0, 0, 0, 0, // seed
        0, 0, // flags
        0, 0, // one entry
        0, 0, // wContentColor
        0, 0, 0, 0, 0, 0, // black
    ];
    let current_resource_refnum = *loaded.process_file_system.current_resource_file;
    for (res_type, data) in [(*b"WIND", wind), (*b"wctb", wctb.to_vec())] {
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: current_resource_refnum,
            path: "Test App".to_string(),
            res_type: u32::from_be_bytes(res_type),
            res_id: 128,
            name: Vec::new(),
            data: data.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
    }
    loaded.cpu.gpr[3] = 128;
    loaded.cpu.gpr[4] = storage_ptr;
    loaded.cpu.gpr[5] = u32::MAX;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], storage_ptr);
    let table = loaded.window_list.window_color_table(storage_ptr).unwrap();
    assert_eq!(
        ppc_window_content_color(&mut loaded.memory, table),
        Some(PPC_RGB_BLACK)
    );
    let back: Vec<u16> = (0..3)
        .map(|i| {
            loaded
                .memory
                .read_u16_be(storage_ptr + PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET + i * 2)
                .unwrap()
        })
        .collect();
    assert_eq!(back, vec![0, 0, 0]);
    let content_rgn = loaded
        .memory
        .read_u32_be(storage_ptr + PPC_CWINDOW_CONTENT_RGN_OFFSET)
        .unwrap();
    let (top, left, _, _) = ppc_read_rgn_bbox(&mut loaded.memory, content_rgn).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let black = ppc_physical_screen_color_pixel(front, PPC_RGB_BLACK, &loaded.screen_clut);
    assert_eq!(
        ppc_quickdraw_read_pixel(
            &mut loaded.memory,
            front,
            (i32::from(left) + 10, i32::from(top) + 10),
        ),
        black,
    );
}

#[test]
fn get_new_cwindow_applies_wind_positioning_word() {
    let pef = synthetic_pef_with_import(b"GetNewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let storage_ptr = PPC_DATA_BASE + 0x1000;
    loaded
        .memory
        .add_region(storage_ptr, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    let mut wind =
        test_wind_resource((46, 56, 466, 576), 4, false, false, 0, b"Super Othello");
    // "Super Othello" is 13 bytes, so the title already ends word-aligned.
    assert_eq!(wind.len() % 2, 0);
    wind.extend_from_slice(&0x280Au16.to_be_bytes());
    assert_eq!(ppc_wind_position_word(&wind), 0x280A);
    let current_resource_refnum = *loaded.process_file_system.current_resource_file;
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: current_resource_refnum,
        path: "Test App".to_string(),
        res_type: u32::from_be_bytes(*b"WIND"),
        res_id: 200,
        name: Vec::new(),
        data: wind.into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    });
    loaded.cpu.gpr[3] = 200;
    loaded.cpu.gpr[4] = storage_ptr;
    loaded.cpu.gpr[5] = u32::MAX;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], storage_ptr);
    let content_rgn = loaded
        .memory
        .read_u32_be(storage_ptr + PPC_CWINDOW_CONTENT_RGN_OFFSET)
        .unwrap();
    let (top, left, bottom, right) =
        ppc_read_rgn_bbox(&mut loaded.memory, content_rgn).unwrap();
    assert_eq!((bottom - top, right - left), (420, 520));
    // kWindowCenterMainScreen centres the structure (frame and shadow
    // included) horizontally.
    let structure = ppc_window_structure_bounds(4, (top, left, bottom, right));
    let screen_width = ppc_main_screen_width() as i16;
    assert!((structure.1 - (screen_width - structure.3)).abs() <= 1);
    assert_ne!((top, left), (46, 56));
    let title_handle = loaded
        .memory
        .read_u32_be(storage_ptr + PPC_CWINDOW_TITLE_HANDLE_OFFSET)
        .unwrap();
    let title = loaded.memory.read_u32_be(title_handle).unwrap();
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, title),
        Some(b"Super Othello".to_vec())
    );
}

#[test]
fn hle_import_runner_handles_get_new_cwindow() {
    let pef = synthetic_pef_with_import(b"GetNewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let storage_ptr = PPC_DATA_BASE + 0x1000;
    loaded
        .memory
        .add_region(storage_ptr, vec![0xaa; PPC_CGRAF_PORT_SIZE as usize]);
    let current_resource_refnum = *loaded.process_file_system.current_resource_file;
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: current_resource_refnum,
        path: "Test App".to_string(),
        res_type: u32::from_be_bytes(*b"WIND"),
        res_id: 1000,
        name: Vec::new(),
        data: test_wind_resource((40, 50, 240, 350), 0, false, true, 0x1234_5678, b"Document").into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    });
    loaded.cpu.gpr[3] = 1000;
    loaded.cpu.gpr[4] = storage_ptr;
    loaded.cpu.gpr[5] = u32::MAX;
    let gworld_count = loaded.gworlds.len();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], storage_ptr);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    assert_eq!(*loaded.current_gworld, PPC_MAIN_GWORLD);
    assert_eq!(*loaded.current_gdevice, PPC_MAIN_GDEVICE);
    assert_eq!(loaded.gworlds.len(), gworld_count + 1);
    let record = loaded
        .gworlds
        .iter()
        .find(|record| record.port == storage_ptr)
        .unwrap();
    assert_eq!(record.width, 300);
    assert_eq!(record.height, 200);
    assert_eq!(record.depth, PPC_MAIN_PIXEL_DEPTH);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, storage_ptr + 16),
        Some((0, 0, 200, 300))
    );
    assert_eq!(
        loaded
            .memory
            .read_u8(storage_ptr + PPC_CWINDOW_VISIBLE_OFFSET),
        Some(0)
    );
    assert_eq!(
        loaded
            .memory
            .read_u8(storage_ptr + PPC_CWINDOW_GO_AWAY_OFFSET),
        Some(1)
    );
    assert_eq!(
        loaded
            .memory
            .read_u32_be(storage_ptr + PPC_CGRAF_PORT_WINDOW_REF_CON_OFFSET),
        Some(0x1234_5678)
    );
    let title_handle = loaded
        .memory
        .read_u32_be(storage_ptr + PPC_CWINDOW_TITLE_HANDLE_OFFSET)
        .unwrap();
    let title = loaded.memory.read_u32_be(title_handle).unwrap();
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, title),
        Some(b"Document".to_vec())
    );
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

    let update_rgn = loaded
        .memory
        .read_u32_be(storage_ptr + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((0, 0, 0, 0))
    );
    loaded.cpu.gpr[3] = storage_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ShowWindow);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((40, 50, 240, 350))
    );
    let surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, storage_ptr).unwrap();
    let black =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK).unwrap();
    assert_eq!(
        loaded
            .memory
            .read_u8(storage_ptr + PPC_CWINDOW_VISIBLE_OFFSET),
        Some(1)
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(
            &mut loaded.memory,
            surface.front_buffer,
            surface.local_point((-1, -18)),
        ),
        Some(black),
        "ShowWindow did not draw the hidden WIND document frame",
    );
}

#[test]
fn get_new_cwindow_uses_a_loaded_template_the_application_edited() {
    let pef = synthetic_pef_with_import(b"GetNewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let storage_ptr = PPC_DATA_BASE + 0x1000;
    loaded
        .memory
        .add_region(storage_ptr, vec![0xaa; PPC_CGRAF_PORT_SIZE as usize]);
    let file_template = test_wind_resource((48, 16, 528, 656), 4, false, false, 0, b"Atlas");
    // The application loaded the 'WIND' with GetResource and sized its
    // bounds to the screen before calling GetNewCWindow.
    let handle = PPC_DATA_BASE + 0x2000;
    let master = handle + 0x10;
    let mut edited = file_template.clone();
    edited[..8].copy_from_slice(&[0, 0, 0, 0, 0x01, 0xe0, 0x02, 0x80]);
    loaded.memory.add_region(handle, vec![0; 0x100]);
    loaded.memory.write_u32_be(handle, master).unwrap();
    loaded.memory.write_bytes(master, &edited).unwrap();
    let current_resource_refnum = *loaded.process_file_system.current_resource_file;
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: current_resource_refnum,
        path: "Test App".to_string(),
        res_type: u32::from_be_bytes(*b"WIND"),
        res_id: 1999,
        name: Vec::new(),
        data: file_template.into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle,
    });
    loaded.cpu.gpr[3] = 1999;
    loaded.cpu.gpr[4] = storage_ptr;
    loaded.cpu.gpr[5] = u32::MAX;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], storage_ptr);
    let record = loaded
        .gworlds
        .iter()
        .find(|record| record.port == storage_ptr)
        .unwrap();
    assert_eq!((record.width, record.height), (640, 480));
    assert_eq!(
        ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, storage_ptr),
        Some((0, 0, 480, 640))
    );
}

#[test]
fn hle_import_runner_get_new_cwindow_rejects_missing_and_malformed_wind_atomically() {
    let pef = synthetic_pef_with_import(b"GetNewCWindow");
    for (label, resource, expected_error) in [
        ("missing", None, PPC_RES_NOT_FOUND_ERR),
        (
            "truncated title",
            Some({
                let mut wind = test_wind_resource(
                    (40, 50, 240, 350),
                    0,
                    true,
                    true,
                    0x1234_5678,
                    b"Document",
                );
                wind.truncate(21);
                wind
            }),
            PPC_PARAM_ERR,
        ),
    ] {
        let mut loaded = load_pef_application(&pef).unwrap();
        let storage_ptr = PPC_DATA_BASE + 0x1000;
        let storage = vec![0xa5; PPC_CGRAF_PORT_SIZE as usize];
        loaded.memory.add_region(storage_ptr, storage.clone());
        if let Some(data) = resource {
            let current_resource_refnum = *loaded.process_file_system.current_resource_file;
            loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: "Test App".to_string(),
                res_type: u32::from_be_bytes(*b"WIND"),
                res_id: 1000,
                name: Vec::new(),
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
        }
        loaded.cpu.gpr[3] = 1000;
        loaded.cpu.gpr[4] = storage_ptr;
        loaded.cpu.gpr[5] = u32::MAX;
        let gworlds = loaded.gworlds.clone();

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None, "{label}");
        assert_eq!(loaded.cpu.gpr[3], 0, "{label}");
        assert_eq!(loaded.test_resource_error(), expected_error, "{label}");
        assert_eq!(loaded.gworlds, gworlds, "{label}");
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, storage_ptr, PPC_CGRAF_PORT_SIZE,),
            Some(storage),
            "{label}",
        );
    }
}

#[test]
fn hle_import_runner_get_new_cwindow_associates_matching_palette() {
    let pef = synthetic_pef_with_import(b"GetNewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let storage_ptr = PPC_DATA_BASE + 0x1000;
    loaded
        .memory
        .add_region(storage_ptr, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    let current_resource_refnum = *loaded.process_file_system.current_resource_file;
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: current_resource_refnum,
        path: "Test App".to_string(),
        res_type: u32::from_be_bytes(*b"WIND"),
        res_id: 1000,
        name: Vec::new(),
        data: test_wind_resource((20, 30, 220, 330), 0, true, true, 0, b"Palette").into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    });
    let mut palette_resource = vec![0xaa; 48];
    palette_resource[..2].copy_from_slice(&2u16.to_be_bytes());
    palette_resource[16..22].copy_from_slice(&[0x11, 0x11, 0x22, 0x22, 0x33, 0x33]);
    palette_resource[22..24].copy_from_slice(&0x0002u16.to_be_bytes());
    palette_resource[24..26].copy_from_slice(&0u16.to_be_bytes());
    let current_resource_refnum = *loaded.process_file_system.current_resource_file;
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: current_resource_refnum,
        path: "Test App".to_string(),
        res_type: u32::from_be_bytes(*b"pltt"),
        res_id: 1000,
        name: Vec::new(),
        data: palette_resource.into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    });
    loaded.cpu.gpr[3] = 1000;
    loaded.cpu.gpr[4] = storage_ptr;
    loaded.cpu.gpr[5] = u32::MAX;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    let palette_handle = loaded.toolbox_startup.port_palettes.get(&storage_ptr).map(|entry| entry.0)
        .unwrap();
    assert_ne!(palette_handle, 0);
    assert_eq!(
        loaded.toolbox_startup.port_palettes.get(&storage_ptr).map(|entry| entry.1),
        Some(1)
    );
    let palette = loaded.memory.read_u32_be(palette_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(palette), Some(2));
    assert_eq!(loaded.memory.read_u16_be(palette + 2), Some(0));
    assert_eq!(loaded.memory.read_u16_be(palette + 16), Some(0x1111));
    assert_eq!(loaded.memory.read_u16_be(palette + 18), Some(0x2222));
    assert_eq!(loaded.memory.read_u16_be(palette + 20), Some(0x3333));
    assert_eq!(
        loaded.screen_clut[ppc_test_palette_cell(&loaded, palette_handle, 0)],
        [0x1111, 0x2222, 0x3333]
    );
}

#[test]
fn hle_import_runner_handles_set_w_ref_con() {
    let pef = synthetic_pef_with_import(b"SetWRefCon");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window_ptr = PPC_DATA_BASE + 0x1000;
    loaded
        .memory
        .add_region(window_ptr, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    loaded
        .memory
        .write_u32_be(window_ptr + 152, 0x1111_2222)
        .unwrap();

    loaded.cpu.gpr[3] = window_ptr;
    loaded.cpu.gpr[4] = 0x1234_5678;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u32_be(window_ptr + 152),
        Some(0x1234_5678)
    );
}

#[test]
fn hle_import_runner_handles_get_w_ref_con() {
    let pef = synthetic_pef_with_import(b"GetWRefCon");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window_ptr = PPC_DATA_BASE + 0x1000;
    loaded
        .memory
        .add_region(window_ptr, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    loaded
        .memory
        .write_u32_be(window_ptr + 152, 0x1234_5678)
        .unwrap();

    loaded.cpu.gpr[3] = window_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0x1234_5678);
}

#[test]
fn hle_import_runner_handles_size_window() {
    let pef = synthetic_pef_with_import(b"SizeWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window_ptr = PPC_DATA_BASE + 0x1000;
    let pixmap_handle = PPC_DATA_BASE + 0x1100;
    let pixmap = PPC_DATA_BASE + 0x1200;
    loaded
        .memory
        .add_region(window_ptr, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    loaded.memory.add_region(pixmap_handle, vec![0; 4]);
    loaded
        .memory
        .add_region(pixmap, vec![0; PPC_PIXMAP_SIZE as usize]);
    loaded
        .memory
        .write_u32_be(window_ptr + 2, pixmap_handle)
        .unwrap();
    loaded.memory.write_u32_be(pixmap_handle, pixmap).unwrap();
    ppc_write_rect(&mut loaded.memory, window_ptr + 16, 0, 0, 240, 320).unwrap();
    ppc_write_rect(&mut loaded.memory, pixmap + 6, -20, -10, 460, 630).unwrap();
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: window_ptr,
        pixmap_handle,
        pixmap,
        base_addr: PPC_DATA_BASE + 0x2000,
        gdevice: PPC_MAIN_GDEVICE,
        width: 320,
        height: 240,
        depth: PPC_MAIN_PIXEL_DEPTH,
        row_bytes: 1280,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded.cpu.gpr[3] = window_ptr;
    loaded.cpu.gpr[4] = 512;
    loaded.cpu.gpr[5] = 384;
    loaded.cpu.gpr[6] = 1;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, window_ptr + 16),
        Some((0, 0, 384, 512))
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, pixmap + 6),
        Some((-20, -10, 460, 630))
    );
    let record = loaded
        .gworlds
        .iter()
        .find(|record| record.port == window_ptr)
        .unwrap();
    assert_eq!(record.width, 512);
    assert_eq!(record.height, 384);
    assert_eq!(record.row_bytes, 1280);
}

#[test]
fn hle_import_runner_handles_move_window() {
    let pef = synthetic_pef_with_import(b"MoveWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window_ptr = PPC_DATA_BASE + 0x1000;
    let pixmap_handle = PPC_DATA_BASE + 0x1100;
    let pixmap = PPC_DATA_BASE + 0x1200;
    loaded
        .memory
        .add_region(window_ptr, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    loaded.memory.add_region(pixmap_handle, vec![0; 4]);
    loaded
        .memory
        .add_region(pixmap, vec![0; PPC_PIXMAP_SIZE as usize]);
    loaded
        .memory
        .write_u32_be(window_ptr + 2, pixmap_handle)
        .unwrap();
    loaded.memory.write_u32_be(pixmap_handle, pixmap).unwrap();
    ppc_write_rect(&mut loaded.memory, window_ptr + 16, 0, 0, 384, 512).unwrap();
    ppc_write_rect(&mut loaded.memory, pixmap + 6, -20, -10, 460, 630).unwrap();
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: window_ptr,
        pixmap_handle,
        pixmap,
        base_addr: PPC_DATA_BASE + 0x2000,
        gdevice: PPC_MAIN_GDEVICE,
        width: 512,
        height: 384,
        depth: PPC_MAIN_PIXEL_DEPTH,
        row_bytes: 1280,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded.cpu.gpr[3] = window_ptr;
    loaded.cpu.gpr[4] = 30;
    loaded.cpu.gpr[5] = 40;
    loaded.cpu.gpr[6] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, window_ptr + 16),
        Some((0, 0, 384, 512))
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, pixmap + 6),
        Some((-40, -30, 440, 610))
    );
    let record = loaded
        .gworlds
        .iter()
        .find(|record| record.port == window_ptr)
        .unwrap();
    assert_eq!(record.width, 512);
    assert_eq!(record.height, 384);
    assert_eq!(record.row_bytes, 1280);
}

#[test]
fn hle_import_runner_tracks_ppc_update_region_until_end_update() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, scratch, 20, 10, 260, 330).unwrap();
    ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"Document");
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    let window = loaded.cpu.gpr[3];
    let update_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    // Service the initial update for the newly visible window first.
    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::BeginUpdate);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EndUpdate);
    let rect_ptr = scratch + 16;
    ppc_write_rect(&mut loaded.memory, rect_ptr, 4, 6, 40, 50).unwrap();

    loaded.cpu.gpr[3] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvalRect);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((24, 16, 60, 60)),
        "InvalRect must publish the local rectangle as a global update region",
    );

    // BeginUpdate leaves the current port alone; the application chooses
    // where to draw. Macintosh Toolbox Essentials (1992), p. 4-129.
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = PPC_MAIN_GWORLD);
    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::BeginUpdate);
    assert_eq!(*loaded.current_gworld, PPC_MAIN_GWORLD);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EndUpdate);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((0, 0, 0, 0)),
        "EndUpdate must clear the committed update region",
    );
}

#[test]
fn inval_and_valid_rect_keep_the_update_region_in_global_coordinates() {
    // updateRgn is in global coordinates. Inside Macintosh Volume I (1985),
    // p. I-278. Imperialism reads it directly and offsets it into its
    // window's local space; a local region lost the window's bottom rows.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"InvalRect")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let window = create_test_cwindow(&mut loaded, scratch, (40, 0, 520, 640), 4, true, u32::MAX);
    let update_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((40, 0, 520, 640)),
        "a window created visible is invalidated over its global content",
    );
    ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = window);

    let rect_ptr = scratch + 16;
    ppc_write_rect(&mut loaded.memory, rect_ptr, 0, 0, 480, 640).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvalRect);
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((40, 0, 520, 640)));

    // A local rectangle after SetOrigin still maps to the same screen rows.
    ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();
    ppc_set_port_origin(&mut loaded.memory, window, 0, -360).unwrap();
    ppc_write_rect(&mut loaded.memory, rect_ptr, -360, 0, -300, 640).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvalRect);
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((40, 0, 100, 640)));

    // MoveWindow carries the pending update region with the window. Hide it
    // first so the move itself adds no newly exposed content.
    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HideWindow);
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((40, 0, 100, 640)));
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = 20;
    loaded.cpu.gpr[5] = 50;
    loaded.cpu.gpr[6] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveWindow);
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((50, 20, 110, 660)));

    // ValidRect takes local coordinates too.
    ppc_write_rect(&mut loaded.memory, rect_ptr, -360, 0, 120, 640).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ValidRect);
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((0, 0, 0, 0)));
}

#[test]
fn ppc_inval_and_valid_rect_and_rgn_apply_exact_region_ops() {
    // Inside Macintosh Volume I (1985), p. I-291 and Macintosh Toolbox
    // Essentials (1992), pp. 4-108--4-110: InvalRect/InvalRgn union the
    // local shape (offset to global coordinates) into updateRgn, and
    // ValidRect/ValidRgn subtract it from updateRgn.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"InvalRect")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let window = create_test_cwindow(&mut loaded, scratch, (40, 20, 140, 180), 0, true, u32::MAX);
    let update_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = window);

    let pt_in_update = |app: &mut PpcLoadedApp, v: i16, h: i16| -> bool {
        app.cpu.gpr[3] = ((v as u16 as u32) << 16) | (h as u16 as u32);
        app.cpu.gpr[4] = update_rgn;
        run_test_import(app, PpcImportDispatcherTarget::PtInRgn);
        app.cpu.gpr[3] != 0
    };

    // 1. Two overlapping InvalRect calls must produce a non-rectangular union,
    // not its bounding box.
    let rect_ptr = scratch + 16;
    ppc_write_rect(&mut loaded.memory, rect_ptr, 10, 10, 50, 50).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvalRect);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 30, 30, 70, 70).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvalRect);

    let union_storage = ppc_region_storage(&mut loaded.memory, update_rgn).unwrap();
    assert!(
        union_storage.len() > 10,
        "InvalRect union of two offset squares must be non-rectangular, got {union_storage:?}"
    );
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((50, 30, 110, 90)));
    assert!(pt_in_update(&mut loaded, 55, 35));
    assert!(!pt_in_update(&mut loaded, 55, 80));

    // 2. Partial ValidRect must subtract only the validated rectangle.
    ppc_write_rect(&mut loaded.memory, rect_ptr, 10, 10, 50, 50).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ValidRect);
    assert!(!pt_in_update(&mut loaded, 55, 35));
    assert!(pt_in_update(&mut loaded, 95, 80));
    assert!(!pt_in_update(&mut loaded, 80, 60));

    // 3. InvalRgn and ValidRgn must preserve non-rectangular input regions
    // without mutating the caller's region handle.
    ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewRgn);
    let rgn_a = loaded.cpu.gpr[3];
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewRgn);
    let rgn_b = loaded.cpu.gpr[3];
    ppc_write_rect(&mut loaded.memory, rect_ptr, 0, 0, 20, 20).unwrap();
    loaded.cpu.gpr[3] = rgn_a;
    loaded.cpu.gpr[4] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RectRgn);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 40, 40, 60, 60).unwrap();
    loaded.cpu.gpr[3] = rgn_b;
    loaded.cpu.gpr[4] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RectRgn);
    loaded.cpu.gpr[3] = rgn_a;
    loaded.cpu.gpr[4] = rgn_b;
    loaded.cpu.gpr[5] = rgn_a;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::UnionRgn);
    let caller_before = ppc_region_storage(&mut loaded.memory, rgn_a).unwrap();

    loaded.cpu.gpr[3] = rgn_a;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvalRgn);
    assert_eq!(
        ppc_region_storage(&mut loaded.memory, rgn_a).unwrap(),
        caller_before,
        "InvalRgn must not mutate the caller's region handle"
    );
    assert!(pt_in_update(&mut loaded, 45, 25));
    assert!(pt_in_update(&mut loaded, 85, 65));
    assert!(!pt_in_update(&mut loaded, 65, 45));

    // ValidRgn removes only rgn_b (the bottom-right square), leaving the top-left square.
    loaded.cpu.gpr[3] = rgn_b;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ValidRgn);
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((40, 20, 60, 40)));

    // 4. InvalRect with coordinates extending past portRect preserves the
    // translated local rectangle in updateRgn (BeginUpdate clips to visRgn).
    ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();
    ppc_write_rect(&mut loaded.memory, rect_ptr, -6, -8, 12, 14).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvalRect);
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((34, 12, 52, 34)));
}

#[test]
fn hle_import_runner_check_update_reports_first_dirty_window() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CheckUpdate")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 48]);
    let window = create_test_cwindow(&mut loaded, scratch, (20, 10, 260, 330), 0, true, u32::MAX);
    let update = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, update, 2, 3, 40, 50).unwrap();
    loaded.cpu.gpr[3] = scratch + 16;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::CheckUpdate),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u16_be(scratch + 16), Some(6));
    assert_eq!(loaded.memory.read_u32_be(scratch + 18), Some(window));
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update), Some((2, 3, 40, 50)));

    ppc_set_empty_rgn(&mut loaded.memory, update).unwrap();
    loaded.cpu.gpr[3] = scratch + 16;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::CheckUpdate),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn hle_import_runner_handles_select_window() {
    let pef = synthetic_pef_with_import(b"SelectWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window_ptr = PPC_DATA_BASE + 0x1000;
    let gdevice = PPC_DATA_BASE + 0x2000;
    loaded
        .memory
        .add_region(window_ptr, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    loaded
        .memory
        .write_u8(window_ptr + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: window_ptr,
        pixmap_handle: PPC_DATA_BASE + 0x1100,
        pixmap: PPC_DATA_BASE + 0x1200,
        base_addr: PPC_DATA_BASE + 0x3000,
        gdevice,
        width: 320,
        height: 240,
        depth: PPC_MAIN_PIXEL_DEPTH,
        row_bytes: 640,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = PPC_MAIN_GWORLD);
    loaded
        .current_gdevice
        .with_mut(|current_gdevice| *current_gdevice = PPC_MAIN_GDEVICE);
    loaded.cpu.gpr[3] = window_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(*loaded.current_gworld, PPC_MAIN_GWORLD);
    assert_eq!(*loaded.current_gdevice, PPC_MAIN_GDEVICE);
    assert_eq!(
        ppc_front_visible_window(&mut loaded.memory, &loaded.gworlds, &loaded.window_list),
        Some(window_ptr)
    );
    assert_eq!(
        loaded
            .memory
            .read_u8(window_ptr + PPC_CWINDOW_HILITED_OFFSET),
        Some(1)
    );
}

#[test]
fn closing_a_window_sends_its_application_definition_wdispose_first() {
    // CloseWindow and DisposeWindow send the definition wDispose while the
    // window record is still whole, so it can release its private data
    // (Macintosh Toolbox Essentials (1992), p. 4-123; System 7 WindowMgr.a
    // CloseWindow), then close the window.
    use window_definition::WDISPOSE;
    for target in [
        PpcImportDispatcherTarget::CloseWindow,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DisposeWindow),
    ] {
        let pef = synthetic_pef_with_import(b"NewCWindow");
        let mut loaded = load_pef_application(&pef).unwrap();
        let window = new_logging_wdef_window(&mut loaded, (60, 60, 100, 160));
        let mut last_mem_error = loaded.last_mem_error();
        let control = with_test_controls!(loaded, |controls| ppc_new_control_record_values(
            None, &mut loaded.memory, test_heap_cursor!(loaded), test_heap_limit!(loaded),
            &mut last_mem_error, test_handles!(loaded), controls, window, (0, 0, 20, 20),
            b"", true, 0, 0, 1, 0, 0,
        ));
        assert_ne!(control, 0);
        assert_eq!(loaded.memory.read_u32_be(window + PPC_CWINDOW_CONTROL_LIST_OFFSET), Some(control));
        assert!(ppc_window_is_visible(&mut loaded.memory, window));
        let before = logging_wdef_call_count(&mut loaded);

        loaded.imports[0].dispatcher_target = target;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        let probe = loaded.run_with_hle_imports(512);

        assert!(matches!(probe.result, PpcRunResult::Halted { .. }), "{target:?}");
        assert_eq!(
            logging_wdef_calls(&mut loaded, before),
            vec![(WDISPOSE as u32, 0)],
            "{target:?}"
        );
        assert_eq!(loaded.memory.read_u32_be(LOGGING_WDEF_LOG + 4), Some(0), "visible at wDispose");
        assert_eq!(loaded.memory.read_u32_be(LOGGING_WDEF_LOG + 8), Some(0), "control list at wDispose");
        assert!(
            !loaded.window_list.windows().contains(&window),
            "{target:?} still closes the window"
        );
    }
}

#[test]
fn hle_import_runner_handles_close_window() {
    let pef = synthetic_pef_with_import(b"CloseWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let underlying_window = PPC_DATA_BASE + 0x0800;
    let window_ptr = PPC_DATA_BASE + 0x1000;
    let gdevice = PPC_DATA_BASE + 0x2000;
    loaded
        .memory
        .add_region(underlying_window, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    loaded
        .memory
        .add_region(window_ptr, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    loaded
        .memory
        .write_u8(underlying_window + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u8(window_ptr + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: underlying_window,
        pixmap_handle: PPC_DATA_BASE + 0x0900,
        pixmap: PPC_DATA_BASE + 0x0a00,
        base_addr: PPC_DATA_BASE + 0x4000,
        gdevice,
        width: 320,
        height: 240,
        depth: PPC_MAIN_PIXEL_DEPTH,
        row_bytes: 640,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: window_ptr,
        pixmap_handle: PPC_DATA_BASE + 0x1100,
        pixmap: PPC_DATA_BASE + 0x1200,
        base_addr: PPC_DATA_BASE + 0x3000,
        gdevice,
        width: 320,
        height: 240,
        depth: PPC_MAIN_PIXEL_DEPTH,
        row_bytes: 640,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded.window_list.extend([window_ptr, underlying_window]);
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = window_ptr);
    loaded
        .current_gdevice
        .with_mut(|current_gdevice| *current_gdevice = gdevice);
    loaded.cpu.gpr[3] = window_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert!(loaded
        .gworlds
        .iter()
        .any(|record| record.port == PPC_MAIN_GWORLD));
    assert!(loaded
        .gworlds
        .iter()
        .any(|record| record.port == PPC_DSP_BACK_GWORLD));
    assert!(!loaded
        .gworlds
        .iter()
        .any(|record| record.port == window_ptr));
    assert_eq!(*loaded.current_gworld, underlying_window);
    assert_eq!(*loaded.current_gdevice, gdevice);
    assert!(loaded
        .event_queue()
        .iter()
        .any(|event| event.what == 6 && event.message == underlying_window));
}

#[test]
fn dispose_window_frees_the_definition_handle_the_window_manager_allocated() {
    // windowDefProc holds a handle to the window's definition (Macintosh
    // Toolbox Essentials (1992), p. 4-120); an application may store its own
    // there. DisposeWindow frees the stand-in definition the Window Manager
    // allocated for a standard window, and no handle the application owns,
    // even one holding the same bytes.
    let def_proc_offset = crate::window_manager::WINDOW_DEF_PROC_HANDLE_OFFSET;
    let pef = synthetic_pef_with_import(b"DisposeWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let live = |loaded: &PpcLoadedApp, handle: u32| {
        loaded.handles().iter().any(|record| record.handle == handle)
    };
    let standard = create_test_cwindow(&mut loaded, bounds_ptr, (40, 40, 140, 240), 0, true, u32::MAX);
    let shim = loaded.memory.read_u32_be(standard + def_proc_offset).unwrap();
    assert!(live(&loaded, shim));
    let shim_data = loaded.memory.read_u32_be(shim).unwrap();
    let shim_bytes: Vec<u8> = (0..10)
        .map(|index| loaded.memory.read_u8(shim_data + index).unwrap())
        .collect();
    // An application handle with the same bytes as the Window Manager's.
    let mut look_alike = || {
        loaded.cpu.gpr[3] = shim_bytes.len() as u32;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewHandle { clear: false });
        let handle = loaded.cpu.gpr[3];
        let data = loaded.memory.read_u32_be(handle).unwrap();
        for (index, byte) in shim_bytes.iter().enumerate() {
            loaded.memory.write_u8(data + index as u32, *byte).unwrap();
        }
        handle
    };
    let replacement = look_alike();
    let installed = look_alike();
    let application = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (60, 60, 160, 260),
        128 * 16,
        false,
        u32::MAX,
    );
    for (window, handle) in [(standard, replacement), (application, installed)] {
        loaded.memory.write_u32_be(window + def_proc_offset, handle).unwrap();
        loaded.cpu.gpr[3] = window;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DisposeWindow),
        );
    }

    assert!(!live(&loaded, shim), "the Window Manager's own handle is freed");
    assert!(live(&loaded, replacement), "a replacement handle stays the application's");
    assert!(live(&loaded, installed), "an installed handle stays the application's");
}

#[test]
fn close_window_releases_its_shim_and_preserves_caller_storage() {
    for replace in [false, true] {
        let (mut loaded, window, tail) = caller_storage_window_with_black_wctab_tail();
        let field = window + crate::window_manager::WINDOW_DEF_PROC_HANDLE_OFFSET;
        let shim = loaded.memory.read_u32_be(field).unwrap();
        assert!(loaded.handles().iter().any(|record| record.handle == shim));
        let expected_field = if replace {
            loaded.cpu.gpr[3] = 10;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::NewHandle { clear: true });
            let replacement = loaded.cpu.gpr[3];
            let original_data = loaded.memory.read_u32_be(shim).unwrap();
            let replacement_data = loaded.memory.read_u32_be(replacement).unwrap();
            for offset in 0..10 {
                let byte = loaded.memory.read_u8(original_data + offset).unwrap();
                loaded.memory.write_u8(replacement_data + offset, byte).unwrap();
            }
            loaded.memory.write_u32_be(field, replacement).unwrap();
            replacement
        } else {
            0
        };
        loaded.cpu.gpr[3] = window;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::CloseWindow);
        assert!(!loaded.handles().iter().any(|record| record.handle == shim));
        assert_eq!(loaded.memory.read_u32_be(field), Some(expected_field));
        assert_eq!(loaded.memory.read_u32_be(window + 164), Some(tail));
        if replace {
            assert!(loaded.handles().iter().any(|record| record.handle == expected_field));
        }
    }
}

#[test]
fn hle_import_runner_new_cwindow_heap_full_does_not_partially_allocate() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let bounds_ptr = scratch;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 20, 10, 260, 330).unwrap();
    let heap_cursor = loaded.heap_cursor();
    let region_count = loaded.memory.region_count();
    let gworld_count = loaded.gworlds.len();
    let required = ppc_heap_allocation_sequence_size(&[
        PPC_PIXMAP_SIZE,
        4,
        PPC_CGRAF_PORT_SIZE,
        4,
        10,
        4,
        10,
        4,
        10,
    ])
    .unwrap();
    loaded.set_heap_limit(heap_cursor + required - 4);
    assert_eq!(loaded.memory.read_u8(heap_cursor), Some(0));
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 2;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0x1234_5678;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.last_mem_error(), PPC_MEM_FULL_ERR);
    assert_eq!(loaded.heap_cursor(), heap_cursor);
    assert_eq!(loaded.memory.region_count(), region_count);
    assert_eq!(loaded.memory.read_u8(heap_cursor), Some(0));
    assert_eq!(loaded.gworlds.len(), gworld_count);
    assert_eq!(*loaded.current_gworld, PPC_MAIN_GWORLD);
    assert_eq!(*loaded.current_gdevice, PPC_MAIN_GDEVICE);
}

#[test]
fn hle_import_runner_new_cwindow_param_err_does_not_partially_allocate() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let bounds_ptr = scratch;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 20, 10, 260, 330).unwrap();
    let heap_cursor = loaded.heap_cursor();
    let region_count = loaded.memory.region_count();
    let gworld_count = loaded.gworlds.len();
    assert_eq!(loaded.memory.read_u8(heap_cursor), Some(0));
    loaded.cpu.gpr[3] = 0x06ff_0000;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 2;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0x1234_5678;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.last_mem_error(), PPC_PARAM_ERR);
    assert_eq!(loaded.heap_cursor(), heap_cursor);
    assert_eq!(loaded.memory.region_count(), region_count);
    assert_eq!(loaded.memory.read_u8(heap_cursor), Some(0));
    assert_eq!(loaded.gworlds.len(), gworld_count);
    assert_eq!(*loaded.current_gworld, PPC_MAIN_GWORLD);
    assert_eq!(*loaded.current_gdevice, PPC_MAIN_GDEVICE);
}

#[test]
fn calc_vis_behind_rebuilds_visible_window_regions_below_the_menu_bar() {
    let pef = synthetic_pef_with_import(b"CalcVisBehind");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 10, 40, 110, 240).unwrap();

    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[6] = 1;
    let window = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(window, 0);

    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 0, 0, 200, 300).unwrap();
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = clobbered_rgn;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    let vis_rgn = loaded.memory.read_u32_be(window + 24).unwrap();
    assert_ne!(vis_rgn, 0);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((10, 0, 100, 200))
    );
}

#[test]
fn calc_vis_behind_reaches_a_menu_bar_strip_added_to_gray_rgn() {
    // Avernum 3 hides the menu bar by unioning its rectangle into GrayRgn,
    // calling CalcVisBehind, and only then clearing MBarHeight. The window
    // visRgn must follow GrayRgn so the game's title art covers the strip.
    let pef = synthetic_pef_with_import(b"CalcVisBehind");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, -6, -6, 606, 806).unwrap();

    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[6] = 1;
    let window = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(window, 0);

    let gray_rgn = loaded.memory.read_u32_be(PPC_GRAY_RGN_ADDR).unwrap();
    let (_, left, bottom, right) = ppc_read_rgn_bbox(&mut loaded.memory, gray_rgn).unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, gray_rgn, 0, left, bottom, right).unwrap();
    assert_eq!(loaded.memory.read_u16_be(PPC_MBAR_HEIGHT_ADDR), Some(20));

    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 0, 0, 20, 800).unwrap();
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = clobbered_rgn;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let vis_rgn = loaded.memory.read_u32_be(window + 24).unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((6, 0, 612, 812))
    );
}

#[test]
fn calc_vis_behind_preserves_front_window_occlusion_on_rear_window() {
    // Enigma 1.3 restores the menu bar with CalcVisBehind(FrontWindow(), menuBarRgn)
    // followed by PaintBehind. Recalculating the rear backdrop window's visRgn must
    // keep the front window's structure region subtracted so subsequent backdrop
    // redraws cannot paint over the front game window.
    let pef = synthetic_pef_with_import(b"CalcVisBehind");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let rear_bounds_ptr = PPC_DATA_BASE + 0x1000;
    let front_bounds_ptr = PPC_DATA_BASE + 0x1010;
    loaded.memory.add_region(rear_bounds_ptr, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, rear_bounds_ptr, 0, -5, 605, 810).unwrap();
    ppc_write_rect(&mut loaded.memory, front_bounds_ptr, 127, 147, 474, 654).unwrap();

    let mut rear_cpu = loaded.cpu.clone();
    rear_cpu.gpr[3] = 0;
    rear_cpu.gpr[4] = rear_bounds_ptr;
    rear_cpu.gpr[6] = 1;
    rear_cpu.gpr[7] = 0;
    rear_cpu.gpr[8] = u32::MAX;
    let rear = ppc_new_cwindow(
        &rear_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(rear, 0);

    let mut front_cpu = loaded.cpu.clone();
    front_cpu.gpr[3] = 0;
    front_cpu.gpr[4] = front_bounds_ptr;
    front_cpu.gpr[6] = 1;
    front_cpu.gpr[7] = 9002;
    front_cpu.gpr[8] = u32::MAX;
    let front = ppc_new_cwindow(
        &front_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(front, 0);

    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 0, 0, 20, 800).unwrap();
    loaded.cpu.gpr[3] = front;
    loaded.cpu.gpr[4] = clobbered_rgn;

    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);

    let rear_vis_rgn = loaded.memory.read_u32_be(rear + 24).unwrap();
    let rear_vis = ppc_region_storage(&mut loaded.memory, rear_vis_rgn).unwrap();
    assert!(
        rear_vis.len() > 10,
        "rear visRgn should remain non-rectangular after CalcVisBehind"
    );
    // Global (300, 300) is inside the front window -> rear-local (300, 305) must be occluded.
    assert!(!ppc_point_in_region_storage(&rear_vis, 300, 305));
    // Global (10, 100) is in the menu bar -> rear-local (10, 105) must be excluded.
    assert!(!ppc_point_in_region_storage(&rear_vis, 10, 105));
    // Global (60, 100) and (300, 50) are exposed backdrop areas -> must remain visible.
    assert!(ppc_point_in_region_storage(&rear_vis, 60, 105));
    assert!(ppc_point_in_region_storage(&rear_vis, 300, 55));
}

#[test]
fn calc_vis_preserves_front_window_occlusion_and_menu_bar_exclusion() {
    let pef = synthetic_pef_with_import(b"CalcVis");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let rear_bounds_ptr = PPC_DATA_BASE + 0x1000;
    let front_bounds_ptr = PPC_DATA_BASE + 0x1010;
    loaded.memory.add_region(rear_bounds_ptr, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, rear_bounds_ptr, 0, 0, 400, 500).unwrap();
    ppc_write_rect(&mut loaded.memory, front_bounds_ptr, 100, 120, 260, 360).unwrap();

    let mut rear_cpu = loaded.cpu.clone();
    rear_cpu.gpr[3] = 0;
    rear_cpu.gpr[4] = rear_bounds_ptr;
    rear_cpu.gpr[6] = 1;
    rear_cpu.gpr[7] = 0;
    rear_cpu.gpr[8] = u32::MAX;
    let rear = ppc_new_cwindow(
        &rear_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    let mut front_cpu = loaded.cpu.clone();
    front_cpu.gpr[3] = 0;
    front_cpu.gpr[4] = front_bounds_ptr;
    front_cpu.gpr[6] = 1;
    front_cpu.gpr[7] = 0;
    front_cpu.gpr[8] = u32::MAX;
    let _front = ppc_new_cwindow(
        &front_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );

    loaded.cpu.gpr[3] = rear;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);

    let rear_vis_rgn = loaded.memory.read_u32_be(rear + 24).unwrap();
    let rear_vis = ppc_region_storage(&mut loaded.memory, rear_vis_rgn).unwrap();
    assert!(!ppc_point_in_region_storage(&rear_vis, 180, 200));
    assert!(!ppc_point_in_region_storage(&rear_vis, 10, 50));
    assert!(ppc_point_in_region_storage(&rear_vis, 50, 50));
}

#[test]
fn union_rgn_adds_the_menu_bar_strip_to_the_system_gray_rgn() {
    // Return of the Incredible Machine: Contraptions hides the menu bar with
    // CopyRgn(GetGrayRgn(), saved); RectRgn(mBar, menu bar);
    // UnionRgn(saved, mBar, GetGrayRgn()). GrayRgn lives in fixed system
    // storage, so the union must be written in place rather than failing
    // with nilHandleErr and leaving the strip outside every window visRgn.
    let pef = synthetic_pef_with_import(b"UnionRgn");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let gray_rgn = loaded.memory.read_u32_be(PPC_GRAY_RGN_ADDR).unwrap();
    let (gray_top, gray_left, gray_bottom, gray_right) =
        ppc_read_rgn_bbox(&mut loaded.memory, gray_rgn).unwrap();
    assert_eq!(gray_top, 20);

    let saved_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(
        &mut loaded.memory,
        saved_rgn,
        gray_top,
        gray_left,
        gray_bottom,
        gray_right,
    )
    .unwrap();
    let menu_bar_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, menu_bar_rgn, 0, gray_left, 20, gray_right).unwrap();
    loaded.cpu.gpr[3] = saved_rgn;
    loaded.cpu.gpr[4] = menu_bar_rgn;
    loaded.cpu.gpr[5] = gray_rgn;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, gray_rgn),
        Some((0, gray_left, gray_bottom, gray_right))
    );
}

#[test]
fn paint_behind_nil_draws_the_classic_desktop_inside_the_clobbered_region() {
    let pef = synthetic_pef_with_import(b"PaintBehind");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 20, 0, 22, 2).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = clobbered_rgn;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 20)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(
            ppc_standard_desktop_color(&loaded.gworlds, 0, 0)
        )))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 20)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(
            ppc_standard_desktop_color(&loaded.gworlds, 1, 0)
        )))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 21)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(
            ppc_standard_desktop_color(&loaded.gworlds, 1, 0)
        )))
    );
}

#[test]
fn paint_behind_nil_preserves_pixels_covered_by_a_visible_window() {
    let pef = synthetic_pef_with_import(b"PaintBehind");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 20, 0, 100, 100).unwrap();
    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[6] = 1;
    let window = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(window, 0);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (50, 30), PPC_RGB_BLACK);
    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 20, 0, 40, 100).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = clobbered_rgn;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (50, 30)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_BLACK)))
    );
}

#[test]
fn paint_behind_nil_keeps_the_dbox_proc_outer_border_ring() {
    // Inside Macintosh Volume I (1985), p. I-273: dBoxProc's structure
    // region extends eight pixels outside the content, so a desktop repaint
    // must not erase the outer ring of its double border (Five Stones PPC).
    let pef = synthetic_pef_with_import(b"PaintBehind");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 100, 100, 200, 300).unwrap();
    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[5] = 0;
    window_cpu.gpr[6] = 1;
    window_cpu.gpr[7] = 1;
    window_cpu.gpr[8] = u32::MAX;
    let window = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(window, 0);
    assert_eq!(
        ppc_window_structure_bounds(1, (100, 100, 200, 300)),
        (92, 92, 208, 308)
    );
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let black = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_BLACK)));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (92, 150)), black);
    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 80, 80, 220, 320).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = clobbered_rgn;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    for point in [(92, 150), (150, 92), (307, 150), (150, 207)] {
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, point),
            black,
            "outer dBoxProc ring pixel {point:?}"
        );
    }
}

#[test]
fn paint_behind_erases_exposed_content_with_wctab_color_and_respects_paint_white() {
    let pef = synthetic_pef_with_import(b"PaintBehind");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 480, 640).unwrap();

    // Create a full-screen plainDBox backdrop while MBarHeight == 20, then
    // assign black wContentColor (Apple Tech Note TB05 menu-bar hide sequence).
    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[6] = 1;
    window_cpu.gpr[7] = 2;
    let backdrop = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(backdrop, 0);
    let table = [
        0, 0, 0, 1, // seed
        0, 0, // flags
        0, 0, // one entry
        0, 0, // wContentColor
        0, 0, 0, 0, 0, 0, // black
    ];
    let table_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &table,
    );
    loaded.window_list.set_window_color_table(backdrop, table_handle);

    // Hide the menu bar before calling PaintBehind (prior to CalcVisBehind)
    // and seed stale white pixels in the top strip plus a sentinel pixel below.
    loaded.memory.write_u16_be(PPC_MBAR_HEIGHT_ADDR, 0).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let white = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)));
    let black = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_BLACK)));
    let red = PpcRgbColor {
        red: 0xFFFF,
        green: 0x0000,
        blue: 0x0000,
    };
    let red_px = Some(u16::from(ppc_rgb_color_to_8bpp_index(red)));
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (10, 10), PPC_RGB_WHITE);
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (320, 10), PPC_RGB_WHITE);
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (320, 40), red);

    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 0, 0, 20, 640).unwrap();

    // PaintWhite == 0 must preserve pixels while still growing updateRgn.
    loaded
        .memory
        .write_u16_be(crate::memory::globals::addr::PAINT_WHITE, 0)
        .unwrap();
    loaded.cpu.gpr[3] = backdrop;
    loaded.cpu.gpr[4] = clobbered_rgn;
    let probe_skip = loaded.run_with_hle_imports(64);
    assert_eq!(probe_skip.handled_import_count, 1);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (10, 10)), white);
    let update_rgn = loaded
        .memory
        .read_u32_be(backdrop + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((0, 0, 20, 640))
    );

    // PaintWhite != 0 erases the exposed menu-bar strip to black wContentColor
    // without touching pixels outside clobberedRgn.
    loaded
        .memory
        .write_u16_be(crate::memory::globals::addr::PAINT_WHITE, 1)
        .unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = backdrop;
    loaded.cpu.gpr[4] = clobbered_rgn;
    let probe_erase = loaded.run_with_hle_imports(64);
    assert_eq!(probe_erase.handled_import_count, 1);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (10, 10)), black);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (320, 10)), black);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (320, 40)), red_px);
}

#[test]
fn paint_behind_follows_window_list_z_order_and_preserves_front_occlusion() {
    let pef = synthetic_pef_with_import(b"PaintBehind");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);

    // Window A created first at (40, 40, 200, 200).
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 40, 40, 200, 200).unwrap();
    let mut cpu_a = loaded.cpu.clone();
    cpu_a.gpr[3] = 0;
    cpu_a.gpr[4] = bounds_ptr;
    cpu_a.gpr[6] = 1;
    cpu_a.gpr[7] = 2;
    let win_a = ppc_new_cwindow(
        &cpu_a,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    // Window B created second at (80, 80, 240, 240), overlapping A.
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 80, 80, 240, 240).unwrap();
    let mut cpu_b = loaded.cpu.clone();
    cpu_b.gpr[3] = 0;
    cpu_b.gpr[4] = bounds_ptr;
    cpu_b.gpr[6] = 1;
    cpu_b.gpr[7] = 2;
    let win_b = ppc_new_cwindow(
        &cpu_b,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    // Reorder so A is in front of B (opposite of gworlds allocation order).
    loaded.window_list.bring_to_front(win_a);
    assert_eq!(loaded.window_list.windows(), vec![win_a, win_b]);

    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let red = PpcRgbColor {
        red: 0xFFFF,
        green: 0x0000,
        blue: 0x0000,
    };
    let blue = PpcRgbColor {
        red: 0x0000,
        green: 0x0000,
        blue: 0xFFFF,
    };
    let red_px = Some(u16::from(ppc_rgb_color_to_8bpp_index(red)));
    let white_px = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)));
    // (100, 100) is inside A (front) overlapping B; (220, 220) is only in B (back).
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (100, 100), red);
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (220, 220), blue);

    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 80, 80, 240, 240).unwrap();

    // PaintBehind(win_b, clobbered) must erase B's exposed area (220, 220)
    // while leaving A's overlapping pixel (100, 100) intact.
    loaded.cpu.gpr[3] = win_b;
    loaded.cpu.gpr[4] = clobbered_rgn;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (100, 100)), red_px);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (220, 220)), white_px);

    // PaintBehind(win_a, clobbered) must follow window_list z-order [win_a, win_b]
    // and erase both A's exposed area (100, 100) and B's exposed area (220, 220).
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (220, 220), blue);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = win_a;
    loaded.cpu.gpr[4] = clobbered_rgn;
    let probe2 = loaded.run_with_hle_imports(64);
    assert_eq!(probe2.handled_import_count, 1);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (100, 100)), white_px);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (220, 220)), white_px);
}

#[test]
fn paint_one_skips_erasure_when_paint_white_is_zero() {
    let pef = synthetic_pef_with_import(b"PaintOne");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 30, 40, 130, 240).unwrap();

    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[6] = 1;
    let window = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(window, 0);
    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 35, 45, 45, 55).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let black = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_BLACK)));
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (50, 40), PPC_RGB_BLACK);
    loaded
        .memory
        .write_u16_be(crate::memory::globals::addr::PAINT_WHITE, 0)
        .unwrap();
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = clobbered_rgn;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (50, 40)), black);
    let update_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((35, 45, 45, 55))
    );
}

#[test]
fn paint_one_erases_exposed_content_and_updates_the_window_region() {
    let pef = synthetic_pef_with_import(b"PaintOne");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 30, 40, 130, 240).unwrap();

    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[6] = 1;
    let window = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(window, 0);

    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 35, 45, 45, 55).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (50, 40), PPC_RGB_BLACK);
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = clobbered_rgn;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    let update_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((35, 45, 45, 55))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (50, 40)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)))
    );
}

#[test]
fn paint_one_posts_an_update_event_for_the_grown_update_region() {
    // Avernum 3 hides the menu bar with PaintOne(window, menuBarRgn) and
    // redraws the strip from its update event. Without the event the strip
    // stayed white behind the Preferences dialog. The Event Manager reports
    // an updateEvt for any visible window whose update region is not empty
    // (Macintosh Toolbox Essentials, 1992, pp. 2-28 and 4-118).
    let pef = synthetic_pef_with_import(b"PaintOne");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 600, 800).unwrap();
    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[6] = 1;
    window_cpu.gpr[7] = 2;
    let window = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(window, 0);
    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 0, 0, 20, 800).unwrap();
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = clobbered_rgn;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    let updates = loaded
        .event_queue()
        .iter()
        .filter(|event| event.what == 6)
        .map(|event| event.message)
        .collect::<Vec<_>>();
    assert_eq!(updates, vec![window]);
}

#[test]
fn paint_one_outside_the_window_posts_no_update_event() {
    let pef = synthetic_pef_with_import(b"PaintOne");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 100, 100, 200, 200).unwrap();
    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[6] = 1;
    window_cpu.gpr[7] = 2;
    let window = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(window, 0);
    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 0, 0, 20, 800).unwrap();
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = clobbered_rgn;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert!(loaded.event_queue().iter().all(|event| event.what != 6));
}

#[test]
fn paint_one_uses_color_window_content_instead_of_white() {
    let pef = synthetic_pef_with_import(b"PaintOne");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 100, 100).unwrap();
    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[6] = 1;
    let window = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(window, 0);
    let table = [
        0, 0, 0, 1, // seed
        0, 0, // flags
        0, 0, // one entry
        0, 0, // wContentColor
        0, 0, 0, 0, 0, 0, // black
    ];
    let table_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &table,
    );
    loaded.window_list.set_window_color_table(window, table_handle);
    let clobbered_rgn = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, clobbered_rgn, 0, 0, 20, 100).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (50, 10), PPC_RGB_WHITE);
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = clobbered_rgn;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (50, 10)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_BLACK)))
    );
}

#[test]
fn show_window_does_not_read_dialog_edit_state_as_a_color_table() {
    let pef = synthetic_pef_with_import(b"ShowWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 100, 100).unwrap();
    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[6] = 0;
    window_cpu.gpr[7] = 1;
    let dialog = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(dialog, 0);
    loaded
        .memory
        .write_u16_be(
            dialog + PPC_CWINDOW_WINDOW_KIND_OFFSET,
            crate::dialog_manager::DIALOG_WINDOW_KIND,
        )
        .unwrap();
    let black_table = [
        0, 0, 0, 1, // seed
        0, 0, // flags
        0, 0, // one entry
        0, 0, // wContentColor
        0, 0, 0, 0, 0, 0, // black
    ];
    let edit_state = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &black_table,
    );
    // DialogRecord.editField/editOpen occupy these bytes. If interpreted as
    // a WCTab handle, they would falsely paint the dialog black.
    loaded
        .memory
        .write_u32_be(
            dialog + crate::dialog_manager::DIALOG_EDIT_FIELD_OFFSET,
            edit_state,
        )
        .unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (50, 50), PPC_RGB_WHITE);
    loaded.cpu.gpr[3] = dialog;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (50, 50)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)))
    );
    assert_eq!(
        loaded
            .memory
            .read_u32_be(dialog + crate::dialog_manager::DIALOG_EDIT_FIELD_OFFSET),
        Some(edit_state)
    );
}

/// Shows a hidden window of `proc_id` (a dialog when `dialog_kind`) over a
/// black probe pixel with `import`, and returns the probe pixel afterwards.
fn reveal_hidden_window_over_black(import: &[u8], proc_id: u32, dialog_kind: bool) -> Option<u16> {
    let pef = synthetic_pef_with_import(import);
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 60, 40, 160, 200).unwrap();
    let mut window_cpu = loaded.cpu.clone();
    window_cpu.gpr[3] = 0;
    window_cpu.gpr[4] = bounds_ptr;
    window_cpu.gpr[6] = 0;
    window_cpu.gpr[7] = proc_id;
    window_cpu.gpr[8] = u32::MAX;
    let window = ppc_new_cwindow(
        &window_cpu,
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        &mut loaded.gworlds,
        &mut loaded.window_list,
    );
    assert_ne!(window, 0);
    if dialog_kind {
        loaded
            .memory
            .write_u16_be(
                window + PPC_CWINDOW_WINDOW_KIND_OFFSET,
                crate::dialog_manager::DIALOG_WINDOW_KIND,
            )
            .unwrap();
    }
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (120, 110), PPC_RGB_BLACK);
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = 1;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u8(window + PPC_CWINDOW_VISIBLE_OFFSET),
        Some(1)
    );
    ppc_quickdraw_read_pixel(&mut loaded.memory, front, (120, 110))
}

#[test]
fn show_window_erases_a_revealed_movable_modal_dialog_without_a_color_table() {
    // Macintosh Toolbox Essentials (1992), pp. 4-91 and 4-115: ShowWindow
    // reveals the window through PaintOne, which erases its content region
    // with the window's content color (white without a color table).
    // Super Othello builds its movable-modal "Enter code" dialog hidden and
    // shows it; the board behind it must not show through the dialog.
    let white = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)));
    assert_eq!(reveal_hidden_window_over_black(b"ShowWindow", 5, true), white);
    assert_eq!(reveal_hidden_window_over_black(b"ShowWindow", 0, false), white);
}

#[test]
fn show_hide_erases_a_revealed_window_without_a_color_table() {
    let white = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)));
    assert_eq!(reveal_hidden_window_over_black(b"ShowHide", 5, true), white);
    assert_eq!(reveal_hidden_window_over_black(b"ShowHide", 4, false), white);
}

#[test]
fn show_hide_erases_a_revealed_floating_window_but_not_a_custom_wdef_window() {
    // kWindowFloatGrowProc (1987) is the system floating-window WDEF 124, so
    // PaintOne erases its content to white like any system window. Bubbles
    // shows its side panel this way while its New Game dialog is still on
    // screen; without the erase the panel kept the dialog's popup, checkbox
    // and Cancel button. An application WDEF (Descent's procID 2048, WDEF
    // 128) computes its own content region, so its pixels are left alone.
    let white = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)));
    let black = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_BLACK)));
    assert_eq!(reveal_hidden_window_over_black(b"ShowHide", 1987, false), white);
    assert_eq!(reveal_hidden_window_over_black(b"ShowWindow", 1985, false), white);
    assert_eq!(reveal_hidden_window_over_black(b"ShowHide", 2048, false), black);
}

#[test]
fn system_content_region_proc_ids_cover_standard_appearance_and_floating_wdefs() {
    for proc_id in [0, 4, 15, 16, 1024, 1087, 1985, 1987, 1999] {
        assert!(ppc_window_proc_has_system_content_region(proc_id), "{proc_id}");
    }
    for proc_id in [32, 128, 1088, 1983, 2000, 2048, -1] {
        assert!(!ppc_window_proc_has_system_content_region(proc_id), "{proc_id}");
    }
}

/// Creates a visible window of `proc_id` with NewCWindow over a black probe
/// pixel and returns the probe pixel afterwards.
fn new_visible_window_over_black(proc_id: u32) -> Option<u16> {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 60, 40, 160, 200).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (120, 110), PPC_RGB_BLACK);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = proc_id;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    let window = loaded.cpu.gpr[3];
    assert_ne!(window, 0);
    assert!(
        loaded
            .event_queue
            .iter()
            .any(|event| event.what == 6 && event.message == window)
    );
    ppc_quickdraw_read_pixel(&mut loaded.memory, front, (120, 110))
}

#[test]
fn new_visible_window_erases_its_content_like_paint_one() {
    // Macintosh Toolbox Essentials (1992), pp. 4-80 and 4-91: a window
    // created visible is drawn through PaintOne, which erases its content
    // with the content color (white without a color table). Icebreaker's
    // full-screen plainDBox backdrop otherwise showed the stale desktop
    // behind its 256-colour alert.
    let white = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)));
    assert_eq!(new_visible_window_over_black(2), white);
    assert_eq!(new_visible_window_over_black(0), white);
    // A custom WDEF computes its own content region; leave it to the app.
    let black = Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_BLACK)));
    assert_eq!(new_visible_window_over_black(128 * 16), black);
}

#[test]
fn application_wdef_structure_is_its_content() {
    // Systemless neither runs an application WDEF's wCalcRgns nor draws its
    // frame, so no structure lies outside the content.
    let content = (20, 624, 153, 800);
    assert_eq!(ppc_window_structure_bounds(128 * 16, content), content);
    assert_eq!(ppc_window_structure_bounds(2, content), (19, 623, 154, 801));
}

/// Creates a visible window with application WDEF 128 through NewCWindow.
fn new_custom_wdef_window(loaded: &mut PpcLoadedApp, rect: (i16, i16, i16, i16)) -> u32 {
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    ppc_write_rect(&mut loaded.memory, bounds_ptr, rect.0, rect.1, rect.2, rect.3).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 128 * 16;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    run_test_import(loaded, PpcImportDispatcherTarget::NewCWindow);
    let window = loaded.cpu.gpr[3];
    assert_ne!(window, 0);
    window
}

#[test]
fn abutting_application_wdef_window_leaves_the_window_behind_visible() {
    // Civilization II tiles custom-WDEF windows edge to edge. A frame
    // guessed outside the front window's content clipped the window behind
    // from its own update, leaving a closed dialog's pixels on screen.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(PPC_DATA_BASE + 0x1000, vec![0; 8]);
    let behind = new_custom_wdef_window(&mut loaded, (60, 40, 160, 200));
    new_custom_wdef_window(&mut loaded, (60, 200, 160, 300));
    let vis_rgn = loaded
        .memory
        .read_u32_be(behind + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((0, 0, 100, 160))
    );
}

#[test]
fn legacy_window_imports_pre_resolve_to_typed_operations() {
    for (symbol, operation) in [
        ("BringToFront", PpcLegacyWindowOperation::BringToFront),
        ("CalcVis", PpcLegacyWindowOperation::CalculateVisibleRegion),
        ("DisposeWindow", PpcLegacyWindowOperation::DisposeWindow),
        ("DragWindow", PpcLegacyWindowOperation::DragWindow),
        ("GetNewWindow", PpcLegacyWindowOperation::GetNewWindow),
        ("GetWTitle", PpcLegacyWindowOperation::GetWindowTitle),
        ("GrowWindow", PpcLegacyWindowOperation::GrowWindow),
        ("HiliteWindow", PpcLegacyWindowOperation::HighlightWindow),
        ("NewWindow", PpcLegacyWindowOperation::NewWindow),
        ("SendBehind", PpcLegacyWindowOperation::SendBehind),
        ("SetWTitle", PpcLegacyWindowOperation::SetWindowTitle),
        ("TrackBox", PpcLegacyWindowOperation::TrackBox),
        ("TrackGoAway", PpcLegacyWindowOperation::TrackGoAway),
        ("ZoomWindow", PpcLegacyWindowOperation::ZoomWindow),
    ] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::LegacyWindow(operation),
        );
    }
}

#[test]
fn import_bindings_classify_window_creation_and_disposal_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // InitWindows / initwindows
        assert_eq!(
            dispatcher_target_for_import(lib, "InitWindows"),
            PpcImportDispatcherTarget::InitWindows
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "initwindows"),
            PpcImportDispatcherTarget::InitWindows
        );

        // NewWindow / newwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "NewWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::NewWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "newwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::NewWindow)
        );

        // NewCWindow / newcwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "NewCWindow"),
            PpcImportDispatcherTarget::NewCWindow
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "newcwindow"),
            PpcImportDispatcherTarget::NewCWindow
        );

        // GetNewWindow / getnewwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "GetNewWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetNewWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getnewwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetNewWindow)
        );

        // GetNewCWindow / getnewcwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "GetNewCWindow"),
            PpcImportDispatcherTarget::GetNewCWindow
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getnewcwindow"),
            PpcImportDispatcherTarget::GetNewCWindow
        );

        // DisposeWindow / disposewindow / DisposWindow / disposwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "DisposeWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DisposeWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "disposewindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DisposeWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "DisposWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DisposeWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "disposwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DisposeWindow)
        );

        // CloseWindow / closewindow
        assert_eq!(
            dispatcher_target_for_import(lib, "CloseWindow"),
            PpcImportDispatcherTarget::CloseWindow
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "closewindow"),
            PpcImportDispatcherTarget::CloseWindow
        );

        // CreateNewWindow / createnewwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "CreateNewWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::CreateNewWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "createnewwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::CreateNewWindow)
        );
    }
}

#[test]
fn window_creation_and_disposal_commands_dispatch_with_canonical_evaluation() {
    for lib in [
        b"InterfaceLib".as_slice(),
        b"AppearanceLib".as_slice(),
        b"CarbonLib".as_slice(),
    ] {
        // 1. InitWindows
        {
            let pef = synthetic_pef_with_library_import(lib, b"InitWindows");
            let mut loaded = load_pef_application(&pef).unwrap();
            assert!(!loaded.toolbox_startup.windows_initialized);
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert!(loaded.toolbox_startup.windows_initialized);
        }

        // 2. NewWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"NewWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            ppc_write_rect(&mut loaded.memory, bounds_ptr, 20, 20, 120, 220).unwrap();
            loaded.cpu.gpr[3] = 0; // storage
            loaded.cpu.gpr[4] = bounds_ptr;
            loaded.cpu.gpr[5] = 0; // title
            loaded.cpu.gpr[6] = 1; // visible
            loaded.cpu.gpr[7] = 0; // procID
            loaded.cpu.gpr[8] = u32::MAX; // behind
            loaded.cpu.gpr[9] = 1; // goAway
            loaded.cpu.gpr[10] = 0; // refCon
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            let window = loaded.cpu.gpr[3];
            assert_ne!(window, 0);
            assert!(loaded.window_list.contains(&window));

            // NewWindow with bounds = 0 returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 3. NewCWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"NewCWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            ppc_write_rect(&mut loaded.memory, bounds_ptr, 30, 30, 130, 230).unwrap();
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = bounds_ptr;
            loaded.cpu.gpr[5] = 0;
            loaded.cpu.gpr[6] = 1;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = u32::MAX;
            loaded.cpu.gpr[9] = 1;
            loaded.cpu.gpr[10] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            let window = loaded.cpu.gpr[3];
            assert_ne!(window, 0);
            assert!(loaded.window_list.contains(&window));

            // NewCWindow with bounds = 0 returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 4. GetNewWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"GetNewWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let current_resource_refnum = *loaded.process_file_system.current_resource_file;
            loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: "Test App".to_string(),
                res_type: u32::from_be_bytes(*b"WIND"),
                res_id: 1100,
                name: Vec::new(),
                data: test_wind_resource((50, 60, 250, 360), 0, true, true, 0x1234_5678, b"Doc").into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
            loaded.cpu.gpr[3] = 1100;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = u32::MAX;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            let window = loaded.cpu.gpr[3];
            assert_ne!(window, 0);
            assert!(loaded.window_list.contains(&window));
        }

        // 5. GetNewCWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"GetNewCWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let current_resource_refnum = *loaded.process_file_system.current_resource_file;
            loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: "Test App".to_string(),
                res_type: u32::from_be_bytes(*b"WIND"),
                res_id: 1101,
                name: Vec::new(),
                data: test_wind_resource((60, 70, 260, 370), 0, true, true, 0x5678_1234, b"CDoc").into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
            loaded.cpu.gpr[3] = 1101;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = u32::MAX;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            let window = loaded.cpu.gpr[3];
            assert_ne!(window, 0);
            assert!(loaded.window_list.contains(&window));
        }

        // 6. CloseWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"CloseWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (40, 40, 140, 240), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "CloseWindow");
            assert!(loaded.window_list.contains(&window));
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert!(!loaded.window_list.contains(&window));

            // CloseWindow with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 7. DisposeWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"DisposeWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (40, 40, 140, 240), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "DisposeWindow");
            assert!(loaded.window_list.contains(&window));
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert!(!loaded.window_list.contains(&window));

            // DisposeWindow with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 8. CreateNewWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"CreateNewWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            let out_window_ptr = PPC_DATA_BASE + 0x1020;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            ppc_write_rect(&mut loaded.memory, bounds_ptr, 50, 50, 250, 350).unwrap();
            loaded.memory.add_region(out_window_ptr, vec![0; 4]);
            loaded.cpu.gpr[3] = 6; // kDocumentWindowClass
            loaded.cpu.gpr[4] = 1; // attributes
            loaded.cpu.gpr[5] = bounds_ptr;
            loaded.cpu.gpr[6] = out_window_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0); // noErr
            let created_window = loaded.memory.read_u32_be(out_window_ptr).unwrap();
            assert_ne!(created_window, 0);
            assert!(loaded.window_list.contains(&created_window));

            // CreateNewWindow rejects invalid window_class
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 1;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = bounds_ptr;
            loaded.cpu.gpr[6] = out_window_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3] as i32, -50);

            // CreateNewWindow rejects bounds = 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 6;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = 0;
            loaded.cpu.gpr[6] = out_window_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3] as i32, -50);

            // CreateNewWindow rejects out_window = 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 6;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = bounds_ptr;
            loaded.cpu.gpr[6] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3] as i32, -50);
        }
    }
}

#[test]
fn create_new_plain_window_preserves_bounds_and_suppresses_updates() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"CreateNewWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    let out_window_ptr = PPC_DATA_BASE + 0x1020;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 50, 50, 250, 350).unwrap();
    loaded.memory.add_region(out_window_ptr, vec![0; 4]);
    loaded.cpu.gpr[3] = 13; // kPlainWindowClass
    loaded.cpu.gpr[4] = 1 << 16; // kWindowNoUpdatesAttribute
    loaded.cpu.gpr[5] = bounds_ptr;
    loaded.cpu.gpr[6] = out_window_ptr;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let window = loaded.memory.read_u32_be(out_window_ptr).unwrap();
    assert_ne!(window, 0);
    assert_eq!(ppc_window_proc_id(&loaded.window_list, window), 2);
    assert!(loaded.toolbox_startup.windows_without_updates.contains(&window));
    assert_eq!(ppc_window_structure_bounds(2, (50, 50, 250, 350)), (49, 49, 251, 351));
    let mut queue = VecDeque::new();
    queue.push_back(PpcQueuedEvent {
        what: 6,
        message: window,
        when: 0,
        where_v: 0,
        where_h: 0,
        modifiers: 0,
    });
    ppc_suppress_window_updates(
        &mut queue,
        &loaded.toolbox_startup.windows_without_updates,
    );
    assert!(queue.is_empty());
}

#[test]
fn import_bindings_classify_window_visibility_and_activation_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // ShowWindow / showwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "ShowWindow"),
            PpcImportDispatcherTarget::ShowWindow
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "showwindow"),
            PpcImportDispatcherTarget::ShowWindow
        );

        // HideWindow / hidewindow
        assert_eq!(
            dispatcher_target_for_import(lib, "HideWindow"),
            PpcImportDispatcherTarget::HideWindow
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "hidewindow"),
            PpcImportDispatcherTarget::HideWindow
        );

        // ShowHide / showhide
        assert_eq!(
            dispatcher_target_for_import(lib, "ShowHide"),
            PpcImportDispatcherTarget::ShowHide
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "showhide"),
            PpcImportDispatcherTarget::ShowHide
        );

        // SelectWindow / selectwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "SelectWindow"),
            PpcImportDispatcherTarget::SelectWindow
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "selectwindow"),
            PpcImportDispatcherTarget::SelectWindow
        );

        // FrontWindow / frontwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "FrontWindow"),
            PpcImportDispatcherTarget::FrontWindow
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "frontwindow"),
            PpcImportDispatcherTarget::FrontWindow
        );

        // BringToFront / bringtofront
        assert_eq!(
            dispatcher_target_for_import(lib, "BringToFront"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::BringToFront)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "bringtofront"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::BringToFront)
        );

        // SendBehind / sendbehind
        assert_eq!(
            dispatcher_target_for_import(lib, "SendBehind"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SendBehind)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "sendbehind"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SendBehind)
        );

        // HiliteWindow / hilitewindow / HighlightWindow / highlightwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "HiliteWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::HighlightWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "hilitewindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::HighlightWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "HighlightWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::HighlightWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "highlightwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::HighlightWindow)
        );
    }
}

#[test]
fn window_visibility_and_activation_commands_dispatch_with_canonical_evaluation() {
    for lib in [
        b"InterfaceLib".as_slice(),
        b"AppearanceLib".as_slice(),
        b"CarbonLib".as_slice(),
    ] {
        // 1. ShowWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"ShowWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, false, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "ShowWindow");
            assert!(!ppc_window_is_visible(&mut loaded.memory, window));
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert!(ppc_window_is_visible(&mut loaded.memory, window));

            // ShowWindow with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 2. HideWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"HideWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "HideWindow");
            assert!(ppc_window_is_visible(&mut loaded.memory, window));
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert!(!ppc_window_is_visible(&mut loaded.memory, window));

            // HideWindow with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 3. ShowHide
        {
            let pef = synthetic_pef_with_library_import(lib, b"ShowHide");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "ShowHide");
            assert!(ppc_window_is_visible(&mut loaded.memory, window));

            // Hide with ShowHide(window, 0)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert!(!ppc_window_is_visible(&mut loaded.memory, window));

            // Show with ShowHide(window, 1)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert!(ppc_window_is_visible(&mut loaded.memory, window));

            // ShowHide with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = 1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 4. FrontWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"FrontWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let _w1 = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            let bounds2_ptr = PPC_DATA_BASE + 0x1040;
            loaded.memory.add_region(bounds2_ptr, vec![0; 32]);
            let w2 = create_test_cwindow(&mut loaded, bounds2_ptr, (40, 40, 140, 240), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "FrontWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], w2);

            // An active context's blanking window takes precedence.
            loaded.draw_sprocket.active_context = Some(PPC_DSP_CONTEXT);
            loaded.draw_sprocket.blanking_window = Some(0x1234);
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0x1234);

            // A paused context allows ordinary windows to become frontmost.
            loaded.draw_sprocket.active_context = None;
            loaded.draw_sprocket.context_state = PpcDspContextPlayState::Paused;
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], w2);
        }

        // 5. SelectWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"SelectWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let w1 = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            let bounds2_ptr = PPC_DATA_BASE + 0x1040;
            loaded.memory.add_region(bounds2_ptr, vec![0; 32]);
            let w2 = create_test_cwindow(&mut loaded, bounds2_ptr, (40, 40, 140, 240), 0, true, u32::MAX);
            assert_eq!(ppc_front_visible_process_window(&mut loaded.memory, &loaded.window_list), Some(w2));

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "SelectWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = w1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(ppc_front_visible_process_window(&mut loaded.memory, &loaded.window_list), Some(w1));
            assert_eq!(loaded.memory.read_u8(w1 + PPC_CWINDOW_HILITED_OFFSET), Some(1));

            // SelectWindow with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 6. BringToFront
        {
            let pef = synthetic_pef_with_library_import(lib, b"BringToFront");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let w1 = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            let bounds2_ptr = PPC_DATA_BASE + 0x1040;
            loaded.memory.add_region(bounds2_ptr, vec![0; 32]);
            let w2 = create_test_cwindow(&mut loaded, bounds2_ptr, (40, 40, 140, 240), 0, true, u32::MAX);
            assert_eq!(ppc_front_visible_process_window(&mut loaded.memory, &loaded.window_list), Some(w2));

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "BringToFront");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = w1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(ppc_front_visible_process_window(&mut loaded.memory, &loaded.window_list), Some(w1));

            // BringToFront with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 7. SendBehind
        {
            let pef = synthetic_pef_with_library_import(lib, b"SendBehind");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let w1 = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            let bounds2_ptr = PPC_DATA_BASE + 0x1040;
            loaded.memory.add_region(bounds2_ptr, vec![0; 32]);
            let w2 = create_test_cwindow(&mut loaded, bounds2_ptr, (40, 40, 140, 240), 0, true, u32::MAX);
            assert_eq!(ppc_front_visible_process_window(&mut loaded.memory, &loaded.window_list), Some(w2));

            // Send w2 to the back (behind = 0)
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "SendBehind");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = w2;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(ppc_front_visible_process_window(&mut loaded.memory, &loaded.window_list), Some(w1));

            // SendBehind with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = w1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 8. HiliteWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"HiliteWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "HiliteWindow");
            // Un-highlight window with HiliteWindow(window, 0)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.memory.read_u8(window + PPC_CWINDOW_HILITED_OFFSET), Some(0));

            // Re-highlight window with HiliteWindow(window, 1)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.memory.read_u8(window + PPC_CWINDOW_HILITED_OFFSET), Some(1));

            // HiliteWindow with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = 1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }
    }
}

#[test]
fn import_bindings_classify_window_sizing_positioning_and_zooming_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // SizeWindow / sizewindow
        assert_eq!(
            dispatcher_target_for_import(lib, "SizeWindow"),
            PpcImportDispatcherTarget::SizeWindow
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "sizewindow"),
            PpcImportDispatcherTarget::SizeWindow
        );

        // MoveWindow / movewindow
        assert_eq!(
            dispatcher_target_for_import(lib, "MoveWindow"),
            PpcImportDispatcherTarget::MoveWindow
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "movewindow"),
            PpcImportDispatcherTarget::MoveWindow
        );

        // DragWindow / dragwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "DragWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DragWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "dragwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DragWindow)
        );

        // GrowWindow / growwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "GrowWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GrowWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "growwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GrowWindow)
        );

        // RepositionWindow / repositionwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "RepositionWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::RepositionWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "repositionwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::RepositionWindow)
        );

        // TrackBox / trackbox
        assert_eq!(
            dispatcher_target_for_import(lib, "TrackBox"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::TrackBox)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "trackbox"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::TrackBox)
        );

        // TrackGoAway / trackgoaway
        assert_eq!(
            dispatcher_target_for_import(lib, "TrackGoAway"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::TrackGoAway)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "trackgoaway"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::TrackGoAway)
        );

        // ZoomWindow / zoomwindow
        assert_eq!(
            dispatcher_target_for_import(lib, "ZoomWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ZoomWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "zoomwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ZoomWindow)
        );
    }

    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // CollapseWindow / collapsewindow
        assert_eq!(
            dispatcher_target_for_import(lib, "CollapseWindow"),
            PpcImportDispatcherTarget::CollapseWindow
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "collapsewindow"),
            PpcImportDispatcherTarget::CollapseWindow
        );

        // IsWindowCollapsed / iswindowcollapsed
        assert_eq!(
            dispatcher_target_for_import(lib, "IsWindowCollapsed"),
            PpcImportDispatcherTarget::IsWindowCollapsed
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "iswindowcollapsed"),
            PpcImportDispatcherTarget::IsWindowCollapsed
        );
    }
}

#[test]
fn window_sizing_positioning_and_zooming_commands_dispatch_with_canonical_evaluation() {
    for lib in [
        b"InterfaceLib".as_slice(),
        b"AppearanceLib".as_slice(),
        b"CarbonLib".as_slice(),
    ] {
        // 1. MoveWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"MoveWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "MoveWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 60; // hGlobal
            loaded.cpu.gpr[5] = 70; // vGlobal
            loaded.cpu.gpr[6] = 1;  // front
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            let bounds = ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window).unwrap();
            assert_eq!(bounds.0, 70);
            assert_eq!(bounds.1, 60);

            // Null window handles gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 2. SizeWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"SizeWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "SizeWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 300; // w
            loaded.cpu.gpr[5] = 200; // h
            loaded.cpu.gpr[6] = 1;   // fUpdate
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            let bounds = ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window).unwrap();
            assert_eq!(bounds.3 - bounds.1, 300);
            assert_eq!(bounds.2 - bounds.0, 200);

            // Null window handles gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 3. ZoomWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"ZoomWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (100, 100, 240, 300), 8, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "ZoomWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 8; // inZoomOut
            loaded.cpu.gpr[5] = 1; // front
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(
                ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, window),
                Some((20, 0, ppc_main_screen_height() as i16, ppc_main_screen_width() as i16)),
            );

            // ZoomWindow with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = 8;
            loaded.cpu.gpr[5] = 1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 4. RepositionWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"RepositionWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (40, 50, 240, 350), 0, false, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "RepositionWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = 1; // kWindowCenterOnMainScreen
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0); // noErr
        }

        // 5. TrackGoAway
        {
            let pef = synthetic_pef_with_library_import(lib, b"TrackGoAway");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (50, 50, 200, 300), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "TrackGoAway");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = (60u32 << 16) | 60;
            loaded.set_input_snapshot(PpcInputSnapshot {
                mouse_button: false,
                mouse_v: 60,
                mouse_h: 60,
                ..PpcInputSnapshot::default()
            });
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            // TrackGoAway with window = 0 returns 0 (false)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = (60u32 << 16) | 60;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 6. TrackBox
        {
            let pef = synthetic_pef_with_library_import(lib, b"TrackBox");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (50, 50, 200, 300), 8, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "TrackBox");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = (60u32 << 16) | 60;
            loaded.cpu.gpr[5] = 8; // inZoomOut
            loaded.set_input_snapshot(PpcInputSnapshot {
                mouse_button: false,
                mouse_v: 60,
                mouse_h: 60,
                ..PpcInputSnapshot::default()
            });
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            // TrackBox with window = 0 returns 0 (false)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = (60u32 << 16) | 60;
            loaded.cpu.gpr[5] = 8;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 7. DragWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"DragWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            let bounds_limit_ptr = PPC_DATA_BASE + 0x1030;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            loaded.memory.add_region(bounds_limit_ptr, vec![0; 32]);
            ppc_write_rect(&mut loaded.memory, bounds_limit_ptr, 0, 0, 1000, 1000).unwrap();
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (50, 50, 200, 300), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "DragWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = (60u32 << 16) | 100;
            loaded.cpu.gpr[5] = bounds_limit_ptr;
            loaded.set_input_snapshot(PpcInputSnapshot {
                mouse_button: false,
                mouse_v: 60,
                mouse_h: 100,
                ..PpcInputSnapshot::default()
            });
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            // DragWindow with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = (60u32 << 16) | 100;
            loaded.cpu.gpr[5] = bounds_limit_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 8. GrowWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"GrowWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            let size_rect_ptr = PPC_DATA_BASE + 0x1030;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            loaded.memory.add_region(size_rect_ptr, vec![0; 32]);
            ppc_write_rect(&mut loaded.memory, size_rect_ptr, 50, 50, 500, 500).unwrap();
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (50, 50, 200, 300), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "GrowWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = (195u32 << 16) | 295;
            loaded.cpu.gpr[5] = size_rect_ptr;
            loaded.set_input_snapshot(PpcInputSnapshot {
                mouse_button: false,
                mouse_v: 195,
                mouse_h: 295,
                ..PpcInputSnapshot::default()
            });
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            // GrowWindow with window = 0 returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = (195u32 << 16) | 295;
            loaded.cpu.gpr[5] = size_rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }
    }
}

#[test]
fn window_repositioning_methods_and_placement_dispatch_with_canonical_evaluation() {
    for lib in [
        b"AppearanceLib".as_slice(),
        b"CarbonLib".as_slice(),
    ] {
        let lib_str = std::str::from_utf8(lib).unwrap();

        // 1. RepositionWindow across methods 1..=9
        for method in 1..=9 {
            let pef = synthetic_pef_with_library_import(lib, b"RepositionWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            let parent_bounds_ptr = PPC_DATA_BASE + 0x1030;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            loaded.memory.add_region(parent_bounds_ptr, vec![0; 32]);
            let parent_window = create_test_cwindow(&mut loaded, parent_bounds_ptr, (100, 150, 400, 550), 0, true, u32::MAX);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (40, 50, 240, 350), 0, false, parent_window);

            let parent_structure = ppc_window_global_structure_bounds(
                &mut loaded.memory,
                &loaded.window_list,
                &loaded.gworlds,
                parent_window,
            );
            let initial_content = (40, 50, 240, 350);
            let initial_structure = ppc_window_global_structure_bounds(&mut loaded.memory, &loaded.window_list, &loaded.gworlds, window).unwrap();
            let menu_h = i32::from(loaded.memory.read_u16_be(PPC_MBAR_HEIGHT_ADDR).unwrap_or(20));
            let screen_w = ppc_main_screen_width() as i32;
            let screen_h = ppc_main_screen_height() as i32;

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "RepositionWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = parent_window;
            loaded.cpu.gpr[5] = method;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1, "lib {lib_str} method {method}");
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0, "RepositionWindow should succeed for method {method}");

            let bounds = ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window).unwrap();
            let expected = crate::window_manager::evaluate_reposition_window_bounds(
                initial_content,
                initial_structure,
                parent_structure,
                method as u16,
                screen_w,
                screen_h,
                menu_h,
            ).unwrap();
            assert_eq!(bounds, expected, "lib {lib_str} method {method}");
        }

        // 2. RepositionWindow fallback without parent window (parent = 0)
        {
            let pef = synthetic_pef_with_library_import(lib, b"RepositionWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (40, 50, 240, 350), 0, false, u32::MAX);

            let initial_content = (40, 50, 240, 350);
            let initial_structure = ppc_window_global_structure_bounds(&mut loaded.memory, &loaded.window_list, &loaded.gworlds, window).unwrap();
            let menu_h = i32::from(loaded.memory.read_u16_be(PPC_MBAR_HEIGHT_ADDR).unwrap_or(20));
            let screen_w = ppc_main_screen_width() as i32;
            let screen_h = ppc_main_screen_height() as i32;

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "RepositionWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0; // NULL parent window
            loaded.cpu.gpr[5] = 4; // kWindowCenterOnParentWindow -> falls back to main screen
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
            let bounds = ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window).unwrap();
            let expected = crate::window_manager::evaluate_reposition_window_bounds(
                initial_content,
                initial_structure,
                None,
                4,
                screen_w,
                screen_h,
                menu_h,
            ).unwrap();
            assert_eq!(bounds, expected);
        }

        // 3. RepositionWindow rejects invalid method
        {
            let pef = synthetic_pef_with_library_import(lib, b"RepositionWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (40, 50, 240, 350), 0, false, u32::MAX);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "RepositionWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = 12; // invalid method
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i32, -50); // paramErr

            // RepositionWindow rejects window = 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = 1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i32, -50); // paramErr
        }

        // 4. CollapseWindow and IsWindowCollapsed dispatch
        {
            let pef = synthetic_pef_with_library_import(lib, b"CollapseWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (40, 50, 240, 350), 0, true, u32::MAX);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "CollapseWindow");
            // CollapseWindow(window, false) -> 0 (noErr)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);

            // CollapseWindow(window, true) -> -4 (unimpErr)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i32, -4);

            // CollapseWindow(0, false) -> -50 (paramErr)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i32, -50);

            // IsWindowCollapsed(window) -> 0
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "IsWindowCollapsed");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }
    }
}

#[test]
fn import_bindings_classify_window_invalidation_update_and_drawing_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // BeginUpdate / beginupdate
        assert_eq!(
            dispatcher_target_for_import(lib, "BeginUpdate"),
            PpcImportDispatcherTarget::BeginUpdate
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "beginupdate"),
            PpcImportDispatcherTarget::BeginUpdate
        );

        // EndUpdate / endupdate
        assert_eq!(
            dispatcher_target_for_import(lib, "EndUpdate"),
            PpcImportDispatcherTarget::EndUpdate
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "endupdate"),
            PpcImportDispatcherTarget::EndUpdate
        );

        // InvalRect / invalrect
        assert_eq!(
            dispatcher_target_for_import(lib, "InvalRect"),
            PpcImportDispatcherTarget::InvalRect
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "invalrect"),
            PpcImportDispatcherTarget::InvalRect
        );

        // InvalRgn / invalrgn
        assert_eq!(
            dispatcher_target_for_import(lib, "InvalRgn"),
            PpcImportDispatcherTarget::InvalRgn
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "invalrgn"),
            PpcImportDispatcherTarget::InvalRgn
        );

        // ValidRect / validrect
        assert_eq!(
            dispatcher_target_for_import(lib, "ValidRect"),
            PpcImportDispatcherTarget::ValidRect
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "validrect"),
            PpcImportDispatcherTarget::ValidRect
        );

        // ValidRgn / validrgn
        assert_eq!(
            dispatcher_target_for_import(lib, "ValidRgn"),
            PpcImportDispatcherTarget::ValidRgn
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "validrgn"),
            PpcImportDispatcherTarget::ValidRgn
        );

        // DrawGrowIcon / drawgrowicon
        assert_eq!(
            dispatcher_target_for_import(lib, "DrawGrowIcon"),
            PpcImportDispatcherTarget::DrawGrowIcon
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "drawgrowicon"),
            PpcImportDispatcherTarget::DrawGrowIcon
        );

        // CheckUpdate / checkupdate
        assert_eq!(
            dispatcher_target_for_import(lib, "CheckUpdate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::CheckUpdate)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "checkupdate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::CheckUpdate)
        );

        // PaintOne / paintone
        assert_eq!(
            dispatcher_target_for_import(lib, "PaintOne"),
            PpcImportDispatcherTarget::PaintOne
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "paintone"),
            PpcImportDispatcherTarget::PaintOne
        );

        // PaintBehind / paintbehind
        assert_eq!(
            dispatcher_target_for_import(lib, "PaintBehind"),
            PpcImportDispatcherTarget::PaintBehind
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "paintbehind"),
            PpcImportDispatcherTarget::PaintBehind
        );

        // CalcVis / calcvis
        assert_eq!(
            dispatcher_target_for_import(lib, "CalcVis"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::CalculateVisibleRegion,
            )
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "calcvis"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::CalculateVisibleRegion,
            )
        );

        // CalcVisBehind / calcvisbehind
        assert_eq!(
            dispatcher_target_for_import(lib, "CalcVisBehind"),
            PpcImportDispatcherTarget::CalcVisBehind
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "calcvisbehind"),
            PpcImportDispatcherTarget::CalcVisBehind
        );
    }
}

#[test]
fn window_invalidation_update_and_drawing_commands_dispatch_with_canonical_evaluation() {
    for lib in [
        b"InterfaceLib".as_slice(),
        b"AppearanceLib".as_slice(),
        b"CarbonLib".as_slice(),
    ] {
        // 1. InvalRect & ValidRect
        {
            let pef = synthetic_pef_with_library_import(lib, b"InvalRect");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            let rect_ptr = PPC_DATA_BASE + 0x1030;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            loaded.memory.add_region(rect_ptr, vec![0; 32]);
            ppc_write_rect(&mut loaded.memory, rect_ptr, 20, 20, 80, 80).unwrap();
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            loaded.current_gworld.with_mut(|cg| *cg = window);
            let update_rgn = loaded.memory.read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET).unwrap();
            ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "InvalRect");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((40, 40, 100, 100)));

            // ValidRect removes it
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "ValidRect");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((0, 0, 0, 0)));

            // Null rect_ptr is handled gracefully
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "InvalRect");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 2. InvalRgn & ValidRgn
        {
            let pef = synthetic_pef_with_library_import(lib, b"InvalRgn");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            let rgn_ptr = PPC_DATA_BASE + 0x1040;
            let rgn_handle = PPC_DATA_BASE + 0x1060;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            loaded.memory.add_region(rgn_ptr, vec![0; 32]);
            loaded.memory.add_region(rgn_handle, vec![0; 4]);
            loaded.memory.write_u32_be(rgn_handle, rgn_ptr).unwrap();
            ppc_write_rgn_bbox(&mut loaded.memory, rgn_handle, 15, 15, 75, 75).unwrap();

            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            loaded.current_gworld.with_mut(|cg| *cg = window);
            let update_rgn = loaded.memory.read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET).unwrap();
            ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "InvalRgn");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = rgn_handle;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((35, 35, 95, 95)));

            // ValidRgn removes it
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "ValidRgn");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = rgn_handle;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((0, 0, 0, 0)));

            // Null rgn_handle is handled gracefully
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "InvalRgn");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 3. BeginUpdate & EndUpdate
        {
            let pef = synthetic_pef_with_library_import(lib, b"BeginUpdate");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            let update_rgn = loaded.memory.read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET).unwrap();
            ppc_write_rgn_bbox(&mut loaded.memory, update_rgn, 10, 10, 50, 50).unwrap();

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "BeginUpdate");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded
                .current_gworld
                .with_mut(|current_gworld| *current_gworld = PPC_MAIN_GWORLD);
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(*loaded.current_gworld, PPC_MAIN_GWORLD);

            // EndUpdate empties update region
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "EndUpdate");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((0, 0, 0, 0)));

            // Null window handles gracefully
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "BeginUpdate");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "EndUpdate");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 4. DrawGrowIcon
        {
            let pef = synthetic_pef_with_library_import(lib, b"DrawGrowIcon");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "DrawGrowIcon");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            // Null window handles gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 5. CheckUpdate
        {
            let pef = synthetic_pef_with_library_import(lib, b"CheckUpdate");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            let event_record_ptr = PPC_DATA_BASE + 0x1040;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            loaded.memory.add_region(event_record_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);
            let update_rgn = loaded.memory.read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET).unwrap();
            ppc_write_rgn_bbox(&mut loaded.memory, update_rgn, 5, 5, 25, 25).unwrap();

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "CheckUpdate");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = event_record_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 1);
            assert_eq!(loaded.memory.read_u16_be(event_record_ptr), Some(6));
            assert_eq!(loaded.memory.read_u32_be(event_record_ptr + 2), Some(window));
        }

        // 6. CalcVis & CalcVisBehind
        {
            let pef = synthetic_pef_with_library_import(lib, b"CalcVis");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "CalcVis");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            // CalcVis with window = 0 returns gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            // CalcVisBehind
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "CalcVisBehind");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 7. PaintOne & PaintBehind
        {
            let pef = synthetic_pef_with_library_import(lib, b"PaintOne");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "PaintOne");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            // PaintBehind
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "PaintBehind");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 8. ClipAbove
        {
            let pef = synthetic_pef_with_library_import(lib, b"ClipAbove");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "ClipAbove");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            // Null window handles gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }

        // 9. SetWinColor
        {
            let pef = synthetic_pef_with_library_import(lib, b"SetWinColor");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);

            // Null color table handles gracefully
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "SetWinColor");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
        }
    }
}

#[test]
fn get_wmgr_port_writes_the_basic_port_and_get_cwmgr_port_the_color_port() {
    // GetWMgrPort returns the Window Manager port, a basic GrafPort, and
    // GetCWMgrPort the colour Window Manager port, a CGrafPort. Inside
    // Macintosh: Macintosh Toolbox Essentials (1992), Window Manager;
    // Imaging With QuickDraw (1994) for the two port layouts.
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"GetWMgrPort");
    let mut loaded = load_pef_application(&pef).unwrap();
    let port_out = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(port_out, vec![0; 8]);

    loaded.imports[0].dispatcher_target = dispatcher_target_for_import("InterfaceLib", "GetWMgrPort");
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = port_out;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(port_out), Some(PPC_WMGR_PORT));

    loaded.cpu.gpr[3] = port_out + 4;
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "GetCWMgrPort"),
    );
    assert_eq!(
        loaded.memory.read_u32_be(port_out + 4),
        Some(PPC_MAIN_GWORLD)
    );
    assert_eq!(
        loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 6).unwrap() & 0xc000,
        0xc000
    );

    // LMGetWMgrPort and the WMgrPort global name the same basic port.
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "LMGetWMgrPort"),
    );
    assert_eq!(loaded.cpu.gpr[3], PPC_WMGR_PORT);
    assert_eq!(loaded.memory.read_u32_be(0x09DE), Some(PPC_WMGR_PORT));

    // The basic port holds screenBits inline and OpenPort's defaults.
    // Imaging With QuickDraw (1994), Table 2-2.
    let port = PPC_WMGR_PORT;
    let screen = (
        0,
        0,
        ppc_main_screen_height() as i16,
        ppc_main_screen_width() as i16,
    );
    assert_eq!(
        loaded.memory.read_u32_be(port + 2),
        Some(PPC_MAIN_SCREEN_BASE)
    );
    assert_eq!(
        loaded.memory.read_u16_be(port + 6),
        Some(ppc_main_screen_row_bytes() as u16)
    );
    assert_eq!(ppc_read_rect(&mut loaded.memory, port + 8), Some(screen));
    assert_eq!(ppc_read_rect(&mut loaded.memory, port + 16), Some(screen));
    let vis_rgn = loaded.memory.read_u32_be(port + 24).unwrap();
    assert_ne!(vis_rgn, PPC_MAIN_VIS_RGN_HANDLE);
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn), Some(screen));
    assert_eq!(
        loaded.memory.read_u32_be(port + 28),
        Some(PPC_MAIN_CLIP_RGN_HANDLE)
    );
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, port + 32, 8),
        Some(vec![0; 8])
    );
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, port + 40, 8),
        Some(vec![0xff; 8])
    );
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, port + 52, 6),
        Some(vec![0, 1, 0, 1, 0, 8])
    );
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, port + 58, 8),
        Some(vec![0xff; 8])
    );
    assert_eq!(loaded.memory.read_u32_be(port + 104), Some(0));

    // Null pointer handles gracefully
    loaded.imports[0].dispatcher_target =
        dispatcher_target_for_import("InterfaceLib", "GetWMgrPort");
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
}

#[test]
fn import_bindings_classify_window_property_title_picture_and_low_memory_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // GetWTitle / SetWTitle
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWTitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwtitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowTitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowtitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWTitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwtitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowTitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowtitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowTitle)
        );

        // GetWRefCon / SetWRefCon
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWRefCon"),
            PpcImportDispatcherTarget::GetWRefCon
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwrefcon"),
            PpcImportDispatcherTarget::GetWRefCon
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowRefCon"),
            PpcImportDispatcherTarget::GetWRefCon
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowrefcon"),
            PpcImportDispatcherTarget::GetWRefCon
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWRefCon"),
            PpcImportDispatcherTarget::SetWRefCon
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwrefcon"),
            PpcImportDispatcherTarget::SetWRefCon
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowRefCon"),
            PpcImportDispatcherTarget::SetWRefCon
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowrefcon"),
            PpcImportDispatcherTarget::SetWRefCon
        );

        // GetWindowPic / SetWindowPic
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowPic"),
            PpcImportDispatcherTarget::GetWindowPic
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowpic"),
            PpcImportDispatcherTarget::GetWindowPic
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowPic"),
            PpcImportDispatcherTarget::SetWindowPic
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowpic"),
            PpcImportDispatcherTarget::SetWindowPic
        );

        // SetWinColor / GetAuxWin
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWinColor"),
            PpcImportDispatcherTarget::SetWinColor
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwincolor"),
            PpcImportDispatcherTarget::SetWinColor
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "GetAuxWin"),
            PpcImportDispatcherTarget::GetAuxWin
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getauxwin"),
            PpcImportDispatcherTarget::GetAuxWin
        );

        // LMGetWindowList / LMSetWindowList
        assert_eq!(
            dispatcher_target_for_import(lib, "LMGetWindowList"),
            PpcImportDispatcherTarget::LMGetWindowList
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "lmgetwindowlist"),
            PpcImportDispatcherTarget::LMGetWindowList
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "LMSetWindowList"),
            PpcImportDispatcherTarget::LMSetWindowList
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "lmsetwindowlist"),
            PpcImportDispatcherTarget::LMSetWindowList
        );
    }
}

#[test]
fn window_property_title_picture_and_low_memory_commands_dispatch_with_canonical_evaluation() {
    for lib in [b"InterfaceLib".as_slice(), b"AppearanceLib".as_slice(), b"CarbonLib".as_slice()] {
        // 1. GetWTitle & SetWTitle
        {
            let pef = synthetic_pef_with_library_import(lib, b"GetWTitle");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            let title_in_ptr = PPC_DATA_BASE + 0x1100;
            let title_out_ptr = PPC_DATA_BASE + 0x1200;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            loaded.memory.add_region(title_in_ptr, vec![0; 256]);
            loaded.memory.add_region(title_out_ptr, vec![0; 256]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);

            assert!(ppc_write_pstring_bytes(&mut loaded.memory, title_in_ptr, b"Test Window Title"));

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "SetWTitle");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = title_in_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "GetWTitle");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = title_out_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(
                ppc_read_pstring_bytes(&mut loaded.memory, title_out_ptr).as_deref(),
                Some(b"Test Window Title".as_slice())
            );
        }

        // 2. GetWRefCon & SetWRefCon
        {
            let pef = synthetic_pef_with_library_import(lib, b"GetWRefCon");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "GetWRefCon");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "SetWRefCon");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0x1234_5678;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "GetWRefCon");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0x1234_5678);
        }

        // 3. SetWindowPic & GetWindowPic
        {
            let pef = synthetic_pef_with_library_import(lib, b"GetWindowPic");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "GetWindowPic");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "SetWindowPic");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0xABCD_EF01;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "GetWindowPic");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0xABCD_EF01);
        }

        // 4. SetWinColor & GetAuxWin
        {
            let pef = synthetic_pef_with_library_import(lib, b"GetAuxWin");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            let aw_out = PPC_DATA_BASE + 0x1300;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            loaded.memory.add_region(aw_out, vec![0; 16]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);

            // Fresh window is tracked, GetAuxWin returns TRUE
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "GetAuxWin");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = aw_out;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 1);

            // SetWinColor installs color table
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "SetWinColor");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0x5555_4444;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            // GetAuxWin returns color table
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "GetAuxWin");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = aw_out;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 1);
            assert_eq!(loaded.memory.read_u32_be(aw_out), Some(0x5555_4444));

            // Untracked window returns FALSE
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0x9999_8888;
            loaded.cpu.gpr[4] = aw_out;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
            assert_eq!(loaded.memory.read_u32_be(aw_out), Some(0));
        }

        // 5. LMGetWindowList & LMSetWindowList
        {
            let pef = synthetic_pef_with_library_import(lib, b"LMGetWindowList");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds1_ptr = PPC_DATA_BASE + 0x1000;
            let bounds2_ptr = PPC_DATA_BASE + 0x1400;
            loaded.memory.add_region(bounds1_ptr, vec![0; 32]);
            loaded.memory.add_region(bounds2_ptr, vec![0; 32]);
            let window1 = create_test_cwindow(&mut loaded, bounds1_ptr, (20, 20, 120, 220), 0, true, u32::MAX);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "LMGetWindowList");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], window1);

            let window2 = create_test_cwindow(&mut loaded, bounds2_ptr, (30, 30, 130, 230), 0, true, u32::MAX);

            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], window2);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "LMSetWindowList");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "LMGetWindowList");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], window1);
        }
    }
}

#[test]
fn import_bindings_classify_window_hit_testing_clipping_and_region_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // FindWindow
        assert_eq!(
            dispatcher_target_for_import(lib, "FindWindow"),
            PpcImportDispatcherTarget::FindWindow
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "findwindow"),
            PpcImportDispatcherTarget::FindWindow
        );

        // PinRect
        assert_eq!(
            dispatcher_target_for_import(lib, "PinRect"),
            PpcImportDispatcherTarget::PinRect
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "pinrect"),
            PpcImportDispatcherTarget::PinRect
        );

        // GetWVariant
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWVariant"),
            PpcImportDispatcherTarget::GetWVariant
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwvariant"),
            PpcImportDispatcherTarget::GetWVariant
        );

        // ClipAbove
        assert_eq!(
            dispatcher_target_for_import(lib, "ClipAbove"),
            PpcImportDispatcherTarget::ClipAbove
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "clipabove"),
            PpcImportDispatcherTarget::ClipAbove
        );

        // SaveOld
        assert_eq!(
            dispatcher_target_for_import(lib, "SaveOld"),
            PpcImportDispatcherTarget::SaveOld
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "saveold"),
            PpcImportDispatcherTarget::SaveOld
        );

        // DrawNew
        assert_eq!(
            dispatcher_target_for_import(lib, "DrawNew"),
            PpcImportDispatcherTarget::DrawNew
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "drawnew"),
            PpcImportDispatcherTarget::DrawNew
        );

        // DragGrayRgn
        assert_eq!(
            dispatcher_target_for_import(lib, "DragGrayRgn"),
            PpcImportDispatcherTarget::DragGrayRgn
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "draggrayrgn"),
            PpcImportDispatcherTarget::DragGrayRgn
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "DragTheRgn"),
            PpcImportDispatcherTarget::DragGrayRgn
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "dragthergn"),
            PpcImportDispatcherTarget::DragGrayRgn
        );
    }
}

#[test]
fn window_hit_testing_clipping_and_region_commands_dispatch_with_canonical_evaluation() {
    for lib in [b"InterfaceLib".as_slice(), b"AppearanceLib".as_slice(), b"CarbonLib".as_slice()] {
        // 1. FindWindow
        {
            let pef = synthetic_pef_with_library_import(lib, b"FindWindow");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            let window_out = PPC_DATA_BASE + 0x1100;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            loaded.memory.add_region(window_out, vec![0xff; 4]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (40, 50, 140, 250), 0, true, u32::MAX);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "FindWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = (80 << 16) | 100;
            loaded.cpu.gpr[4] = window_out;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 3);
            assert_eq!(loaded.memory.read_u32_be(window_out), Some(window));

            // Point outside windows (in desktop area)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = (300 << 16) | 300;
            loaded.cpu.gpr[4] = window_out;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0); // inDesk
            assert_eq!(loaded.memory.read_u32_be(window_out), Some(0));
        }

        // 2. PinRect
        {
            let pef = synthetic_pef_with_library_import(lib, b"PinRect");
            let mut loaded = load_pef_application(&pef).unwrap();
            let rect_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(rect_ptr, vec![0; 32]);
            ppc_write_rect(&mut loaded.memory, rect_ptr, 20, 30, 100, 200).unwrap();

            // Point inside: returned unchanged
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "PinRect");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = rect_ptr;
            loaded.cpu.gpr[4] = (50 << 16) | 80;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], (50 << 16) | 80);

            // Point outside top-right: clamped to top (20) and right - 1 (199)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = rect_ptr;
            loaded.cpu.gpr[4] = (10 << 16) | 250;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], (20 << 16) | 199);

            // Point outside bottom-left: clamped to bottom - 1 (99) and left (30)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = rect_ptr;
            loaded.cpu.gpr[4] = (150 << 16) | 5;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], (99 << 16) | 30);

            // Null rect pointer returns point unchanged
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = (50 << 16) | 80;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], (50 << 16) | 80);
        }

        // 3. GetWVariant
        {
            let pef = synthetic_pef_with_library_import(lib, b"GetWVariant");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0x0023, true, u32::MAX);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "GetWVariant");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 3);
        }

        // 4. ClipAbove
        {
            let pef = synthetic_pef_with_library_import(lib, b"ClipAbove");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds1_ptr = PPC_DATA_BASE + 0x1000;
            let bounds2_ptr = PPC_DATA_BASE + 0x1100;
            loaded.memory.add_region(bounds1_ptr, vec![0; 32]);
            loaded.memory.add_region(bounds2_ptr, vec![0; 32]);

            let window2 = create_test_cwindow(&mut loaded, bounds2_ptr, (50, 50, 150, 150), 0, true, u32::MAX);
            let window1 = create_test_cwindow(&mut loaded, bounds1_ptr, (20, 20, 120, 220), 0, true, u32::MAX);

            loaded.current_gworld.with_mut(|cg| *cg = PPC_MAIN_GWORLD);
            let clip_rgn = loaded.memory.read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET).unwrap();
            let win1_struct = ppc_window_global_structure_bounds(&mut loaded.memory, &loaded.window_list, &loaded.gworlds, window1).unwrap();
            ppc_write_rgn_bbox(&mut loaded.memory, clip_rgn, win1_struct.0, win1_struct.1, win1_struct.2 + 50, win1_struct.3).unwrap();

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "ClipAbove");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window2;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            let updated_bbox = ppc_read_rgn_bbox(&mut loaded.memory, clip_rgn).unwrap();
            assert_eq!(updated_bbox, (win1_struct.2, win1_struct.1, win1_struct.2 + 50, win1_struct.3));
        }

        // 5. SaveOld & DrawNew
        {
            let pef = synthetic_pef_with_library_import(lib, b"SaveOld");
            let mut loaded = load_pef_application(&pef).unwrap();
            let bounds_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(bounds_ptr, vec![0; 32]);
            let window = create_test_cwindow(&mut loaded, bounds_ptr, (20, 20, 120, 220), 0, true, u32::MAX);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "SaveOld");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], window);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "DrawNew");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], window);

            // Null window handled gracefully
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = 1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 6. DragGrayRgn
        {
            let pef = synthetic_pef_with_library_import(lib, b"DragGrayRgn");
            let mut loaded = load_pef_application(&pef).unwrap();
            let slop_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(slop_ptr, vec![0; 32]);
            ppc_write_rect(&mut loaded.memory, slop_ptr, 0, 0, 200, 200).unwrap();

            // Mouse inside slop: delta (mouse - start)
            loaded.process_input.set_mouse_state((70, 95), false);
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(std::str::from_utf8(lib).unwrap(), "DragGrayRgn");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = (50 << 16) | 60;
            loaded.cpu.gpr[5] = 0;
            loaded.cpu.gpr[6] = slop_ptr;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], (20 << 16) | 35);

            // Mouse outside slop: 0x8000_8000
            loaded.process_input.set_mouse_state((250, 250), false);
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = (50 << 16) | 60;
            loaded.cpu.gpr[5] = 0;
            loaded.cpu.gpr[6] = slop_ptr;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0x8000_8000);

            // Null slop_rect_ptr: defaults to in-slop delta
            loaded.process_input.set_mouse_state((70, 95), false);
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = (50 << 16) | 60;
            loaded.cpu.gpr[5] = 0;
            loaded.cpu.gpr[6] = 0;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], (20 << 16) | 35);
        }
    }
}

#[test]
fn import_bindings_classify_window_default_cancel_button_focus_and_region_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // SetWindowDefaultButton
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowDefaultButton"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowDefaultButton)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowdefaultbutton"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowDefaultButton)
        );

        // GetWindowDefaultButton
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowDefaultButton"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowDefaultButton)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowdefaultbutton"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowDefaultButton)
        );

        // SetWindowCancelButton
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowCancelButton"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowCancelButton)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowcancelbutton"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowCancelButton)
        );

        // GetWindowCancelButton
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowCancelButton"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowCancelButton)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowcancelbutton"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowCancelButton)
        );

        // SetUserFocusWindow
        assert_eq!(
            dispatcher_target_for_import(lib, "SetUserFocusWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetUserFocusWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setuserfocuswindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetUserFocusWindow)
        );

        // GetUserFocusWindow
        assert_eq!(
            dispatcher_target_for_import(lib, "GetUserFocusWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetUserFocusWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getuserfocuswindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetUserFocusWindow)
        );

        // GetWindowFromPort
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowFromPort"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowFromPort)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowfromport"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowFromPort)
        );

        // GetWindowRegion
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowRegion"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowRegion)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowregion"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowRegion)
        );

        // GetWindowFeatures
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowFeatures"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowFeatures)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowfeatures"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowFeatures)
        );

        // GetWindowStructureWidths
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowStructureWidths"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowStructureWidths)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowstructurewidths"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowStructureWidths)
        );
    }
}

#[test]
fn window_default_cancel_button_focus_and_region_commands_dispatch_with_canonical_evaluation() {
    for lib in [b"InterfaceLib".as_slice(), b"AppearanceLib".as_slice(), b"CarbonLib".as_slice()] {
        let lib_str = std::str::from_utf8(lib).unwrap();
        let pef = synthetic_pef_with_library_import(lib, b"SetWindowDefaultButton");
        let mut loaded = load_pef_application(&pef).unwrap();
        let bounds_ptr = PPC_DATA_BASE + 0x1000;
        let scratch_ptr = PPC_DATA_BASE + 0x1200;
        let rgn_ptr = PPC_DATA_BASE + 0x1300;
        let rgn_handle = PPC_DATA_BASE + 0x1340;
        loaded.memory.add_region(bounds_ptr, vec![0; 64]);
        loaded.memory.add_region(scratch_ptr, vec![0; 64]);
        loaded.memory.add_region(rgn_ptr, vec![0; 32]);
        loaded.memory.add_region(rgn_handle, vec![0; 4]);
        loaded.memory.write_u32_be(rgn_handle, rgn_ptr).unwrap();

        let window = create_test_cwindow(&mut loaded, bounds_ptr, (40, 50, 140, 250), 0, true, u32::MAX);
        let control_1 = 0x2000_1000;
        let control_2 = 0x2000_2000;

        // 1. SetWindowDefaultButton & GetWindowDefaultButton
        {
            // Initial default button is 0
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowDefaultButton");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(scratch_ptr), Some(0));

            // Set default button to control_1
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowDefaultButton");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = control_1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // Get default button returns control_1
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowDefaultButton");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(scratch_ptr), Some(control_1));

            // Passing window = 0 returns paramErr (-50)
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowDefaultButton");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = control_1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 2. SetWindowCancelButton & GetWindowCancelButton
        {
            // Initial cancel button is 0
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowCancelButton");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(scratch_ptr), Some(0));

            // Set cancel button to control_2
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowCancelButton");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = control_2;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // Get cancel button returns control_2
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowCancelButton");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(scratch_ptr), Some(control_2));

            // Clear cancel button with 0
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowCancelButton");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowCancelButton");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(scratch_ptr), Some(0));
        }

        // 3. SetUserFocusWindow & GetUserFocusWindow
        {
            // Initial user focus window falls back to front window
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetUserFocusWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], window);

            // Set explicit user focus window
            let custom_focus = 0x3000_1000;
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetUserFocusWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = custom_focus;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // GetUserFocusWindow returns explicit focus
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetUserFocusWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], custom_focus);
        }

        // 4. GetWindowFromPort
        {
            // Valid window port returns itself
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowFromPort");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], window);

            // Null port returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 5. GetWindowRegion
        {
            // Structure region (kWindowStructureRgn = 32)
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowRegion");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 32;
            loaded.cpu.gpr[5] = rgn_handle;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            let struct_bbox = ppc_read_rgn_bbox(&mut loaded.memory, rgn_handle).unwrap();
            let expected_struct = ppc_window_global_structure_bounds(
                &mut loaded.memory,
                &loaded.window_list,
                &loaded.gworlds,
                window,
            )
            .unwrap();
            assert_eq!(struct_bbox, expected_struct);

            // Content region (kWindowContentRgn = 33)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 33;
            loaded.cpu.gpr[5] = rgn_handle;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            let content_bbox = ppc_read_rgn_bbox(&mut loaded.memory, rgn_handle).unwrap();
            let expected_content = ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window).unwrap();
            assert_eq!(content_bbox, expected_content);

            // Invalid window = 0 returns paramErr (-50)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = 32;
            loaded.cpu.gpr[5] = rgn_handle;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);

            // Invalid rgn_handle = 0 returns paramErr (-50)
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 32;
            loaded.cpu.gpr[5] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 6. GetWindowFeatures
        {
            let feat_ptr = scratch_ptr;
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowFeatures");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = feat_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(feat_ptr), Some(0x0000_0007));

            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = feat_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 7. GetWindowStructureWidths
        {
            let rect_ptr = scratch_ptr;
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowStructureWidths");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rect(&mut loaded.memory, rect_ptr), Some((20, 1, 1, 1)));

            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }
    }
}

#[test]
fn import_bindings_classify_window_proxy_icon_modified_and_state_rect_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // IsWindowHilited
        assert_eq!(
            dispatcher_target_for_import(lib, "IsWindowHilited"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowHilited)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "iswindowhilited"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowHilited)
        );

        // IsWindowVisible
        assert_eq!(
            dispatcher_target_for_import(lib, "IsWindowVisible"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowVisible)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "iswindowvisible"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowVisible)
        );

        // IsWindowModified
        assert_eq!(
            dispatcher_target_for_import(lib, "IsWindowModified"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowModified)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "iswindowmodified"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowModified)
        );

        // SetWindowModified
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowModified"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowModified)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowmodified"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowModified)
        );

        // GetWindowProxyIcon
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowProxyIcon"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowProxyIcon)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowproxyicon"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowProxyIcon)
        );

        // SetWindowProxyIcon
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowProxyIcon"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowProxyIcon)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowproxyicon"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowProxyIcon)
        );

        // RemoveWindowProxy
        assert_eq!(
            dispatcher_target_for_import(lib, "RemoveWindowProxy"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::RemoveWindowProxy)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "removewindowproxy"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::RemoveWindowProxy)
        );

        // GetWindowIdealUserState
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowIdealUserState"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowIdealUserState)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowidealuserstate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowIdealUserState)
        );

        // SetWindowIdealUserState
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowIdealUserState"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowIdealUserState)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowidealuserstate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowIdealUserState)
        );

        // GetWindowStandardState
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowStandardState"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowStandardState)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowstandardstate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowStandardState)
        );

        // SetWindowStandardState
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowStandardState"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowStandardState)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowstandardstate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowStandardState)
        );

        // IsWindowPathSelectClick
        assert_eq!(
            dispatcher_target_for_import(lib, "IsWindowPathSelectClick"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowPathSelectClick)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "iswindowpathselectclick"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowPathSelectClick)
        );
    }
}

#[test]
fn window_proxy_icon_modified_and_state_rect_commands_dispatch_with_canonical_evaluation() {
    for lib in [b"InterfaceLib".as_slice(), b"AppearanceLib".as_slice(), b"CarbonLib".as_slice()] {
        let lib_str = std::str::from_utf8(lib).unwrap();
        let pef = synthetic_pef_with_library_import(lib, b"IsWindowHilited");
        let mut loaded = load_pef_application(&pef).unwrap();
        let bounds_ptr = PPC_DATA_BASE + 0x1000;
        let scratch_ptr = PPC_DATA_BASE + 0x1200;
        let in_rect_ptr = PPC_DATA_BASE + 0x1300;
        loaded.memory.add_region(bounds_ptr, vec![0; 64]);
        loaded.memory.add_region(scratch_ptr, vec![0; 64]);
        loaded.memory.add_region(in_rect_ptr, vec![0; 64]);

        let window = create_test_cwindow(&mut loaded, bounds_ptr, (40, 50, 140, 250), 0, true, u32::MAX);

        // 1. IsWindowHilited & IsWindowVisible
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "IsWindowHilited");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 1);

            loaded.memory.write_u8(window + PPC_CWINDOW_HILITED_OFFSET, 0).unwrap();
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);

            // window = 0 returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);

            // IsWindowVisible
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "IsWindowVisible");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 1);

            loaded.memory.write_u8(window + PPC_CWINDOW_VISIBLE_OFFSET, 0).unwrap();
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
            loaded.memory.write_u8(window + PPC_CWINDOW_VISIBLE_OFFSET, 1).unwrap();

            // window = 0 returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 2. IsWindowModified & SetWindowModified
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "IsWindowModified");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);

            // SetWindowModified(window, true)
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowModified");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // IsWindowModified returns 1
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "IsWindowModified");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 1);

            // SetWindowModified(window, false)
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowModified");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // IsWindowModified returns 0
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "IsWindowModified");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);

            // window = 0 returns paramErr
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowModified");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = 1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 3. GetWindowProxyIcon, SetWindowProxyIcon, RemoveWindowProxy
        {
            let icon_val = 0x4943_4F4E; // 'ICON'
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowProxyIcon");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(scratch_ptr), Some(0));

            // SetWindowProxyIcon
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowProxyIcon");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = icon_val;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // GetWindowProxyIcon returns icon_val
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowProxyIcon");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(scratch_ptr), Some(icon_val));

            // RemoveWindowProxy
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "RemoveWindowProxy");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // GetWindowProxyIcon returns 0 again
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowProxyIcon");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(scratch_ptr), Some(0));

            // window = 0 returns paramErr
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowProxyIcon");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = icon_val;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 4. GetWindowIdealUserState & SetWindowIdealUserState
        {
            let custom_user_rect = (50, 60, 250, 360);
            ppc_write_rect(&mut loaded.memory, in_rect_ptr, custom_user_rect.0, custom_user_rect.1, custom_user_rect.2, custom_user_rect.3).unwrap();

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowIdealUserState");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = in_rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowIdealUserState");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rect(&mut loaded.memory, scratch_ptr), Some(custom_user_rect));

            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 5. GetWindowStandardState & SetWindowStandardState
        {
            let custom_std_rect = (30, 20, 500, 700);
            ppc_write_rect(&mut loaded.memory, in_rect_ptr, custom_std_rect.0, custom_std_rect.1, custom_std_rect.2, custom_std_rect.3).unwrap();

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowStandardState");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = in_rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowStandardState");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rect(&mut loaded.memory, scratch_ptr), Some(custom_std_rect));

            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 6. IsWindowPathSelectClick
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "IsWindowPathSelectClick");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }
    }
}

#[test]
fn import_bindings_classify_window_invalidation_geometry_and_attribute_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // InvalWindowRect
        assert_eq!(
            dispatcher_target_for_import(lib, "InvalWindowRect"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::InvalWindowRect)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "invalwindowrect"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::InvalWindowRect)
        );

        // InvalWindowRgn
        assert_eq!(
            dispatcher_target_for_import(lib, "InvalWindowRgn"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::InvalWindowRgn)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "invalwindowrgn"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::InvalWindowRgn)
        );

        // ValidWindowRect
        assert_eq!(
            dispatcher_target_for_import(lib, "ValidWindowRect"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ValidWindowRect)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "validwindowrect"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ValidWindowRect)
        );

        // ValidWindowRgn
        assert_eq!(
            dispatcher_target_for_import(lib, "ValidWindowRgn"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ValidWindowRgn)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "validwindowrgn"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ValidWindowRgn)
        );

        // GetWindowPortBounds
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowPortBounds"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowPortBounds)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowportbounds"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowPortBounds)
        );

        // GetWindowBounds
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowBounds"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowBounds)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowbounds"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowBounds)
        );

        // SetWindowBounds
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowBounds"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowBounds)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowbounds"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowBounds)
        );

        // GetWindowGreatestArea
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowGreatestArea"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowGreatestArea)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowgreatestarea"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowGreatestArea)
        );

        // GetWindowAttributes
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowAttributes"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowAttributes)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowattributes"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowAttributes)
        );

        // ChangeWindowAttributes
        assert_eq!(
            dispatcher_target_for_import(lib, "ChangeWindowAttributes"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ChangeWindowAttributes)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "changewindowattributes"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ChangeWindowAttributes)
        );

        // ReshapeCustomWindow
        assert_eq!(
            dispatcher_target_for_import(lib, "ReshapeCustomWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ReshapeCustomWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "reshapecustomwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ReshapeCustomWindow)
        );
    }
}

#[test]
fn window_invalidation_geometry_and_attribute_commands_dispatch_with_canonical_evaluation() {
    for lib in [b"InterfaceLib".as_slice(), b"AppearanceLib".as_slice(), b"CarbonLib".as_slice()] {
        let lib_str = std::str::from_utf8(lib).unwrap();
        let pef = synthetic_pef_with_library_import(lib, b"InvalWindowRect");
        let mut loaded = load_pef_application(&pef).unwrap();
        let bounds_ptr = PPC_DATA_BASE + 0x1000;
        let scratch_ptr = PPC_DATA_BASE + 0x1200;
        let in_rect_ptr = PPC_DATA_BASE + 0x1300;
        let rgn_ptr = PPC_DATA_BASE + 0x1400;
        let rgn_handle = PPC_DATA_BASE + 0x1420;
        loaded.memory.add_region(bounds_ptr, vec![0; 64]);
        loaded.memory.add_region(scratch_ptr, vec![0; 64]);
        loaded.memory.add_region(in_rect_ptr, vec![0; 64]);
        loaded.memory.add_region(rgn_ptr, vec![0; 64]);
        loaded.memory.add_region(rgn_handle, vec![0; 4]);
        loaded.memory.write_u32_be(rgn_handle, rgn_ptr).unwrap();

        let window = create_test_cwindow(&mut loaded, bounds_ptr, (40, 50, 140, 250), 0, true, u32::MAX);
        let update_rgn = loaded.memory.read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET).unwrap();

        // 1. InvalWindowRect & ValidWindowRect
        {
            ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();
            ppc_write_rect(&mut loaded.memory, in_rect_ptr, 10, 10, 50, 60).unwrap();

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "InvalWindowRect");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = in_rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((50, 60, 90, 110)));

            // ValidWindowRect clears it
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "ValidWindowRect");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = in_rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((0, 0, 0, 0)));

            // in_rect = 0 invalidates whole portRect
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "InvalWindowRect");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((40, 50, 140, 250)));

            // in_rect = 0 validates whole portRect
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "ValidWindowRect");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((0, 0, 0, 0)));

            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = in_rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 2. InvalWindowRgn & ValidWindowRgn
        {
            ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();
            ppc_write_rgn_bbox(&mut loaded.memory, rgn_handle, 15, 20, 65, 80).unwrap();

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "InvalWindowRgn");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = rgn_handle;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((55, 70, 105, 130)));

            // ValidWindowRgn clears it
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "ValidWindowRgn");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = rgn_handle;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((0, 0, 0, 0)));

            // rgn_handle = 0 invalidates whole portRect
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "InvalWindowRgn");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((40, 50, 140, 250)));

            // rgn_handle = 0 validates whole portRect
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "ValidWindowRgn");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, update_rgn), Some((0, 0, 0, 0)));

            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = rgn_handle;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 3. GetWindowPortBounds
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowPortBounds");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], scratch_ptr);
            assert_eq!(ppc_read_rect(&mut loaded.memory, scratch_ptr), Some((0, 0, 100, 200)));

            // window = 0 returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 4. GetWindowBounds & SetWindowBounds
        {
            // kWindowContentRgn = 33
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowBounds");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 33;
            loaded.cpu.gpr[5] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rect(&mut loaded.memory, scratch_ptr), Some((40, 50, 140, 250)));

            // SetWindowBounds
            let new_geom = (60, 70, 180, 290);
            ppc_write_rect(&mut loaded.memory, in_rect_ptr, new_geom.0, new_geom.1, new_geom.2, new_geom.3).unwrap();
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowBounds");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 33;
            loaded.cpu.gpr[5] = in_rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // Verify with GetWindowBounds
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowBounds");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 33;
            loaded.cpu.gpr[5] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rect(&mut loaded.memory, scratch_ptr), Some(new_geom));

            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = 33;
            loaded.cpu.gpr[5] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);

            // out_rect = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 33;
            loaded.cpu.gpr[5] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);

            // SetWindowBounds in_rect = 0 returns paramErr
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowBounds");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 33;
            loaded.cpu.gpr[5] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);

            // SetWindowBounds window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = 33;
            loaded.cpu.gpr[5] = in_rect_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 5. GetWindowGreatestArea
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowGreatestArea");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rect(&mut loaded.memory, scratch_ptr), Some((0, 0, 480, 640)));

            // scratch_ptr = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 6. GetWindowAttributes & ChangeWindowAttributes
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowAttributes");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(scratch_ptr), Some(0x0000_0007));

            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);

            // ChangeWindowAttributes
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "ChangeWindowAttributes");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 7. ReshapeCustomWindow
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "ReshapeCustomWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }
    }
}

#[test]
fn import_bindings_classify_window_user_state_flags_and_kind_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // GetWindowDefProc
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowDefProc"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowDefProc)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowdefproc"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowDefProc)
        );

        // GetWindowGoAwayFlag
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowGoAwayFlag"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowGoAwayFlag)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowgoawayflag"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowGoAwayFlag)
        );

        // GetWindowKind
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowKind"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowKind)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowkind"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowKind)
        );

        // GetWindowSpareFlag
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowSpareFlag"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowSpareFlag)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowspareflag"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowSpareFlag)
        );

        // GetWindowUserState
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowUserState"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowUserState)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowuserstate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowUserState)
        );

        // SetWindowKind
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowKind"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowKind)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowkind"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowKind)
        );

        // SetWindowUserState
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowUserState"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowUserState)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowuserstate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowUserState)
        );
    }
}

#[test]
fn window_user_state_flags_and_kind_commands_dispatch_with_canonical_evaluation() {
    for lib in [b"InterfaceLib".as_slice(), b"AppearanceLib".as_slice(), b"CarbonLib".as_slice()] {
        let lib_str = std::str::from_utf8(lib).unwrap();
        let pef = synthetic_pef_with_library_import(lib, b"GetWindowKind");
        let mut loaded = load_pef_application(&pef).unwrap();
        let bounds_ptr = PPC_DATA_BASE + 0x1000;
        let scratch_ptr = PPC_DATA_BASE + 0x1100;
        let window_storage = PPC_DATA_BASE + 0x2000;
        loaded.memory.add_region(PPC_DATA_BASE + 0x1000, vec![0; 0x4000]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 40, 50, 240, 350).unwrap();

        // Create window
        let title_bytes = b"\x07TestWin";
        let title_ptr = PPC_DATA_BASE + 0x1200;
        loaded.memory.write_bytes(title_ptr, title_bytes).unwrap();
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "NewWindow");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window_storage;
        loaded.cpu.gpr[4] = bounds_ptr;
        loaded.cpu.gpr[5] = title_ptr;
        loaded.cpu.gpr[6] = 1; // visible
        loaded.cpu.gpr[7] = 8; // zoomDocProc
        loaded.cpu.gpr[8] = 0xFFFF_FFFF;
        loaded.cpu.gpr[9] = 1; // goAwayFlag = true
        loaded.cpu.gpr[10] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        let window = loaded.cpu.gpr[3];
        assert_ne!(window, 0);

        // 1. GetWindowKind & SetWindowKind
        {
            // Default windowKind for new window is 8 (userKind)
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowKind");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 8);

            // SetWindowKind to 2 (dialogKind)
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowKind");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 2;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);

            // Verify with GetWindowKind
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowKind");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 2);

            // window = 0 returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        }

        // 2. GetWindowGoAwayFlag
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowGoAwayFlag");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 1);

            // window = 0 returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 3. GetWindowSpareFlag
        {
            // Default spareFlag is 0
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowSpareFlag");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);

            // Write 1 to spareFlag byte (offset 113)
            let _ = loaded.memory.write_u8(window + 113, 1);
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 1);

            // window = 0 returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 4. GetWindowUserState & SetWindowUserState
        {
            // SetWindowUserState
            let user_rect = (50, 60, 250, 360);
            ppc_write_rect(&mut loaded.memory, scratch_ptr, 50, 60, 250, 360).unwrap();
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowUserState");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = scratch_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // Read back with GetWindowUserState
            let out_ptr = PPC_DATA_BASE + 0x1300;
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowUserState");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = out_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(ppc_read_rect(&mut loaded.memory, out_ptr), Some(user_rect));

            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = out_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);

            // out_ptr = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }

        // 5. GetWindowDefProc
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowDefProc");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = window;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            // Default defProc handle
            let def_proc = loaded.memory.read_u32_be(window + 126).unwrap_or(0);
            assert_eq!(loaded.cpu.gpr[3], def_proc);

            // window = 0 returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }
    }
}

#[test]
fn import_bindings_classify_window_modality_activation_and_chain_traversal_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // ActiveNonFloatingWindow
        assert_eq!(
            dispatcher_target_for_import(lib, "ActiveNonFloatingWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ActiveNonFloatingWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "activenonfloatingwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ActiveNonFloatingWindow)
        );

        // GetNextWindow
        assert_eq!(
            dispatcher_target_for_import(lib, "GetNextWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetNextWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getnextwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetNextWindow)
        );

        // GetPreviousWindow
        assert_eq!(
            dispatcher_target_for_import(lib, "GetPreviousWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetPreviousWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getpreviouswindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetPreviousWindow)
        );

        // GetWindowContentRgn
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowContentRgn"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowContentRgn)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowcontentrgn"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowContentRgn)
        );

        // GetWindowModality
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowModality"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowModality)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowmodality"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowModality)
        );

        // GetWindowStructureRgn
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowStructureRgn"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowStructureRgn)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowstructurergn"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowStructureRgn)
        );

        // GetWindowUpdateRgn
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowUpdateRgn"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowUpdateRgn)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowupdatergn"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowUpdateRgn)
        );

        // IsWindowActive
        assert_eq!(
            dispatcher_target_for_import(lib, "IsWindowActive"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowActive)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "iswindowactive"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowActive)
        );

        // IsWindowUpdatePending
        assert_eq!(
            dispatcher_target_for_import(lib, "IsWindowUpdatePending"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowUpdatePending)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "iswindowupdatepending"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowUpdatePending)
        );

        // SetWindowModality
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowModality"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowModality)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowmodality"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowModality)
        );
    }
}

#[test]
fn window_modality_activation_and_chain_traversal_commands_dispatch_with_canonical_evaluation() {
    for lib in [b"InterfaceLib".as_slice(), b"AppearanceLib".as_slice(), b"CarbonLib".as_slice()] {
        let lib_str = std::str::from_utf8(lib).unwrap();
        let pef = synthetic_pef_with_library_import(lib, b"GetNextWindow");
        let mut loaded = load_pef_application(&pef).unwrap();
        let bounds_ptr1 = PPC_DATA_BASE + 0x1000;
        let bounds_ptr2 = PPC_DATA_BASE + 0x1050;
        let window_storage1 = PPC_DATA_BASE + 0x2000;
        let window_storage2 = PPC_DATA_BASE + 0x3000;
        let scratch_ptr = PPC_DATA_BASE + 0x1100;
        loaded.memory.add_region(PPC_DATA_BASE + 0x1000, vec![0; 0x5000]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr1, 40, 50, 240, 350).unwrap();
        ppc_write_rect(&mut loaded.memory, bounds_ptr2, 60, 70, 260, 370).unwrap();

        // 1. Create window 1
        let title1 = b"\x04Win1";
        let title_ptr1 = PPC_DATA_BASE + 0x1200;
        loaded.memory.write_bytes(title_ptr1, title1).unwrap();
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "NewWindow");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window_storage1;
        loaded.cpu.gpr[4] = bounds_ptr1;
        loaded.cpu.gpr[5] = title_ptr1;
        loaded.cpu.gpr[6] = 1; // visible
        loaded.cpu.gpr[7] = 0; // documentProc
        loaded.cpu.gpr[8] = 0xFFFF_FFFF;
        loaded.cpu.gpr[9] = 1;
        loaded.cpu.gpr[10] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        let win1 = loaded.cpu.gpr[3];
        assert_ne!(win1, 0);

        // 2. Create window 2 behind window 1
        let title2 = b"\x04Win2";
        let title_ptr2 = PPC_DATA_BASE + 0x1250;
        loaded.memory.write_bytes(title_ptr2, title2).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window_storage2;
        loaded.cpu.gpr[4] = bounds_ptr2;
        loaded.cpu.gpr[5] = title_ptr2;
        loaded.cpu.gpr[6] = 1; // visible
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0; // behind window 1
        loaded.cpu.gpr[9] = 1;
        loaded.cpu.gpr[10] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        let win2 = loaded.cpu.gpr[3];
        assert_ne!(win2, 0);

        // 3. GetNextWindow
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetNextWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], win2);

            // Win2 is last, so nextWindow is 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win2;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0);

            // Null window
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 4. GetPreviousWindow
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetPreviousWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win2;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], win1);

            // Win1 is front, so previous is 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0);

            // Null window
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 5. IsWindowActive
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "IsWindowActive");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 1);

            // Null window
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 6. ActiveNonFloatingWindow
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "ActiveNonFloatingWindow");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], win1);
        }

        // 7. GetWindowStructureRgn, GetWindowContentRgn, GetWindowUpdateRgn
        {
            let struc_rgn = loaded.memory.read_u32_be(win1 + 114).unwrap_or(0);
            let cont_rgn = loaded.memory.read_u32_be(win1 + 118).unwrap_or(0);
            let update_rgn = loaded.memory.read_u32_be(win1 + 122).unwrap_or(0);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowStructureRgn");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], struc_rgn);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowContentRgn");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], cont_rgn);

            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowUpdateRgn");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], update_rgn);

            // Null window returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 8. IsWindowUpdatePending
        {
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "IsWindowUpdatePending");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            // A newly visible window starts with its content pending update.
            assert_eq!(loaded.cpu.gpr[3], 1);

            // Once serviced, no update is pending.
            let update_rgn_handle = loaded.memory.read_u32_be(win1 + 122).unwrap();
            ppc_set_empty_rgn(&mut loaded.memory, update_rgn_handle).unwrap();
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0);

            // Populate update region with non-empty bounds
            let update_rgn_ptr = loaded.memory.read_u32_be(update_rgn_handle).unwrap();
            ppc_write_rect(&mut loaded.memory, update_rgn_ptr + 2, 10, 10, 50, 50).unwrap();

            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 1);

            // Null window returns 0
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }

        // 9. GetWindowModality and SetWindowModality
        {
            let out_kind = scratch_ptr;
            let out_unavail = scratch_ptr + 4;

            // Initially modality is kWindowModalityNone (0)
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowModality");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            loaded.cpu.gpr[4] = out_kind;
            loaded.cpu.gpr[5] = out_unavail;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(out_kind), Some(0));
            assert_eq!(loaded.memory.read_u32_be(out_unavail), Some(0));

            // Set win1 to kWindowModalityAppModal (2)
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowModality");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            loaded.cpu.gpr[4] = 2; // kWindowModalityAppModal
            loaded.cpu.gpr[5] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // Read back win1 modality
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowModality");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            loaded.cpu.gpr[4] = out_kind;
            loaded.cpu.gpr[5] = out_unavail;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(out_kind), Some(2));
            assert_eq!(loaded.memory.read_u32_be(out_unavail), Some(0));

            // Set win2 to kWindowModalityWindowModal (3) targeting win1
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowModality");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win2;
            loaded.cpu.gpr[4] = 3; // kWindowModalityWindowModal
            loaded.cpu.gpr[5] = win1;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);

            // Read back win2 modality
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowModality");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win2;
            loaded.cpu.gpr[4] = out_kind;
            loaded.cpu.gpr[5] = out_unavail;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3] as i16, 0);
            assert_eq!(loaded.memory.read_u32_be(out_kind), Some(3));
            assert_eq!(loaded.memory.read_u32_be(out_unavail), Some(win1));

            // Error cases:
            // window = 0 returns paramErr
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = out_kind;
            loaded.cpu.gpr[5] = out_unavail;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);

            // SetWindowModality with invalid kind returns paramErr
            loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowModality");
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = win1;
            loaded.cpu.gpr[4] = 99; // invalid modality
            loaded.cpu.gpr[5] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3] as i16, -50);
        }
    }
}

#[test]
fn import_bindings_classify_window_property_management_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // ChangeWindowPropertyAttributes
        assert_eq!(
            dispatcher_target_for_import(lib, "ChangeWindowPropertyAttributes"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::ChangeWindowPropertyAttributes
            )
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "changewindowpropertyattributes"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::ChangeWindowPropertyAttributes
            )
        );

        // GetWindowProperty
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowProperty"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowProperty)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowproperty"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowProperty)
        );

        // GetWindowPropertyAttributes
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowPropertyAttributes"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::GetWindowPropertyAttributes
            )
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowpropertyattributes"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::GetWindowPropertyAttributes
            )
        );

        // GetWindowPropertySize
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowPropertySize"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowPropertySize)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowpropertysize"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowPropertySize)
        );

        // RemoveWindowProperty
        assert_eq!(
            dispatcher_target_for_import(lib, "RemoveWindowProperty"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::RemoveWindowProperty)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "removewindowproperty"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::RemoveWindowProperty)
        );

        // SetWindowProperty
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowProperty"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowProperty)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowproperty"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowProperty)
        );
    }
}

#[test]
fn window_property_management_commands_dispatch_with_canonical_evaluation() {
    for lib in [b"InterfaceLib".as_slice(), b"AppearanceLib".as_slice(), b"CarbonLib".as_slice()] {
        let lib_str = std::str::from_utf8(lib).unwrap();
        let pef = synthetic_pef_with_library_import(lib, b"SetWindowProperty");
        let mut loaded = load_pef_application(&pef).unwrap();
        let bounds_ptr1 = PPC_DATA_BASE + 0x1000;
        let bounds_ptr2 = PPC_DATA_BASE + 0x1050;
        let window_storage1 = PPC_DATA_BASE + 0x2000;
        let window_storage2 = PPC_DATA_BASE + 0x3000;
        let scratch_ptr = PPC_DATA_BASE + 0x1100;
        let prop_data_in_ptr = PPC_DATA_BASE + 0x1200;
        let prop_data_out_ptr = PPC_DATA_BASE + 0x1300;
        let out_size_ptr = scratch_ptr;
        let out_attr_ptr = scratch_ptr + 4;

        loaded.memory.add_region(PPC_DATA_BASE + 0x1000, vec![0; 0x5000]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr1, 40, 50, 240, 350).unwrap();
        ppc_write_rect(&mut loaded.memory, bounds_ptr2, 60, 70, 260, 370).unwrap();

        // 1. Create window 1
        let title1 = b"\x04Win1";
        let title_ptr1 = PPC_DATA_BASE + 0x1400;
        loaded.memory.write_bytes(title_ptr1, title1).unwrap();
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "NewWindow");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window_storage1;
        loaded.cpu.gpr[4] = bounds_ptr1;
        loaded.cpu.gpr[5] = title_ptr1;
        loaded.cpu.gpr[6] = 1; // visible
        loaded.cpu.gpr[7] = 0; // documentProc
        loaded.cpu.gpr[8] = 0xFFFF_FFFF;
        loaded.cpu.gpr[9] = 1;
        loaded.cpu.gpr[10] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        let win1 = loaded.cpu.gpr[3];
        assert_ne!(win1, 0);

        // 2. Create window 2
        let title2 = b"\x04Win2";
        let title_ptr2 = PPC_DATA_BASE + 0x1450;
        loaded.memory.write_bytes(title_ptr2, title2).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window_storage2;
        loaded.cpu.gpr[4] = bounds_ptr2;
        loaded.cpu.gpr[5] = title_ptr2;
        loaded.cpu.gpr[6] = 1; // visible
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0xFFFF_FFFF;
        loaded.cpu.gpr[9] = 1;
        loaded.cpu.gpr[10] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        let win2 = loaded.cpu.gpr[3];
        assert_ne!(win2, 0);

        let creator_test = 0x5445_5354; // 'TEST'
        let tag1 = 0x5441_4731; // 'TAG1'
        let tag2 = 0x5441_4732; // 'TAG2'

        // 3. Query non-existent property on win1 -> -5604 (errWindowPropertyNotFound)
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowProperty");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = 16;
        loaded.cpu.gpr[7] = out_size_ptr;
        loaded.cpu.gpr[8] = prop_data_out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -5604);
        assert_eq!(loaded.memory.read_u32_be(out_size_ptr), Some(0));

        // 4. SetWindowProperty(win1, 'TEST', 'TAG1', 4, [0x11, 0x22, 0x33, 0x44])
        loaded.memory.write_bytes(prop_data_in_ptr, &[0x11, 0x22, 0x33, 0x44]).unwrap();
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowProperty");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = 4;
        loaded.cpu.gpr[7] = prop_data_in_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        // 5. GetWindowPropertySize(win1, 'TEST', 'TAG1', out_size_ptr) -> 4
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowPropertySize");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = out_size_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_size_ptr), Some(4));

        // 6. GetWindowProperty(win1, 'TEST', 'TAG1', 16, out_size_ptr, prop_data_out_ptr) -> size 4, data
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowProperty");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = 16;
        loaded.cpu.gpr[7] = out_size_ptr;
        loaded.cpu.gpr[8] = prop_data_out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_size_ptr), Some(4));
        let read_bytes = ppc_memory_read_bytes(&mut loaded.memory, prop_data_out_ptr, 4).unwrap();
        assert_eq!(read_bytes, [0x11, 0x22, 0x33, 0x44]);

        // 7. GetWindowProperty with buffer_size = 2 (truncated copy)
        loaded.memory.write_bytes(prop_data_out_ptr, &[0xAA; 4]).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = 2; // only 2 bytes buffer
        loaded.cpu.gpr[7] = out_size_ptr;
        loaded.cpu.gpr[8] = prop_data_out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_size_ptr), Some(4)); // actual size is still 4
        let read_bytes = ppc_memory_read_bytes(&mut loaded.memory, prop_data_out_ptr, 4).unwrap();
        assert_eq!(read_bytes, [0x11, 0x22, 0xAA, 0xAA]); // only first 2 bytes overwritten

        // 8. Attributes get/change
        // Initial attributes are 0
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowPropertyAttributes");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = out_attr_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_attr_ptr), Some(0));

        // Change attributes: set 0x20
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "ChangeWindowPropertyAttributes");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = 0x20; // to_set
        loaded.cpu.gpr[7] = 0;    // to_clear
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        // Verify updated attributes
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowPropertyAttributes");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = out_attr_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_attr_ptr), Some(0x20));

        // 9. Add property TAG2 to win1 and property TAG1 to win2
        loaded.memory.write_bytes(prop_data_in_ptr, &[0xDE, 0xAD, 0xBE, 0xEF]).unwrap();
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowProperty");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag2;
        loaded.cpu.gpr[6] = 4;
        loaded.cpu.gpr[7] = prop_data_in_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        loaded.memory.write_bytes(prop_data_in_ptr, &[0xCA, 0xFE]).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win2;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = 2;
        loaded.cpu.gpr[7] = prop_data_in_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        // Verify isolation between win1 and win2
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowPropertySize");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = out_size_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.memory.read_u32_be(out_size_ptr), Some(4));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win2;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = out_size_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.memory.read_u32_be(out_size_ptr), Some(2));

        // 10. RemoveWindowProperty(win1, 'TEST', 'TAG1')
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "RemoveWindowProperty");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        // Query removed property -> -5604
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowProperty");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = 16;
        loaded.cpu.gpr[7] = out_size_ptr;
        loaded.cpu.gpr[8] = prop_data_out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -5604);

        // Removing already removed property returns -5604
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "RemoveWindowProperty");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -5604);

        // Check that win1's tag2 and win2's tag1 are still present
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowPropertySize");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag2;
        loaded.cpu.gpr[6] = out_size_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_size_ptr), Some(4));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win2;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = out_size_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_size_ptr), Some(2));

        // 11. Error handling: window == 0 returns paramErr (-50)
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWindowProperty");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = 4;
        loaded.cpu.gpr[7] = prop_data_in_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWindowProperty");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        loaded.cpu.gpr[6] = 16;
        loaded.cpu.gpr[7] = out_size_ptr;
        loaded.cpu.gpr[8] = prop_data_out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "RemoveWindowProperty");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = creator_test;
        loaded.cpu.gpr[5] = tag1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);
    }
}

#[test]
fn import_bindings_classify_window_pic_refcon_variant_port_and_low_memory_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // GetWindowPic
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowPic"),
            PpcImportDispatcherTarget::GetWindowPic
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowpic"),
            PpcImportDispatcherTarget::GetWindowPic
        );

        // SetWindowPic
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowPic"),
            PpcImportDispatcherTarget::SetWindowPic
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowpic"),
            PpcImportDispatcherTarget::SetWindowPic
        );

        // GetWRefCon
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWRefCon"),
            PpcImportDispatcherTarget::GetWRefCon
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwrefcon"),
            PpcImportDispatcherTarget::GetWRefCon
        );

        // SetWRefCon
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWRefCon"),
            PpcImportDispatcherTarget::SetWRefCon
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwrefcon"),
            PpcImportDispatcherTarget::SetWRefCon
        );

        // GetWVariant & GetWindowVariant
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWVariant"),
            PpcImportDispatcherTarget::GetWVariant
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwvariant"),
            PpcImportDispatcherTarget::GetWVariant
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowVariant"),
            PpcImportDispatcherTarget::GetWVariant
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowvariant"),
            PpcImportDispatcherTarget::GetWVariant
        );

        // GetWindowPort
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowPort"),
            PpcImportDispatcherTarget::GetWindowPort
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowport"),
            PpcImportDispatcherTarget::GetWindowPort
        );

        // SetPortWindowPort
        assert_eq!(
            dispatcher_target_for_import(lib, "SetPortWindowPort"),
            PpcImportDispatcherTarget::SetPortWindowPort
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setportwindowport"),
            PpcImportDispatcherTarget::SetPortWindowPort
        );

        // GetAuxWin
        assert_eq!(
            dispatcher_target_for_import(lib, "GetAuxWin"),
            PpcImportDispatcherTarget::GetAuxWin
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getauxwin"),
            PpcImportDispatcherTarget::GetAuxWin
        );

        // LMGetWindowList
        assert_eq!(
            dispatcher_target_for_import(lib, "LMGetWindowList"),
            PpcImportDispatcherTarget::LMGetWindowList
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "lmgetwindowlist"),
            PpcImportDispatcherTarget::LMGetWindowList
        );

        // LMSetWindowList
        assert_eq!(
            dispatcher_target_for_import(lib, "LMSetWindowList"),
            PpcImportDispatcherTarget::LMSetWindowList
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "lmsetwindowlist"),
            PpcImportDispatcherTarget::LMSetWindowList
        );

        // LMGetAuxWinHead
        assert_eq!(
            dispatcher_target_for_import(lib, "LMGetAuxWinHead"),
            PpcImportDispatcherTarget::LMGetAuxWinHead
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "lmgetauxwinhead"),
            PpcImportDispatcherTarget::LMGetAuxWinHead
        );

        // LMSetAuxWinHead
        assert_eq!(
            dispatcher_target_for_import(lib, "LMSetAuxWinHead"),
            PpcImportDispatcherTarget::LMSetAuxWinHead
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "lmsetauxwinhead"),
            PpcImportDispatcherTarget::LMSetAuxWinHead
        );
    }
}

#[test]
fn window_pic_refcon_variant_port_and_low_memory_commands_dispatch_with_canonical_evaluation() {
    for lib in [
        b"InterfaceLib".as_slice(),
        b"AppearanceLib".as_slice(),
        b"CarbonLib".as_slice(),
    ] {
        let lib_str = std::str::from_utf8(lib).unwrap();
        let pef = synthetic_pef_with_library_import(lib, b"GetWRefCon");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1400;
        let bounds_ptr1 = scratch;
        let bounds_ptr2 = scratch + 0x200;
        let out_ctable_ptr = scratch + 0x400;
        loaded.memory.add_region(scratch, vec![0; 0x1000]);

        let win1 =
            create_test_cwindow(&mut loaded, bounds_ptr1, (40, 50, 140, 250), 0, true, u32::MAX);
        let win2 =
            create_test_cwindow(&mut loaded, bounds_ptr2, (60, 70, 160, 270), 19, true, u32::MAX);

        // 1. GetWindowPort & SetPortWindowPort
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowPort");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], win1);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetPortWindowPort");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);

        // 2. RefCon: GetWRefCon and SetWRefCon
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWRefCon");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);

        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "SetWRefCon");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = 0x1234_5678;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);

        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWRefCon");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0x1234_5678);

        // RefCon on NULL window
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);

        // 3. WindowPic: GetWindowPic and SetWindowPic
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowPic");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowPic");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = 0xCAFE_BABE;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowPic");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0xCAFE_BABE);

        // WindowPic on NULL window
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);

        // 4. Variant: GetWVariant & GetWindowVariant
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetWVariant");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win2;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 19 & 0x0F);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowVariant");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win2;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 19 & 0x0F);

        // 5. AuxWin: GetAuxWin
        loaded.imports[0].dispatcher_target = dispatcher_target_for_import(lib_str, "GetAuxWin");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        loaded.cpu.gpr[4] = out_ctable_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 1);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = out_ctable_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);

        // 6. Low-memory: LMGetWindowList and LMSetWindowList
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "LMGetWindowList");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], win2);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "LMSetWindowList");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "LMGetWindowList");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], win1);

        // 7. Low-memory: LMGetAuxWinHead and LMSetAuxWinHead
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "LMGetAuxWinHead");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        let initial_aux_head = loaded.cpu.gpr[3];

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "LMSetAuxWinHead");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0x5566_7788;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "LMGetAuxWinHead");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0x5566_7788);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "LMSetAuxWinHead");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = initial_aux_head;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
    }
}

#[test]
fn import_bindings_classify_window_proxy_icon_modified_features_and_structure_widths_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        // GetWindowFeatures
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowFeatures"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowFeatures)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowfeatures"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowFeatures)
        );

        // GetWindowStructureWidths
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowStructureWidths"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::GetWindowStructureWidths
            )
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowstructurewidths"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::GetWindowStructureWidths
            )
        );

        // IsWindowModified
        assert_eq!(
            dispatcher_target_for_import(lib, "IsWindowModified"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowModified)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "iswindowmodified"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::IsWindowModified)
        );

        // SetWindowModified
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowModified"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowModified)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowmodified"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowModified)
        );

        // GetWindowProxyIcon
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowProxyIcon"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowProxyIcon)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowproxyicon"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowProxyIcon)
        );

        // SetWindowProxyIcon
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowProxyIcon"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowProxyIcon)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowproxyicon"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowProxyIcon)
        );

        // RemoveWindowProxy
        assert_eq!(
            dispatcher_target_for_import(lib, "RemoveWindowProxy"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::RemoveWindowProxy)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "removewindowproxy"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::RemoveWindowProxy)
        );

        // IsWindowPathSelectClick
        assert_eq!(
            dispatcher_target_for_import(lib, "IsWindowPathSelectClick"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::IsWindowPathSelectClick
            )
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "iswindowpathselectclick"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::IsWindowPathSelectClick
            )
        );
    }
}

#[test]
fn window_proxy_icon_modified_features_and_structure_widths_commands_dispatch_with_canonical_evaluation(
) {
    for lib in [
        b"InterfaceLib".as_slice(),
        b"AppearanceLib".as_slice(),
        b"CarbonLib".as_slice(),
    ] {
        let lib_str = std::str::from_utf8(lib).unwrap();
        let pef = synthetic_pef_with_library_import(lib, b"GetWindowFeatures");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1400;
        let bounds_ptr = scratch;
        let out_features_ptr = scratch + 0x200;
        let out_rect_ptr = scratch + 0x210;
        let out_icon_ptr = scratch + 0x220;
        let event_ptr = scratch + 0x230;
        loaded.memory.add_region(scratch, vec![0; 0x1000]);

        let win =
            create_test_cwindow(&mut loaded, bounds_ptr, (40, 50, 140, 250), 0, true, u32::MAX);

        // 1. GetWindowFeatures
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowFeatures");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_features_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(
            loaded.memory.read_u32_be(out_features_ptr),
            Some(0x0000_0007)
        );

        // GetWindowFeatures on NULL window -> paramErr (-50)
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = out_features_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        // 2. GetWindowStructureWidths
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowStructureWidths");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(
            ppc_read_rect(&mut loaded.memory, out_rect_ptr),
            Some((20, 1, 1, 1))
        );

        // GetWindowStructureWidths on NULL window -> paramErr (-50)
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = out_rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        // 3. IsWindowModified & SetWindowModified
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "IsWindowModified");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowModified");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = 1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "IsWindowModified");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 1);

        // Clear modified
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowModified");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "IsWindowModified");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);

        // SetWindowModified on NULL window -> paramErr (-50)
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowModified");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        // 4. WindowProxyIcon: GetWindowProxyIcon, SetWindowProxyIcon, RemoveWindowProxy
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowProxyIcon");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_icon_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_icon_ptr), Some(0));

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowProxyIcon");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = 0xABCD_1234;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowProxyIcon");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_icon_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_icon_ptr), Some(0xABCD_1234));

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "RemoveWindowProxy");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowProxyIcon");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_icon_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_icon_ptr), Some(0));

        // Proxy icon operations on NULL window -> paramErr (-50)
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowProxyIcon");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = out_icon_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowProxyIcon");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0xABCD_1234;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "RemoveWindowProxy");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        // 5. IsWindowPathSelectClick
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "IsWindowPathSelectClick");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = event_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);
    }
}

#[test]
fn import_bindings_classify_window_attributes_focus_buttons_and_reshape_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowAttributes"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowAttributes)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowattributes"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowAttributes)
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "ChangeWindowAttributes"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::ChangeWindowAttributes
            )
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "changewindowattributes"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::ChangeWindowAttributes
            )
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "ReshapeCustomWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ReshapeCustomWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "reshapecustomwindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::ReshapeCustomWindow)
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowDefaultButton"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::GetWindowDefaultButton
            )
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowdefaultbutton"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::GetWindowDefaultButton
            )
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowDefaultButton"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::SetWindowDefaultButton
            )
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowdefaultbutton"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::SetWindowDefaultButton
            )
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowCancelButton"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::GetWindowCancelButton
            )
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowcancelbutton"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::GetWindowCancelButton
            )
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowCancelButton"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::SetWindowCancelButton
            )
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowcancelbutton"),
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::SetWindowCancelButton
            )
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "GetUserFocusWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetUserFocusWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getuserfocuswindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetUserFocusWindow)
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "SetUserFocusWindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetUserFocusWindow)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setuserfocuswindow"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetUserFocusWindow)
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowFromPort"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowFromPort)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowfromport"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowFromPort)
        );
    }
}

#[test]
fn window_attributes_focus_buttons_and_reshape_commands_dispatch_with_canonical_evaluation() {
    for lib in [
        b"InterfaceLib".as_slice(),
        b"AppearanceLib".as_slice(),
        b"CarbonLib".as_slice(),
    ] {
        let lib_str = std::str::from_utf8(lib).unwrap();
        let pef = synthetic_pef_with_library_import(lib, b"GetWindowAttributes");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1400;
        let bounds_ptr = scratch;
        let out_ptr = scratch + 0x200;
        let control_1 = 0x3000_1000;
        let control_2 = 0x3000_2000;
        loaded.memory.add_region(scratch, vec![0; 0x1000]);

        let win =
            create_test_cwindow(&mut loaded, bounds_ptr, (40, 50, 140, 250), 0, true, u32::MAX);

        // 1. GetWindowAttributes & ChangeWindowAttributes
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowAttributes");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(
            loaded.memory.read_u32_be(out_ptr),
            Some(crate::window_manager::WINDOW_ATTRIBUTES_STANDARD)
        );

        // Error cases for GetWindowAttributes
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        // ChangeWindowAttributes: add resizable (0x10), clear close box (0x01)
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "ChangeWindowAttributes");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = crate::window_manager::WINDOW_RESIZABLE_ATTRIBUTE;
        loaded.cpu.gpr[5] = crate::window_manager::WINDOW_CLOSE_BOX_ATTRIBUTE;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        // Query attributes after mutation
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowAttributes");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(
            loaded.memory.read_u32_be(out_ptr),
            Some((0x0007 | 0x0010) & !0x0001)
        );

        // Error case: ChangeWindowAttributes on window = 0
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "ChangeWindowAttributes");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        // 2. ReshapeCustomWindow
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "ReshapeCustomWindow");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        // Error case: ReshapeCustomWindow on window = 0
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        // 3. SetWindowDefaultButton & GetWindowDefaultButton
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowDefaultButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_ptr), Some(0));

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowDefaultButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = control_1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowDefaultButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_ptr), Some(control_1));

        // Error cases for default button
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowDefaultButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = control_1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowDefaultButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        // 4. SetWindowCancelButton & GetWindowCancelButton
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowCancelButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_ptr), Some(0));

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowCancelButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = control_2;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowCancelButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_ptr), Some(control_2));

        // Clear cancel button with 0
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowCancelButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowCancelButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(loaded.memory.read_u32_be(out_ptr), Some(0));

        // Error cases for cancel button
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowCancelButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = control_2;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowCancelButton");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        // 5. SetUserFocusWindow & GetUserFocusWindow
        loaded.window_list.push(win);
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetUserFocusWindow");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], win);

        let explicit_focus = 0x4000_1000;
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetUserFocusWindow");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = explicit_focus;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetUserFocusWindow");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], explicit_focus);

        // Clear explicit focus with 0
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetUserFocusWindow");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetUserFocusWindow");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], win);

        // 6. GetWindowFromPort
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowFromPort");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], win);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);
    }
}

#[test]
fn std_bits_copies_into_the_current_port_like_copy_bits() {
    // StdBits is the CopyBits bottleneck with the current port's bits as
    // destination; its first five arguments omit dstBits.
    fn blit(target: PpcImportDispatcherTarget) -> (Vec<Option<u16>>, [u32; 5]) {
        let std_bits = target == PpcImportDispatcherTarget::StdBits;
        let pef = synthetic_pef_with_import(b"NewCWindow");
        let mut loaded = load_pef_application(&pef).unwrap();
        let bounds_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(bounds_ptr, vec![0; 32]);
        let window = create_test_cwindow(
            &mut loaded,
            bounds_ptr,
            (100, 100, 260, 300),
            0,
            true,
            u32::MAX,
        );
        let front_buffer = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        let bitmap = PPC_DATA_BASE + 0x2000;
        let pixels = bitmap + 64;
        loaded.memory.add_region(bitmap, vec![0; 128]);
        loaded.memory.write_u32_be(bitmap, pixels).unwrap();
        loaded.memory.write_u16_be(bitmap + 4, 8).unwrap();
        ppc_write_rect(&mut loaded.memory, bitmap + 6, 0, 0, 8, 64).unwrap();
        for row in 0..8 {
            loaded
                .memory
                .write_u32_be(pixels + row * 8, 0xf0f0_0ff0)
                .unwrap();
        }
        ppc_write_rect(&mut loaded.memory, bitmap + 20, 0, 0, 8, 64).unwrap();
        ppc_write_rect(&mut loaded.memory, bitmap + 28, 50, 100, 58, 164).unwrap();
        loaded.cpu.gpr[3] = window;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
        let points: Vec<_> = (0..8)
            .flat_map(|y| (0..40).map(move |x| (200 + x, 150 + y)))
            .collect();
        for &point in &points {
            assert!(ppc_quickdraw_write_raw_pixel(
                &mut loaded.memory,
                front_buffer,
                point,
                0x7b,
            ));
        }
        loaded.cpu.gpr[3] = bitmap;
        if std_bits {
            loaded.cpu.gpr[4] = bitmap + 20;
            loaded.cpu.gpr[5] = bitmap + 28;
            loaded.cpu.gpr[6] = 0;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = 0x1234_5678;
        } else {
            loaded.cpu.gpr[4] = window + 2;
            loaded.cpu.gpr[5] = bitmap + 20;
            loaded.cpu.gpr[6] = bitmap + 28;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = 0;
        }
        let arguments = [
            loaded.cpu.gpr[4],
            loaded.cpu.gpr[5],
            loaded.cpu.gpr[6],
            loaded.cpu.gpr[7],
            loaded.cpu.gpr[8],
        ];
        run_test_import(&mut loaded, target);
        let after = [
            loaded.cpu.gpr[4],
            loaded.cpu.gpr[5],
            loaded.cpu.gpr[6],
            loaded.cpu.gpr[7],
            loaded.cpu.gpr[8],
        ];
        if std_bits {
            assert_eq!(
                after, arguments,
                "StdBits must restore its argument registers"
            );
        }
        let painted = points
            .iter()
            .map(|&point| ppc_quickdraw_read_pixel(&mut loaded.memory, front_buffer, point))
            .collect();
        (painted, arguments)
    }

    let (copy_bits, _) = blit(PpcImportDispatcherTarget::CopyBits);
    let (std_bits, _) = blit(PpcImportDispatcherTarget::StdBits);
    assert!(
        copy_bits.iter().any(|pixel| *pixel != Some(0x7b)),
        "the CopyBits reference must paint the destination"
    );
    assert_eq!(std_bits, copy_bits);
}

#[test]
fn import_bindings_classify_window_state_title_greatest_area_and_port_bounds_imports() {
    for lib in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowIdealUserState"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowIdealUserState)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowidealuserstate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowIdealUserState)
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowIdealUserState"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowIdealUserState)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowidealuserstate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowIdealUserState)
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowStandardState"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowStandardState)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowstandardstate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowStandardState)
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowStandardState"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowStandardState)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowstandardstate"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowStandardState)
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowTitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowtitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "GetWTitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwtitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowTitle)
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "SetWindowTitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwindowtitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "SetWTitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowTitle)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "setwtitle"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::SetWindowTitle)
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowGreatestArea"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowGreatestArea)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowgreatestarea"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowGreatestArea)
        );

        assert_eq!(
            dispatcher_target_for_import(lib, "GetWindowPortBounds"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowPortBounds)
        );
        assert_eq!(
            dispatcher_target_for_import(lib, "getwindowportbounds"),
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::GetWindowPortBounds)
        );
    }
}

#[test]
fn window_state_title_greatest_area_and_port_bounds_commands_dispatch_with_canonical_evaluation() {
    for lib in [
        b"InterfaceLib".as_slice(),
        b"AppearanceLib".as_slice(),
        b"CarbonLib".as_slice(),
    ] {
        let lib_str = std::str::from_utf8(lib).unwrap();
        let pef = synthetic_pef_with_library_import(lib, b"GetWindowPortBounds");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1400;
        let bounds_ptr = scratch;
        let rect_ptr = scratch + 0x100;
        let title_in_ptr = scratch + 0x200;
        let title_out_ptr = scratch + 0x300;
        loaded.memory.add_region(scratch, vec![0; 0x1000]);

        let win = create_test_cwindow(&mut loaded, bounds_ptr, (30, 40, 230, 340), 0, true, u32::MAX);

        // 1. GetWindowPortBounds
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowPortBounds");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], rect_ptr);
        assert_eq!(ppc_read_rect(&mut loaded.memory, rect_ptr), Some((0, 0, 200, 300)));

        // Error cases for GetWindowPortBounds
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);

        // 2. GetWindowGreatestArea
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowGreatestArea");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(ppc_read_rect(&mut loaded.memory, rect_ptr), Some((0, 0, 480, 640)));

        // Error case: out_greatest = 0
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        // 3. SetWindowTitle & GetWindowTitle
        assert!(ppc_write_pstring_bytes(&mut loaded.memory, title_in_ptr, b"Canonical Title"));
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowTitle");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = title_in_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowTitle");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = title_out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, title_out_ptr).as_deref(),
            Some(b"Canonical Title".as_slice())
        );

        // Error cases: SetWindowTitle & GetWindowTitle with window = 0
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowTitle");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = title_in_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowTitle");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = title_out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);

        // 4. SetWindowIdealUserState & GetWindowIdealUserState
        let ideal_rect = (55, 65, 255, 365);
        ppc_write_rect(&mut loaded.memory, rect_ptr, ideal_rect.0, ideal_rect.1, ideal_rect.2, ideal_rect.3).unwrap();
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowIdealUserState");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        let out_rect_ptr = scratch + 0x400;
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowIdealUserState");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(ppc_read_rect(&mut loaded.memory, out_rect_ptr), Some(ideal_rect));

        // Error cases: SetWindowIdealUserState / GetWindowIdealUserState with window = 0
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = out_rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowIdealUserState");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        // 5. SetWindowStandardState & GetWindowStandardState
        let std_rect = (35, 25, 435, 595);
        ppc_write_rect(&mut loaded.memory, rect_ptr, std_rect.0, std_rect.1, std_rect.2, std_rect.3).unwrap();
        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowStandardState");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "GetWindowStandardState");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = win;
        loaded.cpu.gpr[4] = out_rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);
        assert_eq!(ppc_read_rect(&mut loaded.memory, out_rect_ptr), Some(std_rect));

        // Error cases: SetWindowStandardState / GetWindowStandardState with window = 0
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = out_rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);

        loaded.imports[0].dispatcher_target =
            dispatcher_target_for_import(lib_str, "SetWindowStandardState");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = rect_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3] as i16, -50);
    }
}
#[test]
fn window_removal_discards_pending_updates_without_consuming_unrelated_events() {
    for operation in [
        PpcImportDispatcherTarget::CloseWindow,
        PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DisposeWindow),
    ] {
        let mut loaded =
            load_pef_application(&synthetic_pef_with_import(b"DisposeWindow")).unwrap();
        let scratch = PPC_DATA_BASE + 0x1400;
        loaded.memory.add_region(scratch, vec![0; 0x100]);
        let other = create_test_cwindow(
            &mut loaded,
            scratch,
            (100, 100, 260, 300),
            0,
            true,
            u32::MAX,
        );
        let removed = create_test_cwindow(
            &mut loaded,
            scratch,
            (120, 120, 220, 220),
            0,
            true,
            u32::MAX,
        );
        let event = |what, message| PpcQueuedEvent {
            what,
            message,
            when: 17,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        };
        loaded.set_event_queue([
            event(6, removed),
            event(3, removed),
            event(6, other),
            event(6, removed),
        ]);
        loaded.cpu.gpr[3] = removed;
        run_test_import(&mut loaded, operation);
        assert!(!loaded.window_list.contains(&removed));
        assert!(!loaded
            .event_queue()
            .iter()
            .any(|e| e.what == 6 && e.message == removed));
        assert!(loaded
            .event_queue()
            .iter()
            .any(|e| e.what == 3 && e.message == removed));
        assert!(loaded
            .event_queue()
            .iter()
            .any(|e| e.what == 6 && e.message == other));

        // Exercise the public event poll after removal: it must deliver a
        // surviving window's update, never the disposed window's reference.
        loaded.cpu.gpr[3] = 1 << 6;
        loaded.cpu.gpr[4] = scratch + 32;
        loaded.cpu.gpr[5] = 0;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::GetNextEvent),
        );
        assert_eq!(loaded.cpu.gpr[3], 1);
        assert_eq!(loaded.memory.read_u16_be(scratch + 32), Some(6));
        assert_eq!(loaded.memory.read_u32_be(scratch + 34), Some(other));
        assert!(loaded
            .event_queue()
            .iter()
            .any(|e| e.what == 3 && e.message == removed));
    }
}

#[test]
fn native_execution_does_not_infer_windows_from_offscreen_gworlds() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TickCount")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, scratch, 0, 0, 16, 16).unwrap();
    loaded.cpu.gpr[3] = scratch + 8;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = scratch;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
    let port = loaded.memory.read_u32_be(scratch + 8).unwrap();
    assert_ne!(port, 0);
    assert!(loaded.window_list.is_empty());
    let address = port + PPC_CWINDOW_NEXT_WINDOW_OFFSET;
    loaded.memory.write_u32_be(address, 0x5a5a_a5a5).unwrap();

    run_test_import(&mut loaded, PpcImportDispatcherTarget::FrontWindow);

    assert!(loaded.window_list.is_empty());
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u32_be(0x09D6), Some(0));
    assert_eq!(loaded.memory.read_u32_be(address), Some(0x5a5a_a5a5));
}

#[test]
fn front_non_floating_window_uses_classes_visibility_and_live_window_order() {
    for library in ["InterfaceLib", "AppearanceLib", "CarbonLib"] {
        let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
            library.as_bytes(),
            b"FrontNonFloatingWindow",
        ))
        .unwrap();
        let target = dispatcher_target_for_import(library, "FrontNonFloatingWindow");
        assert_eq!(
            target,
            PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::FrontNonFloatingWindow,
            )
        );
        assert_eq!(
            dispatcher_target_for_import(library, "frontnonfloatingwindow"),
            target
        );
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], 0);
        let scratch = PPC_DATA_BASE + 0x1400;
        loaded.memory.add_region(scratch, vec![0; 0x100]);
        let back = create_test_cwindow(&mut loaded, scratch, (40, 50, 140, 250), 0, true, u32::MAX);
        let front =
            create_test_cwindow(&mut loaded, scratch, (60, 70, 160, 270), 0, true, u32::MAX);
        let legacy_float = create_test_cwindow(
            &mut loaded,
            scratch,
            (80, 90, 180, 290),
            1985,
            true,
            u32::MAX,
        );
        assert_eq!(loaded.window_list.window_class(legacy_float), Some(5));
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], front);
        // A negative application windowKind is unrelated to the Carbon class.
        loaded
            .memory
            .write_u16_be(front + PPC_CWINDOW_WINDOW_KIND_OFFSET, 0xFFFF)
            .unwrap();
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], front);
        loaded
            .memory
            .write_u8(front + PPC_CWINDOW_VISIBLE_OFFSET, 0)
            .unwrap();
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], back);
        loaded
            .memory
            .write_u8(front + PPC_CWINDOW_VISIBLE_OFFSET, 0xFF)
            .unwrap();
        loaded.window_list.bring_to_front(back);
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], back);
        // CreateNewWindow records the actual class independently of windowKind.
        loaded.cpu.gpr[3] = 5;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = scratch + 8;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::CreateNewWindow),
        );
        assert_eq!(loaded.cpu.gpr[3], 0);
        let carbon_float = loaded.memory.read_u32_be(scratch + 8).unwrap();
        assert_ne!(carbon_float, 0);
        assert_eq!(loaded.window_list.window_class(carbon_float), Some(5));
        loaded
            .memory
            .write_u8(carbon_float + PPC_CWINDOW_VISIBLE_OFFSET, 1)
            .unwrap();
        loaded.window_list.bring_to_front(carbon_float);
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], back);
        for window in [back, front] {
            loaded.cpu.gpr[3] = window;
            run_test_import(
                &mut loaded,
                PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::DisposeWindow),
            );
            assert_eq!(loaded.window_list.window_class(window), None);
        }
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], 0);
    }
}


#[test]
fn window_screen_constraint_weak_import_moves_live_geometry_and_calculates_frame_bounds() {
    for library in ["InterfaceLib", "CarbonLib"] {
        for symbol in ["ConstrainWindowToScreen", "constrainwindowtoscreen"] {
            let loader = synthetic_loader_with_symbol_class(
                library.as_bytes(),
                symbol.as_bytes(),
                0x82,
                &[run_reloc(0x23, 1)],
            );
            let mut loaded = load_pef_application(&synthetic_pef_with_loader(loader)).unwrap();
            let operation = PpcImportDispatcherTarget::LegacyWindow(
                PpcLegacyWindowOperation::ConstrainWindowToScreen,
            );
            assert_eq!(loaded.imports[0].dispatcher_target, operation);
            assert!(loaded.imports[0].weak);
            assert_ne!(loaded.imports[0].address, 0);
            let scratch = PPC_DATA_BASE + 0x1400;
            loaded.memory.add_region(scratch, vec![0; 0x100]);
            let window =
                create_test_cwindow(&mut loaded, scratch, (-40, -80, 60, 120), 0, true, u32::MAX);
            let other =
                create_test_cwindow(&mut loaded, scratch, (40, 50, 90, 150), 0, true, u32::MAX);
            let screen = scratch + 32;
            let output = scratch + 48;
            ppc_write_rect(&mut loaded.memory, screen, 20, 30, 180, 260).unwrap();
            let invoke = |loaded: &mut PpcLoadedApp, region, options, screen, output| {
                loaded.cpu.gpr[3] = window;
                loaded.cpu.gpr[4] = region;
                loaded.cpu.gpr[5] = options;
                loaded.cpu.gpr[6] = screen;
                loaded.cpu.gpr[7] = output;
                run_test_import(loaded, operation.clone());
                loaded.cpu.gpr[3] as i16
            };
            // Calculate-only frame constraint returns a translated structure,
            // without changing the content, window ordering or other window.
            let order = loaded.window_list.windows();
            assert_eq!(invoke(&mut loaded, 32, 2 | 8, screen, output), PPC_NO_ERR);
            assert_eq!(
                ppc_read_rect(&mut loaded.memory, output),
                Some((20, 30, 141, 233))
            );
            assert_eq!(
                ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window),
                Some((-40, -80, 60, 120))
            );
            assert_eq!(loaded.window_list.windows(), order);
            // Real content constraint preserves size and local port origin;
            // outStructure still includes the title and frame.
            let local = ppc_read_rect(&mut loaded.memory, window + 16);
            assert_eq!(invoke(&mut loaded, 33, 2, screen, output), PPC_NO_ERR);
            assert_eq!(
                ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window),
                Some((20, 30, 120, 230))
            );
            assert_eq!(
                ppc_read_rect(&mut loaded.memory, output),
                Some((1, 29, 122, 232))
            );
            assert_eq!(ppc_read_rect(&mut loaded.memory, window + 16), local);
            assert_eq!(
                ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, other),
                Some((40, 50, 90, 150))
            );
            // Already intersecting is sufficient for AllowPartial: no movement.
            ppc_write_rect(&mut loaded.memory, screen, 100, 200, 160, 260).unwrap();
            assert_eq!(invoke(&mut loaded, 33, 2 | 4, screen, 0), PPC_NO_ERR);
            assert_eq!(
                ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window),
                Some((20, 30, 120, 230))
            );
            // Without resizing an oversized window reports the documented fit
            // error. Calculate-only does not apply its hypothetical move.
            assert_eq!(invoke(&mut loaded, 33, 8, screen, output), -5611);
            assert_eq!(
                ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window),
                Some((20, 30, 120, 230))
            );
            // MayResize really shrinks the content to the supplied screen.
            assert_eq!(invoke(&mut loaded, 33, 1 | 2, screen, output), PPC_NO_ERR);
            assert_eq!(
                ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window),
                Some((100, 200, 160, 260))
            );
            assert_eq!(
                ppc_read_rect(&mut loaded.memory, output),
                Some((81, 199, 162, 262))
            );
            // Invalid output is rejected before moving/resizing the window.
            assert_eq!(invoke(&mut loaded, 33, 2, 0, u32::MAX - 3), PPC_PARAM_ERR);
            assert_eq!(
                ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window),
                Some((100, 200, 160, 260))
            );
            // Move beyond the virtual screen using explicit global bounds,
            // then prove a null screen really uses the current display.
            ppc_write_rect(&mut loaded.memory, screen, 900, 900, 960, 960).unwrap();
            assert_eq!(invoke(&mut loaded, 33, 2, screen, 0), PPC_NO_ERR);
            assert_eq!(
                ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window),
                Some((900, 900, 960, 960))
            );
            assert_eq!(invoke(&mut loaded, 33, 2, 0, 0), PPC_NO_ERR);
            let height = ppc_main_screen_height() as i16;
            let width = ppc_main_screen_width() as i16;
            assert_eq!(
                ppc_window_global_content_bounds(&mut loaded.memory, &loaded.gworlds, window),
                Some((height - 60, width - 60, height, width))
            );
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = 33;
            loaded.cpu.gpr[5] = 2;
            loaded.cpu.gpr[6] = 0;
            loaded.cpu.gpr[7] = output;
            run_test_import(&mut loaded, operation.clone());
            assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);
        }
    }
}

#[test]
fn fullscreen_owned_window_storage_creates_real_port_and_releases_fixed_blocks() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewCWindow")).unwrap();
    let shared = loaded.process_memory_manager.0.clone();
    let mut manager = shared.borrow_mut();
    let manager = manager.native_mut();
    let heap = manager.native_heap_state().unwrap();
    let mut cursor = heap.heap_cursor;
    let mut error = heap.last_mem_error;
    let mut handles = manager.native_handle_records().to_vec();
    let old_handles = handles.len();
    let old_ptrs = manager.native_ptr_records().len();
    let device = *loaded.current_gdevice;
    let mut allocator = PpcProcessAllocatorView {
        memory_manager: manager,
    };
    let mut first_cycle_cursor = None;
    for _ in 0..16 {
        let storage = dispatch_window::ppc_new_owned_cwindow(
            PpcNewCWindowParameters {
                storage_ptr: 0,
                bounds: (0, 0, 600, 800),
                visible: true,
                proc_id: 2,
                behind: u32::MAX,
                go_away: false,
                ref_con: 0,
            },
            &mut allocator,
            &mut loaded.memory,
            &mut cursor,
            heap.heap_limit,
            &mut error,
            &mut handles,
            &mut loaded.gworlds,
            &loaded.window_list,
            device,
        )
        .unwrap();
        assert_eq!(
            allocator.memory_manager.native_ptr_records().len(),
            old_ptrs + 3
        );
        assert_eq!(
            loaded.memory.read_u32_be(storage.window + 2),
            Some(storage.pixmap_handle)
        );
        assert_eq!(
            loaded.memory.read_u32_be(storage.pixmap_handle),
            Some(storage.pixmap)
        );
        assert_eq!(loaded.memory.read_u16_be(storage.window + 6), Some(0xc000));
        assert_eq!(
            ppc_read_rect(&mut loaded.memory, storage.window + 16),
            Some((0, 0, 600, 800))
        );
        assert!(loaded
            .gworlds
            .iter()
            .any(|record| record.port == storage.window));
        let mut current = storage.window;
        let mut selected_device = device;
        dispatch_window::ppc_dispose_window(
            &mut allocator,
            &mut loaded.memory,
            &mut cursor,
            heap.heap_limit,
            &mut error,
            &mut handles,
            &mut Vec::new(),
            &mut loaded.gworlds,
            &loaded.window_list,
            &mut VecDeque::new(),
            &mut current,
            &mut selected_device,
            storage.window,
        );
        storage.release(allocator.memory_manager);
        assert_eq!(
            allocator.memory_manager.native_ptr_records().len(),
            old_ptrs
        );
        assert_eq!(handles.len(), old_handles);
        assert!(!loaded
            .gworlds
            .iter()
            .any(|record| record.port == storage.window));
        let released_cursor = allocator
            .memory_manager
            .native_heap_state()
            .unwrap()
            .heap_cursor;
        if let Some(first) = first_cycle_cursor {
            assert_eq!(
                released_cursor, first,
                "repeated fullscreen windows must reuse their storage"
            );
        } else {
            first_cycle_cursor = Some(released_cursor);
        }
    }
}

#[test]
fn fullscreen_owned_window_failure_releases_partial_fixed_storage() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewCWindow")).unwrap();
    let shared = loaded.process_memory_manager.0.clone();
    let mut manager = shared.borrow_mut();
    let manager = manager.native_mut();
    let heap = manager.native_heap_state().unwrap();
    let limit = heap.heap_cursor + PPC_CGRAF_PORT_SIZE + PPC_PIXMAP_SIZE + 16;
    manager.set_application_heap_limit(limit);
    let old_ptrs = manager.native_ptr_records().len();
    let mut cursor = heap.heap_cursor;
    let mut error = 0;
    let mut handles = manager.native_handle_records().to_vec();
    let old_handles = handles.len();
    let mut allocator = PpcProcessAllocatorView {
        memory_manager: manager,
    };
    let storage = dispatch_window::ppc_new_owned_cwindow(
        PpcNewCWindowParameters {
            storage_ptr: 0,
            bounds: (0, 0, 600, 800),
            visible: true,
            proc_id: 2,
            behind: u32::MAX,
            go_away: false,
            ref_con: 0,
        },
        &mut allocator,
        &mut loaded.memory,
        &mut cursor,
        limit,
        &mut error,
        &mut handles,
        &mut loaded.gworlds,
        &loaded.window_list,
        *loaded.current_gdevice,
    );
    assert_eq!(storage, None);
    assert_eq!(error, PPC_MEM_FULL_ERR);
    assert_eq!(
        allocator.memory_manager.native_ptr_records().len(),
        old_ptrs
    );
    assert_eq!(handles.len(), old_handles);
}

#[test]
fn fullscreen_import_creates_guest_window_and_restores_screen_port_menu_cursor() {
    for library in [
        b"QuickTimeLib".as_slice(),
        b"Apple;Carbon;Multimedia".as_slice(),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
            library,
            b"BeginFullScreen",
        ))
        .unwrap();
        assert_eq!(
            loaded.imports[0].dispatcher_target,
            PpcImportDispatcherTarget::QtBeginFullScreen
        );
        let end = load_pef_application(&synthetic_pef_with_library_import(
            library,
            b"EndFullScreen",
        ))
        .unwrap();
        assert_eq!(
            end.imports[0].dispatcher_target,
            PpcImportDispatcherTarget::QtEndFullScreen
        );
        let scratch = PPC_DATA_BASE + 0x1400;
        loaded.memory.add_region(scratch, vec![0; 0x100]);
        let previous = create_test_cwindow(
            &mut loaded,
            scratch + 64,
            (40, 50, 140, 250),
            0,
            true,
            u32::MAX,
        );
        let previous_device = *loaded.current_gdevice;
        let old_windows = loaded.window_list.with_ref(|windows| windows.to_vec());
        let old_cursor = loaded.cursor_state.level();
        let front =
            ppc_live_front_buffer_for_gworld(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
                .unwrap();
        let sample = front.base_addr + front.row_bytes * 80 + 80;
        loaded.memory.write_u8(sample, 0x33).unwrap();
        let old_menu_height = loaded.memory.read_u16_be(PPC_MBAR_HEIGHT_ADDR).unwrap();
        let pointers = loaded
            .process_memory_manager
            .0
            .borrow_mut()
            .native_mut()
            .native_ptr_records()
            .len();
        loaded.memory.write_u16_be(scratch + 8, 640).unwrap();
        loaded.memory.write_u16_be(scratch + 10, 480).unwrap();
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = scratch + 8;
        loaded.cpu.gpr[6] = scratch + 10;
        loaded.cpu.gpr[7] = scratch + 4;
        loaded.cpu.gpr[8] = 0;
        loaded.cpu.gpr[9] = 1;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QtBeginFullScreen);
        assert_eq!(loaded.cpu.gpr[3], 0);
        let state = loaded.memory.read_u32_be(scratch).unwrap();
        let window = loaded.memory.read_u32_be(scratch + 4).unwrap();
        assert_ne!(state, 0);
        assert_ne!(window, 0);
        assert_ne!(window, previous);
        assert_eq!(*loaded.current_gworld, window);
        assert!(loaded
            .window_list
            .with_ref(|windows| windows.to_vec())
            .contains(&window));
        let pixmap_handle = loaded.memory.read_u32_be(window + 2).unwrap();
        assert_ne!(loaded.memory.read_u32_be(pixmap_handle), Some(0));
        assert_eq!(
            loaded.memory.read_u16_be(scratch + 8),
            Some(front.width as u16)
        );
        assert_eq!(
            loaded.memory.read_u16_be(scratch + 10),
            Some(front.height as u16)
        );
        assert!(loaded.toolbox_startup.host_menu_bar_hidden);
        assert_eq!(loaded.memory.read_u16_be(PPC_MBAR_HEIGHT_ADDR), Some(0));
        assert_eq!(loaded.cursor_state.level(), old_cursor - 1);
        assert_ne!(loaded.memory.read_u8(sample), Some(0x33));
        loaded.cpu.gpr[3] = state;
        loaded.cpu.gpr[4] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QtEndFullScreen);
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(*loaded.current_gworld, previous);
        assert_eq!(*loaded.current_gdevice, previous_device);
        assert_eq!(
            loaded.window_list.with_ref(|windows| windows.to_vec()),
            old_windows
        );
        assert_eq!(loaded.memory.read_u8(sample), Some(0x33));
        assert_eq!(
            loaded.memory.read_u16_be(PPC_MBAR_HEIGHT_ADDR),
            Some(old_menu_height)
        );
        assert!(!loaded.toolbox_startup.host_menu_bar_hidden);
        assert_eq!(loaded.cursor_state.level(), old_cursor);
        assert!(loaded.toolbox_startup.fullscreen.is_none());
        assert_eq!(
            loaded
                .process_memory_manager
                .0
                .borrow_mut()
                .native_mut()
                .native_ptr_records()
                .len(),
            pointers
        );
        loaded.cpu.gpr[3] = state;
        loaded.cpu.gpr[4] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QtEndFullScreen);
        assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);
    }
}

#[test]
fn fullscreen_preflight_and_invalid_outputs_leave_guest_state_unchanged() {
    let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
        b"QuickTimeLib",
        b"BeginFullScreen",
    ))
    .unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0xa5; 0x100]);
    let port = *loaded.current_gworld;
    let windows = loaded.window_list.with_ref(|windows| windows.to_vec());
    let menu = loaded.memory.read_u16_be(PPC_MBAR_HEIGHT_ADDR);
    loaded.memory.write_u16_be(scratch + 8, 640).unwrap();
    loaded.memory.write_u16_be(scratch + 10, 480).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = scratch + 10;
    loaded.cpu.gpr[7] = u32::MAX;
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtBeginFullScreen);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u32_be(scratch), Some(0xa5a5a5a5));
    assert_eq!(*loaded.current_gworld, port);
    assert_eq!(
        loaded.window_list.with_ref(|windows| windows.to_vec()),
        windows
    );
    assert_eq!(loaded.memory.read_u16_be(PPC_MBAR_HEIGHT_ADDR), menu);
    assert!(loaded.toolbox_startup.fullscreen.is_none());
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = scratch + 10;
    loaded.cpu.gpr[7] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtBeginFullScreen);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);
    assert_eq!(loaded.memory.read_u32_be(scratch), Some(0xa5a5a5a5));
    assert_eq!(*loaded.current_gworld, port);
    assert!(loaded.toolbox_startup.fullscreen.is_none());
}

#[test]
fn select_window_preserves_current_port_and_device() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SelectWindow")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let selected = create_test_cwindow(&mut loaded, scratch, (20, 20, 120, 220), 0, true, u32::MAX);
    let current = create_test_cwindow(&mut loaded, scratch, (40, 50, 140, 250), 0, true, u32::MAX);
    let device = *loaded.current_gdevice;
    loaded.cpu.gpr[3] = selected;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SelectWindow);
    assert_eq!(*loaded.current_gworld, current);
    assert_eq!(*loaded.current_gdevice, device);
    assert_eq!(ppc_front_visible_process_window(&mut loaded.memory, &loaded.window_list), Some(selected));
}

#[test]
fn select_window_posts_deactivate_and_activate_events() {
    // Odyssey selects its character window from a key press and shows the
    // list scroll bars only from its activateEvt handler (IM:I I-286).
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SelectWindow")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let selected = create_test_cwindow(&mut loaded, scratch, (20, 20, 120, 220), 0, true, u32::MAX);
    let previous = create_test_cwindow(&mut loaded, scratch, (40, 250, 140, 450), 0, true, u32::MAX);
    loaded.event_queue.clear();
    loaded.cpu.gpr[3] = selected;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SelectWindow);
    let activations: Vec<(u32, u16)> = loaded
        .event_queue
        .iter()
        .filter(|event| event.what == 8)
        .map(|event| (event.message, event.modifiers & 1))
        .collect();
    assert_eq!(activations, vec![(previous, 0), (selected, 1)]);

    // Selecting the already active window generates no activation events.
    loaded.event_queue.clear();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SelectWindow);
    assert!(!loaded.event_queue.iter().any(|event| event.what == 8));
}

#[test]
fn classic_window_creation_preserves_port_for_hidden_and_backmost_windows() {
    use PpcImportDispatcherTarget as T;
    for target in [T::NewCWindow, T::LegacyWindow(PpcLegacyWindowOperation::NewWindow)] {
        for (visible, behind, preserve) in [
            (false, u32::MAX, true),
            (true, 0, true),
            (true, u32::MAX, false),
        ] {
            let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewCWindow")).unwrap();
            let scratch = PPC_DATA_BASE + 0x1400;
            loaded.memory.add_region(scratch, vec![0; 0x100]);
            ppc_write_rect(&mut loaded.memory, scratch, 40, 50, 140, 250).unwrap();
            let old_port = create_test_cwindow(
                &mut loaded, scratch, (20, 20, 120, 220), 0, true, u32::MAX,
            );
            let old_device = *loaded.current_gdevice;
            ppc_write_rect(&mut loaded.memory, scratch, 40, 50, 140, 250).unwrap();
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = scratch;
            loaded.cpu.gpr[5] = 0;
            loaded.cpu.gpr[6] = u32::from(visible);
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = behind;
            loaded.cpu.gpr[9] = 1;
            loaded.cpu.gpr[10] = 0;
            run_test_import(&mut loaded, target.clone());
            let window = loaded.cpu.gpr[3];
            assert_ne!(window, 0);
            assert_eq!(
                *loaded.current_gworld,
                if preserve { old_port } else { window },
                "{target:?}, visible={visible}, behind={behind:#x}"
            );
            if preserve {
                assert_eq!(*loaded.current_gdevice, old_device);
            }
        }
    }
}

#[test]
fn resource_window_creation_preserves_port_for_hidden_and_backmost_windows() {
    use PpcImportDispatcherTarget as T;
    for target in [T::GetNewCWindow, T::LegacyWindow(PpcLegacyWindowOperation::GetNewWindow)] {
        for (visible, behind, preserve) in [
            (false, u32::MAX, true),
            (true, 0, true),
            (true, u32::MAX, false),
        ] {
            let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetNewCWindow")).unwrap();
            let scratch = PPC_DATA_BASE + 0x1400;
            loaded.memory.add_region(scratch, vec![0; 0x100]);
            let old_port = create_test_cwindow(
                &mut loaded, scratch, (20, 20, 120, 220), 0, true, u32::MAX,
            );
            let old_device = *loaded.current_gdevice;
            let current_resource_refnum = *loaded.process_file_system.current_resource_file;
            loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: "Test App".to_string(),
                res_type: u32::from_be_bytes(*b"WIND"),
                res_id: 1000,
                name: Vec::new(),
                data: test_wind_resource((40, 50, 140, 250), 0, visible, true, 0, b"Test").into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
            loaded.cpu.gpr[3] = 1000;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = behind;
            run_test_import(&mut loaded, target.clone());
            let window = loaded.cpu.gpr[3];
            assert_ne!(window, 0);
            assert_eq!(
                *loaded.current_gworld,
                if preserve { old_port } else { window },
                "{target:?}, visible={visible}, behind={behind:#x}"
            );
            if preserve {
                assert_eq!(*loaded.current_gdevice, old_device);
            }
        }
    }
}

#[path = "quicktime_align_window.rs"]
mod align_window_tests;

#[test]
fn alternate_dialog_initializes_opaque_content_on_kiosk_stage() {
    for (depth, visible) in [(8, true), (16, true), (8, false), (16, false)] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewCWindow")).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[4] = depth;
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = 1;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);
        loaded.toolbox_startup.host_menu_bar_hidden = true;
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        let black =
            ppc_physical_screen_color_pixel(front, PPC_RGB_BLACK, &loaded.screen_clut).unwrap();
        let white =
            ppc_physical_screen_color_pixel(front, PPC_RGB_WHITE, &loaded.screen_clut).unwrap();
        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (150, 150), black);
        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (100, 99), white);
        let scratch = PPC_DATA_BASE + 0x1400;
        loaded.memory.add_region(scratch, vec![0; 0x100]);
        let window = create_test_cwindow(
            &mut loaded,
            scratch,
            (100, 100, 220, 320),
            3,
            visible,
            u32::MAX,
        );
        if !visible {
            assert_eq!(
                ppc_quickdraw_read_pixel(&mut loaded.memory, front, (150, 150)),
                Some(black)
            );
            loaded.cpu.gpr[3] = window;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::ShowWindow);
        }
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (100, 99)),
            Some(black),
            "alternate dialog frame must remain visible in kiosk mode"
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (150, 150)),
            Some(white),
            "{depth}bpp alternate dialog must erase its content independently of desktop colors"
        );
        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (150, 150), black);
        ppc_draw_existing_window_frame(
            &mut loaded.memory,
            &loaded.gworlds,
            &loaded.window_list,
            window,
            true,
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (150, 150)),
            Some(black),
            "redrawing the frame must retain application content"
        );
    }
}

#[test]
fn alternate_dialog_initialization_preserves_windows_above_it() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewCWindow")).unwrap();
    loaded.toolbox_startup.host_menu_bar_hidden = true;
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let front_window = create_test_cwindow(
        &mut loaded,
        scratch,
        (120, 130, 180, 230),
        0,
        true,
        u32::MAX,
    );
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let black = ppc_physical_screen_color_pixel(front, PPC_RGB_BLACK, &loaded.screen_clut).unwrap();
    let white = ppc_physical_screen_color_pixel(front, PPC_RGB_WHITE, &loaded.screen_clut).unwrap();
    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (150, 150), black);
    create_test_cwindow(
        &mut loaded,
        scratch,
        (100, 100, 220, 320),
        3,
        true,
        front_window,
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (110, 110)),
        Some(white),
        "exposed alternate-dialog content must initialize"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (150, 150)),
        Some(black),
        "initialization must not erase the window above the dialog"
    );
}

#[test]
fn update_event_recurs_until_the_update_region_is_empty() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetNextEvent")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let window = create_test_cwindow(&mut loaded, scratch, (40, 50, 140, 250), 0, true, u32::MAX);
    let update_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, update_rgn, 0, 0, 10, 10);
    loaded.set_event_queue([PpcQueuedEvent {
        what: 6,
        message: window,
        when: 0,
        where_v: 0,
        where_h: 0,
        modifiers: 0,
    }]);
    let event = scratch + 0x80;

    loaded.cpu.gpr[3] = 0xFFFF;
    loaded.cpu.gpr[4] = event;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::GetNextEvent),
    );
    assert_eq!(loaded.memory.read_u16_be(event), Some(6));
    assert!(loaded.event_queue().iter().any(|queued| queued.what == 6));

    ppc_write_rgn_bbox(&mut loaded.memory, update_rgn, 0, 0, 0, 0);
    loaded.cpu.gpr[3] = 0xFFFF;
    loaded.cpu.gpr[4] = event;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::GetNextEvent),
    );
    assert!(!loaded.event_queue().iter().any(|queued| queued.what == 6));
}

#[test]
fn update_event_does_not_recur_for_a_hidden_window() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetNextEvent")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let window = create_test_cwindow(&mut loaded, scratch, (40, 50, 140, 250), 0, false, u32::MAX);
    let update_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, update_rgn, 0, 0, 10, 10);
    loaded.set_event_queue([PpcQueuedEvent {
        what: 6,
        message: window,
        when: 0,
        where_v: 0,
        where_h: 0,
        modifiers: 0,
    }]);

    loaded.cpu.gpr[3] = 0xFFFF;
    loaded.cpu.gpr[4] = scratch + 0x80;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::GetNextEvent),
    );
    assert!(!loaded.event_queue().iter().any(|queued| queued.what == 6));
}

#[test]
fn alt_dbox_window_frames_content_with_one_pixel_border_and_two_pixel_shadow() {
    // Domain shows its splash PICT in a NewCWindow with altDBoxProc (3). The
    // PPC WDEF gave it a six-pixel structure and painted that band white
    // around the black artwork, which 68K and the original WDEF never draw.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let front =
        ppc_live_front_buffer_for_gworld(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
            .unwrap();
    let framebuffer_len = usize::try_from(front.row_bytes * front.height).unwrap();
    loaded
        .memory
        .write_bytes(front.base_addr, &vec![0x5a; framebuffer_len])
        .unwrap();
    let desktop = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (90, 90)).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    let window = create_test_cwindow(&mut loaded, scratch, (100, 100, 200, 300), 3, true, u32::MAX);

    let structure = ppc_window_global_structure_bounds(
        &mut loaded.memory,
        &loaded.window_list,
        &loaded.gworlds,
        window,
    );
    assert_eq!(structure, Some((99, 99, 203, 303)));
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, window).unwrap();
    let black =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK).unwrap();
    let pixel = |loaded: &mut PpcLoadedApp, h: i32, v: i32| {
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (h, v)).unwrap()
    };
    // One-pixel frame hugging the content on every side.
    for (h, v) in [(99, 150), (200, 99), (300, 150), (200, 200)] {
        assert_eq!(pixel(&mut loaded, h, v), black, "frame at ({h},{v})");
    }
    // Two-pixel drop shadow below and to the right of the frame.
    for (h, v) in [(301, 150), (302, 150), (200, 201), (200, 202)] {
        assert_eq!(pixel(&mut loaded, h, v), black, "shadow at ({h},{v})");
    }
    // Nothing is painted beyond the frame on the top and left.
    for (h, v) in [(98, 150), (94, 150), (200, 98), (200, 94), (303, 150), (200, 203)] {
        assert_eq!(pixel(&mut loaded, h, v), desktop, "outside at ({h},{v})");
    }
}

#[test]
fn plain_dbox_window_frames_content_with_one_pixel_border() {
    // Please Shoot Me's registration-code dialog (DLOG 135) is a plainDBox.
    // The PPC WDEF drew no frame for procID 2, so the grey dialog merged
    // into the nag dialog behind it; 68K draws the one-pixel border.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let front =
        ppc_live_front_buffer_for_gworld(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
            .unwrap();
    let framebuffer_len = usize::try_from(front.row_bytes * front.height).unwrap();
    loaded
        .memory
        .write_bytes(front.base_addr, &vec![0x5a; framebuffer_len])
        .unwrap();
    let desktop = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (90, 90)).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    let window = create_test_cwindow(&mut loaded, scratch, (100, 100, 200, 300), 2, true, u32::MAX);

    let structure = ppc_window_global_structure_bounds(
        &mut loaded.memory,
        &loaded.window_list,
        &loaded.gworlds,
        window,
    );
    assert_eq!(structure, Some((99, 99, 201, 301)));
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, window).unwrap();
    let black =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK).unwrap();
    let pixel = |loaded: &mut PpcLoadedApp, h: i32, v: i32| {
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (h, v)).unwrap()
    };
    for (h, v) in [(99, 150), (200, 99), (300, 150), (200, 200), (99, 99), (300, 200)] {
        assert_eq!(pixel(&mut loaded, h, v), black, "frame at ({h},{v})");
    }
    // No shadow or wider band beyond the one-pixel frame.
    for (h, v) in [(98, 150), (200, 98), (301, 150), (200, 201), (302, 150), (200, 202)] {
        assert_eq!(pixel(&mut loaded, h, v), desktop, "outside at ({h},{v})");
    }
}

#[test]
fn new_visible_cwindow_leaves_bytes_after_an_open_cport_port_alone() {
    // OpenCPort ports are 108-byte CGrafPorts with no WindowRecord fields.
    // Prince of Destruction allocates its offscreen ports back to back, so
    // the "visible" and "hilited" bytes of one port (+110, +111) are the
    // portPixMap handle of the next. Creating a visible window used to treat
    // the first port as the previous front window and clear its "hilited"
    // byte, corrupting its neighbour's PixMap handle.
    let pef = synthetic_pef_with_import(b"OpenCPort");
    let mut loaded = load_pef_application(&pef).unwrap();
    let port = PPC_DATA_BASE + 0x7000;
    loaded.memory.add_region(port, vec![0; 2 * PPC_GRAF_PORT_SIZE as usize]);
    let neighbour_pixmap_handle = 0x030e_50c0;
    loaded
        .memory
        .write_u32_be(port + PPC_GRAF_PORT_SIZE + 2, neighbour_pixmap_handle)
        .unwrap();
    loaded.cpu.gpr[3] = port;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpenCPort);
    assert!(loaded.gworlds.iter().any(|record| record.port == port));

    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 109, 145, 491, 655).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 2;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);

    let window = loaded.cpu.gpr[3];
    assert_ne!(window, 0);
    assert_eq!(
        loaded.memory.read_u32_be(port + PPC_GRAF_PORT_SIZE + 2),
        Some(neighbour_pixmap_handle)
    );
    assert_eq!(
        ppc_front_visible_window(&mut loaded.memory, &loaded.gworlds, &loaded.window_list),
        Some(window)
    );
}

#[test]
fn window_vis_region_excludes_the_menu_bar_outside_gray_rgn() {
    // GrayRgn starts below the menu bar, so a backdrop window placed at the
    // top of the screen (Diamonds 3D, HeartQuest) must leave the menu bar
    // visible; hiding the menu bar (MBarHeight 0) lifts the restriction.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let height = ppc_main_screen_height() as i16;
    let width = ppc_main_screen_width() as i16;
    assert_eq!(loaded.memory.read_u16_be(PPC_MBAR_HEIGHT_ADDR), Some(20));

    let window =
        create_test_cwindow(&mut loaded, bounds_ptr, (0, 0, height, width), 2, true, u32::MAX);
    let vis_rgn = loaded.memory.read_u32_be(window + PPC_CGRAF_PORT_VIS_RGN_OFFSET).unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((20, 0, height, width))
    );

    loaded.memory.write_u16_be(PPC_MBAR_HEIGHT_ADDR, 0).unwrap();
    let full =
        create_test_cwindow(&mut loaded, bounds_ptr, (0, 0, height, width), 2, true, u32::MAX);
    let full_vis = loaded.memory.read_u32_be(full + PPC_CGRAF_PORT_VIS_RGN_OFFSET).unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, full_vis),
        Some((0, 0, height, width))
    );
}

#[test]
fn window_frame_under_the_menu_bar_leaves_the_menu_bar_pixels() {
    // The WDEF draws through the Window Manager port clipped to GrayRgn, so a
    // title bar tucked under the menu bar (Odyssey's "Hidden Message") must
    // not paint over the menu bar.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, (300, 12), PPC_RGB_WHITE);
    let menu_pixel = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (300, 12));

    create_test_cwindow(&mut loaded, bounds_ptr, (26, 100, 200, 500), 0, true, u32::MAX);

    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (300, 12)),
        menu_pixel,
        "title bar must stay below the menu bar",
    );
    // The part of the title bar below the menu bar is still drawn.
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (99, 22)),
        ppc_physical_screen_color_pixel(front, PPC_RGB_BLACK, &loaded.screen_clut),
    );
}

#[test]
fn application_definition_structure_regions_follow_their_window() {
    // An application WDEF calculates its own structure region (wCalcRgns,
    // Macintosh Toolbox Essentials (1992), p. 4-123). The native Window
    // Manager keeps that region's margins and shape as the window moves,
    // rather than replacing it with a standard frame.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, scratch, 60, 60, 100, 160).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 128 * 16 + 5;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    let window = loaded.cpu.gpr[3];
    assert_ne!(window, 0);
    let structure_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_STRUCTURE_RGN_OFFSET)
        .unwrap();
    // The definition's region: an 11-pixel drag strip above the content,
    // a one-pixel frame, and a two-pixel shadow along the bottom.
    let words: [i16; 20] = [
        40, 49, 59, 103, 163, // size and bounding box
        49, 59, 161, 32767, // frame rows
        101, 59, 62, 161, 163, 32767, // shadow rows
        103, 62, 163, 32767, // end of shadow
        32767,
    ];
    let storage: Vec<u8> = words.iter().flat_map(|word| word.to_be_bytes()).collect();
    let mut last_mem_error = PPC_NO_ERR;
    assert_eq!(
        ppc_write_region_storage(
            None,
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            &mut last_mem_error,
            test_handles!(loaded),
            structure_rgn,
            &storage,
        ),
        PPC_NO_ERR
    );

    let moved = (70, 80, 110, 180);
    assert_eq!(
        ppc_window_structure_for_content(&mut loaded.memory, &loaded.window_list, window, moved),
        (59, 79, 113, 183)
    );
    ppc_update_window_manager_regions(&mut loaded.memory, &loaded.window_list, window, moved)
        .unwrap();
    let content_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_CONTENT_RGN_OFFSET)
        .unwrap();
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, content_rgn), Some(moved));
    // Moving keeps the region's shape: every coordinate shifts by the
    // content's offset of (10, 20).
    let structure_ptr = loaded.memory.read_u32_be(structure_rgn).unwrap();
    let moved_words: Vec<i16> = (0..20)
        .map(|index| loaded.memory.read_u16_be(structure_ptr + index * 2).unwrap() as i16)
        .collect();
    assert_eq!(
        moved_words,
        [
            40, 59, 79, 113, 183, 59, 79, 181, 32767, 111, 79, 82, 181, 183, 32767, 113, 82,
            183, 32767, 32767,
        ]
    );

    // A standard definition keeps its fixed frame geometry.
    // QuickDraw coordinates are signed words, but a valid rect can span
    // more than i16::MAX pixels.
    let wide = (70, -20000, 110, 20000);
    ppc_update_window_manager_regions(&mut loaded.memory, &loaded.window_list, window, wide)
        .unwrap();
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, content_rgn), Some(wide));
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, content_rgn),
        Some(wide)
    );
    assert_eq!(
        ppc_window_structure_for_content(
            &mut loaded.memory,
            &loaded.window_list,
            PPC_MAIN_GWORLD,
            moved
        ),
        ppc_window_structure_bounds(0, moved)
    );
}

#[test]
fn get_aux_win_with_nil_window_returns_the_default_auxiliary_record() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetAuxWin")).unwrap();
    let out = PPC_DATA_BASE + 0x1300;
    loaded.memory.add_region(out, vec![0xAA; 4]);

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetAuxWin);

    // FALSE identifies the default record. The output is still a valid handle.
    assert_eq!(loaded.cpu.gpr[3], 0);
    let handle = loaded.memory.read_u32_be(out).unwrap();
    assert_ne!(handle, 0);
    let record = loaded.memory.read_u32_be(handle).unwrap();
    assert_ne!(record, 0);
    assert_eq!(loaded.memory.read_u32_be(record + 4), Some(0));
    let color_table = loaded.memory.read_u32_be(record + 8).unwrap();
    assert_ne!(color_table, 0);
    let table = loaded.memory.read_u32_be(color_table).unwrap();
    assert_eq!(loaded.memory.read_u16_be(table + 10), Some(u16::MAX));

    let heap_cursor = loaded.heap_cursor();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetAuxWin);
    assert_eq!(loaded.memory.read_u32_be(out), Some(handle));
    assert_eq!(loaded.heap_cursor(), heap_cursor);
}

use crate::systems::macintosh::window_definition;

const LOGGING_WDEF_VECTOR: u32 = 0x0180_0000;
/// The answer the logging WDEF returns, its call count at +16, and each
/// call's message and param from +32.
const LOGGING_WDEF_LOG: u32 = LOGGING_WDEF_VECTOR + 0x80;

/// Installs application WDEF 128 as native code that logs every message and
/// param and returns the word at `LOGGING_WDEF_LOG`.
fn install_logging_wdef(loaded: &mut PpcLoadedApp) {
    install_native_wdef(
        loaded,
        &[
            0x3d80_0180u32, // lis r12, LOG@h
            0x618c_0080,    // ori r12, r12, 0x80
            0x816c_0010,    // lwz r11, 16(r12)
            0x556a_1838,    // slwi r10, r11, 3
            0x7d4a_6214,    // add r10, r10, r12
            0x90aa_0020,    // stw r5, 32(r10): message
            0x90ca_0024,    // stw r6, 36(r10): param
            0x396b_0001,    // addi r11, r11, 1
            0x916c_0010,    // stw r11, 16(r12)
            0x8924_006e,    // lbz r9, 110(r4): window.visible
            0x912c_0004,    // stw r9, 4(r12)
            0x8124_008c,    // lwz r9, 140(r4): window.controlList
            0x912c_0008,    // stw r9, 8(r12)
            0x806c_0000,    // lwz r3, 0(r12): the answer
            0x4e80_0020,    // blr
        ],
    );
}

/// Installs application WDEF 128 as native code at
/// `LOGGING_WDEF_VECTOR + 8`, behind a routine descriptor.
fn install_native_wdef(loaded: &mut PpcLoadedApp, code: &[u32]) {
    loaded
        .memory
        .add_region(LOGGING_WDEF_VECTOR, vec![0; 0x400]);
    loaded
        .memory
        .write_u32_be(LOGGING_WDEF_VECTOR, LOGGING_WDEF_VECTOR + 8)
        .unwrap();
    loaded
        .memory
        .write_u32_be(LOGGING_WDEF_VECTOR + 4, PPC_DATA_BASE)
        .unwrap();
    for (index, &word) in code.iter().enumerate() {
        loaded
            .memory
            .write_u32_be(LOGGING_WDEF_VECTOR + 8 + index as u32 * 4, word)
            .unwrap();
    }
    let mut descriptor =
        vec![0; (PPC_ROUTINE_DESCRIPTOR_HEADER_SIZE + PPC_ROUTINE_RECORD_SIZE) as usize];
    descriptor[..2].copy_from_slice(&PPC_MIXED_MODE_TRAP.to_be_bytes());
    descriptor[2] = PPC_ROUTINE_DESCRIPTOR_VERSION;
    let record = PPC_ROUTINE_DESCRIPTOR_HEADER_SIZE as usize;
    descriptor[record..record + 4].copy_from_slice(&0x3bb0u32.to_be_bytes());
    descriptor[record + 5] = PPC_ROUTINE_RECORD_POWERPC_ISA;
    descriptor[record + 6..record + 8]
        .copy_from_slice(&PPC_ROUTINE_FLAG_USE_NATIVE_ISA.to_be_bytes());
    descriptor[record + 8..record + 12].copy_from_slice(&LOGGING_WDEF_VECTOR.to_be_bytes());
    let ref_num = *loaded.process_file_system.current_resource_file;
    loaded
        .process_file_system
        .push_vfs_resource(PpcVfsResourceRecord {
            ref_num,
            path: String::new(),
            res_type: u32::from_be_bytes(*b"WDEF"),
            res_id: 128,
            name: Vec::new(),
            data: descriptor.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
}

/// The (message, param) pairs the logging WDEF received after the first
/// `skip` calls.
fn logging_wdef_calls(loaded: &mut PpcLoadedApp, skip: u32) -> Vec<(u32, u32)> {
    let count = loaded.memory.read_u32_be(LOGGING_WDEF_LOG + 16).unwrap();
    (skip..count)
        .map(|call| {
            let entry = LOGGING_WDEF_LOG + 32 + call * 8;
            (
                loaded.memory.read_u32_be(entry).unwrap(),
                loaded.memory.read_u32_be(entry + 4).unwrap(),
            )
        })
        .collect()
}

/// Creates a visible window drawn by the logging WDEF, which receives its
/// creation messages as NewCWindow returns.
fn new_logging_wdef_window(loaded: &mut PpcLoadedApp, rect: (i16, i16, i16, i16)) -> u32 {
    install_logging_wdef(loaded);
    let window = new_wdef_window(loaded, rect);
    assert!(
        logging_wdef_call_count(loaded) > 0,
        "creation messages reach the WDEF"
    );
    window
}

/// Creates a visible window drawn by the installed WDEF 128.
fn new_wdef_window(loaded: &mut PpcLoadedApp, rect: (i16, i16, i16, i16)) -> u32 {
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    ppc_write_rect(
        &mut loaded.memory,
        bounds_ptr,
        rect.0,
        rect.1,
        rect.2,
        rect.3,
    )
    .unwrap();
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::NewCWindow;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 128 * 16;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0;
    let probe = loaded.run_with_hle_imports(512);
    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    let window = loaded.cpu.gpr[3];
    assert_ne!(window, 0);
    window
}

fn logging_wdef_call_count(loaded: &mut PpcLoadedApp) -> u32 {
    loaded.memory.read_u32_be(LOGGING_WDEF_LOG + 16).unwrap()
}

#[test]
fn find_window_asks_an_application_definition_with_whit_and_reports_its_part() {
    // FindWindow sends wHit with the global point to an application window
    // definition and reports its answer plus two as the part code; wNoHit
    // searches on behind. Macintosh Toolbox Essentials (1992), p. 4-122.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window = new_logging_wdef_window(&mut loaded, (60, 60, 100, 160));
    let scratch = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(scratch, vec![0; 16]);
    let point = window_definition::hit_parameter(70, 80);

    for (answer, part, found) in [(4u32, 6u32, window), (1, 3, window), (0, 0, 0)] {
        loaded
            .memory
            .write_u32_be(LOGGING_WDEF_LOG, answer)
            .unwrap();
        let before = logging_wdef_call_count(&mut loaded);
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FindWindow;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = point;
        loaded.cpu.gpr[4] = scratch;
        let probe = loaded.run_with_hle_imports(512);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(
            logging_wdef_calls(&mut loaded, before),
            vec![(window_definition::WHIT as u32, point)]
        );
        assert_eq!(loaded.cpu.gpr[3], part, "answer {answer}");
        assert_eq!(loaded.memory.read_u32_be(scratch), Some(found));
        assert!(loaded.toolbox_startup.window_hits.is_empty());
    }

    // A point outside the structure region never reaches the definition.
    loaded.memory.write_u32_be(LOGGING_WDEF_LOG, 4).unwrap();
    let before = logging_wdef_call_count(&mut loaded);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = window_definition::hit_parameter(200, 300);
    loaded.cpu.gpr[4] = scratch;
    let probe = loaded.run_with_hle_imports(512);
    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(logging_wdef_calls(&mut loaded, before), vec![]);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn track_go_away_lets_an_application_definition_test_and_highlight_its_close_box() {
    // TrackGoAway asks the definition to highlight its close box with wDraw
    // and wInGoAway, re-tests a moved pointer with wHit and removes the
    // highlighting before it returns. Macintosh Toolbox Essentials (1992),
    // pp. 4-103 and 4-121.
    use window_definition::{WDRAW, WHIT, W_IN_GO_AWAY};
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window = new_logging_wdef_window(&mut loaded, (60, 60, 100, 160));
    let draw = (WDRAW as u32, W_IN_GO_AWAY);
    let input = |button: bool, v: i16, h: i16| PpcInputSnapshot {
        mouse_button: button,
        mouse_v: v,
        mouse_h: h,
        ..PpcInputSnapshot::default()
    };
    let mouse_up = |v: i16, h: i16| PpcQueuedEvent {
        what: 2,
        message: 0,
        when: 0,
        where_v: v,
        where_h: h,
        modifiers: 0,
    };

    for release_inside in [false, true] {
        let before = logging_wdef_call_count(&mut loaded);
        loaded.imports[0].dispatcher_target =
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::TrackGoAway);
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = window_definition::hit_parameter(62, 66);
        loaded.set_input_snapshot(input(true, 62, 66));
        let probe = loaded.run_with_hle_imports(512);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(loaded.cpu.gpr[3], window);
        assert_eq!(logging_wdef_calls(&mut loaded, before), vec![draw]);

        let expected = if release_inside {
            loaded.event_queue.push_back(mouse_up(62, 66));
            loaded.set_input_snapshot(input(false, 62, 66));
            vec![draw, draw]
        } else {
            // Held and moved: the definition tests the point (wInContent,
            // not the close box), and the highlighting comes off.
            loaded.memory.write_u32_be(LOGGING_WDEF_LOG, 1).unwrap();
            loaded.set_input_snapshot(input(true, 90, 150));
            let probe = loaded.run_with_hle_imports(512);
            assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
            loaded.event_queue.push_back(mouse_up(90, 150));
            loaded.set_input_snapshot(input(false, 90, 150));
            vec![
                draw,
                (WHIT as u32, window_definition::hit_parameter(90, 150)),
                draw,
            ]
        };
        let probe = loaded.run_with_hle_imports(512);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(logging_wdef_calls(&mut loaded, before), expected);
        assert_eq!(loaded.cpu.gpr[3], u32::from(release_inside));
        assert!(loaded.toolbox_startup.definition_go_away.is_none());
        assert!(!loaded.event_queue.iter().any(|event| event.what == 2));
        loaded.memory.write_u32_be(LOGGING_WDEF_LOG, 0).unwrap();
    }
}

#[test]
fn bringing_an_application_definition_window_forward_has_it_redraw_its_frame() {
    // SelectWindow removes the previous window's highlighting and highlights
    // the window it brings to the front; BringToFront redraws the window in
    // front of all others. An application definition draws its own frame
    // for both (wDraw). Macintosh Toolbox Essentials (1992), pp. 4-87,
    // 4-90 and 4-121.
    let draw = (window_definition::WDRAW as u32, 0);
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let back = new_logging_wdef_window(&mut loaded, (60, 60, 160, 260));
    let front = new_wdef_window(&mut loaded, (100, 120, 200, 320));
    let call = |loaded: &mut PpcLoadedApp, target, window| {
        let before = logging_wdef_call_count(loaded);
        loaded.imports[0].dispatcher_target = target;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        let probe = loaded.run_with_hle_imports(512);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        logging_wdef_calls(loaded, before)
    };

    // The window brought forward and the one it deactivates.
    assert_eq!(
        call(&mut loaded, PpcImportDispatcherTarget::SelectWindow, back),
        vec![draw, draw]
    );
    assert_eq!(loaded.window_list.front_window(), Some(back));
    // Already active: no effect.
    assert_eq!(
        call(&mut loaded, PpcImportDispatcherTarget::SelectWindow, back),
        vec![]
    );
    assert_eq!(
        call(
            &mut loaded,
            PpcImportDispatcherTarget::LegacyWindow(PpcLegacyWindowOperation::BringToFront),
            front,
        ),
        vec![draw]
    );
    assert_eq!(loaded.window_list.front_window(), Some(front));
}

#[test]
fn hiding_a_window_has_an_uncovered_application_definition_redraw_its_frame_through_clip_above() {
    // Removing a window repaints the frames it uncovered. An application
    // definition draws its own (wDraw, Macintosh Toolbox Essentials (1992),
    // p. 4-121) in the Window Manager port, clipped to the desktop less the
    // windows still in front (ClipAbove, Inside Macintosh Volume I, p. I-296).
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let behind = new_logging_wdef_window(&mut loaded, (60, 60, 160, 260));
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    let front = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 200, 200, 400),
        0,
        true,
        u32::MAX,
    );
    let covering = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (80, 70, 120, 150),
        0,
        true,
        u32::MAX,
    );
    // Creation draws the frame as before, without a lent clip.
    assert!(loaded.toolbox_startup.definition_clips_free.is_empty());
    let before = logging_wdef_call_count(&mut loaded);

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HideWindow;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = covering;
    let probe = loaded.run_with_hle_imports(512);

    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(
        logging_wdef_calls(&mut loaded, before),
        vec![(window_definition::WDRAW as u32, 0)]
    );
    // The definition drew through GrayRgn less the visible window in front.
    let gray = ppc_region_storage(&mut loaded.memory, PPC_GRAY_RGN_HANDLE).unwrap();
    let front_structure = loaded
        .memory
        .read_u32_be(front + PPC_CWINDOW_STRUCTURE_RGN_OFFSET)
        .unwrap();
    let front_structure = ppc_region_storage(&mut loaded.memory, front_structure).unwrap();
    let expected =
        ppc_region_storage_boolean(&gray, &front_structure, PpcRegionBooleanOp::Difference)
            .unwrap();
    let lent = *loaded
        .toolbox_startup
        .definition_clips_free
        .last()
        .expect("the lent clip region is back in the pool");
    assert_eq!(ppc_region_storage(&mut loaded.memory, lent), Some(expected));
    // The port has its own clip region back.
    assert_eq!(
        loaded
            .memory
            .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET),
        Some(PPC_MAIN_CLIP_RGN_HANDLE)
    );
    let _ = behind;
}

#[test]
fn a_basic_window_manager_port_sharing_the_clip_follows_a_lent_redraw_clip() {
    // Classic code asking GetWMgrPort while an uncovered frame redraws gets
    // a basic port that shares the main GWorld's clipRgn, so it draws
    // through the same lent clip and gets the port's own clip back after.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    install_native_wdef(
        &mut loaded,
        &[
            0x3d80_0180u32, // lis r12, LOG@h
            0x618c_0080,    // ori r12, r12, 0x80
            0x8120_09de,    // lwz r9, $09DE: WMgrPort
            0x8129_001c,    // lwz r9, 28(r9): its clipRgn
            0x912c_0014,    // stw r9, 20(r12)
            0x3860_0000,    // li r3, 0
            0x4e80_0020,    // blr
        ],
    );
    new_wdef_window(&mut loaded, (60, 60, 160, 260));
    let covering = create_test_cwindow(
        &mut loaded,
        PPC_DATA_BASE + 0x1000,
        (80, 70, 120, 150),
        0,
        true,
        u32::MAX,
    );
    let basic_port = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(basic_port, vec![0; 108]);
    loaded
        .memory
        .write_u32_be(
            basic_port + PPC_CGRAF_PORT_CLIP_RGN_OFFSET,
            PPC_MAIN_CLIP_RGN_HANDLE,
        )
        .unwrap();
    loaded.memory.write_u32_be(0x09DE, basic_port).unwrap();
    loaded
        .memory
        .write_u32_be(LOGGING_WDEF_LOG + 20, 0)
        .unwrap();

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HideWindow;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = covering;
    let probe = loaded.run_with_hle_imports(512);

    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    let lent = *loaded
        .toolbox_startup
        .definition_clips_free
        .last()
        .expect("the lent clip region is back in the pool");
    assert_eq!(loaded.memory.read_u32_be(LOGGING_WDEF_LOG + 20), Some(lent));
    assert_eq!(
        loaded
            .memory
            .read_u32_be(basic_port + PPC_CGRAF_PORT_CLIP_RGN_OFFSET),
        Some(PPC_MAIN_CLIP_RGN_HANDLE)
    );
}

#[test]
fn uncovered_frame_skips_drawing_when_the_desktop_clip_is_unavailable() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    new_logging_wdef_window(&mut loaded, (60, 60, 160, 260));
    let covering = create_test_cwindow(
        &mut loaded, PPC_DATA_BASE + 0x1000, (80, 70, 120, 150), 0, true, u32::MAX,
    );
    let before = logging_wdef_call_count(&mut loaded);
    loaded.memory.write_u32_be(PPC_GRAY_RGN_HANDLE, 0).unwrap();
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HideWindow;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = covering;
    let probe = loaded.run_with_hle_imports(512);
    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert!(logging_wdef_calls(&mut loaded, before).is_empty());
    assert_eq!(
        loaded.memory.read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET),
        Some(PPC_MAIN_CLIP_RGN_HANDLE)
    );
}

/// Minimal PowerPC encoders for hand-written test definitions.
mod ppc_asm {
    pub(super) fn lis(rt: u32, imm: u16) -> u32 {
        (15 << 26) | (rt << 21) | u32::from(imm)
    }
    pub(super) fn ori(ra: u32, rs: u32, imm: u16) -> u32 {
        (24 << 26) | (rs << 21) | (ra << 16) | u32::from(imm)
    }
    pub(super) fn li(rt: u32, imm: i16) -> u32 {
        (14 << 26) | (rt << 21) | u32::from(imm as u16)
    }
    pub(super) fn addi(rt: u32, ra: u32, imm: i16) -> u32 {
        (14 << 26) | (rt << 21) | (ra << 16) | u32::from(imm as u16)
    }
    pub(super) fn lwz(rt: u32, d: i16, ra: u32) -> u32 {
        (32 << 26) | (rt << 21) | (ra << 16) | u32::from(d as u16)
    }
    pub(super) fn stw(rs: u32, d: i16, ra: u32) -> u32 {
        (36 << 26) | (rs << 21) | (ra << 16) | u32::from(d as u16)
    }
    pub(super) fn stwu(rs: u32, d: i16, ra: u32) -> u32 {
        (37 << 26) | (rs << 21) | (ra << 16) | u32::from(d as u16)
    }
    pub(super) fn lhz(rt: u32, d: i16, ra: u32) -> u32 {
        (40 << 26) | (rt << 21) | (ra << 16) | u32::from(d as u16)
    }
    pub(super) fn sth(rs: u32, d: i16, ra: u32) -> u32 {
        (44 << 26) | (rs << 21) | (ra << 16) | u32::from(d as u16)
    }
    pub(super) fn cmpwi(ra: u32, imm: i16) -> u32 {
        (11 << 26) | (ra << 16) | u32::from(imm as u16)
    }
    /// slwi ra, rs, 4 (rlwinm ra, rs, 4, 0, 27).
    pub(super) fn slwi4(ra: u32, rs: u32) -> u32 {
        (21 << 26) | (rs << 21) | (ra << 16) | (4 << 11) | (27 << 1)
    }
    pub(super) fn add(rt: u32, ra: u32, rb: u32) -> u32 {
        (31 << 26) | (rt << 21) | (ra << 16) | (rb << 11) | (266 << 1)
    }
    pub(super) fn mflr(rt: u32) -> u32 {
        0x7C08_02A6 | (rt << 21)
    }
    pub(super) fn mtlr(rs: u32) -> u32 {
        0x7C08_03A6 | (rs << 21)
    }
    pub(super) fn mtctr(rs: u32) -> u32 {
        0x7C09_03A6 | (rs << 21)
    }
    pub(super) const BCTRL: u32 = 0x4E80_0421;
    pub(super) const BLR: u32 = 0x4E80_0020;
    /// bne/beq on cr0 to a byte offset from this instruction.
    pub(super) fn bne(offset: i32) -> u32 {
        (16 << 26) | (4 << 21) | (2 << 16) | (offset as u32 & 0xFFFC)
    }
    pub(super) fn beq(offset: i32) -> u32 {
        (16 << 26) | (12 << 21) | (2 << 16) | (offset as u32 & 0xFFFC)
    }
    pub(super) fn bl(offset: i32) -> u32 {
        (18 << 26) | (offset as u32 & 0x03FF_FFFC) | 1
    }
}

#[test]
fn nested_uncovered_frame_redraws_each_keep_their_own_clip() {
    // A definition's wDraw may call the Window Manager. Hiding a second
    // window from inside the outer redraw exposes the same window again;
    // the inner wDraw draws through its own ClipAbove region, and the outer
    // draw's clip is unchanged when the inner one returns (ClipAbove,
    // Inside Macintosh Volume I, p. I-296).
    use ppc_asm::*;
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    // Log: +0 one-shot trigger, +4 window to hide, +8 entry count, then
    // 16-byte entries from +16: the port's clip handle and its bounds.
    let log = LOGGING_WDEF_VECTOR + 0x200;
    let (log_hi, log_lo) = ((log >> 16) as u16, log as u16);
    let clip_field = PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET;
    let import = loaded.import_trap_base;
    let mut code = vec![
        cmpwi(5, 0),     // 0: wDraw?
        0,               // 1: bne ret
        mflr(0),         // 2
        stw(0, 8, 1),    // 3
        stwu(1, -64, 1), // 4
        0,               // 5: bl record
        lis(11, log_hi), // 6
        ori(11, 11, log_lo),
        lwz(10, 0, 11), // 8: trigger
        cmpwi(10, 0),
        0, // 10: beq out
        li(10, 0),
        stw(10, 0, 11), // 12: one-shot
        lwz(3, 4, 11),  // 13: HideWindow(window)
        lis(12, (import >> 16) as u16),
        ori(12, 12, import as u16),
        mtctr(12),
        BCTRL,          // 17
        0,              // 18: bl record (outer clip after the inner draw)
        addi(1, 1, 64), // 19: out
        lwz(0, 8, 1),
        mtlr(0),
        li(3, 0), // 22: ret
        BLR,
        // 24: record
        lis(11, log_hi),
        ori(11, 11, log_lo),
        lwz(10, 8, 11),
        slwi4(9, 10),
        add(9, 9, 11),
        addi(10, 10, 1),
        stw(10, 8, 11),
        lis(12, (clip_field >> 16) as u16),
        ori(12, 12, clip_field as u16),
        lwz(12, 0, 12),
        stw(12, 16, 9),
        lwz(12, 0, 12),
    ];
    for field in 0..4i16 {
        code.push(lhz(8, 2 + field * 2, 12));
        code.push(sth(8, 20 + field * 2, 9));
    }
    code.push(BLR);
    let at = |index: usize, target: usize| (target as i32 - index as i32) * 4;
    code[1] = bne(at(1, 22));
    code[5] = bl(at(5, 24));
    code[10] = beq(at(10, 19));
    code[18] = bl(at(18, 24));
    install_native_wdef(&mut loaded, &code);

    let behind = new_wdef_window(&mut loaded, (60, 100, 300, 400));
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    // Spans the top of the desktop, so the clip that excludes it has
    // different bounds from the one that doesn't.
    let top = create_test_cwindow(&mut loaded, bounds_ptr, (30, 0, 80, 800), 0, true, u32::MAX);
    let covering = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (150, 150, 200, 250),
        0,
        true,
        u32::MAX,
    );
    // A first, unnested redraw leaves a clip region in the pool.
    let warm_up = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (220, 150, 260, 250),
        0,
        true,
        u32::MAX,
    );
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HideWindow;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = warm_up;
    let probe = loaded.run_with_hle_imports(4096);
    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(loaded.toolbox_startup.definition_clips_free.len(), 1);
    loaded.memory.write_u32_be(log, 1).unwrap();
    loaded.memory.write_u32_be(log + 4, top).unwrap();
    loaded.memory.write_u32_be(log + 8, 0).unwrap();

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HideWindow;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = covering;
    let probe = loaded.run_with_hle_imports(4096);
    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));

    let entry = |loaded: &mut PpcLoadedApp, index: u32| {
        let at = log + 16 + index * 16;
        let bounds: Vec<i16> = (0..4)
            .map(|field| loaded.memory.read_u16_be(at + 4 + field * 2).unwrap() as i16)
            .collect();
        (loaded.memory.read_u32_be(at).unwrap(), bounds)
    };
    assert_eq!(
        loaded.memory.read_u32_be(log + 8),
        Some(3),
        "outer, inner, outer again"
    );
    let (outer_clip, outer_bounds) = entry(&mut loaded, 0);
    let (inner_clip, inner_bounds) = entry(&mut loaded, 1);
    let (after_clip, after_bounds) = entry(&mut loaded, 2);
    assert_ne!(inner_clip, outer_clip, "each draw has its own clip region");
    assert!(
        inner_bounds[0] < outer_bounds[0],
        "the inner clip includes the area the hidden top window uncovered: {inner_bounds:?} vs {outer_bounds:?}"
    );
    assert_eq!((after_clip, after_bounds), (outer_clip, outer_bounds));
    assert_eq!(
        loaded.memory.read_u32_be(clip_field),
        Some(PPC_MAIN_CLIP_RGN_HANDLE)
    );
    let _ = behind;
}

#[test]
fn nested_find_window_preserves_both_powerpc_whit_answers() {
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window = new_logging_wdef_window(&mut loaded, (60, 60, 100, 160));
    let log = LOGGING_WDEF_VECTOR + 0x200;
    let import = loaded.import_trap_base;
    // On its first wHit the WDEF calls FindWindow for a second point in the
    // same window. The inner wHit answers wInContent and the outer wInGoAway.
    let code = [
        0x3d60_0180, 0x616b_0200, // r11 = log
        0x814b_0000, 0x2c0a_0000, // lwz r10,0(r11); cmpwi r10,0
        0x4082_0054,             // bne inner
        0x3940_0001, 0x914b_0000, // mark inner invocation
        0x7c08_02a6, 0x9001_0008, 0x9421_ffc0, // save LR and allocate frame
        0x3c60_0048, 0x6063_0052, // FindWindow point (72,82)
        0x388b_0004,             // r4 = inner window result pointer
        0x3d80_0000 | (import >> 16), 0x618c_0000 | (import & 0xffff),
        0x7d89_03a6, 0x4e80_0421, // mtctr r12; bctrl
        0x3d60_0180, 0x616b_0200, 0x906b_0008, // log inner part
        0x3821_0040, 0x8001_0008, 0x7c08_03a6, // restore SP and LR
        0x3860_0004, 0x4e80_0020, // outer: li r3,4; blr
        0x3860_0001, 0x4e80_0020, // inner: li r3,1; blr
    ];
    for (index, word) in code.into_iter().enumerate() {
        loaded.memory.write_u32_be(LOGGING_WDEF_VECTOR + 8 + index as u32 * 4, word).unwrap();
    }
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FindWindow;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = window_definition::hit_parameter(70, 80);
    loaded.cpu.gpr[4] = log + 12;
    let probe = loaded.run_with_hle_imports(1024);
    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(loaded.cpu.gpr[3], 6);
    assert_eq!(loaded.memory.read_u32_be(log + 12), Some(window));
    assert_eq!(loaded.memory.read_u32_be(log + 8), Some(3));
    assert_eq!(loaded.memory.read_u32_be(log + 4), Some(window));
    assert!(loaded.toolbox_startup.window_hits.is_empty());
}

#[test]
fn size_window_has_an_application_definition_recalculate_and_redraw_its_frame() {
    // SizeWindow redraws the window in its new size (Macintosh Toolbox
    // Essentials (1992), p. 4-101): the definition recalculates its regions
    // from the new port rectangle with wCalcRgns, which the Window Manager
    // sends only to a visible window (p. 4-123), then draws with wDraw.
    use window_definition::{WCALC_RGNS, WDRAW};
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let window = new_logging_wdef_window(&mut loaded, (60, 60, 100, 160));
    let before = logging_wdef_call_count(&mut loaded);

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SizeWindow;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = 150;
    loaded.cpu.gpr[5] = 70;
    loaded.cpu.gpr[6] = 1;
    let probe = loaded.run_with_hle_imports(512);

    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(
        logging_wdef_calls(&mut loaded, before),
        vec![(WCALC_RGNS as u32, 0), (WDRAW as u32, 0)]
    );
    assert_eq!(ppc_read_rect(&mut loaded.memory, window + 16), Some((0, 0, 70, 150)));

    // Moving it likewise recalculates and draws once, at the new position,
    // not first at the regions it is leaving.
    let before = logging_wdef_call_count(&mut loaded);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::MoveWindow;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = window;
    loaded.cpu.gpr[4] = 90;
    loaded.cpu.gpr[5] = 80;
    loaded.cpu.gpr[6] = 1;
    let probe = loaded.run_with_hle_imports(512);
    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(
        logging_wdef_calls(&mut loaded, before),
        vec![(WCALC_RGNS as u32, 0), (WDRAW as u32, 0)]
    );
}

#[test]
fn showing_a_window_erases_the_content_its_application_definition_calculated() {
    // PaintOne erases a shown window's content region after its definition
    // has calculated it.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let paint_black = |loaded: &mut PpcLoadedApp| {
        assert!(ppc_paint_rect_bounds(
            &mut loaded.memory,
            &loaded.gworlds,
            PPC_MAIN_GWORLD,
            (40, 40, 120, 180),
            PPC_RGB_BLACK,
            None,
        ));
    };
    let pixel = |loaded: &mut PpcLoadedApp, v: i32, h: i32| {
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (h, v))
    };
    let black = ppc_physical_screen_color_pixel(front, PPC_RGB_BLACK, &loaded.screen_clut);
    let white = ppc_physical_screen_color_pixel(front, PPC_RGB_WHITE, &loaded.screen_clut);
    paint_black(&mut loaded);
    let window = new_logging_wdef_window(&mut loaded, (60, 60, 100, 160));
    assert_eq!(pixel(&mut loaded, 60, 60), white, "created visible");
    assert_eq!(pixel(&mut loaded, 99, 159), white, "created visible");
    assert_eq!(pixel(&mut loaded, 59, 60), black, "outside the content");
    assert_eq!(pixel(&mut loaded, 100, 60), black, "outside the content");

    for (target, show) in [
        (PpcImportDispatcherTarget::HideWindow, 0),
        (PpcImportDispatcherTarget::ShowHide, 1),
    ] {
        if show != 0 {
            paint_black(&mut loaded);
        }
        loaded.imports[0].dispatcher_target = target;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = window;
        loaded.cpu.gpr[4] = show;
        let probe = loaded.run_with_hle_imports(512);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    }
    assert_eq!(pixel(&mut loaded, 60, 60), white, "revealed");
    assert_eq!(pixel(&mut loaded, 99, 159), white, "revealed");
    assert_eq!(pixel(&mut loaded, 59, 60), black, "outside the content");
}

#[test]
fn removing_a_window_erases_the_application_definition_content_it_covered() {
    // Removing a window erases the content it covered in the window below.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    new_logging_wdef_window(&mut loaded, (60, 60, 160, 260));
    let covering = create_test_cwindow(
        &mut loaded,
        PPC_DATA_BASE + 0x1000,
        (80, 70, 120, 150),
        0,
        true,
        u32::MAX,
    );
    assert!(ppc_paint_rect_bounds(
        &mut loaded.memory,
        &loaded.gworlds,
        PPC_MAIN_GWORLD,
        (40, 40, 200, 300),
        PPC_RGB_BLACK,
        None,
    ));
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HideWindow;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = covering;
    let probe = loaded.run_with_hle_imports(512);
    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));

    let mut pixel = |v: i32, h: i32| ppc_quickdraw_read_pixel(&mut loaded.memory, front, (h, v));
    let black = ppc_physical_screen_color_pixel(front, PPC_RGB_BLACK, &loaded.screen_clut);
    let white = ppc_physical_screen_color_pixel(front, PPC_RGB_WHITE, &loaded.screen_clut);
    assert_eq!(pixel(80, 70), white);
    assert_eq!(pixel(119, 149), white);
    assert_eq!(pixel(155, 255), black, "never covered");
}

#[test]
fn closing_the_front_dialog_leaves_no_title_bar_chrome_above_it() {
    // Macintosh Toolbox Essentials (1992), p. 4-105: CloseWindow removes the
    // window from the screen and redraws what was behind it. FiveStones
    // disposed its dBox dialogs and the closed dialog was then redrawn as the
    // deactivated "previous front" window, using the default documentProc
    // frame, leaving a title-bar strip on the desktop above it.
    let pef = synthetic_pef_with_import(b"NewCWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, scratch, 120, 100, 200, 300).unwrap();
    ppc_write_pstring_bytes(&mut loaded.memory, scratch + 8, b"");
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let probes = [(110, 99), (110, 200), (105, 150), (101, 250)];
    let before: Vec<_> = probes
        .iter()
        .map(|&(v, h)| ppc_quickdraw_read_pixel(&mut loaded.memory, front, (h, v)))
        .collect();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    loaded.cpu.gpr[5] = scratch + 8;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 1; // dBoxProc
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    let window = loaded.cpu.gpr[3];
    assert_ne!(window, 0);

    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CloseWindow);

    let after: Vec<_> = probes
        .iter()
        .map(|&(v, h)| ppc_quickdraw_read_pixel(&mut loaded.memory, front, (h, v)))
        .collect();
    assert_eq!(after, before);
}

#[test]
fn ppc_zoom_box_part_zooms_out_a_resized_window_and_saves_its_user_state() {
    // TIM3's Playfield (zoomDocProc) zoom box restored the old size after a
    // resize because FindWindow always answered inZoomIn. StandardWDEF.a
    // HitDoc/IsItSmall answers inZoomOut and saves the current rect as the
    // user state unless the window already sits at its standard state.
    let pef = synthetic_pef_with_import(b"ZoomWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let window = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 100, 240, 300),
        8,
        true,
        u32::MAX,
    );
    let state_handle = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_STATE_HANDLE_OFFSET)
        .unwrap();
    let state = loaded.memory.read_u32_be(state_handle).unwrap();
    ppc_write_rect(&mut loaded.memory, state, 10, 10, 50, 50).unwrap();
    ppc_write_rect(&mut loaded.memory, state + 8, 40, 2, 598, 798).unwrap();

    let user = (100, 100, 240, 300);
    assert_eq!(ppc_zoom_box_part(&mut loaded.memory, window, user), 8);
    assert_eq!(ppc_read_rect(&mut loaded.memory, state), Some(user));

    let standard = (43, 0, 600, 795);
    assert_eq!(ppc_zoom_box_part(&mut loaded.memory, window, standard), 7);
    assert_eq!(ppc_read_rect(&mut loaded.memory, state), Some(user));
}

#[test]
fn ppc_occlusion_row_span_save_restore_preserves_8bpp_and_16bpp_pixels_and_kiosk_skips_chrome() {
    for depth in [8u32, 16u32] {
        let pef = synthetic_pef_with_import(b"NewCWindow");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[4] = depth;
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = 1;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);

        let bounds_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(bounds_ptr, vec![0; 32]);
        let back = create_test_cwindow(
            &mut loaded,
            bounds_ptr,
            (80, 80, 240, 320),
            0,
            true,
            u32::MAX,
        );
        let _front = create_test_cwindow(
            &mut loaded,
            bounds_ptr,
            (100, 220, 220, 380),
            0,
            true,
            u32::MAX,
        );
        let front_buf = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        // Place probes directly on `back`'s drawn border & title-bar region
        // (right border x=320, title bar y=70 within front's overlap) so a
        // missing or corrupted restore would be overwritten by back's chrome.
        let _front_overlap_title = create_test_cwindow(
            &mut loaded,
            bounds_ptr,
            (60, 220, 220, 380),
            0,
            true,
            u32::MAX,
        );
        let probes = [
            (320, 110, if depth == 8 { 0x42u16 } else { 0x3A5Cu16 }),
            (260, 70, if depth == 8 { 0x7Eu16 } else { 0x6F12u16 }),
            (320, 200, if depth == 8 { 0xA5u16 } else { 0x1C89u16 }),
        ];
        for &(x, y, val) in &probes {
            assert!(ppc_quickdraw_write_raw_pixel(
                &mut loaded.memory,
                front_buf,
                (x, y),
                val,
            ));
        }

        // Redraw back window frame with title bar active -> bulk row-span save/restore preserves front pixels.
        ppc_draw_existing_window_frame(
            &mut loaded.memory,
            &loaded.gworlds,
            &loaded.window_list,
            back,
            false,
        );
        for &(x, y, val) in &probes {
            assert_eq!(
                ppc_quickdraw_read_pixel(&mut loaded.memory, front_buf, (x, y)),
                Some(val),
                "depth={depth} front pixel at ({x},{y}) must survive back chrome redraw",
            );
        }

        // Kiosk mode (host_menu_bar_hidden = true) on standard document proc_id 0 skips chrome & occlusion writes.
        ppc_draw_existing_window_frame(
            &mut loaded.memory,
            &loaded.gworlds,
            &loaded.window_list,
            back,
            true,
        );
        for &(x, y, val) in &probes {
            assert_eq!(
                ppc_quickdraw_read_pixel(&mut loaded.memory, front_buf, (x, y)),
                Some(val),
            );
        }
    }
}

#[test]
fn window_definition_port_idiom_leaves_a_black_pen_and_a_white_background() {
    // A window definition copies the pen and text fields of the basic
    // Window Manager port into the colour one and installs its pnPat and
    // bkPat there, reading both ports at basic GrafPort offsets.
    use PpcImportDispatcherTarget as T;
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetWMgrPort")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x40]);
    let gray = scratch + 0x10;
    loaded
        .memory
        .write_bytes(gray, &[0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55])
        .unwrap();
    let pen_pat = T::QuickDrawCompatibility(PpcQuickDrawCompatibilityOperation::PenPat);
    let back_pat = T::QuickDrawCompatibility(PpcQuickDrawCompatibilityOperation::BackPat);

    loaded.cpu.gpr[3] = scratch;
    run_test_import(&mut loaded, T::GetWMgrPort);
    loaded.cpu.gpr[3] = scratch + 4;
    run_test_import(&mut loaded, T::GetCWMgrPort);
    let wmgr_port = loaded.memory.read_u32_be(scratch).unwrap();
    let color_port = loaded.memory.read_u32_be(scratch + 4).unwrap();
    assert_ne!(wmgr_port, color_port);

    // The colour port starts with patterns and a pen of its own.
    loaded.cpu.gpr[3] = color_port;
    run_test_import(&mut loaded, T::SetPort);
    loaded.cpu.gpr[3] = gray;
    run_test_import(&mut loaded, pen_pat);
    loaded.cpu.gpr[3] = gray;
    run_test_import(&mut loaded, back_pat);
    loaded
        .memory
        .write_bytes(color_port + 52, &[0, 3, 0, 3, 0, 10])
        .unwrap();

    for (offset, count) in [(0x30u32, 10u32), (0x42, 14)] {
        loaded.cpu.gpr[3] = wmgr_port + offset;
        loaded.cpu.gpr[4] = color_port + offset;
        loaded.cpu.gpr[5] = count;
        run_test_import(&mut loaded, T::BlockMove);
    }
    loaded.cpu.gpr[3] = wmgr_port + 0x3a;
    run_test_import(&mut loaded, pen_pat);
    loaded.cpu.gpr[3] = wmgr_port + 0x20;
    run_test_import(&mut loaded, back_pat);

    assert_eq!(
        loaded.memory.read_u16_be(color_port + 6).unwrap() & 0xc000,
        0xc000
    );
    assert_eq!(
        ppc_port_pen_pattern(&mut loaded.memory, color_port),
        [0xff; 8]
    );
    assert_eq!(loaded.toolbox_startup.quickdraw_back_pattern, [0; 8]);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, color_port + 52, 6),
        Some(vec![0, 1, 0, 1, 0, 8])
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(color_port + PPC_CGRAF_PORT_TX_MODE_OFFSET),
        Some(PPC_QD_TEXT_MODE_SRC_OR as u16)
    );
    // The basic port keeps its own patterns.
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, wmgr_port + 58, 8),
        Some(vec![0xff; 8])
    );
}

#[test]
fn drawing_through_the_basic_window_manager_port_reaches_the_screen_clipped() {
    // The basic port's portBits addresses the screen, so drawing in it goes
    // to the screen at the screen's depth (Imaging With QuickDraw (1994),
    // pp. 2-38--2-40 and 4-5), through the port's visRgn and clipRgn. The
    // port follows the screen through each depth change.
    use PpcImportDispatcherTarget as T;
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PaintRect")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x40]);
    let port = PPC_WMGR_PORT;
    for depth in [8u32, 16, 8] {
        loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[4] = depth;
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = 1;
        run_test_import(&mut loaded, T::SetDepth);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u32_be(port + 2),
            Some(PPC_MAIN_SCREEN_BASE)
        );
        assert_eq!(
            loaded.memory.read_u16_be(port + 6),
            loaded
                .memory
                .read_u16_be(PPC_MAIN_PIXMAP + 4)
                .map(|row_bytes| row_bytes & 0x3fff)
        );
        let surface =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, port).unwrap();
        assert_eq!(surface.front_buffer.depth, depth);
        let screen =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
                .unwrap()
                .front_buffer;
        assert_eq!(surface.front_buffer.row_bytes, screen.row_bytes);

        // Start from black rows: index 255 at 8 bits, zero at 16.
        let black_byte = if depth == 8 { 0xff } else { 0 };
        loaded
            .memory
            .write_bytes(
                screen.base_addr,
                &vec![black_byte; (screen.row_bytes * 40) as usize],
            )
            .unwrap();

        loaded.cpu.gpr[3] = port;
        run_test_import(&mut loaded, T::SetPort);
        assert_eq!(*loaded.current_gworld, port);
        assert_eq!(*loaded.current_gdevice, PPC_MAIN_GDEVICE);
        loaded.cpu.gpr[3] = 30; // whiteColor
        run_test_import(&mut loaded, T::ForeColor);
        ppc_write_rect(&mut loaded.memory, scratch, 0, 0, 20, 40).unwrap();
        loaded.cpu.gpr[3] = scratch;
        run_test_import(&mut loaded, T::ClipRect);
        ppc_write_rect(&mut loaded.memory, scratch + 8, 10, 20, 30, 60).unwrap();
        loaded.cpu.gpr[3] = scratch + 8;
        run_test_import(&mut loaded, T::PaintRect);

        let (white, cleared) = if depth == 8 { (0, 0xff) } else { (0x7fff, 0) };
        let mut pixel =
            |x: i32, y: i32| ppc_quickdraw_read_pixel(&mut loaded.memory, screen, (x, y));
        assert_eq!(pixel(25, 15), Some(white), "depth {depth}");
        assert_eq!(pixel(39, 19), Some(white), "depth {depth}");
        assert_eq!(
            pixel(50, 15),
            Some(cleared),
            "right of the clip at depth {depth}"
        );
        assert_eq!(
            pixel(25, 25),
            Some(cleared),
            "below the clip at depth {depth}"
        );
        assert_eq!(
            pixel(19, 15),
            Some(cleared),
            "left of the rectangle at depth {depth}"
        );

        ppc_write_rect(
            &mut loaded.memory,
            scratch,
            i16::MIN,
            i16::MIN,
            i16::MAX,
            i16::MAX,
        )
        .unwrap();
        loaded.cpu.gpr[3] = scratch;
        run_test_import(&mut loaded, T::ClipRect);
    }
}

#[test]
fn basic_window_manager_port_keeps_its_origin_through_a_depth_change() {
    use PpcImportDispatcherTarget as T;
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SetDepth")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x40]);
    let port = PPC_WMGR_PORT;
    let (width, height) = (
        ppc_main_screen_width() as i16,
        ppc_main_screen_height() as i16,
    );
    for depth in [8u32, 16] {
        if depth == 16 {
            ppc_set_port_origin(&mut loaded.memory, port, 5, 7).unwrap();
        }
        loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[4] = depth;
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = 1;
        run_test_import(&mut loaded, T::SetDepth);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    }
    let moved = (7, 5, 7 + height, 5 + width);
    assert_eq!(ppc_read_rect(&mut loaded.memory, port + 8), Some(moved));
    assert_eq!(ppc_read_rect(&mut loaded.memory, port + 16), Some(moved));

    // Local (5, 7) is still the screen's top left pixel.
    loaded.cpu.gpr[3] = port;
    run_test_import(&mut loaded, T::SetPort);
    loaded.cpu.gpr[3] = 30; // whiteColor
    run_test_import(&mut loaded, T::ForeColor);
    ppc_write_rect(&mut loaded.memory, scratch, 7, 5, 8, 6).unwrap();
    loaded.cpu.gpr[3] = scratch;
    run_test_import(&mut loaded, T::PaintRect);
    assert_eq!(
        loaded.memory.read_u16_be(PPC_MAIN_SCREEN_BASE),
        Some(0x7fff)
    );
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_SCREEN_BASE + 2), Some(0));
}

#[test]
fn basic_window_manager_port_is_not_a_window() {
    // InvalRect in either Window Manager port has no window to invalidate.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"InvalRect")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x40]);
    loaded.cpu.gpr[3] = PPC_WMGR_PORT;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    let before = ppc_memory_read_bytes(&mut loaded.memory, PPC_WMGR_PORT, 256);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 10, 50, 50).unwrap();
    loaded.cpu.gpr[3] = scratch;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvalRect);
    assert!(!loaded.event_queue.iter().any(|event| event.what == 6));
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, PPC_WMGR_PORT, 256),
        before
    );

    // GetPortBounds knows the port.
    loaded.cpu.gpr[3] = PPC_WMGR_PORT;
    loaded.cpu.gpr[4] = scratch + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPortBounds);
    assert_eq!(loaded.cpu.gpr[3], scratch + 8);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, scratch + 8),
        Some((
            0,
            0,
            ppc_main_screen_height() as i16,
            ppc_main_screen_width() as i16
        ))
    );
}

#[test]
fn basic_window_manager_port_keeps_colors_of_its_own() {
    // Each port has its own foreground and background colours. A basic
    // GrafPort's fgColor and bkColor hold classic colour constants. Inside
    // Macintosh Volume I (1985), QuickDraw.
    use PpcImportDispatcherTarget as T;
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PaintRect")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let port = PPC_WMGR_PORT;
    loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
    loaded.cpu.gpr[4] = 16;
    loaded.cpu.gpr[5] = 1;
    loaded.cpu.gpr[6] = 1;
    run_test_import(&mut loaded, T::SetDepth);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    let window = create_test_cwindow(
        &mut loaded,
        scratch,
        (200, 200, 300, 400),
        0,
        false,
        u32::MAX,
    );
    let color_port = ppc_memory_read_bytes(&mut loaded.memory, PPC_MAIN_GWORLD, 108);
    let set_port = |loaded: &mut PpcLoadedApp, port: u32| {
        loaded.cpu.gpr[3] = port;
        run_test_import(loaded, T::SetPort);
    };
    let rgb = scratch + 0x40;
    let set_rgb = |loaded: &mut PpcLoadedApp, target: T, color: PpcRgbColor| {
        ppc_write_rgb_color(&mut loaded.memory, rgb, color).unwrap();
        loaded.cpu.gpr[3] = rgb;
        run_test_import(loaded, target);
    };
    let green = PpcRgbColor {
        red: 0,
        green: 0xffff,
        blue: 0,
    };
    let orange = PpcRgbColor {
        red: 0xffff,
        green: 0x9000,
        blue: 0x1000,
    };

    // A colour set in a window does not follow into the basic port, which
    // starts black on white.
    set_port(&mut loaded, window);
    set_rgb(&mut loaded, T::RGBForeColor, green);
    set_rgb(&mut loaded, T::RGBBackColor, orange);
    let window_colors = ppc_port_rgb_colors(&mut loaded.memory, window);
    assert_eq!(window_colors, Some((green, orange)));
    set_port(&mut loaded, port);
    assert_eq!(loaded.quickdraw_fore_color, PPC_RGB_BLACK);
    assert_eq!(loaded.quickdraw_back_color, PPC_RGB_WHITE);
    loaded
        .memory
        .write_bytes(PPC_MAIN_SCREEN_BASE, &[0xff; 8])
        .unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 0x50, 0, 0, 1, 2).unwrap();
    loaded.cpu.gpr[3] = scratch + 0x50;
    run_test_import(&mut loaded, T::PaintRect);
    assert_eq!(loaded.memory.read_u32_be(PPC_MAIN_SCREEN_BASE), Some(0));
    assert_eq!(
        loaded.memory.read_u16_be(PPC_MAIN_SCREEN_BASE + 4),
        Some(0xffff)
    );

    // Colours set in the basic port stay with it: fgColor and bkColor hold
    // the nearest classic constants, and no other port changes.
    loaded.cpu.gpr[3] = 205; // redColor
    run_test_import(&mut loaded, T::ForeColor);
    set_rgb(&mut loaded, T::RGBBackColor, orange);
    let red = ppc_legacy_qd_color_to_rgb(205);
    assert_eq!(loaded.memory.read_u32_be(port + 80), Some(205));
    assert_eq!(loaded.memory.read_u32_be(port + 84), Some(69)); // yellowColor
    assert_eq!(loaded.memory.read_u16_be(port + 6).unwrap() & 0xc000, 0);
    loaded.cpu.gpr[3] = rgb;
    run_test_import(&mut loaded, T::GetForeColor);
    assert_eq!(ppc_read_rgb_color(&mut loaded.memory, rgb), Some(red));
    set_port(&mut loaded, window);
    assert_eq!(loaded.quickdraw_fore_color, green);
    assert_eq!(loaded.quickdraw_back_color, orange);
    set_port(&mut loaded, PPC_MAIN_GWORLD);
    assert_eq!(loaded.quickdraw_fore_color, PPC_RGB_BLACK);
    assert_eq!(loaded.quickdraw_back_color, PPC_RGB_WHITE);
    set_port(&mut loaded, port);
    assert_eq!(loaded.quickdraw_fore_color, red);
    assert_eq!(loaded.quickdraw_back_color, orange);
    loaded.cpu.gpr[3] = port;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, T::SetGWorld);
    assert_eq!(loaded.quickdraw_fore_color, red);
    assert_eq!(loaded.quickdraw_back_color, orange);
    assert_eq!(
        ppc_port_rgb_colors(&mut loaded.memory, window),
        window_colors
    );
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, PPC_MAIN_GWORLD, 108),
        color_port
    );

    // A classic constant other code stores in fgColor is the port's colour.
    loaded.memory.write_u32_be(port + 80, 409).unwrap(); // blueColor
    set_port(&mut loaded, port);
    assert_eq!(loaded.quickdraw_fore_color, ppc_legacy_qd_color_to_rgb(409));
    assert_eq!(loaded.quickdraw_back_color, orange);
}

#[test]
fn basic_window_manager_port_draw_state_reloads_pen_and_text_fields() {
    // Other code drawing in the shared port changes pnLoc, txMode and txSize
    // in the port record. Inside Macintosh Volume I (1985), QuickDraw.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PaintRect")).unwrap();
    let port = PPC_WMGR_PORT;
    loaded.memory.write_u16_be(port + 48, 30).unwrap(); // pnLoc.v
    loaded.memory.write_u16_be(port + 50, 40).unwrap(); // pnLoc.h
    loaded.memory.write_u16_be(port + 72, 2).unwrap(); // txMode = srcXor
    loaded.memory.write_u16_be(port + 74, 14).unwrap(); // txSize
    let other = PpcRgbColor {
        red: 0x1234,
        green: 0x5678,
        blue: 0x9abc,
    };
    let (mut fore, mut back) = (other, other);
    let (mut pen_h, mut pen_v, mut text_mode, mut text_size) = (0, 0, 0, 0);
    ppc_restore_process_port_draw_state(
        &mut loaded.memory,
        port,
        &mut fore,
        &mut back,
        &mut pen_h,
        &mut pen_v,
        &mut text_mode,
        &mut text_size,
    );
    assert_eq!((pen_v, pen_h, text_mode, text_size), (30, 40, 2, 14));
    assert_eq!(
        (fore, back),
        ppc_port_rgb_colors(&mut loaded.memory, port).unwrap()
    );
}

#[test]
fn move_window_erases_uncovered_behind_window_content_including_former_title_bar() {
    let pef = synthetic_pef_with_import(b"MoveWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    // Back window ("Score") on the right; front window starts overlapping it
    // so the front window's title bar (y = 81..100) sits directly inside the
    // back window's content area (y = 60..200).
    let back = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (60, 300, 200, 500),
        0,
        true,
        u32::MAX,
    );
    let front = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (100, 220, 240, 460),
        0,
        true,
        u32::MAX,
    );
    let screen = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    // Paint a distinctive non-white pixel in the front window's content to
    // verify MoveWindow preserves its own moved bits, and paint a dark pixel
    // where the front window's title bar overlaps the back window's content.
    let marker = PpcRgbColor {
        red: 0x0000,
        green: 0x0000,
        blue: 0xffff,
    };
    let back_surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, back).unwrap();
    let expected_white =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, back_surface, PPC_RGB_WHITE)
            .unwrap();
    let front_surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, front).unwrap();
    let expected_marker =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, front_surface, marker).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, screen, (260, 140), marker);
    ppc_quickdraw_write_pixel(&mut loaded.memory, screen, (350, 90), PPC_RGB_BLACK);
    ppc_quickdraw_write_pixel(&mut loaded.memory, screen, (350, 130), PPC_RGB_BLACK);
    // Also paint a marker in the uncovered part of the back window (outside
    // front's structure) to verify untouched pixels are preserved.
    ppc_quickdraw_write_pixel(&mut loaded.memory, screen, (480, 180), marker);

    // Move front window away to the left (left=20, top=60).
    loaded.cpu.gpr[3] = front;
    loaded.cpu.gpr[4] = 20;
    loaded.cpu.gpr[5] = 60;
    loaded.cpu.gpr[6] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveWindow);

    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, screen, (350, 90)),
        Some(expected_white),
        "MoveWindow must erase where the moved window's title bar overlapped a window behind it",
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, screen, (350, 130)),
        Some(expected_white),
        "MoveWindow must erase where the moved window's content overlapped a window behind it",
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, screen, (480, 180)),
        Some(expected_marker),
        "MoveWindow must preserve untouched pixels of the window behind it",
    );
    // Front window's content shifted by (-200, -40): (260, 140) -> (60, 100).
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, screen, (60, 100)),
        Some(expected_marker),
        "MoveWindow must preserve the moved window's own copied content bits",
    );
}

#[test]
fn size_window_shrink_erases_uncovered_behind_window_content() {
    let pef = synthetic_pef_with_import(b"SizeWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let back = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (60, 260, 220, 460),
        0,
        true,
        u32::MAX,
    );
    let front = create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (80, 100, 200, 400),
        0,
        true,
        u32::MAX,
    );
    let screen = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let back_surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, back).unwrap();
    let expected_white =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, back_surface, PPC_RGB_WHITE)
            .unwrap();
    let marker = PpcRgbColor {
        red: 0x0000,
        green: 0x0000,
        blue: 0xffff,
    };
    let front_surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, front).unwrap();
    let expected_marker =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, front_surface, marker).unwrap();
    ppc_quickdraw_write_pixel(&mut loaded.memory, screen, (150, 140), marker);
    ppc_quickdraw_write_pixel(&mut loaded.memory, screen, (350, 140), PPC_RGB_BLACK);

    // Shrink front window width from 300 to 120 (right moves from 400 to 220),
    // uncovering (260..400, 80..200) of the back window.
    loaded.cpu.gpr[3] = front;
    loaded.cpu.gpr[4] = 120;
    loaded.cpu.gpr[5] = 120;
    loaded.cpu.gpr[6] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SizeWindow);

    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, screen, (350, 140)),
        Some(expected_white),
        "shrinking a front window must erase newly uncovered content of windows behind it",
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, screen, (150, 140)),
        Some(expected_marker),
        "shrinking a front window must preserve its own remaining content",
    );
}

#[test]
fn ppc_begin_update_clips_vis_and_clears_update_and_end_update_restores_vis() {
    // Inside Macintosh: Macintosh Toolbox Essentials (1992), pp. 4-106--4-107:
    // BeginUpdate saves visRgn, replaces it with visRgn ∩ local(updateRgn),
    // and empties updateRgn without changing the current port. EndUpdate
    // restores the saved visRgn without discarding new damage accumulated
    // during the update cycle.
    let pef = synthetic_pef_with_import(b"BeginUpdate");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 64]);

    let window = create_test_cwindow(&mut loaded, scratch, (40, 50, 160, 250), 0, true, u32::MAX);
    let vis_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    let update_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((0, 0, 120, 200))
    );

    // Invalidate local (10, 20, 50, 90) -> global (50, 70, 90, 140).
    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    ppc_write_rect(&mut loaded.memory, scratch + 32, 10, 20, 50, 90).unwrap();
    loaded.cpu.gpr[3] = scratch + 32;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvalRect);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((50, 70, 90, 140))
    );

    // BeginUpdate must preserve the current port, narrow visRgn to the local
    // intersection, and empty updateRgn.
    loaded
        .current_gworld
        .with_mut(|port| *port = PPC_MAIN_GWORLD);
    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::BeginUpdate);
    assert_eq!(*loaded.current_gworld, PPC_MAIN_GWORLD);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((0, 0, 0, 0)),
        "BeginUpdate must empty updateRgn"
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((10, 20, 50, 90)),
        "BeginUpdate must intersect visRgn with local updateRgn"
    );

    // Damage recorded between BeginUpdate and EndUpdate must survive EndUpdate.
    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    ppc_write_rect(&mut loaded.memory, scratch + 32, 60, 10, 80, 40).unwrap();
    loaded.cpu.gpr[3] = scratch + 32;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvalRect);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((100, 60, 120, 90))
    );

    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EndUpdate);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((0, 0, 120, 200)),
        "EndUpdate must restore the pre-BeginUpdate visRgn"
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((100, 60, 120, 90)),
        "EndUpdate must preserve damage invalidated during the update"
    );

    // BeginUpdate with an empty updateRgn narrows visRgn to empty and EndUpdate
    // restores the saved visRgn.
    ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();
    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::BeginUpdate);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((0, 0, 0, 0))
    );
    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EndUpdate);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((0, 0, 120, 200))
    );
}

#[test]
fn ppc_show_window_invalidates_update_rgn_for_begin_update() {
    let pef = synthetic_pef_with_import(b"ShowWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 64]);

    let window = create_test_cwindow(&mut loaded, scratch, (40, 50, 160, 250), 0, false, u32::MAX);
    let vis_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    let update_rgn = loaded
        .memory
        .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    ppc_set_empty_rgn(&mut loaded.memory, update_rgn).unwrap();

    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ShowWindow);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((40, 50, 160, 250)),
        "ShowWindow must add the window content to updateRgn so BeginUpdate does not clip out redraws"
    );

    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::BeginUpdate);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn),
        Some((0, 0, 120, 200))
    );
    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EndUpdate);
}
