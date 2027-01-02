use super::*;

#[test]
fn native_list_manager_stores_cells_rows_selection_and_geometry_in_public_records() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LScroll"),
        PpcImportDispatcherTarget::LScroll
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LSize"),
        PpcImportDispatcherTarget::LSize
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LSetDrawingMode"),
        PpcImportDispatcherTarget::LSetDrawingMode
    );
    let pef = synthetic_pef_with_import(b"LNew");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let view_ptr = scratch;
    let bounds_ptr = scratch + 8;
    let text_ptr = scratch + 20;
    let output_ptr = scratch + 32;
    let length_ptr = scratch + 48;
    let cell_ptr = scratch + 52;
    loaded.memory.add_region(scratch, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, view_ptr, 10, 20, 90, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
    loaded.memory.write_bytes(text_ptr, b"Pilot").unwrap();
    loaded.cpu.gpr[3] = view_ptr;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = (20u32 << 16) | 100;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    loaded
        .memory
        .write_u32_be(
            ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
                .unwrap(),
            1,
        )
        .unwrap();
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let list = loaded.cpu.gpr[3];
    let list_ptr = loaded.memory.read_u32_be(list).unwrap();
    assert_ne!(list, 0);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, list_ptr + PPC_LIST_DATA_BOUNDS_OFFSET),
        Some((0, 0, 2, 2))
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, list_ptr + PPC_LIST_VISIBLE_OFFSET),
        Some((0, 0, 2, 2))
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(list_ptr + PPC_LIST_MAX_INDEX_OFFSET),
        Some(8)
    );
    assert_eq!(
        loaded
            .list_manager
            .get_record(list)
            .map(|record| record.cell_size),
        Some((20, 100))
    );
    let vertical_scroll = loaded
        .memory
        .read_u32_be(list_ptr + PPC_LIST_VSCROLL_OFFSET)
        .unwrap();
    assert_ne!(vertical_scroll, 0);
    assert_eq!(
        loaded
            .memory
            .read_u32_be(list_ptr + PPC_LIST_HSCROLL_OFFSET),
        Some(0)
    );
    let vertical_scroll_ptr = ppc_control_ptr(&mut loaded.memory, vertical_scroll).unwrap();
    assert_eq!(
        ppc_read_rect(
            &mut loaded.memory,
            vertical_scroll_ptr + PPC_CONTROL_RECT_OFFSET,
        ),
        Some((9, 220, 91, 236))
    );
    assert_eq!(
        loaded
            .memory
            .read_u8(vertical_scroll_ptr + PPC_CONTROL_VISIBLE_OFFSET),
        Some(0)
    );
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LSetDrawingMode);
    assert!(loaded.list_manager.get_record(list).unwrap().draw_enabled);
    assert_eq!(
        loaded
            .memory
            .read_u8(vertical_scroll_ptr + PPC_CONTROL_VISIBLE_OFFSET),
        Some(0xff)
    );

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LSetDrawingMode);
    assert!(!loaded.list_manager.get_record(list).unwrap().draw_enabled);
    assert_eq!(loaded.memory.read_u8(vertical_scroll_ptr + PPC_CONTROL_VISIBLE_OFFSET), Some(0xff));
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LSetDrawingMode);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LSetCell;
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = 5;
    loaded.cpu.gpr[5] = (1u32 << 16) | 1;
    loaded.cpu.gpr[6] = list;
    loaded.run_with_hle_imports(128);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LGetCell;
    loaded.memory.write_u16_be(length_ptr, 16).unwrap();
    loaded.cpu.gpr[3] = output_ptr;
    loaded.cpu.gpr[4] = length_ptr;
    loaded.cpu.gpr[5] = (1u32 << 16) | 1;
    loaded.cpu.gpr[6] = list;
    loaded.run_with_hle_imports(128);
    assert_eq!(loaded.memory.read_u16_be(length_ptr), Some(5));
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, output_ptr, 5),
        Some(b"Pilot".to_vec())
    );

    loaded.memory.write_bytes(output_ptr, b"XXXXX").unwrap();
    loaded.memory.write_u16_be(length_ptr, 3).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.run_with_hle_imports(128);
    assert_eq!(loaded.memory.read_u16_be(length_ptr), Some(3));
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, output_ptr, 5),
        Some(b"PilXX".to_vec())
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LSetSelect;
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = (1u32 << 16) | 1;
    loaded.cpu.gpr[5] = list;
    loaded.run_with_hle_imports(128);
    loaded.memory.write_u16_be(cell_ptr, 0).unwrap();
    loaded.memory.write_u16_be(cell_ptr + 2, 0).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LGetSelect;
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = cell_ptr;
    loaded.cpu.gpr[5] = list;
    loaded.run_with_hle_imports(128);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u16_be(cell_ptr), Some(1));
    assert_eq!(loaded.memory.read_u16_be(cell_ptr + 2), Some(1));

    let selected_before_rejected_clicks = loaded.list_manager.get_record(list).unwrap().selected;
    loaded.cpu.gpr[3] = (9u32 << 16) | 20;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LClick);
    assert_eq!(
        loaded.list_manager.get_record(list).unwrap().selected, selected_before_rejected_clicks,
        "LClick must ignore points outside rView",
    );

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LActivate);
    assert_eq!(
        loaded
            .memory
            .read_u8(vertical_scroll_ptr + PPC_CONTROL_HILITE_OFFSET),
        Some(0xfe)
    );
    loaded.cpu.gpr[3] = (10u32 << 16) | 20;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LClick);
    assert_eq!(
        loaded.list_manager.get_record(list).unwrap().selected, selected_before_rejected_clicks,
        "LClick must ignore inactive lists",
    );
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LActivate);
    assert_eq!(
        loaded
            .memory
            .read_u8(vertical_scroll_ptr + PPC_CONTROL_HILITE_OFFSET),
        Some(0)
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LAddRow;
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = 2;
    loaded.cpu.gpr[5] = list;
    loaded.run_with_hle_imports(128);
    let list_ptr = loaded.memory.read_u32_be(list).unwrap();
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, list_ptr + PPC_LIST_DATA_BOUNDS_OFFSET),
        Some((0, 0, 5, 2))
    );
    assert_eq!(
        loaded.list_manager.get_record(list).map(|record| record.visible),
        Some((0, 0, 4, 2))
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, list_ptr + PPC_LIST_VISIBLE_OFFSET),
        Some((0, 0, 4, 2))
    );

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LScroll);
    let list_ptr = loaded.memory.read_u32_be(list).unwrap();
    assert_eq!(
        loaded.list_manager.get_record(list).map(|record| record.visible),
        Some((1, 0, 5, 2))
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, list_ptr + PPC_LIST_VISIBLE_OFFSET),
        Some((1, 0, 5, 2))
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(vertical_scroll_ptr + PPC_CONTROL_VALUE_OFFSET),
        Some(1)
    );

    loaded.cpu.gpr[3] = 100;
    loaded.cpu.gpr[4] = 40;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LSize);
    let list_ptr = loaded.memory.read_u32_be(list).unwrap();
    assert_eq!(
        loaded
            .list_manager
            .get_record(list)
            .map(|record| record.view_rect),
        Some((10, 20, 50, 120))
    );
    assert_eq!(
        loaded.list_manager.get_record(list).map(|record| record.visible),
        Some((1, 0, 3, 1))
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, list_ptr + PPC_LIST_VIEW_OFFSET),
        Some((10, 20, 50, 120))
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, list_ptr + PPC_LIST_VISIBLE_OFFSET),
        Some((1, 0, 3, 1))
    );
    assert_eq!(
        ppc_read_rect(
            &mut loaded.memory,
            vertical_scroll_ptr + PPC_CONTROL_RECT_OFFSET,
        ),
        Some((9, 120, 51, 136))
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(vertical_scroll_ptr + PPC_CONTROL_MAX_OFFSET),
        Some(3)
    );

    loaded.cpu.gpr[3] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LDispose);
    assert_eq!(loaded.memory.read_u32_be(vertical_scroll), Some(0));
    assert!(!loaded.controls.contains_handle(vertical_scroll));
}

#[test]
fn native_list_manager_draws_cell_backgrounds_in_port_coordinates() {
    let pef = synthetic_pef_with_import(b"LNew");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x2200;
    let view_ptr = scratch;
    let bounds_ptr = scratch + 8;
    loaded.memory.add_region(scratch, vec![0; 24]);
    ppc_write_rect(&mut loaded.memory, view_ptr, 10, 20, 50, 120).unwrap();
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 3, 1).unwrap();
    loaded.cpu.gpr[3] = view_ptr;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = (20u32 << 16) | 100;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    loaded
        .memory
        .write_u32_be(
            ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
                .unwrap(),
            0,
        )
        .unwrap();
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let list = loaded.cpu.gpr[3];
    loaded
        .list_manager
        .with_record_mut(list, |record| {
            record.selected.insert((0, 0));
        })
        .unwrap();

    // NewCWindow gives an on-screen window a negative PixMap origin so
    // its local port coordinates map to its global screen position.
    ppc_set_port_origin(&mut loaded.memory, PPC_MAIN_GWORLD, -150, -40).unwrap();
    let surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
            .unwrap();
    assert_eq!((surface.top, surface.left), (-40, -150));
    let front = surface.front_buffer;
    let black =
        ppc_physical_screen_color_pixel(front, PPC_RGB_BLACK, &loaded.screen_clut).unwrap();
    let white =
        ppc_physical_screen_color_pixel(front, PPC_RGB_WHITE, &loaded.screen_clut).unwrap();
    assert!(ppc_fill_front_rect(
        &mut loaded.memory,
        front,
        (0, 0, front.height as i16, front.width as i16),
        PPC_RGB_WHITE,
    ));
    let record = loaded.list_manager.get_record(list).unwrap();
    ppc_list_draw(&mut loaded.memory, &loaded.gworlds, &record);

    // Row 0, column 0 is local (10,20)-(30,120), which maps to
    // screen (50,170)-(70,270) for this window origin.
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (260, 65)),
        Some(black),
        "selected list background must follow the port origin"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (110, 25)),
        Some(white),
        "selected list background must not remain at port-local screen coordinates"
    );
}

#[test]
fn native_list_manager_draws_nothing_through_an_empty_vis_rgn() {
    let pef = synthetic_pef_with_import(b"LNew");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x2200;
    let view_ptr = scratch;
    let bounds_ptr = scratch + 8;
    loaded.memory.add_region(scratch, vec![0; 24]);
    ppc_write_rect(&mut loaded.memory, view_ptr, 10, 20, 50, 120).unwrap();
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 3, 1).unwrap();
    loaded.cpu.gpr[3] = view_ptr;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = (20u32 << 16) | 100;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    loaded
        .memory
        .write_u32_be(
            ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
                .unwrap(),
            0,
        )
        .unwrap();
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let list = loaded.cpu.gpr[3];
    loaded
        .list_manager
        .with_record_mut(list, |record| {
            record.selected.insert((0, 0));
        })
        .unwrap();

    let front = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
        .unwrap()
        .front_buffer;
    let white =
        ppc_physical_screen_color_pixel(front, PPC_RGB_WHITE, &loaded.screen_clut).unwrap();
    assert!(ppc_fill_front_rect(
        &mut loaded.memory,
        front,
        (0, 0, front.height as i16, front.width as i16),
        PPC_RGB_WHITE,
    ));
    // A hidden window's visRgn is empty.
    let vis_rgn = loaded
        .memory
        .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    let region = loaded.memory.read_u32_be(vis_rgn).unwrap();
    loaded.memory.write_u16_be(region, 10).unwrap();
    ppc_write_rect(&mut loaded.memory, region + 2, 0, 0, 0, 0).unwrap();

    let record = loaded.list_manager.get_record(list).unwrap();
    ppc_list_draw(&mut loaded.memory, &loaded.gworlds, &record);

    // Row 0, the selected cell, covers local (10,20)-(30,120).
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (60, 20)),
        Some(white),
        "a list must not draw its selected cell through an empty visRgn"
    );
}

#[test]
fn native_list_manager_clips_partly_visible_row_text_to_view() {
    let pef = synthetic_pef_with_import(b"LNew");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x2200;
    let view_ptr = scratch;
    let bounds_ptr = scratch + 8;
    loaded.memory.add_region(scratch, vec![0; 24]);
    // A 30-pixel view of 20-pixel rows: row 1 is only half visible.
    ppc_write_rect(&mut loaded.memory, view_ptr, 10, 20, 40, 120).unwrap();
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 1).unwrap();
    loaded.cpu.gpr[3] = view_ptr;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = (20u32 << 16) | 100;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    loaded
        .memory
        .write_u32_be(
            ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
                .unwrap(),
            0,
        )
        .unwrap();
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let list = loaded.cpu.gpr[3];
    loaded
        .list_manager
        .with_record_mut(list, |record| {
            record.cells.insert((1, 0), b"WWWWWWWW".to_vec());
        })
        .unwrap();

    let surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
            .unwrap();
    let front = surface.front_buffer;
    let white =
        ppc_physical_screen_color_pixel(front, PPC_RGB_WHITE, &loaded.screen_clut).unwrap();
    assert!(ppc_fill_front_rect(
        &mut loaded.memory,
        front,
        (0, 0, front.height as i16, front.width as i16),
        PPC_RGB_WHITE,
    ));
    let record = loaded.list_manager.get_record(list).unwrap();
    assert_eq!(record.visible.2, 2, "the half-visible row is drawn");
    ppc_list_draw(&mut loaded.memory, &loaded.gworlds, &record);

    let ink_rows = |memory: &mut PpcSectionMem, rows: std::ops::Range<i16>| {
        rows.flat_map(|v| (20..120).map(move |h| (h, v)))
            .filter(|&(h, v)| {
                let (top, left, _, _) = surface.local_rect_i16((v, h, v, h));
                ppc_quickdraw_read_pixel(memory, front, (i32::from(left), i32::from(top))) != Some(white)
            })
            .count()
    };
    assert!(
        ink_rows(&mut loaded.memory, 30..40) > 0,
        "the visible half of row 1 keeps its text"
    );
    assert_eq!(
        ink_rows(&mut loaded.memory, 40..52),
        0,
        "row text must be clipped at the bottom of rView"
    );
}

#[test]
fn attached_list_manager_mutations_and_lifetime_cross_isa_immediately() {
    let mut native = load_pef_application(&synthetic_pef_with_import(b"LNew")).unwrap();
    let (mut classic, _classic_cpu, _classic_bus) = setup_with_port();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);

    let scratch = PPC_DATA_BASE + 0x1800;
    let view_ptr = scratch;
    let bounds_ptr = scratch + 8;
    let classic_text_ptr = scratch + 20;
    let native_text_ptr = scratch + 32;
    let output_ptr = scratch + 48;
    let length_ptr = scratch + 64;
    native.memory.add_region(scratch, vec![0; 80]);
    ppc_write_rect(&mut native.memory, view_ptr, 10, 20, 50, 220).unwrap();
    ppc_write_rect(&mut native.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
    native
        .memory
        .write_bytes(classic_text_ptr, b"Classic")
        .unwrap();
    native
        .memory
        .write_bytes(native_text_ptr, b"Native")
        .unwrap();

    native.cpu.gpr[3] = view_ptr;
    native.cpu.gpr[4] = bounds_ptr;
    native.cpu.gpr[5] = (20u32 << 16) | 100;
    native.cpu.gpr[6] = 0;
    native.cpu.gpr[7] = PPC_MAIN_GWORLD;
    native.cpu.gpr[8] = 0;
    native.cpu.gpr[9] = 0;
    native.cpu.gpr[10] = 0;
    native
        .memory
        .write_u32_be(
            ppc_parameter_area_slot_addr(native.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
                .unwrap(),
            0,
        )
        .unwrap();
    native.run_with_hle_imports(128);
    let first_list = native.cpu.gpr[3];
    assert!(classic.list_states.contains_handle(first_list));
    assert_eq!(
        native
            .list_manager
            .get_record(first_list)
            .map(|record| record.cell_size),
        Some((20, 100))
    );

    classic
        .list_states
        .with_record_mut(first_list, |classic_state| {
            classic_state.cells.insert((1, 1), b"Classic".to_vec());
            classic_state.selected.insert((1, 1));
            classic_state.draw_enabled = true;
        })
        .unwrap();

    native.memory.write_u16_be(length_ptr, 16).unwrap();
    native.cpu.gpr[3] = output_ptr;
    native.cpu.gpr[4] = length_ptr;
    native.cpu.gpr[5] = (1u32 << 16) | 1;
    native.cpu.gpr[6] = first_list;
    run_test_import(&mut native, PpcImportDispatcherTarget::LGetCell);
    assert_eq!(native.memory.read_u16_be(length_ptr), Some(7));
    assert_eq!(
        ppc_memory_read_bytes(&mut native.memory, output_ptr, 7),
        Some(b"Classic".to_vec())
    );

    native.cpu.gpr[3] = native_text_ptr;
    native.cpu.gpr[4] = 6;
    native.cpu.gpr[5] = 0;
    native.cpu.gpr[6] = first_list;
    run_test_import(&mut native, PpcImportDispatcherTarget::LSetCell);
    assert_eq!(
        classic
            .list_states
            .get_record(first_list)
            .and_then(|record| record.cells.get(&(0, 0)).cloned())
            .as_deref(),
        Some(b"Native".as_slice())
    );

    native.cpu.gpr[3] = view_ptr;
    native.cpu.gpr[4] = bounds_ptr;
    native.cpu.gpr[5] = (20u32 << 16) | 100;
    native.cpu.gpr[6] = 0;
    native.cpu.gpr[7] = PPC_MAIN_GWORLD;
    native.cpu.gpr[8] = 0;
    native.cpu.gpr[9] = 0;
    native.cpu.gpr[10] = 0;
    run_test_import(&mut native, PpcImportDispatcherTarget::LNew);
    let second_list = native.cpu.gpr[3];
    assert_ne!(first_list, second_list);
    assert_eq!(classic.list_states.len(), 2);
    assert_eq!(
        native
            .list_manager
            .get_record(second_list)
            .map(|record| record.cell_size),
        Some((20, 100))
    );

    native.cpu.gpr[3] = first_list;
    run_test_import(&mut native, PpcImportDispatcherTarget::LDispose);
    assert!(!classic.list_states.contains_handle(first_list));
    assert!(classic.list_states.contains_handle(second_list));
}

#[test]
fn cloned_native_adapter_detaches_list_manager_state() {
    let original = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    original.list_manager.insert_record(
        0x0032_1000,
        PpcListRecord {
            handle: 0x0032_1000,
            cells_handle: 0x0032_2000,
            view_rect: (0, 0, 40, 100),
            data_bounds: (0, 0, 2, 1),
            cell_size: (20, 100),
            visible: (0, 0, 2, 1),
            port: PPC_MAIN_GWORLD,
            draw_enabled: true,
            active: true,
            cells: [((0, 0), b"Original".to_vec())].into(),
            selected: [(0, 0)].into(),
            last_click: (0, 0),
            last_click_tick: 10,
            definition: 0,
            definition_messages: Default::default(),
        },
    );
    let detached = original.clone();
    detached
        .list_manager
        .with_record_mut(0x0032_1000, |detached_record| {
            detached_record.cells.insert((0, 0), b"Detached".to_vec());
            detached_record.selected.clear();
        })
        .unwrap();
    detached.list_manager.insert_record(
        0x0032_3000,
        PpcListRecord {
            handle: 0x0032_3000,
            cells_handle: 0x0032_4000,
            view_rect: (0, 0, 20, 100),
            data_bounds: (0, 0, 1, 1),
            cell_size: (20, 100),
            visible: (0, 0, 1, 1),
            port: PPC_MAIN_GWORLD,
            draw_enabled: false,
            active: true,
            cells: Default::default(),
            selected: Default::default(),
            last_click: (-1, -1),
            last_click_tick: 0,
            definition: 0,
            definition_messages: Default::default(),
        },
    );

    assert_eq!(
        original
            .list_manager
            .get_record(0x0032_1000)
            .unwrap()
            .cells[&(0, 0)],
        b"Original"
    );
    assert!(original
        .list_manager
        .get_record(0x0032_1000)
        .unwrap()
        .selected
        .contains(&(0, 0)));
    assert!(!original.list_manager.contains_handle(0x0032_3000));
}

#[test]
fn native_list_manager_lnextcell_walks_rows_then_columns() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LNextCell"),
        PpcImportDispatcherTarget::LNextCell
    );
    let pef = synthetic_pef_with_import(b"LNew");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let (view_ptr, bounds_ptr, cell_ptr) = (scratch, scratch + 8, scratch + 52);
    loaded.memory.add_region(scratch, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, view_ptr, 10, 20, 90, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
    loaded.cpu.gpr[3] = view_ptr;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = (20u32 << 16) | 100;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = PPC_MAIN_GWORLD;
    for register in 8..=10 {
        loaded.cpu.gpr[register] = 0;
    }
    loaded
        .memory
        .write_u32_be(
            ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
                .unwrap(),
            1,
        )
        .unwrap();
    assert_eq!(
        loaded.run_with_hle_imports(128).unsupported_import_index,
        None
    );
    let list = loaded.cpu.gpr[3];

    let next = |loaded: &mut PpcLoadedApp, h_next: u32, v_next: u32| {
        loaded.cpu.gpr[3] = h_next;
        loaded.cpu.gpr[4] = v_next;
        loaded.cpu.gpr[5] = cell_ptr;
        loaded.cpu.gpr[6] = list;
        run_test_import(loaded, PpcImportDispatcherTarget::LNextCell);
        let cell = (
            loaded.memory.read_u16_be(cell_ptr).unwrap() as i16,
            loaded.memory.read_u16_be(cell_ptr + 2).unwrap() as i16,
        );
        (loaded.cpu.gpr[3], cell)
    };
    loaded.memory.write_u32_be(cell_ptr, 0).unwrap();
    assert_eq!(next(&mut loaded, 1, 1), (1, (0, 1)));
    assert_eq!(next(&mut loaded, 1, 1), (1, (1, 0)));
    assert_eq!(next(&mut loaded, 1, 0), (1, (1, 1)));
    assert_eq!(next(&mut loaded, 1, 0), (0, (1, 1)));
    assert_eq!(next(&mut loaded, 0, 1), (0, (1, 1)));
}

#[test]
fn llastclick_writes_the_last_clicked_cell_through_the_result_pointer() {
    let pef = synthetic_pef_with_import(b"LLastClick");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let handle = scratch;
    let list_ptr = scratch + 0x10;
    let result_ptr = scratch + 0x100;
    loaded.memory.add_region(scratch, vec![0; 0x110]);
    loaded.memory.write_u32_be(handle, list_ptr).unwrap();
    loaded
        .memory
        .write_u32_be(list_ptr + PPC_LIST_LAST_CLICK_OFFSET, 0x0002_0000)
        .unwrap();
    loaded.cpu.gpr[3] = result_ptr;
    loaded.cpu.gpr[4] = handle;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(result_ptr), Some(0x0002_0000));
}

#[test]
fn lautoscroll_pins_the_origin_when_every_row_fits() {
    let pef = synthetic_pef_with_import(b"LNew");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let view_ptr = scratch;
    let bounds_ptr = scratch + 8;
    loaded.memory.add_region(scratch, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, view_ptr, 10, 20, 90, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 1).unwrap();
    loaded.cpu.gpr[3] = view_ptr;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = (20u32 << 16) | 200;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    loaded.run_with_hle_imports(128);
    let list = loaded.cpu.gpr[3];
    let list_ptr = loaded.memory.read_u32_be(list).unwrap();

    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = 1u32 << 16;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LSetSelect);
    loaded.cpu.gpr[3] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LAutoScroll);

    assert_eq!(
        ppc_read_rect(&mut loaded.memory, list_ptr + PPC_LIST_VISIBLE_OFFSET),
        Some((0, 0, 2, 1))
    );
}

#[test]
fn lautoscroll_moves_the_list_only_for_a_selection_out_of_view() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"LNew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 90, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 0, 0, 20, 1).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    loaded.cpu.gpr[5] = (20u32 << 16) | 200;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    loaded.run_with_hle_imports(128);
    let list = loaded.cpu.gpr[3];

    // Four rows show: 0-3 at first, then 10-13.
    for (selected, first_visible) in [(3, 0), (10, 10), (13, 10), (2, 2)] {
        loaded.list_manager.with_record_mut(list, |record| {
            record.selected = [(selected, 0)].into();
        });
        loaded.cpu.gpr[3] = list;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::LAutoScroll);
        let record = loaded.list_manager.get_record(list).unwrap();
        assert_eq!(record.visible.0, first_visible, "row {selected} selected");
    }
}

const LOGGING_LDEF_VECTOR: u32 = 0x0180_0000;
/// The logging LDEF's call count, then one 32-byte entry per call from +16:
/// message, select, cell, data offset, data length and the lRect words.
const LOGGING_LDEF_LOG: u32 = LOGGING_LDEF_VECTOR + 0x80;

/// Native code that appends its arguments to the log.
const LOGGING_LDEF_CODE: [u32; 17] = [
    0x3d80_0180, // lis r12, LOG@h
    0x618c_0080, // ori r12, r12, 0x80
    0x816c_0000, // lwz r11, 0(r12)
    0x556a_2834, // slwi r10, r11, 5
    0x7d4a_6214, // add r10, r10, r12
    0x906a_0010, // stw r3, 16(r10): lMessage
    0x908a_0014, // stw r4, 20(r10): lSelect
    0x90ca_0018, // stw r6, 24(r10): lCell
    0x90ea_001c, // stw r7, 28(r10): lDataOffset
    0x910a_0020, // stw r8, 32(r10): lDataLen
    0x8005_0000, // lwz r0, 0(r5): lRect top/left
    0x900a_0024, // stw r0, 36(r10)
    0x8005_0004, // lwz r0, 4(r5): lRect bottom/right
    0x900a_0028, // stw r0, 40(r10)
    0x396b_0001, // addi r11, r11, 1
    0x916c_0000, // stw r11, 0(r12)
    0x4e80_0020, // blr
];

/// Installs application LDEF 128 as native code behind a routine descriptor
/// that logs every message it receives.
fn install_logging_ldef(loaded: &mut PpcLoadedApp) {
    loaded
        .memory
        .add_region(LOGGING_LDEF_VECTOR, vec![0; 0x800]);
    loaded
        .memory
        .write_u32_be(LOGGING_LDEF_VECTOR, LOGGING_LDEF_VECTOR + 8)
        .unwrap();
    loaded
        .memory
        .write_u32_be(LOGGING_LDEF_VECTOR + 4, PPC_DATA_BASE)
        .unwrap();
    for (index, &word) in LOGGING_LDEF_CODE.iter().enumerate() {
        loaded
            .memory
            .write_u32_be(LOGGING_LDEF_VECTOR + 8 + index as u32 * 4, word)
            .unwrap();
    }
    let mut descriptor =
        vec![0; (PPC_ROUTINE_DESCRIPTOR_HEADER_SIZE + PPC_ROUTINE_RECORD_SIZE) as usize];
    descriptor[..2].copy_from_slice(&PPC_MIXED_MODE_TRAP.to_be_bytes());
    descriptor[2] = PPC_ROUTINE_DESCRIPTOR_VERSION;
    let record = PPC_ROUTINE_DESCRIPTOR_HEADER_SIZE as usize;
    descriptor[record..record + 4].copy_from_slice(&0x000e_bd80u32.to_be_bytes());
    descriptor[record + 5] = PPC_ROUTINE_RECORD_POWERPC_ISA;
    descriptor[record + 6..record + 8]
        .copy_from_slice(&PPC_ROUTINE_FLAG_USE_NATIVE_ISA.to_be_bytes());
    descriptor[record + 8..record + 12].copy_from_slice(&LOGGING_LDEF_VECTOR.to_be_bytes());
    let ref_num = *loaded.process_file_system.current_resource_file;
    loaded
        .process_file_system
        .push_vfs_resource(PpcVfsResourceRecord {
            ref_num,
            path: String::new(),
            res_type: u32::from_be_bytes(*b"LDEF"),
            res_id: 128,
            name: Vec::new(),
            data: descriptor.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
}

/// (message, select, (row, column), data offset, data length, lRect) for
/// each logging LDEF call after the first `skip`.
#[allow(clippy::type_complexity)]
fn logging_ldef_calls(
    loaded: &mut PpcLoadedApp,
    skip: u32,
) -> Vec<(u32, u32, (i16, i16), u32, u32, (i16, i16, i16, i16))> {
    let count = loaded.memory.read_u32_be(LOGGING_LDEF_LOG).unwrap();
    (skip..count)
        .map(|call| {
            let entry = LOGGING_LDEF_LOG + 16 + call * 32;
            let word = |memory: &mut PpcSectionMem, offset: u32| {
                memory.read_u32_be(entry + offset).unwrap()
            };
            let cell = word(&mut loaded.memory, 8);
            (
                word(&mut loaded.memory, 0),
                word(&mut loaded.memory, 4),
                ((cell >> 16) as i16, cell as u16 as i16),
                word(&mut loaded.memory, 12),
                word(&mut loaded.memory, 16),
                ppc_read_rect(&mut loaded.memory, entry + 20).unwrap(),
            )
        })
        .collect()
}

fn run_list_import(loaded: &mut PpcLoadedApp, target: PpcImportDispatcherTarget, args: &[u32]) {
    loaded.imports[0].dispatcher_target = target;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    for (index, &arg) in args.iter().enumerate() {
        loaded.cpu.gpr[3 + index] = arg;
    }
    let probe = loaded.run_with_hle_imports(512);
    assert!(
        matches!(probe.result, PpcRunResult::Halted { .. }),
        "{target:?}: {:?}",
        probe.result
    );
}

#[test]
fn application_ldef_in_a_fragment_resource_is_prepared_and_called() {
    // A native definition resource is a routine descriptor followed by the
    // fragment that holds its code; the descriptor's record gives the
    // fragment's offset and says that it still needs preparing (PowerPC
    // System Software (1994), pp. 2-27--2-28). The fragment's initialization
    // routine, if it has one, runs once, before the definition's first
    // message, even when it creates a list with the same definition.
    for initializer in [
        None,
        Some(FragmentLdefInitializer::Succeeds),
        Some(FragmentLdefInitializer::CreatesList),
    ] {
        let mut loaded = app_with_fragment_ldef(fragment_ldef(initializer));
        run_list_import(
            &mut loaded,
            PpcImportDispatcherTarget::LNew,
            &FRAGMENT_LDEF_LIST,
        );
        assert_ne!(loaded.cpu.gpr[3], 0);
        assert_eq!(
            loaded.memory.read_u32_be(LOGGING_LDEF_LOG - 4),
            Some(u32::from(initializer.is_some()))
        );
        assert_fragment_ldef_drew_its_list(&mut loaded);
    }
}

/// What the initialization routine of a fragment LDEF does after it has
/// counted its call in the word before the log.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FragmentLdefInitializer {
    Succeeds,
    CreatesList,
    Fails,
}

const FRAGMENT_LDEF_SCRATCH: u32 = PPC_DATA_BASE + 0x1000;
const FRAGMENT_LDEF_LIST: [u32; 8] = [
    FRAGMENT_LDEF_SCRATCH,
    FRAGMENT_LDEF_SCRATCH + 8,
    (20 << 16) | 100,
    128,
    PPC_MAIN_GWORLD,
    1,
    0,
    0,
];

/// An LDEF resource made of a routine descriptor and a fragment that logs
/// the definition's messages.
fn fragment_ldef(initializer: Option<FragmentLdefInitializer>) -> Vec<u8> {
    let mut loader =
        synthetic_loader_with_chunks(b"InterfaceLib", b"TestImport", &[run_reloc(0x23, 2)]);
    let mut initializer_code = vec![
        0x3d80_0180u32, // lis r12, LOG@h
        0x816c_007c,    // lwz r11, 0x7c(r12)
        0x396b_0001,    // addi r11, r11, 1
        0x916c_007c,    // stw r11, 0x7c(r12)
    ];
    if initializer == Some(FragmentLdefInitializer::CreatesList) {
        let load = |register: u32, value: u32| {
            [
                0x3c00_0000 | register << 21 | value >> 16, // lis
                0x6000_0000 | register << 21 | register << 16 | value & 0xffff, // ori
            ]
        };
        initializer_code.extend([
            0x7c08_02a6, // mflr r0
            0x9421_ffc0, // stwu r1, -64(r1)
            0x9001_0048, // stw r0, 72(r1)
        ]);
        for (register, value) in (3..).zip(FRAGMENT_LDEF_LIST) {
            initializer_code.extend(load(register, value));
        }
        initializer_code.extend(load(12, PPC_IMPORT_TRAP_BASE)); // LNew
        initializer_code.extend([
            0x7d89_03a6, // mtctr r12
            0x4e80_0421, // bctrl
            0x8001_0048, // lwz r0, 72(r1)
            0x7c08_03a6, // mtlr r0
            0x3821_0040, // addi r1, r1, 64
        ]);
    }
    initializer_code.extend([
        if initializer == Some(FragmentLdefInitializer::Fails) {
            0x3860_ffff // li r3, -1
        } else {
            0x3860_0000 // li r3, 0
        },
        0x4e80_0020, // blr
    ]);
    let code: Vec<u8> = LOGGING_LDEF_CODE
        .iter()
        .chain(&initializer_code)
        .flat_map(|word| word.to_be_bytes())
        .collect();
    let mut data = vec![0; 16];
    if initializer.is_some() {
        write_i32(&mut loader, 8, 1);
        write_u32(&mut loader, 12, 8);
        write_u32(&mut data, 8, LOGGING_LDEF_CODE.len() as u32 * 4);
    }
    let fragment = synthetic_pef_with_loader_code_and_data(loader, &code, &data);
    let header = (PPC_ROUTINE_DESCRIPTOR_HEADER_SIZE + PPC_ROUTINE_RECORD_SIZE) as usize;
    let mut resource = vec![0; header];
    resource[..2].copy_from_slice(&PPC_MIXED_MODE_TRAP.to_be_bytes());
    resource[2] = PPC_ROUTINE_DESCRIPTOR_VERSION;
    let record = PPC_ROUTINE_DESCRIPTOR_HEADER_SIZE as usize;
    resource[record..record + 4].copy_from_slice(&0x000e_bd80u32.to_be_bytes());
    resource[record + 5] = PPC_ROUTINE_RECORD_POWERPC_ISA;
    // procDescriptorIsRelative, fragmentNeedsPreparing and useNativeISA.
    resource[record + 6..record + 8].copy_from_slice(&7u16.to_be_bytes());
    resource[record + 8..record + 12].copy_from_slice(&(header as u32).to_be_bytes());
    resource.extend_from_slice(&fragment);
    resource
}

/// An application whose resource file holds `ldef` as LDEF 128.
fn app_with_fragment_ldef(ldef: Vec<u8>) -> PpcLoadedApp {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"LNew")).unwrap();
    loaded
        .memory
        .add_region(LOGGING_LDEF_VECTOR, vec![0; 0x800]);
    let ref_num = *loaded.process_file_system.current_resource_file;
    loaded
        .process_file_system
        .push_vfs_resource(PpcVfsResourceRecord {
            ref_num,
            path: String::new(),
            res_type: u32::from_be_bytes(*b"LDEF"),
            res_id: 128,
            name: Vec::new(),
            data: ldef.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
    loaded.memory.add_region(FRAGMENT_LDEF_SCRATCH, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, FRAGMENT_LDEF_SCRATCH, 10, 20, 50, 120).unwrap();
    ppc_write_rect(&mut loaded.memory, FRAGMENT_LDEF_SCRATCH + 8, 0, 0, 2, 1).unwrap();
    loaded
}

/// The messages `LNew` sends to a definition for `FRAGMENT_LDEF_LIST`.
fn assert_fragment_ldef_drew_its_list(loaded: &mut PpcLoadedApp) {
    assert_eq!(
        logging_ldef_calls(loaded, 0),
        vec![
            (0, 0, (0, 0), 0, 0, (10, 20, 50, 120)),
            (1, 0, (0, 0), 0, 0, (10, 20, 30, 120)),
            (1, 0, (1, 0), 0, 0, (30, 20, 50, 120)),
        ]
    );
}

#[test]
fn failed_ldef_fragment_is_not_retried_until_another_replaces_it() {
    let mut loaded = app_with_fragment_ldef(fragment_ldef(Some(FragmentLdefInitializer::Fails)));
    let definition_address = |loaded: &mut PpcLoadedApp| {
        let handle = loaded.vfs_resources.last().unwrap().handle;
        (handle, loaded.memory.read_u32_be(handle).unwrap())
    };
    run_list_import(
        &mut loaded,
        PpcImportDispatcherTarget::LNew,
        &FRAGMENT_LDEF_LIST,
    );
    let list = loaded.cpu.gpr[3];
    assert_ne!(list, 0);
    let (handle, address) = definition_address(&mut loaded);
    assert_ne!(address, 0);
    // Later messages do not run the initialization routine again, and none
    // reaches the definition.
    run_list_import(
        &mut loaded,
        PpcImportDispatcherTarget::LSetDrawingMode,
        &[1, list],
    );
    run_list_import(&mut loaded, PpcImportDispatcherTarget::LDraw, &[0, list]);
    assert_eq!(loaded.memory.read_u32_be(LOGGING_LDEF_LOG - 4), Some(1));
    assert!(logging_ldef_calls(&mut loaded, 0).is_empty());

    // The application unloads the definition and loads another that takes
    // the same address. It is initialized and receives its messages.
    run_list_import(&mut loaded, PpcImportDispatcherTarget::LDispose, &[list]);
    run_list_import(
        &mut loaded,
        PpcImportDispatcherTarget::ReleaseResource,
        &[handle],
    );
    assert_eq!(loaded.memory.read_u32_be(LOGGING_LDEF_LOG - 4), Some(1));
    loaded
        .process_file_system
        .with_resource_manager_mut(|resource_manager| {
            resource_manager.vfs_resources.last_mut().unwrap().data =
                fragment_ldef(Some(FragmentLdefInitializer::Succeeds)).into();
        });
    run_list_import(
        &mut loaded,
        PpcImportDispatcherTarget::LNew,
        &FRAGMENT_LDEF_LIST,
    );
    assert_ne!(loaded.cpu.gpr[3], 0);
    assert_eq!(definition_address(&mut loaded).1, address);
    assert_eq!(loaded.memory.read_u32_be(LOGGING_LDEF_LOG - 4), Some(2));
    assert_fragment_ldef_drew_its_list(&mut loaded);
}

#[test]
fn definition_stored_in_a_standard_list_draws_its_cells() {
    // Native applications create a standard list, then store a handle to a
    // 68K jump to a universal procedure pointer in listDefProc.
    let pef = synthetic_pef_with_import(b"LNew");
    let mut loaded = load_pef_application(&pef).unwrap();
    install_logging_ldef(&mut loaded);
    let scratch = PPC_DATA_BASE + 0x1000;
    let (stub_handle, stub, descriptor) = (scratch + 0x20, scratch + 0x30, scratch + 0x40);
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 50, 120).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 0, 0, 2, 1).unwrap();
    let bytes = loaded.process_file_system.vfs_resources[0].data.to_vec();
    loaded.memory.write_bytes(descriptor, &bytes).unwrap();
    loaded.memory.write_u32_be(stub_handle, stub).unwrap();
    loaded.memory.write_u16_be(stub, 0x4EF9).unwrap();
    // A transition vector, which 68K code cannot jump to.
    loaded
        .memory
        .write_u32_be(stub + 2, LOGGING_LDEF_VECTOR)
        .unwrap();
    run_list_import(
        &mut loaded,
        PpcImportDispatcherTarget::LNew,
        &[
            scratch,
            scratch + 8,
            (20 << 16) | 100,
            0,
            PPC_MAIN_GWORLD,
            1,
            0,
            0,
        ],
    );
    let list = loaded.cpu.gpr[3];
    let list_ptr = loaded.memory.read_u32_be(list).unwrap();
    loaded
        .memory
        .write_u32_be(list_ptr + 64, stub_handle)
        .unwrap();
    run_list_import(
        &mut loaded,
        PpcImportDispatcherTarget::LSetDrawingMode,
        &[1, list],
    );
    assert_eq!(logging_ldef_calls(&mut loaded, 0), vec![]);
    let has_definition = |loaded: &mut PpcLoadedApp| {
        let record = loaded.list_manager.get_record(list).unwrap();
        super::super::dispatch_control_definition::ppc_list_has_application_definition(
            &mut loaded.memory,
            &record,
        )
    };
    assert!(!has_definition(&mut loaded));

    loaded.memory.write_u32_be(stub + 2, descriptor).unwrap();
    assert!(has_definition(&mut loaded));

    // A handle to the routine descriptor itself needs no 68K code to run.
    loaded.memory.write_u32_be(stub_handle, descriptor).unwrap();
    run_list_import(
        &mut loaded,
        PpcImportDispatcherTarget::LSetSelect,
        &[1, 1 << 16, list],
    );
    assert_eq!(
        logging_ldef_calls(&mut loaded, 0),
        vec![
            (1, 0, (0, 0), 0, 0, (10, 20, 30, 120)),
            (1, 1, (1, 0), 0, 0, (30, 20, 50, 120)),
        ]
    );
}

#[test]
fn application_ldef_draws_each_cell_with_its_selection_and_data() {
    // LNew with an application LDEF sends it lInitMsg, then the List
    // Manager sends lDrawMsg for each visible cell with the cell's rectangle,
    // selection and data location, instead of drawing the standard text
    // cells (More Macintosh Toolbox (1993), pp. 4-102--4-104). Escape
    // Velocity Nova's mission BBS list (LDEF 128) drew its highlight on the
    // wrong row because its own definition never ran.
    let pef = synthetic_pef_with_import(b"LNew");
    let mut loaded = load_pef_application(&pef).unwrap();
    install_logging_ldef(&mut loaded);
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 50, 120).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 0, 0, 2, 1).unwrap();
    loaded.memory.write_bytes(scratch + 20, b"Xyon").unwrap();
    let clip_before = loaded
        .memory
        .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
        .unwrap();
    run_list_import(
        &mut loaded,
        PpcImportDispatcherTarget::LNew,
        &[scratch, scratch + 8, (20 << 16) | 100, 128, PPC_MAIN_GWORLD, 1, 0, 0],
    );
    let list = loaded.cpu.gpr[3];
    assert_ne!(list, 0);
    let list_ptr = loaded.memory.read_u32_be(list).unwrap();
    assert_eq!(
        loaded.memory.read_u32_be(list_ptr + PPC_LIST_INDENT_OFFSET),
        Some(0),
        "only the standard LDEF sets indent"
    );
    assert_eq!(
        logging_ldef_calls(&mut loaded, 0),
        vec![
            (0, 0, (0, 0), 0, 0, (10, 20, 50, 120)),
            (1, 0, (0, 0), 0, 0, (10, 20, 30, 120)),
            (1, 0, (1, 0), 0, 0, (30, 20, 50, 120)),
        ]
    );

    run_list_import(
        &mut loaded,
        PpcImportDispatcherTarget::LSetCell,
        &[scratch + 20, 4, 1 << 16, list],
    );
    let before = loaded.memory.read_u32_be(LOGGING_LDEF_LOG).unwrap();
    run_list_import(
        &mut loaded,
        PpcImportDispatcherTarget::LSetSelect,
        &[1, 1 << 16, list],
    );
    assert_eq!(
        logging_ldef_calls(&mut loaded, before),
        vec![
            (1, 0, (0, 0), 0, 0, (10, 20, 30, 120)),
            (1, 1, (1, 0), 0, 4, (30, 20, 50, 120)),
        ],
        "the selected cell is drawn selected"
    );
    assert_eq!(
        loaded
            .memory
            .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET),
        Some(clip_before),
        "the port's own clip region is restored"
    );
}

/// A drawn list of ten 20-pixel rows, four of them visible, with a vertical
/// scroll bar at (9, 120, 91, 136).
fn scrolling_test_list() -> (PpcLoadedApp, u32) {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"LNew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x2400;
    loaded.memory.add_region(scratch, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 90, 120).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 0, 0, 10, 1).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    loaded.cpu.gpr[5] = (20u32 << 16) | 100;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[8] = 1;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    let vertical_scroll_argument =
        ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT).unwrap();
    loaded
        .memory
        .write_u32_be(vertical_scroll_argument, 1)
        .unwrap();
    loaded.run_with_hle_imports(128);
    let list = loaded.cpu.gpr[3];
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LSetDrawingMode);
    loaded.list_manager.with_record_mut(list, |record| {
        record.selected.insert((2, 0));
    });
    (loaded, list)
}

fn press_list(loaded: &mut PpcLoadedApp, list: u32, (v, h): (i16, i16), button: bool) {
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_button: button,
        mouse_v: v,
        mouse_h: h,
        ..PpcInputSnapshot::default()
    });
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LClick;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = (u32::from(v as u16) << 16) | u32::from(h as u16);
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = list;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(
        matches!(probe.result, PpcRunResult::Halted { .. }),
        !button,
        "LClick keeps control exactly while the button is down",
    );
}

fn release_list(loaded: &mut PpcLoadedApp, (v, h): (i16, i16)) {
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_v: v,
        mouse_h: h,
        ..PpcInputSnapshot::default()
    });
    let probe = loaded.run_with_hle_imports(64);
    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(loaded.cpu.gpr[3], 0, "a scroll bar click is no double-click");
}

fn first_visible_row(loaded: &mut PpcLoadedApp, list: u32) -> i16 {
    let record = loaded.list_manager.get_record(list).unwrap();
    let list_ptr = loaded.memory.read_u32_be(list).unwrap();
    let handle = loaded
        .memory
        .read_u32_be(list_ptr + PPC_LIST_VSCROLL_OFFSET)
        .unwrap();
    let control = ppc_control_ptr(&mut loaded.memory, handle).unwrap();
    assert_eq!(
        loaded.memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET),
        Some(record.visible.0 as u16),
        "the scroll bar shows the first visible row",
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, list_ptr + PPC_LIST_VISIBLE_OFFSET),
        Some(record.visible)
    );
    assert_eq!(record.selected.iter().copied().collect::<Vec<_>>(), [(2, 0)]);
    record.visible.0
}

#[test]
fn list_click_in_the_scroll_bar_scrolls_until_the_button_is_released() {
    let (mut loaded, list) = scrolling_test_list();
    let (up, down, below, above) = ((14, 128), (86, 128), (70, 128), (28, 128));

    // An arrow moves one row and a page moves the four visible rows.
    press_list(&mut loaded, list, down, true);
    assert_eq!(first_visible_row(&mut loaded, list), 1);
    release_list(&mut loaded, down);
    assert_eq!(first_visible_row(&mut loaded, list), 1);
    press_list(&mut loaded, list, below, true);
    release_list(&mut loaded, below);
    assert_eq!(first_visible_row(&mut loaded, list), 5);
    press_list(&mut loaded, list, up, true);
    release_list(&mut loaded, up);
    assert_eq!(first_visible_row(&mut loaded, list), 4);
    press_list(&mut loaded, list, above, true);
    release_list(&mut loaded, above);
    assert_eq!(first_visible_row(&mut loaded, list), 0);

    // A click that is already over still counts.
    press_list(&mut loaded, list, down, false);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(first_visible_row(&mut loaded, list), 1);
}

#[test]
fn list_click_in_the_scroll_box_scrolls_to_where_it_is_dropped() {
    let (mut loaded, list) = scrolling_test_list();
    press_list(&mut loaded, list, (30, 128), true);
    assert_eq!(first_visible_row(&mut loaded, list), 0);
    release_list(&mut loaded, (88, 128));
    assert_eq!(first_visible_row(&mut loaded, list), 6);
}

#[test]
fn scrolling_to_the_end_clears_the_space_after_the_last_row() {
    let (mut loaded, list) = scrolling_test_list();
    // Rows of 30 pixels: two whole ones and part of a third fit.
    loaded.cpu.gpr[3] = (30u32 << 16) | 100;
    loaded.cpu.gpr[4] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LCellSize);
    let front = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
        .unwrap()
        .front_buffer;
    // Black left by a row drawn before the scroll.
    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (60, 85), 255);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 20;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LScroll);
    assert_eq!(loaded.list_manager.get_record(list).unwrap().visible.0, 8);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (60, 85)),
        Some(0)
    );
}

#[test]
fn list_scroll_arrow_repeats_while_it_is_held() {
    let (mut loaded, list) = scrolling_test_list();
    let down = (86, 128);
    loaded.set_clock_cycle_timing(1_000_000, 0);
    loaded.set_tick_count(100);
    press_list(&mut loaded, list, down, true);
    assert_eq!(first_visible_row(&mut loaded, list), 1);
    for (tick, row) in [(104, 1), (112, 2), (116, 3), (200, 4)] {
        loaded.set_tick_count(tick);
        loaded.run_with_hle_imports(64);
        assert_eq!(first_visible_row(&mut loaded, list), row);
    }
    // Off the arrow the list stops.
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_button: true,
        mouse_v: 50,
        mouse_h: 60,
        ..PpcInputSnapshot::default()
    });
    loaded.set_tick_count(300);
    loaded.run_with_hle_imports(64);
    assert_eq!(first_visible_row(&mut loaded, list), 4);
    release_list(&mut loaded, (50, 60));
}

#[test]
fn ppc_lget_cell_truncates_cell_data_to_buffer_capacity() {
    let (mut loaded, list) = scrolling_test_list();
    let src_ptr = PPC_DATA_BASE + 0x1000;
    let out_ptr = PPC_DATA_BASE + 0x1040;
    let len_ptr = PPC_DATA_BASE + 0x1080;
    loaded.memory.add_region(src_ptr, b"ABCDEFGH".to_vec());
    loaded.memory.add_region(out_ptr, vec![0xA5; 8]);
    loaded.memory.add_region(len_ptr, vec![0; 4]);

    let cell = (0u32 << 16) | 0;
    loaded.cpu.gpr[3] = src_ptr;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = cell;
    loaded.cpu.gpr[6] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LSetCell);

    // Shorter buffer: Inside Macintosh: More Macintosh Toolbox (1993),
    // pp. 4-82--4-83 specifies copying up to dataLen bytes and leaving
    // trailing buffer bytes untouched.
    loaded.memory.write_u16_be(len_ptr, 3).unwrap();
    loaded.cpu.gpr[3] = out_ptr;
    loaded.cpu.gpr[4] = len_ptr;
    loaded.cpu.gpr[5] = cell;
    loaded.cpu.gpr[6] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LGetCell);
    assert_eq!(loaded.memory.read_u16_be(len_ptr), Some(3));
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, out_ptr, 8),
        Some(b"ABC\xA5\xA5\xA5\xA5\xA5".to_vec())
    );

    // Zero-length buffer copies no bytes and reports 0.
    loaded.memory.write_bytes(out_ptr, &[0x5A; 8]).unwrap();
    loaded.memory.write_u16_be(len_ptr, 0).unwrap();
    loaded.cpu.gpr[3] = out_ptr;
    loaded.cpu.gpr[4] = len_ptr;
    loaded.cpu.gpr[5] = cell;
    loaded.cpu.gpr[6] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LGetCell);
    assert_eq!(loaded.memory.read_u16_be(len_ptr), Some(0));
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, out_ptr, 8),
        Some(vec![0x5A; 8])
    );

    // Cell outside dataBounds leaves buffer and length untouched.
    loaded.memory.write_u16_be(len_ptr, 4).unwrap();
    loaded.cpu.gpr[3] = out_ptr;
    loaded.cpu.gpr[4] = len_ptr;
    loaded.cpu.gpr[5] = (99u32 << 16) | 99;
    loaded.cpu.gpr[6] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LGetCell);
    assert_eq!(loaded.memory.read_u16_be(len_ptr), Some(4));
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, out_ptr, 8),
        Some(vec![0x5A; 8])
    );
}

#[test]
fn ppc_ladd_row_and_column_append_when_index_precedes_data_bounds() {
    let pef = synthetic_pef_with_import(b"LNew");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let view_ptr = scratch;
    let bounds_ptr = scratch + 8;
    let src_ptr = scratch + 16;
    let out_ptr = scratch + 32;
    let len_ptr = scratch + 48;
    loaded.memory.add_region(scratch, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, view_ptr, 0, 0, 80, 120).unwrap();
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
    loaded.cpu.gpr[3..=10].copy_from_slice(&[
        view_ptr,
        bounds_ptr,
        (16u32 << 16) | 40,
        0,
        PPC_MAIN_GWORLD,
        0,
        0,
        0,
    ]);
    loaded.run_with_hle_imports(128);
    let list = loaded.cpu.gpr[3];
    assert_ne!(list, 0);

    let set_cell = |loaded: &mut PpcLoadedApp, row: u32, col: u32, bytes: &[u8]| {
        loaded.memory.write_bytes(src_ptr, bytes).unwrap();
        loaded.cpu.gpr[3] = src_ptr;
        loaded.cpu.gpr[4] = bytes.len() as u32;
        loaded.cpu.gpr[5] = (row << 16) | col;
        loaded.cpu.gpr[6] = list;
        run_test_import(loaded, PpcImportDispatcherTarget::LSetCell);
    };
    let get_cell = |loaded: &mut PpcLoadedApp, row: u32, col: u32| -> Vec<u8> {
        loaded.memory.write_u16_be(len_ptr, 8).unwrap();
        loaded.cpu.gpr[3] = out_ptr;
        loaded.cpu.gpr[4] = len_ptr;
        loaded.cpu.gpr[5] = (row << 16) | col;
        loaded.cpu.gpr[6] = list;
        run_test_import(loaded, PpcImportDispatcherTarget::LGetCell);
        let len = loaded.memory.read_u16_be(len_ptr).unwrap() as u32;
        ppc_memory_read_bytes(&mut loaded.memory, out_ptr, len).unwrap()
    };

    set_cell(&mut loaded, 0, 0, b"R0C0");
    set_cell(&mut loaded, 1, 1, b"R1C1");

    // Inside Macintosh: More Macintosh Toolbox (1993), pp. 4-88--4-90:
    // rowNum/colNum outside dataBounds appends after the last row/column.
    loaded.cpu.gpr[3] = 2;
    loaded.cpu.gpr[4] = (-1i16 as u16) as u32;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LAddRow);
    assert_eq!(loaded.cpu.gpr[3] as i16, 2);
    let list_ptr = loaded.memory.read_u32_be(list).unwrap();
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, list_ptr + PPC_LIST_DATA_BOUNDS_OFFSET),
        Some((0, 0, 4, 2))
    );
    assert_eq!(get_cell(&mut loaded, 0, 0), b"R0C0");
    assert_eq!(get_cell(&mut loaded, 1, 1), b"R1C1");

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = (-1i16 as u16) as u32;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LAddRow);
    assert_eq!(loaded.cpu.gpr[3] as i16, 4);

    loaded.cpu.gpr[3] = 2;
    loaded.cpu.gpr[4] = (-1i16 as u16) as u32;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LAddColumn);
    assert_eq!(loaded.cpu.gpr[3] as i16, 2);
    let list_ptr = loaded.memory.read_u32_be(list).unwrap();
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, list_ptr + PPC_LIST_DATA_BOUNDS_OFFSET),
        Some((0, 0, 4, 4))
    );
    assert_eq!(get_cell(&mut loaded, 0, 0), b"R0C0");
    assert_eq!(get_cell(&mut loaded, 1, 1), b"R1C1");

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = (-1i16 as u16) as u32;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LAddColumn);
    assert_eq!(loaded.cpu.gpr[3] as i16, 4);
}
