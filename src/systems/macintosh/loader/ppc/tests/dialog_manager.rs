use super::*;

#[test]
fn carbon_standard_alert_weak_import_binds_and_dispatches() {
    let weak_pef = synthetic_pef_with_loader(synthetic_loader_with_symbol_class(
        b"CarbonLib",
        b"StandardAlert",
        0x82,
        &[sm_index_reloc(0x30, 0)],
    ));
    let mut weak_loaded = load_pef_application(&weak_pef).unwrap();
    assert_eq!(weak_loaded.imports[0].dispatcher_target, PpcImportDispatcherTarget::StandardAlert);
    assert_ne!(weak_loaded.imports[0].address, 0);
    assert_eq!(
        weak_loaded.memory.read_u32_be(PPC_DATA_BASE),
        Some(weak_loaded.imports[0].address)
    );

    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"StandardAlert");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[7] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn text_services_leave_events_for_the_application_without_an_input_method() {
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"TSMEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let event_ptr = PPC_DATA_BASE + 0x1000;
    let event = [0x00, 0x01, 0x00, 0x00, 0x12, 0x34, 0x56, 0x78];
    loaded.memory.add_region(event_ptr, event.to_vec());
    loaded.cpu.gpr[3] = event_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u32_be(event_ptr), Some(0x0001_0000));
    assert_eq!(loaded.memory.read_u32_be(event_ptr + 4), Some(0x1234_5678));
}

#[test]
fn standard_alert_waits_for_input_then_disposes_the_dialog() {
    let pef = synthetic_pef_with_library_import(b"AppearanceLib", b"StandardAlert");
    let mut loaded = load_pef_application(&pef).unwrap();
    let base = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(base, vec![0; 256]);
    loaded.memory.write_u16_be(base, 0x7fff).unwrap();
    loaded
        .memory
        .write_bytes(base + 32, b"\x0cVideo setup?")
        .unwrap();
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = base + 32;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = base;

    let probe = loaded.run_with_hle_imports(128);
    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(loaded.memory.read_u16_be(base), Some(0x7fff));
    let dialog = *loaded.current_gworld;
    assert!(ppc_window_is_visible(&mut loaded.memory, dialog));
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let point = (i32::from(bounds.1), i32::from(bounds.0));
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let border_pixel = ppc_quickdraw_read_pixel(&mut loaded.memory, front, point);
    let handles = loaded.handles();
    let items = ppc_dialog_items_for_dialog(&mut loaded.memory, &handles, dialog).unwrap();
    assert!(items.iter().any(
        |item| ppc_handle_bytes(&mut loaded.memory, &handles, item.handle).as_deref()
            == Some(b"Video setup?")
    ));
    let window_count = loaded.window_list.len();
    let caller = (loaded.cpu.gpr, loaded.cpu.lr, loaded.cpu.ctr, loaded.cpu.cr);
    assert_eq!(caller.0[3..8], [3, base + 32, 0, 0, base]);
    loaded.run_with_hle_imports(128);
    assert_eq!(
        loaded.window_list.len(),
        window_count,
        "waiting must reuse the alert"
    );
    assert_eq!(
        (loaded.cpu.gpr, loaded.cpu.lr, loaded.cpu.ctr, loaded.cpu.cr),
        caller,
        "an idle pass must leave the caller's registers intact"
    );

    loaded.set_event_queue([
        PpcQueuedEvent {
            what: 3,
            message: (u32::from(PPC_KEY_RETURN) << 8) | 13,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        },
        PpcQueuedEvent {
            what: 6,
            message: dialog,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        },
    ]);
    let probe = loaded.run_with_hle_imports(128);
    assert!(matches!(
        probe.result,
        PpcRunResult::Halted {
            pc: PPC_HALT_PC,
            ..
        }
    ));
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(base), Some(1));
    assert!(!loaded.window_list.contains(&dialog));
    assert!(!loaded
        .event_queue()
        .iter()
        .any(|event| event.what == 6 && event.message == dialog));
    assert!(!loaded
        .handles()
        .iter()
        .any(|record| record.handle == items_handle));
    let desktop_pixel = ppc_physical_screen_color_pixel(
        front,
        ppc_standard_desktop_color(&loaded.gworlds, point.0, point.1),
        &loaded.screen_clut,
    );
    assert_ne!(border_pixel, desktop_pixel);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, point),
        desktop_pixel
    );
}

#[test]
fn standard_alert_preserves_optional_button_ids_for_keyboard_and_mouse() {
    for (key, character, expected) in [(PPC_KEY_RETURN, 13, 2), (PPC_KEY_ESCAPE, 27, 3), (0, 0, 3)]
    {
        let pef = synthetic_pef_with_library_import(b"AppearanceLib", b"StandardAlert");
        let mut loaded = load_pef_application(&pef).unwrap();
        let base = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(base, vec![0; 256]);
        let params = base + 32;
        // No OK button. The second and third buttons retain IDs 2 and 3.
        loaded.memory.write_u32_be(params + 10, u32::MAX).unwrap();
        loaded.memory.write_u32_be(params + 14, base + 100).unwrap();
        loaded.memory.write_bytes(base + 100, b"\x04Quit").unwrap();
        loaded.memory.write_u16_be(params + 18, 2).unwrap();
        loaded.memory.write_u16_be(params + 20, 3).unwrap();
        loaded.cpu.gpr[3] = 3;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = params;
        loaded.cpu.gpr[7] = base;
        loaded.run_with_hle_imports(128);
        let dialog = *loaded.current_gworld;
        assert!(ppc_window_is_visible(&mut loaded.memory, dialog));
        let point = if key == 0 {
            let handles = loaded.handles();
            let items = ppc_dialog_items_for_dialog(&mut loaded.memory, &handles, dialog).unwrap();
            let bounds =
                ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
            (
                bounds.0 + items[2].rect.0 + 5,
                bounds.1 + items[2].rect.1 + 5,
            )
        } else {
            (0, 0)
        };
        loaded.set_event_queue([PpcQueuedEvent {
            what: if key == 0 { 1 } else { 3 },
            message: (u32::from(key) << 8) | character,
            when: 0,
            where_v: point.0,
            where_h: point.1,
            modifiers: 0,
        }]);
        loaded.run_with_hle_imports(128);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(base), Some(expected));
        assert!(!loaded.window_list.contains(&dialog));
    }
}

#[test]
fn standard_alert_rejects_an_invalid_output_pointer_without_creating_a_window() {
    let pef = synthetic_pef_with_library_import(b"AppearanceLib", b"StandardAlert");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[7] = 0;
    let count = loaded.window_list.len();
    loaded.run_with_hle_imports(128);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.window_list.len(), count);
}

#[test]
fn get_dialog_item_as_control_returns_control_handle() {
    let pef = synthetic_pef_with_library_import(b"AppearanceLib", b"GetDialogItemAsControl");
    let mut loaded = load_pef_application(&pef).unwrap();
    let output = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(output, vec![0; 4]);
    let mut ditl = vec![0; 18];
    ditl[2..6].copy_from_slice(&0x1234u32.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"OK");
    let items = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_DIALOG_ITEMS_OFFSET, items)
        .unwrap();
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = output;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(output), Some(0x1234));
}

#[test]
fn dialog_static_text_preserves_resource_line_breaks_before_wrapping() {
    let text =
        b"Toolbox Showcase 2.0\rClassic Macintosh Fat-App Fixture\rRunning 68K and PowerPC slices";

    assert_eq!(
        ppc_dialog_text_lines(text, 260),
        vec![
            b"Toolbox Showcase 2.0".to_vec(),
            b"Classic Macintosh Fat-App Fixture".to_vec(),
            b"Running 68K and PowerPC slices".to_vec(),
        ]
    );
}

#[test]
fn is_dialog_event_routes_front_dialog_input_and_rejects_foreign_updates() {
    let pef = synthetic_pef_with_import(b"IsDialogEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let event_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(event_ptr, vec![0; 16]);
    loaded
        .memory
        .write_u16_be(PPC_MAIN_GWORLD + PPC_CWINDOW_WINDOW_KIND_OFFSET, 2)
        .unwrap();
    loaded
        .memory
        .write_u8(PPC_MAIN_GWORLD + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded.window_list.push(PPC_MAIN_GWORLD);
    ppc_write_event_record(&mut loaded.memory, event_ptr, 3, b'G' as u32, 0, 20, 30, 0);
    loaded.cpu.gpr[3] = event_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    ppc_write_event_record(
        &mut loaded.memory,
        event_ptr,
        6,
        PPC_MAIN_GWORLD + 0x100,
        0,
        20,
        30,
        0,
    );
    loaded.cpu.gpr[3] = event_ptr;
    loaded.run_with_hle_imports(64);

    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn is_dialog_event_ignores_dialog_behind_front_window() {
    let pef = synthetic_pef_with_import(b"IsDialogEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let event_ptr = PPC_DATA_BASE + 0x1000;
    let overlay = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(event_ptr, vec![0; 16]);
    loaded.memory.add_region(overlay, vec![0; 256]);
    loaded
        .memory
        .write_u16_be(PPC_MAIN_GWORLD + PPC_CWINDOW_WINDOW_KIND_OFFSET, 2)
        .unwrap();
    loaded
        .memory
        .write_u8(PPC_MAIN_GWORLD + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u8(overlay + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded.window_list.with_mut(|windows| {
        windows.retain(|window| *window != PPC_MAIN_GWORLD);
        windows.insert(0, PPC_MAIN_GWORLD);
    });
    ppc_write_event_record(&mut loaded.memory, event_ptr, 3, b'G' as u32, 0, 20, 30, 0);
    loaded.cpu.gpr[3] = event_ptr;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 1);

    loaded.window_list.with_mut(|windows| windows.insert(0, overlay));
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = event_ptr;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn dialog_select_reports_enabled_item_hit_in_front_dialog() {
    let pef = synthetic_pef_with_import(b"DialogSelect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let event_ptr = scratch;
    let dialog_out_ptr = scratch + 16;
    let item_hit_ptr = scratch + 20;
    loaded.memory.add_region(scratch, vec![0; 32]);
    loaded
        .memory
        .write_u16_be(PPC_MAIN_GWORLD + PPC_CWINDOW_WINDOW_KIND_OFFSET, 2)
        .unwrap();
    loaded
        .memory
        .write_u8(PPC_MAIN_GWORLD + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded.window_list.push(PPC_MAIN_GWORLD);
    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&40i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&90i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"OK");
    let items = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_DIALOG_ITEMS_OFFSET, items)
        .unwrap();
    ppc_write_event_record(&mut loaded.memory, event_ptr, 1, 0, 0, 20, 30, 0);
    loaded.cpu.gpr[3] = event_ptr;
    loaded.cpu.gpr[4] = dialog_out_ptr;
    loaded.cpu.gpr[5] = item_hit_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(
        loaded.memory.read_u32_be(dialog_out_ptr),
        Some(PPC_MAIN_GWORLD)
    );
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(1));
}

#[test]
fn dialog_select_validates_the_dialog_it_redraws_for_an_update() {
    // DialogSelect redraws between BeginUpdate and EndUpdate, so the update
    // event must not recur after it handles one.
    let pef = synthetic_pef_with_import(b"DialogSelect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let event_ptr = scratch;
    loaded.memory.add_region(scratch, vec![0; 32]);
    loaded
        .memory
        .write_u16_be(PPC_MAIN_GWORLD + PPC_CWINDOW_WINDOW_KIND_OFFSET, 2)
        .unwrap();
    loaded
        .memory
        .write_u8(PPC_MAIN_GWORLD + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    loaded.window_list.push(PPC_MAIN_GWORLD);
    let items = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &[0xFF, 0xFF],
    );
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_DIALOG_ITEMS_OFFSET, items)
        .unwrap();
    let update_rgn = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &[0; 10],
    );
    ppc_write_rgn_bbox(&mut loaded.memory, update_rgn, 0, 0, 10, 10);
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_CWINDOW_UPDATE_RGN_OFFSET, update_rgn)
        .unwrap();
    loaded.set_event_queue([PpcQueuedEvent {
        what: 6,
        message: PPC_MAIN_GWORLD,
        when: 0,
        where_v: 0,
        where_h: 0,
        modifiers: 0,
    }]);
    ppc_write_event_record(&mut loaded.memory, event_ptr, 6, PPC_MAIN_GWORLD, 0, 0, 0, 0);
    loaded.cpu.gpr[3] = event_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;

    loaded.run_with_hle_imports(64);

    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((0, 0, 0, 0))
    );
    assert!(!loaded.event_queue().iter().any(|queued| queued.what == 6));
}

#[test]
fn find_dialog_item_returns_zero_based_index_and_minus_one_for_miss() {
    let pef = synthetic_pef_with_import(b"FindDialogItem");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&40i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&90i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"OK");
    let items = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_DIALOG_ITEMS_OFFSET, items)
        .unwrap();

    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = (20 << 16) | 30;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = (50 << 16) | 30;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], u32::MAX);
}

#[test]
fn created_user_item_upp_draws_dialog_through_original_callback_and_rtoc() {
    let pef = super::mixed_mode::relocated_dialog_upp_test_pef(b"CarbonLib", b"NewUserItemUPP");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 16];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&12i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&40i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&80i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_USER_ITEM;
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let callback = PPC_CODE_BASE + 0x1000;
    let result = PPC_DATA_BASE + 0x1000;
    let mut callback_code = Vec::new();
    for word in [
        d_form_u(15, 5, 0, (result >> 16) as u16), // lis r5, result@h
        d_form_u(24, 5, 5, result as u16),         // ori r5, r5, result@l
        d_form_u(36, 3, 5, 0),                     // stw r3, 0(r5)
        d_form_u(36, 4, 5, 4),                     // stw r4, 4(r5)
        d_form_u(14, 3, 0, 0x1234),                // overwrite volatile argument registers
        d_form_u(14, 4, 0, 0x5678),
        d_form_u(36, 2, 5, 8), // record callback RTOC
        BLR,
    ] {
        callback_code.extend_from_slice(&word.to_be_bytes());
    }
    loaded.memory.add_region(callback, callback_code);
    loaded.memory.add_region(result, vec![0; 12]);
    let tvector = PPC_DATA_BASE + 0x1800;
    let callback_rtoc = PPC_DATA_BASE + 0x1c00;
    loaded.memory.add_region(tvector, vec![0; 8]);
    loaded.memory.add_region(callback_rtoc, vec![0; 4]);
    loaded.memory.write_u32_be(tvector, callback).unwrap();
    loaded
        .memory
        .write_u32_be(tvector + 4, callback_rtoc)
        .unwrap();
    loaded.cpu.gpr[3] = tvector;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewUserItemUPP);
    let upp = loaded.cpu.gpr[3];
    assert_ne!(upp, 0);
    loaded.memory.write_u32_be(items_ptr + 2, upp).unwrap();
    let caller_rtoc = loaded.cpu.gpr[2];

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DrawDialog;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 0xcafe_babe;
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = PPC_MAIN_GWORLD);
    let probe = loaded.run_with_hle_imports(128);

    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(result), Some(dialog));
    assert_eq!(loaded.memory.read_u32_be(result + 4), Some(1));
    assert_eq!(loaded.cpu.gpr[3], dialog);
    assert_eq!(loaded.cpu.gpr[4], 0xcafe_babe);
    assert_eq!(*loaded.current_gworld, dialog);
    assert!(loaded.dialog_callback_stack.is_empty());

    assert_eq!(loaded.memory.read_u32_be(result + 8), Some(callback_rtoc));
    assert_eq!(loaded.cpu.gpr[2], caller_rtoc);
    loaded.cpu.gpr[3] = upp;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeUserItemUPP);
    assert_eq!(loaded.memory.read_u32_be(tvector), Some(callback));
}

#[test]
fn draw_dialog_calls_native_user_item_procedure_with_dialog_and_item_number() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 16];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&12i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&40i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&80i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_USER_ITEM;
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    loaded.run_with_hle_imports(64);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let callback = PPC_CODE_BASE + 0x1000;
    let result = PPC_DATA_BASE + 0x1000;
    let mut callback_code = Vec::new();
    for word in [
        d_form_u(15, 5, 0, (result >> 16) as u16), // lis r5, result@h
        d_form_u(24, 5, 5, result as u16),         // ori r5, r5, result@l
        d_form_u(36, 3, 5, 0),                     // stw r3, 0(r5)
        d_form_u(36, 4, 5, 4),                     // stw r4, 4(r5)
        d_form_u(14, 3, 0, 0x1234),                // overwrite volatile argument registers
        d_form_u(14, 4, 0, 0x5678),
        BLR,
    ] {
        callback_code.extend_from_slice(&word.to_be_bytes());
    }
    loaded.memory.add_region(callback, callback_code);
    loaded.memory.add_region(result, vec![0; 8]);
    loaded.memory.write_u32_be(items_ptr + 2, callback).unwrap();

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DrawDialog;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 0xcafe_babe;
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = PPC_MAIN_GWORLD);
    let probe = loaded.run_with_hle_imports(128);

    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(result), Some(dialog));
    assert_eq!(loaded.memory.read_u32_be(result + 4), Some(1));
    assert_eq!(loaded.cpu.gpr[3], dialog);
    assert_eq!(loaded.cpu.gpr[4], 0xcafe_babe);
    assert_eq!(*loaded.current_gworld, dialog);
    assert!(loaded.dialog_callback_stack.is_empty());

    // ModalDialog must retain its itemHit pointer across the same callback.
    let item_hit_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(item_hit_ptr, vec![0; 2]);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ModalDialog;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = item_hit_ptr;
    loaded.set_event_queue([PpcQueuedEvent {
        what: 6,
        message: dialog,
        when: 1,
        where_v: 0,
        where_h: 0,
        modifiers: 0,
    }]);
    loaded.run_with_hle_imports(128);
    assert_eq!(loaded.cpu.gpr[4], item_hit_ptr);
    loaded.set_event_queue([PpcQueuedEvent {
        what: 3,
        message: 0x0d,
        when: 2,
        where_v: 0,
        where_h: 0,
        modifiers: 0,
    }]);
    loaded.run_with_hle_imports(128);
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(1));
}

const MODAL_FILTER_FALSE: u16 = 0x0100;
const MODAL_FILTER_TRUE: u16 = 0x7f01;

/// Install a native ModalFilterProc at `code` that records each call at
/// `record` and answers `answer` in r3: the low byte is the Boolean, the
/// high byte is noise the caller must ignore. With `item`, the filter
/// also stores that item number through itemHit.
///
/// Record: call count, r3 (dialog), r4 (&event), r5 (&itemHit), r1, then a
/// copy of the 16-byte EventRecord, then r2 (callback RTOC).
fn install_recording_modal_filter(
    loaded: &mut PpcLoadedApp,
    code: u32,
    record: u32,
    answer: u16,
    item: Option<u16>,
) {
    let mut words = vec![
        d_form_u(15, 11, 0, (record >> 16) as u16), // lis r11, record@h
        d_form_u(24, 11, 11, record as u16),        // ori r11, r11, record@l
        d_form_u(32, 12, 11, 0),                    // lwz r12, 0(r11)
        d_form_u(14, 12, 12, 1),                    // addi r12, r12, 1
        d_form_u(36, 12, 11, 0),                    // stw r12, 0(r11)
        d_form_u(36, 3, 11, 4),                     // stw r3, 4(r11)
        d_form_u(36, 4, 11, 8),                     // stw r4, 8(r11)
        d_form_u(36, 5, 11, 12),                    // stw r5, 12(r11)
        d_form_u(36, 1, 11, 16),                    // stw r1, 16(r11)
        d_form_u(36, 2, 11, 36),                    // stw r2, 36(r11)
    ];
    for offset in [0u16, 4, 8, 12] {
        words.push(d_form_u(32, 12, 4, offset)); // lwz r12, offset(r4)
        words.push(d_form_u(36, 12, 11, 20 + offset)); // stw r12, 20+offset(r11)
    }
    if let Some(item) = item {
        words.push(d_form_u(14, 12, 0, item)); // li r12, item
        words.push(d_form_u(44, 12, 5, 0)); // sth r12, 0(r5)
    }
    words.extend([
        d_form_u(14, 3, 0, answer), // li r3, answer
        d_form_u(14, 4, 0, 0x5678), // clobber volatile argument registers
        d_form_u(14, 5, 0, 0x1234),
        BLR,
    ]);
    let bytes = words.iter().flat_map(|word| word.to_be_bytes()).collect();
    loaded.memory.add_region(code, bytes);
    loaded.memory.add_region(record, vec![0; 40]);
}

#[derive(Debug, PartialEq, Eq)]
struct RecordedModalFilterCall {
    count: u32,
    dialog: u32,
    event_ptr: u32,
    item_hit_ptr: u32,
    sp: u32,
    event: PpcQueuedEvent,
}

fn recorded_modal_filter_call(loaded: &mut PpcLoadedApp, record: u32) -> RecordedModalFilterCall {
    let memory = &mut loaded.memory;
    RecordedModalFilterCall {
        count: memory.read_u32_be(record).unwrap(),
        dialog: memory.read_u32_be(record + 4).unwrap(),
        event_ptr: memory.read_u32_be(record + 8).unwrap(),
        item_hit_ptr: memory.read_u32_be(record + 12).unwrap(),
        sp: memory.read_u32_be(record + 16).unwrap(),
        event: PpcQueuedEvent {
            what: memory.read_u16_be(record + 20).unwrap(),
            message: memory.read_u32_be(record + 22).unwrap(),
            when: memory.read_u32_be(record + 26).unwrap(),
            where_v: memory.read_u16_be(record + 30).unwrap() as i16,
            where_h: memory.read_u16_be(record + 32).unwrap() as i16,
            modifiers: memory.read_u16_be(record + 34).unwrap(),
        },
    }
}

/// A GetNewDialog dialog with one OK button at local (12, 20, 32, 90),
/// left with the import rebound to ModalDialog(filter, itemHit).
fn modal_dialog_with_filter(filter: u32) -> (PpcLoadedApp, u32, u32) {
    modal_dialog_with_button_type(filter, PPC_DIALOG_ITEM_BUTTON)
}

fn modal_dialog_with_button_type(filter: u32, item_type: u8) -> (PpcLoadedApp, u32, u32) {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    for (offset, value) in [(0, 60i16), (2, 80), (4, 160), (6, 280)] {
        dlog[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let ditl = make_test_ditl(&[make_test_ditl_item_typed(12, 20, 32, 90, item_type, b"OK")]);
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::MAX;
    loaded.run_with_hle_imports(128);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);

    let item_hit_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(item_hit_ptr, vec![0; 2]);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ModalDialog;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = filter;
    loaded.cpu.gpr[4] = item_hit_ptr;
    (loaded, dialog, item_hit_ptr)
}

fn modal_filter_mouse_down(v: i16, h: i16) -> PpcQueuedEvent {
    PpcQueuedEvent {
        what: 1,
        message: 0,
        when: 77,
        where_v: v,
        where_h: h,
        modifiers: 0x0100,
    }
}

#[test]
fn created_modal_filter_upp_invokes_original_callback_and_masks_boolean_result() {
    for answer in [MODAL_FILTER_FALSE, MODAL_FILTER_TRUE] {
        let callback = PPC_CODE_BASE + 0x1000;
        let record = PPC_DATA_BASE + 0x1800;
        let tvector = PPC_DATA_BASE + 0x2000;
        let callback_rtoc = PPC_DATA_BASE + 0x2400;
        let (mut loaded, dialog, item_hit_ptr) = modal_dialog_with_filter(0);
        install_recording_modal_filter(&mut loaded, callback, record, answer, Some(2));
        loaded.memory.add_region(tvector, vec![0; 8]);
        loaded.memory.write_u32_be(tvector, callback).unwrap();
        loaded
            .memory
            .write_u32_be(tvector + 4, callback_rtoc)
            .unwrap();
        loaded.cpu.gpr[3] = tvector;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewModalFilterUPP);
        let upp = loaded.cpu.gpr[3];
        assert_ne!(upp, 0);
        assert_ne!(upp, tvector);
        let caller_rtoc = loaded.cpu.gpr[2];
        let caller_sp = loaded.cpu.gpr[1];
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ModalDialog;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = upp;
        loaded.cpu.gpr[4] = item_hit_ptr;
        let click = modal_filter_mouse_down(80, 130);
        loaded.set_event_queue([click]);
        let probe = loaded.run_with_hle_imports(512);
        assert!(matches!(
            probe.result,
            PpcRunResult::Halted {
                pc: PPC_HALT_PC,
                ..
            }
        ));
        let call = recorded_modal_filter_call(&mut loaded, record);
        assert_eq!(call.count, 1);
        assert_eq!(call.dialog, dialog);
        assert_eq!(call.event, click);
        assert_eq!(call.item_hit_ptr, item_hit_ptr);
        assert_eq!(
            loaded.memory.read_u16_be(item_hit_ptr),
            Some(if answer == MODAL_FILTER_TRUE { 2 } else { 1 })
        );
        assert_eq!(loaded.memory.read_u32_be(record + 36), Some(callback_rtoc));
        assert_eq!(loaded.cpu.gpr[2], caller_rtoc);
        assert_eq!(loaded.cpu.gpr[1], caller_sp);
        assert_eq!(loaded.cpu.gpr[3..5], [upp, item_hit_ptr]);
        assert!(loaded.dialog_callback_stack.is_empty());
        loaded.cpu.gpr[3] = upp;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::DisposeModalFilterUPP,
        );
        assert_eq!(loaded.memory.read_u32_be(tvector), Some(callback));
    }
}

#[test]
fn modal_dialog_offers_each_event_to_its_filter_before_hit_testing() {
    let filter = PPC_CODE_BASE + 0x1000;
    let record = PPC_DATA_BASE + 0x1800;
    let (mut loaded, dialog, item_hit_ptr) = modal_dialog_with_filter(filter);
    install_recording_modal_filter(&mut loaded, filter, record, MODAL_FILTER_FALSE, None);
    let caller_sp = loaded.cpu.gpr[1];
    // A click in the OK button (dialog global origin 60, 80).
    let click = modal_filter_mouse_down(60 + 20, 80 + 50);
    loaded.set_event_queue([click]);

    let probe = loaded.run_with_hle_imports(512);

    assert!(matches!(
        probe.result,
        PpcRunResult::Halted {
            pc: PPC_HALT_PC,
            ..
        }
    ));
    let call = recorded_modal_filter_call(&mut loaded, record);
    assert_eq!(call.count, 1);
    assert_eq!(call.dialog, dialog);
    assert_eq!(call.item_hit_ptr, item_hit_ptr);
    assert_eq!(call.event, click);
    // The EventRecord lives in a frame below the caller's stack.
    assert!(call.sp < caller_sp && call.sp % 16 == 0);
    assert!(call.event_ptr > call.sp && call.event_ptr + 16 <= caller_sp);
    // Declined: ModalDialog hit-tests the event itself.
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(1));
    assert_eq!(loaded.cpu.gpr[1], caller_sp);
    assert_eq!(loaded.cpu.gpr[3..5], [filter, item_hit_ptr]);
    assert!(loaded.dialog_callback_stack.is_empty());
}

#[test]
fn modal_dialog_returns_the_item_a_filter_stores_for_a_disabled_button() {
    let filter = PPC_CODE_BASE + 0x1000;
    let record = PPC_DATA_BASE + 0x1800;
    let (mut loaded, dialog, item_hit_ptr) = modal_dialog_with_filter(0);
    install_recording_modal_filter(&mut loaded, filter, record, MODAL_FILTER_TRUE, Some(1));
    // The application keeps the button inactive and hit-tests it itself.
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let control_handle = loaded.memory.read_u32_be(items_ptr + 2).unwrap();
    let control = loaded.memory.read_u32_be(control_handle).unwrap();
    loaded
        .memory
        .write_u8(control + PPC_CONTROL_HILITE_OFFSET, 255)
        .unwrap();
    let click = modal_filter_mouse_down(60 + 20, 80 + 50);

    // Without a filter the click on the inactive button selects nothing.
    loaded.set_event_queue([click]);
    let probe = loaded.run_with_hle_imports(512);
    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
    assert_eq!(loaded.memory.read_u32_be(record), Some(0));

    loaded.cpu.gpr[3] = filter;
    loaded.set_event_queue([click]);
    let probe = loaded.run_with_hle_imports(512);

    assert!(matches!(
        probe.result,
        PpcRunResult::Halted {
            pc: PPC_HALT_PC,
            ..
        }
    ));
    assert_eq!(recorded_modal_filter_call(&mut loaded, record).count, 1);
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(1));
    assert_eq!(loaded.cpu.gpr[3..5], [filter, item_hit_ptr]);
    assert!(loaded.dialog_callback_stack.is_empty());
}

#[test]
fn modal_dialog_stamps_no_item_from_an_activate_before_a_filter_swallows_an_update() {
    // Odyssey's welcome dialog reuses an itemHit local that still holds
    // "Open Game" after a cancelled SFPGetFile, and its filter returns true
    // for update events without storing an item. GetNextEvent hands
    // ModalDialog the new dialog's activate event before the older update
    // left behind by the file dialog; the filter declines it and
    // DialogSelect stores -1, so the swallowed update returns no item
    // instead of reopening the file dialog forever.
    let filter = PPC_CODE_BASE + 0x1000;
    let (mut loaded, dialog, item_hit_ptr) = modal_dialog_with_filter(filter);
    let words = [
        d_form_u(40, 12, 4, 0),                    // lhz r12, 0(r4) (what)
        d_form_u(14, 3, 0, MODAL_FILTER_FALSE),    // li r3, false
        d_form_u(11, 0, 12, 6),                    // cmpwi r12, updateEvt
        (16 << 26) | (4 << 21) | (2 << 16) | 8,    // bne +8
        d_form_u(14, 3, 0, MODAL_FILTER_TRUE),     // li r3, true
        BLR,
    ];
    let code = words.iter().flat_map(|word| word.to_be_bytes()).collect();
    loaded.memory.add_region(filter, code);
    loaded.memory.write_u16_be(item_hit_ptr, 1).unwrap();
    let event = |what, message, modifiers| PpcQueuedEvent {
        what,
        message,
        when: 0,
        where_v: 0,
        where_h: 0,
        modifiers,
    };
    loaded.set_event_queue([event(6, dialog + 0x400, 0), event(8, dialog, 1)]);

    // The filter declines the activate event: ModalDialog keeps waiting.
    let probe = loaded.run_with_hle_imports(512);
    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(u16::MAX));

    // It swallows the update on the next pass without storing an item.
    let probe = loaded.run_with_hle_imports(512);
    assert!(matches!(
        probe.result,
        PpcRunResult::Halted {
            pc: PPC_HALT_PC,
            ..
        }
    ));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(u16::MAX));
}

#[test]
fn modal_dialog_offers_null_events_to_its_filter_on_every_idle_pass() {
    let filter = PPC_CODE_BASE + 0x1000;
    let record = PPC_DATA_BASE + 0x1800;
    let (mut loaded, dialog, item_hit_ptr) = modal_dialog_with_filter(filter);
    install_recording_modal_filter(&mut loaded, filter, record, MODAL_FILTER_FALSE, None);
    loaded.set_tick_count(4321);
    loaded.set_input_snapshot(PpcInputSnapshot {
        key_map: [0; 16],
        mouse_button: false,
        mouse_v: 33,
        mouse_h: 44,
    });
    loaded.set_event_queue([]);
    let caller_sp = loaded.cpu.gpr[1];

    for pass in 1..=3 {
        let probe = loaded.run_with_hle_imports(512);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let call = recorded_modal_filter_call(&mut loaded, record);
        assert_eq!(call.count, pass);
        assert_eq!(call.dialog, dialog);
        assert_eq!(call.item_hit_ptr, item_hit_ptr);
        // Each pass reuses the stack frame rather than allocating a record.
        assert!(call.event_ptr > call.sp && call.event_ptr + 16 <= caller_sp);
        // `when` is the current tick count, which includes the guest time
        // elapsed in the execution slice.
        assert!((4321..4321 + 60).contains(&call.event.when));
        assert_eq!(
            call.event,
            PpcQueuedEvent {
                what: 0,
                message: 0,
                when: call.event.when,
                where_v: 33,
                where_h: 44,
                // btnState: the button is up.
                modifiers: 0x0080,
            }
        );
        assert_eq!(loaded.cpu.gpr[1], caller_sp);
        assert_eq!(loaded.cpu.gpr[3..5], [filter, item_hit_ptr]);
        assert!(loaded.dialog_callback_stack.is_empty());
    }
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
}

#[test]
fn resource_alert_calls_its_filter_with_modal_dialog_arguments() {
    let filter_false = PPC_CODE_BASE + 0x1000;
    let filter_true = PPC_CODE_BASE + 0x1100;
    let record = PPC_DATA_BASE + 0x1800;
    let record_true = PPC_DATA_BASE + 0x1900;
    let pef = synthetic_pef_with_import(b"Alert");
    let mut loaded = load_pef_application(&pef).unwrap();
    install_recording_modal_filter(&mut loaded, filter_false, record, MODAL_FILTER_FALSE, None);
    install_recording_modal_filter(
        &mut loaded,
        filter_true,
        record_true,
        MODAL_FILTER_TRUE,
        Some(1),
    );
    let alert_id = 128i16;
    let mut alert = vec![0; 12];
    for (offset, value) in [(0, 130i16), (2, 150), (4, 260), (6, 450)] {
        alert[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    alert[8..10].copy_from_slice(&alert_id.to_be_bytes());
    alert[10..12].copy_from_slice(&0x4444u16.to_be_bytes());
    let ditl = make_test_ditl(&[make_test_ditl_item(90, 210, 110, 280, b"OK")]);
    for (res_type, data) in [(*b"ALRT", alert), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
                res_type: u32::from_be_bytes(res_type),
                res_id: alert_id,
                name: Vec::new(),
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
    loaded.cpu.gpr[3] = alert_id as u16 as u32;
    loaded.cpu.gpr[4] = filter_false;
    let caller_gprs = loaded.cpu.gpr[1..11].to_vec();
    let mut caller_lr = None;

    // Idle passes call the filter with ModalDialog's arguments and leave the
    // caller's registers, including Alert's own arguments, intact.
    for pass in 1..=2 {
        let probe = loaded.run_with_hle_imports(512);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let dialog = *loaded.current_gworld;
        let call = recorded_modal_filter_call(&mut loaded, record);
        assert_eq!(call.count, pass);
        assert_eq!(call.dialog, dialog);
        assert_eq!(
            call.item_hit_ptr,
            dialog + crate::dialog_manager::DIALOG_ALERT_HIT_OFFSET
        );
        assert_eq!(call.event.what, 0);
        assert!(call.event_ptr > call.sp && call.event_ptr + 16 <= caller_gprs[0]);
        assert_eq!(loaded.cpu.gpr[1..11], caller_gprs);
        assert_ne!(loaded.cpu.lr, loaded.cpu.pc);
        assert_eq!(*caller_lr.get_or_insert(loaded.cpu.lr), loaded.cpu.lr);
        assert_eq!(loaded.window_list.first(), Some(dialog));
        assert!(loaded.dialog_callback_stack.is_empty());
    }
    let dialog = *loaded.current_gworld;
    let window_count = loaded.window_list.len();

    // A click outside every item, which the filter claims as item 1.
    loaded.cpu.gpr[4] = filter_true;
    let click = modal_filter_mouse_down(130 + 5, 150 + 5);
    loaded.set_event_queue([click]);
    let probe = loaded.run_with_hle_imports(512);

    assert!(matches!(
        probe.result,
        PpcRunResult::Halted {
            pc: PPC_HALT_PC,
            ..
        }
    ));
    let call = recorded_modal_filter_call(&mut loaded, record_true);
    assert_eq!(call.count, 1);
    assert_eq!(call.dialog, dialog);
    assert_eq!(call.event, click);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.cpu.gpr[1], caller_gprs[0]);
    assert!(!loaded.window_list.contains(&dialog));
    assert_eq!(loaded.window_list.len(), window_count - 1);
    assert!(loaded.dialog_callback_stack.is_empty());
}

#[test]
fn standard_alert_calls_the_filter_from_its_parameter_record() {
    let filter_false = PPC_CODE_BASE + 0x1000;
    let filter_true = PPC_CODE_BASE + 0x1100;
    let record = PPC_DATA_BASE + 0x1800;
    let record_true = PPC_DATA_BASE + 0x1900;
    let pef = synthetic_pef_with_library_import(b"AppearanceLib", b"StandardAlert");
    let mut loaded = load_pef_application(&pef).unwrap();
    install_recording_modal_filter(&mut loaded, filter_false, record, MODAL_FILTER_FALSE, None);
    install_recording_modal_filter(
        &mut loaded,
        filter_true,
        record_true,
        MODAL_FILTER_TRUE,
        Some(1),
    );
    let base = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(base, vec![0; 256]);
    loaded.memory.write_u16_be(base, 0x7fff).unwrap();
    loaded
        .memory
        .write_bytes(base + 32, b"\x0cVideo setup?")
        .unwrap();
    // AlertStdAlertParamRec: filterProc, the default "OK" text, default
    // button 1, no cancel button.
    let alert_params = base + 64;
    loaded
        .memory
        .write_u32_be(alert_params + 2, filter_false)
        .unwrap();
    loaded
        .memory
        .write_u32_be(alert_params + 6, u32::MAX)
        .unwrap();
    loaded.memory.write_u16_be(alert_params + 18, 1).unwrap();
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = base + 32;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = alert_params;
    loaded.cpu.gpr[7] = base;
    let caller_gprs = loaded.cpu.gpr[1..11].to_vec();
    let mut caller_lr = None;

    for pass in 1..=2 {
        let probe = loaded.run_with_hle_imports(512);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let dialog = *loaded.current_gworld;
        let call = recorded_modal_filter_call(&mut loaded, record);
        assert_eq!(call.count, pass);
        assert_eq!(call.dialog, dialog);
        assert_eq!(
            call.item_hit_ptr,
            dialog + crate::dialog_manager::DIALOG_ALERT_HIT_OFFSET
        );
        assert_eq!(call.event.what, 0);
        assert_eq!(loaded.cpu.gpr[1..11], caller_gprs);
        assert_ne!(loaded.cpu.lr, loaded.cpu.pc);
        assert_eq!(*caller_lr.get_or_insert(loaded.cpu.lr), loaded.cpu.lr);
        assert!(ppc_window_is_visible(&mut loaded.memory, dialog));
        assert!(loaded.dialog_callback_stack.is_empty());
    }
    let dialog = *loaded.current_gworld;
    assert_eq!(loaded.memory.read_u16_be(base), Some(0x7fff));

    loaded
        .memory
        .write_u32_be(alert_params + 2, filter_true)
        .unwrap();
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let click = modal_filter_mouse_down(bounds.0 + 2, bounds.1 + 2);
    loaded.set_event_queue([click]);
    let probe = loaded.run_with_hle_imports(512);

    assert!(matches!(
        probe.result,
        PpcRunResult::Halted {
            pc: PPC_HALT_PC,
            ..
        }
    ));
    let call = recorded_modal_filter_call(&mut loaded, record_true);
    assert_eq!(call.count, 1);
    assert_eq!(call.dialog, dialog);
    assert_eq!(call.event, click);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(base), Some(1));
    assert!(!loaded.window_list.contains(&dialog));
    assert!(loaded.dialog_callback_stack.is_empty());
}

#[test]
fn hle_import_runner_handles_get_new_dialog_allocation() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
    dlog[10] = 1;
    dlog[12] = 1;
    dlog[14..18].copy_from_slice(&0x1234_5678u32.to_be_bytes());
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    dlog[20] = 1;
    dlog[21] = b'T';
    let mut ditl = vec![0; 22];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&26i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&190i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 5;
    ditl[16..21].copy_from_slice(b"Hello");
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    assert_eq!(*loaded.current_gworld, dialog);
    assert!(loaded.heap_cursor() > dialog);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    assert_ne!(
        loaded.memory.read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET),
        Some(0)
    );
    assert_eq!(
        loaded
            .memory
            .read_u32_be(dialog + PPC_CGRAF_PORT_WINDOW_REF_CON_OFFSET),
        Some(0x1234_5678)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + crate::dialog_manager::DIALOG_TX_FONT_OFFSET),
        Some(0)
    );
}

#[test]
fn get_new_dialog_respects_caller_record_bounds_and_private_state() {
    // Apple Dialogs.h: packed WindowRecord (156 bytes), two handles and
    // three SInt16 fields. Caller storage ends after aDefItem at byte 170.
    const PUBLIC_SIZE: u32 = 170;
    for guarded in [true, false] {
        let pef = synthetic_pef_with_import(b"GetNewDialog");
        let mut loaded = load_pef_application(&pef).unwrap();
        let storage = PPC_DATA_BASE + 0x2000;
        let out_item = PPC_DATA_BASE + 0x3000;
        loaded.memory.add_region(out_item, vec![0; 2]);
        if guarded {
            loaded
                .memory
                .add_region(storage - 16, vec![0xa5; (16 + PUBLIC_SIZE + 128) as usize]);
        } else {
            loaded
                .memory
                .add_region(storage, vec![0xa5; PUBLIC_SIZE as usize]);
        }
        let mut dlog = vec![0; 22];
        dlog[4..6].copy_from_slice(&100_i16.to_be_bytes());
        dlog[6..8].copy_from_slice(&200_i16.to_be_bytes());
        dlog[18..20].copy_from_slice(&128_i16.to_be_bytes());
        dlog[20] = 1;
        dlog[21] = b'T';
        let mut ditl = vec![0; 22];
        ditl[6..8].copy_from_slice(&10_i16.to_be_bytes());
        ditl[8..10].copy_from_slice(&10_i16.to_be_bytes());
        ditl[10..12].copy_from_slice(&26_i16.to_be_bytes());
        ditl[12..14].copy_from_slice(&90_i16.to_be_bytes());
        ditl[14] = PPC_DIALOG_ITEM_BUTTON;
        ditl[15] = 6;
        ditl[16..22].copy_from_slice(b"Cancel");
        for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
            let ref_num = *loaded.process_file_system.current_resource_file;
            loaded
                .process_file_system
                .push_vfs_resource(PpcVfsResourceRecord {
                    ref_num,
                    path: String::new(),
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
        // Reuse the caller record through repeated creation and close.
        for _ in 0..2 {
            loaded.cpu.gpr[3] = 128;
            loaded.cpu.gpr[4] = storage;
            loaded.cpu.gpr[5] = u32::MAX;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
            assert_eq!(loaded.cpu.gpr[3], storage, "guarded={guarded}");
            assert_eq!(loaded.memory.read_u16_be(storage + 168), Some(1));
            let private_storage = loaded
                .window_list
                .dialog_private_address(storage, PUBLIC_SIZE);
            assert_ne!(private_storage, storage + PUBLIC_SIZE);
            assert!(loaded
                .process_memory_manager
                .0
                .borrow()
                .native_ptr_records()
                .iter()
                .any(|r| r.ptr == private_storage));
            for (operation, argument, expected) in [
                ("GetModalDialogEventMask", out_item, Some(0xffff)),
                ("SetModalDialogEventMask", 0x0008, None),
                ("GetModalDialogEventMask", out_item, Some(0x0008)),
            ] {
                loaded.cpu.gpr[3] = storage;
                loaded.cpu.gpr[4] = argument;
                run_test_import(
                    &mut loaded,
                    dispatcher_target_for_import("InterfaceLib", operation),
                );
                assert_eq!(loaded.cpu.gpr[3], 0);
                if let Some(expected) = expected {
                    assert_eq!(loaded.memory.read_u16_be(out_item), Some(expected));
                }
            }

            loaded.cpu.gpr[3] = storage;
            loaded.cpu.gpr[4] = 1;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogCancelItem);
            assert_eq!(loaded.cpu.gpr[3], 0);
            // CloseWindow removes visibility, not the dialog's private state.
            loaded.cpu.gpr[3] = storage;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::CloseWindow);
            loaded.cpu.gpr[3] = storage;
            loaded.cpu.gpr[4] = out_item;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogCancelItem);
            assert_eq!(loaded.cpu.gpr[3], 0);
            assert_eq!(loaded.memory.read_u16_be(out_item), Some(1));
            loaded.cpu.gpr[3] = storage;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::CloseDialog);
            assert!(!loaded
                .window_list
                .has_caller_dialog_private_storage(storage));
            assert!(!loaded
                .process_memory_manager
                .0
                .borrow()
                .native_ptr_records()
                .iter()
                .any(|r| r.ptr == private_storage));

            if guarded {
                for address in (storage - 16..storage)
                    .chain(storage + PUBLIC_SIZE..storage + PUBLIC_SIZE + 128)
                {
                    assert_eq!(
                        loaded.memory.read_u8(address),
                        Some(0xa5),
                        "guard at {address:#x}"
                    );
                }
            }
        }
    }
}


#[test]
fn hle_import_runner_constructs_new_dialog_from_native_arguments() {
    let pef = synthetic_pef_with_import(b"NewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let bounds_ptr = scratch;
    let title_ptr = scratch + 8;
    loaded.memory.add_region(scratch, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 40, 60, 180, 300).unwrap();
    write_ppc_pstring(&mut loaded.memory, title_ptr, b"Pilot");
    let items = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &[0xff, 0xff],
    );
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = title_ptr;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 5;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0x1234_5678;
    loaded
        .memory
        .write_u32_be(
            ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
                .unwrap(),
            items,
        )
        .unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    assert_eq!(*loaded.current_gworld, dialog);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + PPC_CWINDOW_WINDOW_KIND_OFFSET),
        Some(2)
    );
    assert_eq!(
        loaded.memory.read_u8(dialog + PPC_CWINDOW_VISIBLE_OFFSET),
        Some(1)
    );
    assert_eq!(
        loaded
            .memory
            .read_u32_be(dialog + PPC_CGRAF_PORT_WINDOW_REF_CON_OFFSET),
        Some(0x1234_5678)
    );
    assert_eq!(
        loaded.memory.read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET),
        Some(items)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + PPC_DIALOG_EDIT_FIELD_OFFSET),
        Some(u16::MAX)
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, dialog + 16),
        Some((0, 0, 140, 240))
    );
}

/// Icebreaker opens a full-screen plainDBox backdrop, then a CautionAlert in
/// front of it; the backdrop's update FillRect must not paint over the alert.
#[test]
fn new_dialog_clips_windows_behind_out_of_their_vis_regions() {
    let pef = synthetic_pef_with_import(b"NewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let backdrop_bounds = scratch;
    let dialog_bounds = scratch + 8;
    loaded.memory.add_region(scratch, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, backdrop_bounds, 0, 0, 600, 800).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = backdrop_bounds;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 2;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewCWindow);
    let backdrop = loaded.cpu.gpr[3];
    assert_ne!(backdrop, 0);
    let vis_rgn = loaded
        .memory
        .read_u32_be(backdrop + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    assert!(ppc_point_in_region(&mut loaded.memory, vis_rgn, 380, 600));

    ppc_write_rect(&mut loaded.memory, dialog_bounds, 300, 340, 465, 685).unwrap();
    let items = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &[0xff, 0xff],
    );
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = dialog_bounds;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 1;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    loaded
        .memory
        .write_u32_be(
            ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
                .unwrap(),
            items,
        )
        .unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewDialog);
    assert_ne!(loaded.cpu.gpr[3], 0);

    // The dialog's content is no longer visible through the backdrop port,
    // while the rest of the backdrop still is.
    assert!(!ppc_point_in_region(&mut loaded.memory, vis_rgn, 380, 600));
    assert!(ppc_point_in_region(&mut loaded.memory, vis_rgn, 100, 100));
}

#[test]
fn new_dialog_keeps_missing_resource_items_nil_without_failing_the_dialog() {
    let pef = synthetic_pef_with_import(b"NewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let bounds_ptr = scratch;
    let title_ptr = scratch + 8;
    loaded.memory.add_region(scratch, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 40, 60, 180, 300).unwrap();
    write_ppc_pstring(&mut loaded.memory, title_ptr, b"Missing system icon");
    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&12i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&44i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&52i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_ICON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(&2i16.to_be_bytes());
    let items = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = title_ptr;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 1;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded
        .memory
        .write_u32_be(
            ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
                .unwrap(),
            items,
        )
        .unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    assert_eq!(*loaded.current_gworld, dialog);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    let items_ptr = loaded.memory.read_u32_be(items).unwrap();
    assert_eq!(loaded.memory.read_u32_be(items_ptr + 2), Some(0));
}

#[test]
fn get_new_dialog_installs_owned_control_records_in_the_live_ditl() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&12i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&32i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&90i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"OK");
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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

    let probe = loaded.run_with_hle_imports(128);

    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let control_handle = loaded.memory.read_u32_be(items_ptr + 2).unwrap();
    let control = loaded.memory.read_u32_be(control_handle).unwrap();
    assert_ne!(control_handle, 0);
    assert_eq!(
        loaded
            .memory
            .read_u32_be(dialog + PPC_CWINDOW_CONTROL_LIST_OFFSET),
        Some(control_handle)
    );
    assert_eq!(
        loaded
            .memory
            .read_u32_be(control + PPC_CONTROL_OWNER_OFFSET),
        Some(dialog)
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, control + PPC_CONTROL_RECT_OFFSET),
        Some((12, 20, 32, 90))
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, control + PPC_CONTROL_TITLE_OFFSET),
        Some(b"OK".to_vec())
    );
    assert_eq!(
        loaded.controls.records(),
        vec![PpcControlRecord {
            handle: control_handle,
            pointer: control,
            proc_id: 0,
            popup_menu_id: 0,
            popup_title_width: None,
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
            native_definition_pending_init: false,
            native_definition_draws: Default::default(),
            tab_titles: Vec::new(),
        }]
    );
    // The dialog item hit test only accepts control items whose record
    // reports a part, so the DITL path must register a live record.
    assert_eq!(
        ppc_control_part_at_point(
            &mut loaded.memory,
            &loaded.controls.records(),
            control_handle,
            20,
            50
        ),
        Some(10)
    );
}

#[test]
fn selecting_active_dialog_preserves_its_contents() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&40i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&60i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&140i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&260i16.to_be_bytes());
    dlog[8..10].copy_from_slice(&1i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 32];
    ditl[6..8].copy_from_slice(&12i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&32i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&190i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_CHECKBOX;
    ditl[15] = 13;
    ditl[16..29].copy_from_slice(b"Sound Effects");
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    loaded.run_with_hle_imports(128);
    let dialog = loaded.cpu.gpr[3];
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SelectWindow);
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let marker =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK).unwrap();
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        surface.front_buffer,
        (200, 110),
        marker,
    ));
    loaded.cpu.gpr[3] = dialog;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SelectWindow);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (200, 110)),
        Some(marker),
        "selecting an already-active dialog erased its contents"
    );
}

#[test]
fn draw_dialog_uses_live_checkbox_control_instead_of_button_fallback() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&40i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&60i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&140i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&260i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 32];
    ditl[6..8].copy_from_slice(&12i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&32i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&190i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_CHECKBOX;
    ditl[15] = 13;
    ditl[16..29].copy_from_slice(b"Sound Effects");
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    loaded.run_with_hle_imports(128);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let control_handle = loaded.memory.read_u32_be(items_ptr + 2).unwrap();
    let control = loaded.memory.read_u32_be(control_handle).unwrap();
    loaded
        .memory
        .write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, 1)
        .unwrap();

    // Supply an existing surface; this test exercises item redraw, not
    // window-background initialization.
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert!(ppc_fill_front_rect(
        &mut loaded.memory,
        front,
        (40, 60, 140, 260),
        PPC_RGB_WHITE,
    ));
    // Application drawing outside standard items survives DrawDialog.
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let marker =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK).unwrap();
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        surface.front_buffer,
        (200, 110),
        marker,
    ));

    assert!(ppc_draw_dialog(
        &loaded.window_list,
        &loaded.param_text,
        &mut loaded.memory,
        &test_handle_records!(loaded),
        &loaded.controls.records(),
        &loaded.gworlds,
        &loaded.screen_clut,
        &loaded.process_file_system.vfs_resources,
        *loaded.process_file_system.current_resource_file,
        dialog,
    ));

    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (200, 110)),
        Some(marker),
        "DrawDialog erased application drawing outside its items"
    );
    let black =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK).unwrap();
    let white =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_WHITE).unwrap();
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (82, 56)),
        Some(black),
        "live checkbox indicator was not drawn"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (87, 61)),
        Some(black),
        "live checkbox value did not draw its checkmark"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (249, 52)),
        Some(white),
        "checkbox title area retained the rectangular button frame"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (77, 49)),
        Some(white),
        "the first checkbox incorrectly received the default-button outline"
    );
}

#[test]
fn dialog_control_item_uses_the_loaded_control_resource() {
    // An application may load a 'CNTL' resource and change it in memory
    // before it opens the dialog that uses it, for example to give a pop-up
    // control another menu. The Dialog Manager makes the control from the
    // loaded resource, as GetNewControl does.
    let pef = synthetic_pef_with_import(b"GetResource");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&180i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&320i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&38i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&226i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&58i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&326i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_RESOURCE_CONTROL;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(&200i16.to_be_bytes());
    // The resource file names no menu for the pop-up control.
    let mut cntl = vec![0; 23];
    cntl[4..6].copy_from_slice(&20i16.to_be_bytes());
    cntl[6..8].copy_from_slice(&100i16.to_be_bytes());
    cntl[10] = 1;
    cntl[16..18].copy_from_slice(&1008i16.to_be_bytes());
    let mut menu = vec![0; 15];
    menu[0..2].copy_from_slice(&300i16.to_be_bytes());
    menu[10..14].copy_from_slice(&u32::MAX.to_be_bytes());
    for title in [b"Red".as_slice(), b"Orange".as_slice()] {
        menu.push(title.len() as u8);
        menu.extend_from_slice(title);
        menu.extend_from_slice(&[0; 4]);
    }
    menu.push(0);
    for (res_type, res_id, data) in [
        (*b"DLOG", 128, dlog),
        (*b"DITL", 128, ditl),
        (*b"CNTL", 200, cntl),
        (*b"MENU", 300, menu),
    ] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
                res_type: u32::from_be_bytes(res_type),
                res_id,
                name: Vec::new(),
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
    loaded.cpu.gpr[3] = u32::from_be_bytes(*b"CNTL");
    loaded.cpu.gpr[4] = 200;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let cntl_handle = loaded.cpu.gpr[3];
    let cntl_ptr = loaded.memory.read_u32_be(cntl_handle).unwrap();
    // contrlMin holds the menu ID of a pop-up control.
    loaded.memory.write_u16_be(cntl_ptr + 14, 300).unwrap();

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetNewDialog;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 128;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::MAX;
    let probe = loaded.run_with_hle_imports(128);

    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    assert_eq!(loaded.controls.records()[0].popup_menu_id, 300);
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let control_handle = loaded.memory.read_u32_be(items_ptr + 2).unwrap();
    let control = loaded.memory.read_u32_be(control_handle).unwrap();
    // The control ranges over the two items of the menu it was given.
    assert_eq!(
        loaded.memory.read_u16_be(control + PPC_CONTROL_MAX_OFFSET),
        Some(2)
    );
}

#[test]
fn dialog_popup_controls_use_ditl_bounds_and_menu_resource_items() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&180i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&320i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&38i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&226i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&58i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&326i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_RESOURCE_CONTROL;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(&200i16.to_be_bytes());
    let mut cntl = vec![0; 23];
    cntl[4..6].copy_from_slice(&20i16.to_be_bytes());
    cntl[6..8].copy_from_slice(&100i16.to_be_bytes());
    cntl[10] = 1;
    cntl[14..16].copy_from_slice(&300i16.to_be_bytes());
    cntl[16..18].copy_from_slice(&1008i16.to_be_bytes());
    let mut menu = vec![0; 15];
    menu[0..2].copy_from_slice(&300i16.to_be_bytes());
    menu[10..14].copy_from_slice(&u32::MAX.to_be_bytes());
    for title in [b"Red".as_slice(), b"Orange".as_slice()] {
        menu.push(title.len() as u8);
        menu.extend_from_slice(title);
        menu.extend_from_slice(&[0; 4]);
    }
    menu.push(0);
    for (res_type, res_id, data) in [
        (*b"DLOG", 128, dlog),
        (*b"DITL", 128, ditl),
        (*b"CNTL", 200, cntl),
        (*b"MENU", 300, menu),
    ] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
                res_type: u32::from_be_bytes(res_type),
                res_id,
                name: Vec::new(),
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
    loaded.cpu.gpr[3] = 128;

    let probe = loaded.run_with_hle_imports(128);

    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let control_handle = loaded.memory.read_u32_be(items_ptr + 2).unwrap();
    let control = loaded.memory.read_u32_be(control_handle).unwrap();
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, control + PPC_CONTROL_RECT_OFFSET),
        Some((38, 226, 58, 326))
    );
    assert_eq!(loaded.controls.records()[0].popup_menu_id, 300);
    let menu_list = ppc_current_menu_list(&mut loaded.memory);
    assert_ne!(ppc_get_menu_handle(&mut loaded.memory, menu_list, 300), 0);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(control + PPC_CONTROL_VALUE_OFFSET),
        Some(1)
    );
    assert_eq!(
        loaded.memory.read_u16_be(control + PPC_CONTROL_MIN_OFFSET),
        Some(1)
    );
    assert_eq!(
        loaded.memory.read_u16_be(control + PPC_CONTROL_MAX_OFFSET),
        Some(2)
    );
    assert_eq!(loaded.controls.records()[0].popup_title_width, Some(0));
    assert_eq!(
        ppc_popup_control_selected_text(
            &mut loaded.memory,
            &loaded.process_file_system.vfs_resources,
            *loaded.process_file_system.current_resource_file,
            300,
            2,
        ),
        b"Orange"
    );
    loaded
        .memory
        .write_u16_be(control + PPC_CONTROL_VALUE_OFFSET, 1)
        .unwrap();
    assert!(ppc_track_dialog_popup(
        &mut loaded.memory,
        &loaded.controls.records(),
        &loaded.gworlds,
        &loaded.process_file_system.vfs_resources,
        *loaded.process_file_system.current_resource_file,
        dialog,
        (38, 226, 58, 326),
        PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 54,
            mouse_h: 250,
            ..PpcInputSnapshot::default()
        },
    ));
    assert_eq!(
        loaded
            .memory
            .read_u16_be(control + PPC_CONTROL_VALUE_OFFSET),
        Some(2)
    );

    // A control placed below its dialog must not draw onto the desktop.
    let dialog_bounds =
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let top = dialog_bounds.2 - dialog_bounds.0 + 10;
    ppc_write_rect(
        &mut loaded.memory,
        control + PPC_CONTROL_RECT_OFFSET,
        top,
        10,
        top + 20,
        120,
    )
    .unwrap();
    let front = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
        .unwrap()
        .front_buffer;
    let length = front.row_bytes * front.height;
    let before = ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, length).unwrap();
    let handles = loaded.handles();
    ppc_draw_control_inner(
        &mut loaded.memory,
        &handles,
        &loaded.controls.records(),
        &loaded.gworlds,
        &loaded.process_file_system.vfs_resources,
        *loaded.process_file_system.current_resource_file,
        control_handle,
        true,
    );
    let after = ppc_memory_read_bytes(&mut loaded.memory, front.base_addr, length).unwrap();
    assert!(
        before == after,
        "off-dialog popups must be clipped by their owning port"
    );
}

#[test]
fn hle_import_runner_handles_get_dialog_item_outputs() {
    let pef = synthetic_pef_with_import(b"GetDialogItem");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let item_type_ptr = scratch;
    let item_handle_ptr = scratch + 4;
    let item_rect_ptr = scratch + 8;
    loaded.memory.add_region(scratch, vec![0xaa; 32]);
    let text_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        b"Hello",
    );
    let mut ditl = vec![0; 22];
    ditl[2..6].copy_from_slice(&text_handle.to_be_bytes());
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&26i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&220i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 5;
    ditl[16..21].copy_from_slice(b"Hello");
    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    let dialog = PPC_HEAP_BASE + 0x1000;
    loaded
        .memory
        .write_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = item_type_ptr;
    loaded.cpu.gpr[6] = item_handle_ptr;
    loaded.cpu.gpr[7] = item_rect_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], dialog);
    assert_eq!(
        loaded.memory.read_u16_be(item_type_ptr),
        Some(u16::from(PPC_DIALOG_ITEM_STATIC_TEXT))
    );
    assert_eq!(
        loaded.memory.read_u32_be(item_handle_ptr),
        Some(text_handle)
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, item_rect_ptr),
        Some((10, 10, 26, 220))
    );
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
}

#[test]
fn hle_import_runner_get_dialog_item_outputs_are_all_or_nothing() {
    let pef = synthetic_pef_with_import(b"GetDialogItem");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let item_type_ptr = scratch;
    let item_handle_ptr = scratch + 4;
    let item_rect_ptr = scratch + 8;
    loaded.memory.add_region(scratch, vec![0xee; 12]);
    loaded.set_last_mem_error(PPC_MEM_FULL_ERR);
    let heap_cursor = loaded.heap_cursor();
    loaded.cpu.gpr[3] = PPC_HEAP_BASE + 0x100;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = item_type_ptr;
    loaded.cpu.gpr[6] = item_handle_ptr;
    loaded.cpu.gpr[7] = item_rect_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u16_be(item_type_ptr), Some(0xeeee));
    assert_eq!(
        loaded.memory.read_u32_be(item_handle_ptr),
        Some(0xeeee_eeee)
    );
    assert_eq!(loaded.memory.read_u32_be(item_rect_ptr), Some(0xeeee_eeee));
    assert_eq!(test_handle_records!(loaded).len(), 0);
    assert_eq!(loaded.heap_cursor(), heap_cursor);
    assert_eq!(loaded.last_mem_error(), PPC_MEM_FULL_ERR);

    let pef = synthetic_pef_with_import(b"ModalDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let item_hit_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(item_hit_ptr, vec![0xab; 1]);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = item_hit_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u8(item_hit_ptr), Some(0xab));
}

#[test]
fn hle_import_runner_handles_dialog_text_and_modal_defaults() {
    let pef = synthetic_pef_with_import(b"GetDialogItemText");
    let mut loaded = load_pef_application(&pef).unwrap();
    let text_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(text_ptr, vec![0xaa; 256]);
    loaded.cpu.gpr[3] = PPC_HEAP_BASE;
    loaded.cpu.gpr[4] = text_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], PPC_HEAP_BASE);
    assert_eq!(loaded.memory.read_u8(text_ptr), Some(0));

    let pef = synthetic_pef_with_import(b"SetDialogItemText");
    let mut loaded = load_pef_application(&pef).unwrap();
    let text_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(text_ptr, vec![0; 256]);
    write_ppc_pstring(&mut loaded.memory, text_ptr, b"Gridz");
    let handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        b"old",
    );
    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = text_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], handle);
    assert_eq!(
        ppc_handle_bytes(&mut loaded.memory, &test_handle_records!(loaded), handle),
        Some(b"Gridz".to_vec())
    );
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);

    let pef = synthetic_pef_with_import(b"ModalDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let item_hit_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(item_hit_ptr, vec![0; 2]);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = item_hit_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
    assert!(matches!(
        probe.result,
        PpcRunResult::Halted {
            pc: PPC_HALT_PC,
            ..
        }
    ));
}

#[test]
fn set_dialog_item_text_updates_the_layout_of_the_dialog_text_record() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&260i16.to_be_bytes());
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 16];
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&32i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&120i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_EDIT_TEXT;
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let item_text_handle = loaded.memory.read_u32_be(items_ptr + 2).unwrap();
    let te_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
        .unwrap();

    let text = b"several words that have to wrap inside this narrow item";
    let text_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(text_ptr, vec![0; 256]);
    write_ppc_pstring(&mut loaded.memory, text_ptr, text);
    loaded.cpu.gpr[3] = item_text_handle;
    loaded.cpu.gpr[4] = text_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogItemText);

    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    assert_eq!(
        loaded.memory.read_u16_be(te_ptr + PPC_TE_LENGTH_OFFSET),
        Some(text.len() as u16)
    );
    assert!(loaded.memory.read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET).unwrap() > 1);
}

fn modal_edit_fixture() -> (PpcLoadedApp, u32, u32, [u32; 2]) {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&260i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 42];
    ditl[0..2].copy_from_slice(&1u16.to_be_bytes());
    ditl[6..8].copy_from_slice(&12i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&32i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&220i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_EDIT_TEXT;
    ditl[15] = 5;
    ditl[16..21].copy_from_slice(b"Pilot");
    ditl[26..28].copy_from_slice(&40i16.to_be_bytes());
    ditl[28..30].copy_from_slice(&20i16.to_be_bytes());
    ditl[30..32].copy_from_slice(&60i16.to_be_bytes());
    ditl[32..34].copy_from_slice(&220i16.to_be_bytes());
    ditl[34] = PPC_DIALOG_ITEM_EDIT_TEXT;
    ditl[35] = 5;
    ditl[36..41].copy_from_slice(b"Alias");
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let item_text_handles = [
        loaded.memory.read_u32_be(items_ptr + 2).unwrap(),
        loaded.memory.read_u32_be(items_ptr + 22).unwrap(),
    ];

    let item_hit_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(item_hit_ptr, vec![0; 2]);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ModalDialog;
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = dialog);
    (loaded, dialog, item_hit_ptr, item_text_handles)
}

#[test]
fn modal_idle_blinks_the_insertion_point_and_typing_restarts_it() {
    let (mut loaded, dialog, hit, _) = modal_edit_fixture();
    loaded.set_clock_cycle_timing(1_000_000, 0);
    loaded.memory.write_u32_be(crate::memory::globals::addr::CARET_TIME, 30).unwrap();
    let handle = loaded.memory.read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET).unwrap();
    let ptr = loaded.memory.read_u32_be(handle).unwrap();
    let mut step = |when, key: Option<u32>, expected| {
        loaded.set_tick_count(when);
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = hit;
        loaded.set_event_queue(key.into_iter().map(|message| PpcQueuedEvent {
            what: 3, message, when, where_v: 0, where_h: 0, modifiers: 0,
        }));
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(loaded.memory.read_u16_be(ptr + PPC_TE_CARET_STATE_OFFSET), Some(expected), "tick {when}");
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        (12..32)
            .flat_map(|y| (20..220).map(move |x| front.base_addr + y * front.row_bytes + x))
            .map(|addr| loaded.memory.read_u8(addr).unwrap())
            .collect::<Vec<_>>()
    };
    let visible = step(100, Some(0x0061), 0);
    assert_eq!(step(129, None, 0), visible);
    let hidden = step(130, None, 1);
    assert_ne!(visible, hidden);
    assert_eq!(step(160, None, 0), visible);
    assert_eq!(step(190, None, 1), hidden);
    let edited = step(195, Some(0x0b62), 0);
    assert_eq!(step(224, None, 0), edited);
    assert_ne!(step(225, None, 1), edited);
}

#[test]
fn modal_tab_clips_single_line_text_without_hiding_the_last_word() {
    fn inactive_field(count: usize) -> Vec<u8> {
        let (mut loaded, _, hit, _) = modal_edit_fixture();
        for message in [0x0061, 0x3120].into_iter()
            .chain(std::iter::repeat_n(0x0d77, count))
            .chain([0x3009])
        {
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = hit;
            loaded.set_event_queue([PpcQueuedEvent {
                what: 3, message, when: 0, where_v: 0, where_h: 0, modifiers: 0,
            }]);
            let probe = loaded.run_with_hle_imports(64);
            assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        }
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        (0..100)
            .flat_map(|y| (0..260).map(move |x| front.base_addr + y * front.row_bytes + x))
            .map(|addr| loaded.memory.read_u8(addr).unwrap())
            .collect()
    }

    // Extending the second word past the right edge must preserve its prefix.
    let short = inactive_field(5);
    let long = inactive_field(32);
    let empty = inactive_field(0);
    let mut ink = 0;
    for (i, pixel) in short.iter().enumerate() {
        if *pixel != empty[i] {
            ink += 1;
            assert_eq!(long[i], *pixel, "lost visible glyph at byte {i}");
        }
    }
    assert!(ink > 0);
}

#[test]
fn modal_tab_back_keeps_overflowing_text_on_one_line() {
    let (mut loaded, dialog, hit, _) = modal_edit_fixture();
    let mut press = |message| {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = hit;
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3, message, when: 0, where_v: 0, where_h: 0, modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let handle = loaded.memory.read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET).unwrap();
        let ptr = loaded.memory.read_u32_be(handle).unwrap();
        (
            loaded.memory.read_u16_be(ptr + PPC_TE_N_LINES_OFFSET).unwrap(),
            loaded.memory.read_u16_be(ptr + PPC_TE_SEL_START_OFFSET).unwrap(),
            loaded.memory.read_u16_be(ptr + PPC_TE_SEL_END_OFFSET).unwrap(),
            loaded.memory.read_u16_be(ptr + PPC_TE_LENGTH_OFFSET).unwrap(),
        )
    };
    for _ in 0..24 {
        press(0x0d77); // w
    }
    assert_eq!(press(0x3009), (1, 0, 5, 5)); // Tab to Alias
    assert_eq!(press(0x3009), (1, 0, 24, 24)); // Tab back
    assert_eq!(press(0x7d1f), (1, 24, 24, 24)); // Down to end
    assert_eq!(press(0x067a), (1, 25, 25, 25)); // append z
}

#[test]
fn modal_drag_reveals_both_ends_of_overflowing_text() {
    let (mut loaded, dialog, hit, _) = modal_edit_fixture();
    let handle = loaded.memory.read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET).unwrap();
    let mut step = |what, h, mouse_button, tick| {
        loaded.set_tick_count(tick);
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = hit;
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button, mouse_v: 18, mouse_h: h, ..PpcInputSnapshot::default()
        });
        loaded.set_event_queue([PpcQueuedEvent {
            what, message: if what == 3 { 0x0d77 } else { 0 },
            when: tick, where_v: 18, where_h: h, modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let ptr = loaded.memory.read_u32_be(handle).unwrap();
        (
            ppc_read_rect(&mut loaded.memory, ptr + PPC_TE_DEST_RECT_OFFSET).unwrap().1,
            loaded.memory.read_u16_be(ptr + PPC_TE_SEL_START_OFFSET).unwrap(),
            loaded.memory.read_u16_be(ptr + PPC_TE_SEL_END_OFFSET).unwrap(),
        )
    };
    let mut tail = 20;
    for _ in 0..40 {
        tail = step(3, 100, false, 70).0;
    }
    assert!(tail < 0);
    let (_, anchor, end) = step(1, 120, true, 70);
    assert_eq!(anchor, end);
    assert!(anchor > 0 && anchor < 40);
    assert_eq!(step(0, 80, true, 70).0, tail);
    // Repeated polls during a brief excursion must leave part of the prefix hidden.
    let first = step(0, 19, true, 71);
    assert!(tail < first.0 && first.0 < 20);
    assert!(first.1 > 0 && first.1 < anchor);
    for tick in 71..76 {
        assert_eq!(step(0, 19, true, tick), first);
    }
    assert!(step(0, 19, true, 76).0 > first.0);
    for tick in (81..281).step_by(5) {
        step(0, 19, true, tick);
    }
    assert_eq!(step(0, 19, true, 281), (20, 0, anchor));
    for tick in (286..486).step_by(5) {
        step(0, 220, true, tick);
    }
    assert_eq!(step(2, 220, false, 486), (tail, anchor, 40));
}

#[test]
fn modal_dialog_scrolls_single_line_text_with_the_caret() {
    let (mut loaded, dialog, hit, _) = modal_edit_fixture();
    let handle = loaded.memory.read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET).unwrap();
    let mut press = |message, modifiers| {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = hit;
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3, message, when: 0, where_v: 0, where_h: 0, modifiers,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let ptr = loaded.memory.read_u32_be(handle).unwrap();
        assert_eq!(loaded.memory.read_u16_be(ptr + PPC_TE_N_LINES_OFFSET), Some(1));
        assert_eq!(ppc_read_rect(&mut loaded.memory, ptr + PPC_TE_VIEW_RECT_OFFSET), Some((12, 20, 32, 220)));
        ppc_read_rect(&mut loaded.memory, ptr + PPC_TE_DEST_RECT_OFFSET).unwrap().1
    };
    for _ in 0..24 {
        press(0x0d77, 0); // w
    }
    let tail = press(0x067a, 0); // z
    assert!(tail < 20);
    assert_eq!(press(0x7b1c, 0), tail); // Left within view
    assert_eq!(press(0x7e1e, 0), 20); // Up to start
    assert_eq!(press(0x7d1f, 0), tail); // Down to end
    // The default modal filter leaves Command-A to the application.
    assert_eq!(press(0x0061, 0x0100), tail);
    assert_eq!(press(0x7c1d, 0), tail); // Right at the end
    assert!(press(0x3308, 0) > tail); // Backspace

    // A trailing Control-J scrolls by its full Chicago advance and
    // remains clickable all the way to the right edge of the glyph.
    let origin = press(0x7d1f, 0);
    assert_eq!(press(0x260a, 0), origin - 16);
    let ptr = loaded.memory.read_u32_be(handle).unwrap();
    let len = loaded.memory.read_u16_be(ptr + PPC_TE_LENGTH_OFFSET).unwrap();
    let handles = test_handle_records!(loaded);
    let end = ppc_te_get_point(&mut loaded.memory, &handles, handle, len);
    assert_eq!(end as i16, 219);
    assert_eq!(
        ppc_te_hit_test(&mut loaded.memory, &handles, handle, 18, 218, PpcCaretMode::Dialog),
        Some((usize::from(len), usize::from(len - 1)))
    );
}

#[test]
fn modal_control_f_draws_a_chevron_with_the_same_advance_as_escape() {
    for size in [0, 12] {
        let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, '\x06').unwrap();
        assert_eq!((glyph.width, glyph.height, glyph.advance), (7, 5, 11));
        assert_eq!((glyph.origin_x, glyph.origin_y), (2, -9));
        let rows: Vec<_> = data[glyph.data_offset..][..35]
            .chunks_exact(7)
            .map(|row| row.iter().fold(0u8, |bits, &p| (bits << 1) | u8::from(p != 0)))
            .collect();
        assert_eq!(rows, [0x08, 0x1c, 0x36, 0x77, 0x22]);
        assert_eq!(ppc_text_byte_advance(0x06, size), ppc_text_byte_advance(0x1b, size));
    }
}

#[test]
fn modal_escape_draws_the_chicago_circular_arrow() {
    let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, 12, '\x1b').unwrap();
    assert_eq!((glyph.width, glyph.height, glyph.advance), (9, 9, 11));
    assert_eq!((glyph.origin_x, glyph.origin_y), (1, -9));
    let rows: Vec<_> = data[glyph.data_offset..][..81]
        .chunks_exact(9)
        .map(|row| row.iter().fold(0u16, |bits, &p| (bits << 1) | u16::from(p != 0)))
        .collect();
    assert_eq!(rows, [0x1ec, 0x1c2, 0x1e1, 0x171, 0x021, 0x101, 0x101, 0x082, 0x07c]);
}

#[test]
fn modal_forward_delete_draws_the_chicago_box() {
    let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, 12, '\x7f').unwrap();
    assert_eq!((glyph.width, glyph.height, glyph.advance), (4, 9, 6));
    for (y, row) in data[glyph.data_offset..][..36].chunks_exact(4).enumerate() {
        let bits = row.iter().fold(0u8, |bits, &p| (bits << 1) | u8::from(p != 0));
        assert_eq!(bits, if y == 0 || y == 8 { 15 } else { 9 });
    }
}

#[test]
fn modal_home_uses_the_chicago_missing_character_box() {
    let (glyph, data) =
        crate::quickdraw::text::get_glyph(PPC_QD_TEXT_FONT_DEFAULT, 12, '\x01').unwrap();
    assert_eq!((glyph.width, glyph.height, glyph.advance), (4, 9, 6));
    for y in 0..9 {
        for x in 0..4 {
            let ink = data[glyph.data_offset + y * 4 + x] != 0;
            assert_eq!(ink, x == 0 || x == 3 || y == 0 || y == 8);
        }
    }
}

#[test]
fn dialog_select_tab_arrows_and_typing_edit_the_active_field_and_redraw() {
    // A filter function that passes key-down events to DialogSelect gets
    // the editing ModalDialog itself would do: Tab moves to the next
    // editText item and selects its text, the arrow keys move the
    // insertion point, and typed characters are drawn at once.
    // Macintosh Toolbox Essentials (1992), Dialog Manager, "DialogSelect".
    let (mut loaded, dialog, _, item_text_handles) = modal_edit_fixture();
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DialogCompatibility(
        PpcDialogCompatibilityOperation::DialogSelect,
    );
    let scratch = PPC_DATA_BASE + 0x2000;
    let dialog_out_ptr = scratch + 16;
    let item_hit_ptr = scratch + 20;
    loaded.memory.add_region(scratch, vec![0; 32]);
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let dialog_pixels = |loaded: &mut PpcLoadedApp| {
        let surface =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        let mut pixels = Vec::new();
        for y in bounds.0..bounds.2 {
            for x in bounds.1..bounds.3 {
                pixels.push(ppc_quickdraw_read_pixel(
                    &mut loaded.memory,
                    surface.front_buffer,
                    (i32::from(x), i32::from(y)),
                ));
            }
        }
        pixels
    };
    let tab = (0x30 << 8) | 0x09;
    let left = (0x7b << 8) | 0x1c;
    let right = (0x7c << 8) | 0x1d;
    let command_a = 0x0061;
    for (message, field, start, end, text) in [
        (tab, 1u16, 0, 5, &b"Alias"[..]),
        (right, 1, 5, 5, b"Alias"),
        (left, 1, 4, 4, b"Alias"),
        (0x0778, 1, 5, 5, b"Aliaxs"),
        (0x3308, 1, 4, 4, b"Alias"),
        (tab, 0, 0, 5, b"Pilot"),
        (0x0679, 0, 1, 1, b"y"),
        (0x351b, 0, 2, 2, b"y\x1b"),
        (left, 0, 1, 1, b"y\x1b"),
        (0x757f, 0, 1, 1, b"y"), // DialogSelect still deletes forward.
        (command_a, 0, 0, 1, b"y"), // Modeless Select All remains available.
    ] {
        let before = dialog_pixels(&mut loaded);
        // Every key shows the insertion point again, even when it arrives in
        // the hidden half of the blink.
        let te_handle = loaded
            .memory
            .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
            .unwrap();
        let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
        loaded
            .memory
            .write_u16_be(te_ptr + PPC_TE_CARET_STATE_OFFSET, 1)
            .unwrap();
        let modifiers = if message == command_a { 0x0100 } else { 0 };
        ppc_write_event_record(&mut loaded.memory, scratch, 3, message, 0, 0, 0, modifiers);
        loaded.memory.write_u32_be(dialog_out_ptr, 0).unwrap();
        loaded.memory.write_u16_be(item_hit_ptr, 0).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = dialog_out_ptr;
        loaded.cpu.gpr[5] = item_hit_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 1, "message {message:#06x}");
        assert_eq!(loaded.memory.read_u32_be(dialog_out_ptr), Some(dialog));
        assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(field + 1));
        assert_eq!(
            loaded
                .memory
                .read_u16_be(dialog + PPC_DIALOG_EDIT_FIELD_OFFSET),
            Some(field),
            "message {message:#06x}"
        );
        let te_handle = loaded
            .memory
            .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
            .unwrap();
        let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
        assert_eq!(
            loaded.memory.read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET),
            Some(item_text_handles[usize::from(field)])
        );
        assert_eq!(
            ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle),
            Some(text.to_vec()),
            "message {message:#06x}"
        );
        assert_eq!(
            (
                loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET),
                loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET),
            ),
            (Some(start), Some(end)),
            "message {message:#06x}"
        );
        assert_eq!(
            loaded
                .memory
                .read_u16_be(te_ptr + PPC_TE_CARET_STATE_OFFSET),
            Some(0),
            "message {message:#06x}"
        );
        assert_ne!(
            dialog_pixels(&mut loaded),
            before,
            "message {message:#06x} is drawn"
        );
    }

    // Return is not an editing key, and a key TextEdit cannot apply is not
    // handled: neither reports an item.
    let text_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
        .unwrap();
    for (message, handle) in [(0x240d, text_handle), (0x0778, 0)] {
        loaded
            .memory
            .write_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET, handle)
            .unwrap();
        ppc_write_event_record(&mut loaded.memory, scratch, 3, message, 0, 0, 0, 0);
        loaded.memory.write_u16_be(item_hit_ptr, 0).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = dialog_out_ptr;
        loaded.cpu.gpr[5] = item_hit_ptr;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.cpu.gpr[3], 0, "message {message:#06x}");
        assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
    }
}

#[test]
fn modal_help_toggles_balloons_once_per_press_without_replacing_selected_text() {
    let (mut loaded, dialog, item_hit_ptr, _) = modal_edit_fixture();
    let handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
        .unwrap();
    let ptr = loaded.memory.read_u32_be(handle).unwrap();
    let original =
        ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), handle).unwrap();
    loaded
        .memory
        .write_u16_be(ptr + PPC_TE_SEL_START_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u16_be(ptr + PPC_TE_SEL_END_OFFSET, 3)
        .unwrap();

    for (what, message, modifiers, enabled) in [
        (3, 0x0e05, 0x1000, true), // Control-E
        (5, 0x0e05, 0x1000, true), // auto-key
        (3, 0x7205, 0x0100, true), // Command-Help
        (3, 0x7205, 0, false),     // Help
        (5, 0x7205, 0, false),
    ] {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = item_hit_ptr;
        loaded.set_event_queue([PpcQueuedEvent {
            what,
            message,
            modifiers,
            when: 0,
            where_v: 0,
            where_h: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(loaded.toolbox_startup.help_balloons_enabled, enabled);
        assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
        assert_eq!(
            loaded.memory.read_u16_be(ptr + PPC_TE_SEL_START_OFFSET),
            Some(1)
        );
        assert_eq!(
            loaded.memory.read_u16_be(ptr + PPC_TE_SEL_END_OFFSET),
            Some(3)
        );
        assert_eq!(
            ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), handle).unwrap(),
            original
        );
    }
}

#[test]
fn modal_dialog_tab_arrows_and_clipboard_edit_the_active_field() {
    let (mut loaded, dialog, item_hit_ptr, item_text_handles) = modal_edit_fixture();
    // Macintosh Toolbox Essentials (1992), p. 6-88: Tab selects the whole
    // text of the next editText item, wrapping after the last one.
    // Right collapses the selection to its end. Left and Right then
    // move the caret without changing fields or dismissing the dialog.
    let tab = (0x30 << 8) | 0x09;
    let left = (0x7b << 8) | 0x1c;
    let right = (0x7c << 8) | 0x1d;
    let shift = 0x0200;
    const SELECT: u32 = u32::MAX;
    for (message, modifiers, expected_field, start, end) in [
        (tab, 0, 1usize, 0, 5),
        (right, 0, 1, 5, 5),
        // Shift-arrows step from the corresponding selection edge.
        (SELECT, 0, 1, 0, 5),
        (left, shift, 1, 0, 0),
        (SELECT, 0, 1, 0, 5),
        (right, shift, 1, 5, 5),
        // Paste the initially empty scrap over the last letter, then retype it.
        (SELECT, 0, 1, 4, 5),
        (0x0956, 0x0100, 1, 4, 4),
        (0x0173, 0, 1, 5, 5),
        (left, 0, 1, 4, 4),
        (left, shift, 1, 3, 3),
        (SELECT, 0, 1, 2, 4),
        // Command-A must preserve a partial selection for Copy.
        (0x0061, 0x0100, 1, 2, 4),
        (0x0041, 0x0300, 1, 2, 4),
        // Copy "ia" from Alias.
        (0x0863, 0x0100, 1, 2, 4),
        // Command-S leaves the selected text intact.
        (0x0173, 0x0100, 1, 2, 4),
        // Command-arrows preserve the range.
        (left, 0x0100, 1, 2, 4),
        (right, 0x0100, 1, 2, 4),
        (0x7e1e, 0x0100, 1, 2, 4),
        (0x7d1f, 0x0100, 1, 2, 4),
        (right, 0x0100 | shift, 1, 2, 4),
        (right, shift, 1, 5, 5),
        (tab, 0, 0, 0, 5),
        (left, 0, 0, 0, 0),
        (left, shift, 0, 0, 0),
        (right, shift, 0, 1, 1),
        (left, shift, 0, 0, 0),
        (SELECT, 0, 0, 0, 1),
        // Replace P with "ia", then cut and paste just the "a".
        (0x0976, 0x0100, 0, 2, 2),
        (SELECT, 0, 0, 1, 2),
        (0x0758, 0x0100, 0, 1, 1),
        (0x0976, 0x0100, 0, 2, 2),
        // At a caret, Copy and Cut both clear the scrap. Reselect and
        // copy "i" between them so each starts with nonempty scrap.
        (0x0843, 0x0100, 0, 2, 2),
        (left, 0, 0, 1, 1),
        (SELECT, 0, 0, 0, 1),
        (0x0843, 0x0100, 0, 0, 1),
        // Right steps past the selected "i" and the adjacent "a".
        // Return between the letters for the empty Cut.
        (right, 0, 0, 2, 2),
        (left, 0, 0, 1, 1),
        (0x0778, 0x0100, 0, 1, 1),
        // Command-Backspace and Command-Forward Delete leave both
        // neighbors of the insertion point intact.
        (0x3308, 0x0100, 0, 1, 1),
        (0x757f, 0x0100, 0, 1, 1),
        // Without a Cancel item, Escape reaches TextEdit. Command-period stays a shortcut.
        (0x2f2e, 0x0100, 0, 1, 1),
        (0x351b, 0, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        // Control-J inserts the Chicago forward-delete symbol, not a line break.
        (0x260a, 0x1000, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        // Mac OS 8.1 ModalDialog leaves the caret and selected text
        // intact for Control-P and F5, which both produce byte 0x10.
        (0x2310, 0x1100, 0, 1, 1),
        (0x2310, 0x1000, 0, 1, 1),
        (0x6010, 0x0100, 0, 1, 1),
        (0x6010, 0, 0, 1, 1),
        (SELECT, 0, 0, 1, 4),
        (0x2310, 0x1000, 0, 1, 4),
        (0x6010, 0, 0, 1, 4),
        (SELECT, 0, 0, 1, 1),
        // Control-B/F/G/N/O insert symbols.
        (0x0b02, 0x1000, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        (0x0306, 0x1000, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        (0x0507, 0x1000, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        (0x2d0e, 0x1000, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        (0x1f0f, 0x1000, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        // Mac OS 8.1 inserts the same bytes for Control-letter chords
        // and the corresponding special keys. Command suppresses them.
        (0x0001, 0x1000, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        (0x7301, 0x0100, 0, 1, 1),
        (0x7301, 0, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        (0x0204, 0x1000, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        (0x7704, 0x0100, 0, 1, 1),
        (0x7704, 0, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        (0x280b, 0x1000, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        (0x250c, 0x1000, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
        (0x740b, 0x0100, 0, 1, 1),
        (0x790c, 0x0100, 0, 1, 1),
        (0x740b, 0, 0, 2, 2),
        (0x790c, 0, 0, 3, 3),
        (0x3308, 0, 0, 2, 2),
        (0x3308, 0, 0, 1, 1),
    ]
    .into_iter()
    // Control-Q through Control-Z insert one byte each. Delete it to
    // restore the same caret and neighbors for the next chord.
    .chain([0x0c11, 0x0f12, 0x0113, 0x1114, 0x2015, 0x0916, 0x0d17, 0x0718, 0x1019, 0x061a]
        .into_iter()
        .flat_map(|key| [(key, 0x1000, 0, 2, 2), (0x3308, 0, 0, 1, 1)]))
    {
        // Set up clipboard ranges explicitly, independent of arrow handling.
        if message == SELECT {
            let handle = loaded.memory.read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET).unwrap();
            let ptr = loaded.memory.read_u32_be(handle).unwrap();
            loaded.memory.write_u16_be(ptr + PPC_TE_SEL_START_OFFSET, start).unwrap();
            loaded.memory.write_u16_be(ptr + PPC_TE_SEL_END_OFFSET, end).unwrap();
            continue;
        }
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0; // no filter proc
        loaded.cpu.gpr[4] = item_hit_ptr;
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers,
        }]);

        let probe = loaded.run_with_hle_imports(64);

        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
        assert_eq!(
            loaded
                .memory
                .read_u16_be(dialog + PPC_DIALOG_EDIT_FIELD_OFFSET),
            Some(expected_field as u16)
        );
        let te_handle = loaded
            .memory
            .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
            .unwrap();
        let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
        assert_eq!(
            loaded.memory.read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET),
            Some(item_text_handles[expected_field])
        );
        if message == 0x351b
            || (modifiers == 0x1000 && matches!(message as u8, 0x0a | 0x11..=0x1a))
        {
            assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET), Some(1));
            let mut expected = b"iailot".to_vec();
            expected.insert(1, message as u8);
            assert_eq!(
                ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle),
                Some(expected)
            );
        } else if matches!(
            message,
            0x0863
                | 0x0758
                | 0x0976
                | 0x0843
                | 0x0778
                | 0x3308
                | 0x757f
                | 0x7301
                | 0x0b02
                | 0x0306
                | 0x0507
                | 0x2d0e
                | 0x1f0f
                | 0x2310
                | 0x6010
                | 0x0001
                | 0x0204
                | 0x7704
                | 0x280b
                | 0x250c
                | 0x740b
                | 0x790c
        ) {
            let expected = match message {
                0x0b02 => &b"i\x02ailot"[..],
                0x0306 => &b"i\x06ailot"[..],
                0x0507 => &b"i\x07ailot"[..],
                0x2d0e => &b"i\x0eailot"[..],
                0x1f0f => &b"i\x0failot"[..],
                0x0001 | 0x7301 if modifiers & 0x0100 == 0 => &b"i\x01ailot"[..],
                0x0204 | 0x7704 if modifiers & 0x0100 == 0 => &b"i\x04ailot"[..],
                0x280b | 0x740b if modifiers & 0x0100 == 0 => &b"i\x0bailot"[..],
                0x250c => &b"i\x0cailot"[..],
                0x790c if modifiers == 0 => &b"i\x0b\x0cailot"[..],
                0x3308 if start == 2 => &b"i\x0bailot"[..],
                0x0863 => {
                    assert_eq!(ppc_te_scrap_bytes(&mut loaded.memory), b"ia");
                    &b"Alias"[..]
                }
                0x0758 => {
                    assert_eq!(ppc_te_scrap_bytes(&mut loaded.memory), b"a");
                    b"iilot"
                }
                0x0843 | 0x0778 => {
                    let scrap = if start == end { &b""[..] } else { &b"i"[..] };
                    assert_eq!(ppc_te_scrap_bytes(&mut loaded.memory), scrap);
                    b"iailot"
                }
                _ => b"iailot",
            };
            assert_eq!(
                ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle),
                Some(expected.to_vec())
            );
        }
        assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET), Some(start));
        assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET), Some(end));
    }
}

#[test]
fn modal_dialog_redraws_the_open_edit_field_once_through_its_text_record() {
    // Hextris sets its registration dialog's port to Geneva 9 after
    // GetNewDialog, so the port style differs from the dialog TERec's own
    // font. DialogMgr.a draws the open editText item only by EraseRect and
    // TEUpdate; drawing the item text again over it overprinted each
    // keystroke, and a click that collapsed the selection left the old
    // highlight on screen.
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    for (offset, value) in [(0, 40i16), (2, 60), (4, 100), (6, 260)] {
        dlog[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 22];
    for (offset, value) in [(6, 12i16), (8, 20), (10, 32), (12, 180)] {
        ditl[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    ditl[14] = PPC_DIALOG_ITEM_EDIT_TEXT;
    ditl[15] = 5;
    ditl[16..21].copy_from_slice(b"Pilot");
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    // TextFont(geneva); TextSize(9) on the dialog port.
    let _ = loaded
        .memory
        .write_u16_be(dialog + PPC_CGRAF_PORT_TX_FONT_OFFSET, 3);
    let _ = loaded
        .memory
        .write_u16_be(dialog + PPC_CGRAF_PORT_TX_SIZE_OFFSET, 9);
    let te_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
        .unwrap();
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET), Some(5));
    let field = (52, 80, 72, 240); // global item rect
    let redraw = |loaded: &mut PpcLoadedApp| {
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        assert!(ppc_fill_front_rect(&mut loaded.memory, front, field, PPC_RGB_WHITE));
        assert!(ppc_draw_dialog(
            &loaded.window_list,
            &loaded.param_text,
            &mut loaded.memory,
            &test_handle_records!(loaded),
            &loaded.controls.records(),
            &loaded.gworlds,
            &loaded.screen_clut,
            &loaded.process_file_system.vfs_resources,
            *loaded.process_file_system.current_resource_file,
            dialog,
        ));
    };
    let field_pixels = |loaded: &mut PpcLoadedApp| {
        let surface =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        let mut pixels = Vec::new();
        for y in field.0..field.2 {
            for x in field.1..field.3 {
                pixels.push(
                    ppc_quickdraw_read_pixel(
                        &mut loaded.memory,
                        surface.front_buffer,
                        (i32::from(x), i32::from(y)),
                    )
                    .unwrap(),
                );
            }
        }
        pixels
    };
    redraw(&mut loaded);
    let white = {
        let surface =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_WHITE).unwrap()
    };
    let highlight_probe = |loaded: &mut PpcLoadedApp| {
        let surface =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (81, 55)).unwrap()
    };
    let edge_probe = |loaded: &mut PpcLoadedApp| {
        let surface =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (236, 62)).unwrap()
    };
    // TextEdit.a ChkBounds: a selection reaching the end of its line is
    // highlighted out to the right edge, past the last glyph.
    assert_ne!(edge_probe(&mut loaded), white, "selection runs to the field edge");

    let item_hit_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(item_hit_ptr, vec![0; 2]);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ModalDialog;
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = dialog);
    let modal = |loaded: &mut PpcLoadedApp, event: PpcQueuedEvent| {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = item_hit_ptr;
        loaded.set_event_queue([event]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
    };
    // Two slow clicks place the caret. A quick repeat selects the word.
    let _ = loaded.memory.write_u32_be(crate::memory::globals::addr::DOUBLE_TIME, 20);
    for (when, selected) in [(10, false), (31, false), (36, true)] {
        modal(
            &mut loaded,
            PpcQueuedEvent { what: 1, message: 0, when, where_v: 62, where_h: 86, modifiers: 0 },
        );
        let start = loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET).unwrap();
        let end = loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET).unwrap();
        if selected {
            assert_eq!((start, end), (0, 5));
        } else {
            assert_eq!(start, end);
        }
        assert_eq!(edge_probe(&mut loaded) != white, selected);
    }

    // Drag backwards from the end, then release halfway back. The queued
    // release wins even if the pointer has already returned to the end.
    let pointer = |what, where_h| PpcQueuedEvent {
        what, message: 0, when: 70, where_v: 62, where_h, modifiers: 0,
    };
    let selection = |loaded: &mut PpcLoadedApp| (
        loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET).unwrap(),
        loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET).unwrap(),
    );
    for (button, h, event, expected) in [
        (true, 200, pointer(1, 200), (5, 5)),
        (true, 81, pointer(0, 81), (0, 5)),
        (false, 200, pointer(2, 86), (1, 5)),
    ] {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button, mouse_v: 62, mouse_h: h, ..PpcInputSnapshot::default()
        });
        modal(&mut loaded, event);
        assert_eq!(selection(&mut loaded), expected);
        assert_eq!(edge_probe(&mut loaded) != white, expected.0 != expected.1);
    }

    // A click past the end of the text leaves an insertion point there.
    modal(
        &mut loaded,
        PpcQueuedEvent { what: 1, message: 0, when: 0, where_v: 62, where_h: 230, modifiers: 0 },
    );
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET), Some(5));
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET), Some(5));
    assert_eq!(highlight_probe(&mut loaded), white, "collapsed selection is unhighlighted");

    modal(
        &mut loaded,
        PpcQueuedEvent {
            what: 3,
            message: (0x07 << 8) | u32::from(b'x'),
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        },
    );
    assert_eq!(
        ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle).as_deref(),
        Some(&b"Pilotx"[..])
    );
    let typed = field_pixels(&mut loaded);
    assert!(typed.iter().any(|pixel| *pixel != white));
    // The keystroke's redraw is the field drawn once, not two text layers.
    redraw(&mut loaded);
    assert_eq!(typed, field_pixels(&mut loaded));
    assert_eq!(edge_probe(&mut loaded), white);

    // A selection of only trailing white space still reaches the line end.
    modal(
        &mut loaded,
        PpcQueuedEvent {
            what: 3,
            message: (0x31 << 8) | u32::from(b' '),
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        },
    );
    let _ = loaded.memory.write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, 6);
    let _ = loaded.memory.write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, 7);
    redraw(&mut loaded);
    assert_ne!(edge_probe(&mut loaded), white, "trailing space selection is highlighted");

    // A MacRoman é replaces the selected space as one byte.
    modal(
        &mut loaded,
        PpcQueuedEvent {
            what: 3,
            message: (0x0e << 8) | 0x8e,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        },
    );
    assert_eq!(
        ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle).as_deref(),
        Some(&b"Pilotx\x8e"[..])
    );
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET), Some(7));
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET), Some(7));
    assert_eq!(edge_probe(&mut loaded), white);

    // Mac OS 8.1 Find File moves to a single-line boundary even with Shift
    // held. Start in the middle so either unintended selection is visible.
    let arrow = |message, modifiers| PpcQueuedEvent {
        what: 3, message, when: 0, where_v: 0, where_h: 0, modifiers,
    };
    let shift = 0x0200;
    for (message, modifiers, caret) in [
        (0x7e1e, 0, 0),
        (0x7d1f, 0, 7),
        (0x7e1e, shift, 0),
        (0x7d1f, shift, 7),
    ] {
        let _ = loaded.memory.write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, 3);
        let _ = loaded.memory.write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, 3);
        modal(&mut loaded, arrow(message, modifiers));
        assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET), Some(caret));
        assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET), Some(caret));
        let text = ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle);
        assert_eq!(text.as_deref(), Some(&b"Pilotx\x8e"[..]));
        assert_eq!(edge_probe(&mut loaded), white);
    }

    // In a single-line field Shift-Left moves without selecting the last letter.
    modal(&mut loaded, arrow(0x7b1c, shift));
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET), Some(6));
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET), Some(6));
    assert_eq!(edge_probe(&mut loaded), white);
    modal(&mut loaded, arrow(0x7e1e, shift));
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET), Some(0));
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET), Some(0));

    // A bare Mac OS 8.1 ModalDialog keeps the caret on Command-A.
    modal(&mut loaded, arrow(0x0061, 0x0100));
    assert_eq!(selection(&mut loaded), (0, 0));
    assert_eq!(edge_probe(&mut loaded), white);

    // Tab in a one-field dialog selects the field and redraws it.
    modal(&mut loaded, arrow(0x3009, 0));
    assert_eq!(selection(&mut loaded), (0, 7));
    assert_ne!(edge_probe(&mut loaded), white);

    // An unhandled Command-S must leave the selected text intact.
    let selected = field_pixels(&mut loaded);
    modal(
        &mut loaded,
        PpcQueuedEvent {
            what: 3,
            message: (0x01 << 8) | u32::from(b's'),
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0x0100,
        },
    );
    assert_eq!(
        ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle).as_deref(),
        Some(&b"Pilotx\x8e"[..])
    );
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET), Some(0));
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET), Some(7));
    assert_eq!(field_pixels(&mut loaded), selected);

    // Mac OS 8.1 ModalDialog inserts 0x7f at the caret or over the selection.
    for (start, end, expected) in [
        (7, 7, &b"Pilotx\x8e\x7f"[..]),
        (5, 5, &b"Pilot\x7fx\x8e\x7f"[..]),
        (0, 5, &b"\x7f\x7fx\x8e\x7f"[..]),
    ] {
        let _ = loaded
            .memory
            .write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, start);
        let _ = loaded
            .memory
            .write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, end);
        modal(
            &mut loaded,
            PpcQueuedEvent {
                what: 3,
                message: (0x75 << 8) | 0x7f,
                when: 0,
                where_v: 0,
                where_h: 0,
                modifiers: 0,
            },
        );
        let text = ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle);
        assert_eq!(text.as_deref(), Some(expected));
        assert_eq!(
            loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET),
            Some(start + 1)
        );
        assert_eq!(
            loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET),
            Some(start + 1)
        );
    }

    modal(&mut loaded, PpcQueuedEvent {
        what: 3, message: 0x3009, ..pointer(3, 86)
    });
    // Set up a two-word field for drag and double-click tracking.
    for &byte in b"Pilot Pilot" {
        modal(&mut loaded, PpcQueuedEvent {
            what: 3, message: u32::from(byte), ..pointer(3, 86)
        });
    }
    // Roman dialog edits keep the leading caret through the midpoint of P.
    // Cross it by one pixel, then retract to the midpoint on release.
    let text_left = field.1 + 1; // Left-aligned TextEdit inset.
    let middle = text_left + ppc_text_byte_advance_for_font(b'P', 3, 9) / 2;
    for (when, button, what, h, expected) in [
        (10, true, 1, middle, (0, 0)),
        (12, true, 0, middle + 1, (0, 1)),
        (14, false, 2, middle, (0, 0)),
    ] {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button, mouse_v: 62, mouse_h: h, ..PpcInputSnapshot::default()
        });
        modal(&mut loaded, PpcQueuedEvent { when, ..pointer(what, h) });
        assert_eq!(selection(&mut loaded), expected, "h={h}");
    }
    // Leaving the field vertically selects to an endpoint even if the
    // pointer stays in the same column. Re-entering restores the caret.
    let h = middle + 1;
    for (when, what, v, expected) in [
        (20, 1, 62, (1, 1)),
        (22, 0, field.0 - 1, (0, 1)),
        (24, 0, 62, (1, 1)),
        (26, 0, field.2, (1, 11)),
        (28, 2, field.2, (1, 11)),
    ] {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: what != 2, mouse_v: v, mouse_h: h, ..PpcInputSnapshot::default()
        });
        modal(&mut loaded, PpcQueuedEvent { when, where_v: v, ..pointer(what, h) });
        assert_eq!(selection(&mut loaded), expected, "v={v}, event={what}");
    }
    // Returning to the drag origin is a fresh click, even within DoubleTime.
    for (when, button, what, h, expected) in [
        (40, true, 1, 81, (0, 0)),
        (43, true, 0, 200, (0, 11)),
        (46, false, 2, 200, (0, 11)),
        (49, false, 1, 81, (0, 0)),
    ] {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button, mouse_v: 62, mouse_h: h, ..PpcInputSnapshot::default()
        });
        modal(&mut loaded, PpcQueuedEvent { when, ..pointer(what, h) });
        assert_eq!(selection(&mut loaded), expected);
    }

    // Mac OS 8.1 Find File keeps the first click across arrow navigation.
    // Down moves the caret, but the second click still selects "Pilot".
    modal(&mut loaded, PpcQueuedEvent {
        when: 52, message: (0x7d << 8) | 0x1f, ..pointer(3, 81)
    });
    assert_eq!(selection(&mut loaded), (11, 11));
    modal(&mut loaded, PpcQueuedEvent { when: 55, ..pointer(1, 81) });
    assert_eq!(selection(&mut loaded), (0, 5));

    // A background press interrupts the pair even if the caret stays put.
    modal(&mut loaded, PpcQueuedEvent { when: 58, ..pointer(1, 5) });
    modal(&mut loaded, PpcQueuedEvent { when: 61, ..pointer(1, 81) });
    assert_eq!(selection(&mut loaded), (0, 0));

    // Shift at the same insertion point keeps the caret, even within DoubleTime.
    modal(&mut loaded, PpcQueuedEvent { when: 66, modifiers: 0x0200, ..pointer(1, 81) });
    assert_eq!(selection(&mut loaded), (0, 0));

    // A genuine double-click still extends and reverses by whole words.
    let edge = text_left + b"Pilot".iter()
        .map(|&byte| ppc_text_byte_advance_for_font(byte, 3, 9))
        .sum::<i16>();
    let next_middle = edge + ppc_text_byte_advance_for_font(b' ', 3, 9)
        + ppc_text_byte_advance_for_font(b'P', 3, 9) / 2;
    modal(&mut loaded, PpcQueuedEvent { when: 100, ..pointer(1, 86) });
    for (button, what, h, expected) in [
        (true, 1, 86, (0, 5)),
        // Mac OS 8.1 keeps the second word out until the caret enters it.
        (true, 0, next_middle, (0, 6)),
        (true, 0, next_middle + 1, (0, 11)),
        (true, 0, 200, (0, 11)),
        (true, 0, 86, (0, 5)),
        (false, 2, 200, (0, 11)),
    ] {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button, mouse_v: 62, mouse_h: h, ..PpcInputSnapshot::default()
        });
        modal(&mut loaded, PpcQueuedEvent { when: 105, ..pointer(what, h) });
        assert_eq!(selection(&mut loaded), expected);
        assert_eq!(edge_probe(&mut loaded) != white, expected.1 == 11);
    }

    // A rapid Shift-click back on the original word snaps to its end.
    modal(&mut loaded, PpcQueuedEvent {
        when: 110, modifiers: 0x0200, ..pointer(1, 86)
    });
    assert_eq!(selection(&mut loaded), (0, 5));

    // Drag back from the second Pilot. The trailing half of the first
    // word's final letter still leaves that word outside the selection.
    let last_width = ppc_text_byte_advance_for_font(b't', 3, 9);
    let last_middle = edge - last_width + last_width / 2;
    modal(&mut loaded, PpcQueuedEvent { when: 150, ..pointer(1, next_middle) });
    for (button, what, h, expected) in [
        (true, 1, next_middle, (6, 11)),
        (true, 0, last_middle, (0, 11)),
        (false, 2, last_middle + 1, (5, 11)),
    ] {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button, mouse_v: 62, mouse_h: h, ..PpcInputSnapshot::default()
        });
        modal(&mut loaded, PpcQueuedEvent { when: 155, ..pointer(what, h) });
        assert_eq!(selection(&mut loaded), expected);
    }

    // At the first caret of the word, keep the ordinary Shift anchor.
    modal(&mut loaded, PpcQueuedEvent {
        when: 160, modifiers: 0x0200, ..pointer(1, next_middle)
    });
    assert_eq!(selection(&mut loaded), (5, 6));

    // Find File on Mac OS 8.1 anchors a new Shift-click at the left
    // endpoint even after selecting whole words from right to left.
    modal(&mut loaded, PpcQueuedEvent {
        when: 195, modifiers: 0x0200, ..pointer(1, next_middle + 1)
    });
    assert_eq!(selection(&mut loaded), (5, 7));

    // A rapid Shift-drag after a double-click fixes the word start.
    // Crossing it releases the original word, unlike the second press.
    let inside = next_middle + 1;
    for (when, button, what, h, expected) in [
        (220, false, 1, inside, (7, 7)),
        (225, false, 1, inside, (6, 11)),
        (230, true, 1, inside, (6, 11)),
        (231, true, 0, next_middle, (6, 6)),
        (232, true, 0, 86, (0, 6)),
        (233, true, 0, inside, (6, 11)),
        (234, false, 2, 86, (0, 6)),
    ] {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button, mouse_v: 62, mouse_h: h, ..PpcInputSnapshot::default()
        });
        modal(&mut loaded, PpcQueuedEvent {
            when, modifiers: if when >= 230 { 0x0200 } else { 0 }, ..pointer(what, h)
        });
        assert_eq!(selection(&mut loaded), expected, "tick {when}");
    }

    // Repeating at the first caret of exactly the selected word fixes
    // its end and still tracks whole words (Mac OS 8.1 Find File).
    for (when, button, what, h, expected) in [
        (250, false, 1, next_middle, (6, 6)),
        (255, false, 1, next_middle, (6, 11)),
        (260, true, 1, next_middle, (6, 11)),
        (261, true, 0, inside, (6, 11)),
        (262, true, 0, 86, (0, 11)),
        (263, true, 0, next_middle, (6, 11)),
        (264, false, 2, 200, (11, 11)),
    ] {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button, mouse_v: 62, mouse_h: h, ..PpcInputSnapshot::default()
        });
        modal(&mut loaded, PpcQueuedEvent {
            when, modifiers: if when >= 260 { 0x0200 } else { 0 }, ..pointer(what, h)
        });
        assert_eq!(selection(&mut loaded), expected, "tick {when}");
    }

    // After dragging back over both words, a rapid Shift-drag from
    // inside the second word can shrink the selection to the first.
    for (when, button, what, h, expected) in [
        (275, false, 1, inside, (7, 7)),
        (280, true, 1, inside, (6, 11)),
        (281, false, 2, 86, (0, 11)),
        (285, true, 1, inside, (0, 11)),
        (286, true, 0, 86, (0, 5)),
        (287, false, 2, 86, (0, 5)),
    ] {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button, mouse_v: 62, mouse_h: h, ..PpcInputSnapshot::default()
        });
        modal(&mut loaded, PpcQueuedEvent {
            when, modifiers: if when >= 285 { 0x0200 } else { 0 }, ..pointer(what, h)
        });
        assert_eq!(selection(&mut loaded), expected, "tick {when}");
    }

    // At the right edge of Pilot, a single click places the caret after
    // the word. A double-click still selects it until the next pixel.
    for (when, h, expected) in [(300, edge, (0, 5)), (400, edge + 1, (5, 6))] {
        modal(&mut loaded, PpcQueuedEvent { when, ..pointer(1, h) });
        assert_eq!(selection(&mut loaded), (5, 5));
        modal(&mut loaded, PpcQueuedEvent { when: when + 5, ..pointer(1, h) });
        assert_eq!(selection(&mut loaded), expected);
    }

    // Find the trailing half of the space using single clicks. The caret
    // belongs before the second Pilot, but a double-click hits the space.
    for h in 81..160 {
        let when = 200 + u32::from(h as u16) * 30;
        modal(&mut loaded, PpcQueuedEvent { when, ..pointer(1, h) });
        if selection(&mut loaded) == (6, 6) {
            modal(&mut loaded, PpcQueuedEvent { when: when + 5, ..pointer(1, h) });
            break;
        }
    }
    assert_eq!(selection(&mut loaded), (5, 6));
    assert_eq!(edge_probe(&mut loaded), white);

    // Mac OS 8.1 Find File keeps a double-clicked word intact on a
    // prompt Shift-click at the same position. A lone click has no word
    // to preserve, and after DoubleTime the same press selects a prefix.
    for (when, clicks, delay, expected) in [
        (5000, 1, 5, (1, 1)),
        (5100, 2, 5, (0, 5)),
        (5200, 2, 60, (0, 1)),
    ] {
        for step in 0..clicks {
            modal(&mut loaded, PpcQueuedEvent {
                when: when + step * 5, ..pointer(1, middle + 1)
            });
        }
        modal(&mut loaded, PpcQueuedEvent {
            when: when + (clicks - 1) * 5 + delay, modifiers: 0x0200,
            ..pointer(1, middle + 1)
        });
        assert_eq!(selection(&mut loaded), expected, "clicks={clicks} delay={delay}");
    }

    // Shift-clicking the start of a double-clicked word keeps it selected.
    // Clicking inside a fresh word selection still selects its prefix.
    for (when, h, expected) in [(5300, middle, (0, 5)), (5400, middle + 1, (0, 1))] {
        modal(&mut loaded, PpcQueuedEvent { when, ..pointer(1, 86) });
        modal(&mut loaded, PpcQueuedEvent { when: when + 5, ..pointer(1, 86) });
        assert_eq!(selection(&mut loaded), (0, 5));
        modal(&mut loaded, PpcQueuedEvent {
            when: when + 45, modifiers: 0x0200, ..pointer(1, h)
        });
        assert_eq!(selection(&mut loaded), expected);
    }

    // Find File on Mac OS 8.1 steps past a double-clicked word.
    // Up and Down clear the selection even with Shift held.
    for (when, message, modifiers, edge) in [
        (5424, 0x7e1e, 0x0200, 0),
        (5436, 0x7d1f, 0x0200, 11),
        (5448, 0x7b1c, 0, 0),
        (5460, 0x7c1d, 0, 6),
        (5472, 0x7b1c, 0x0200, 0),
        (5484, 0x7c1d, 0x0200, 6),
    ] {
        modal(&mut loaded, PpcQueuedEvent { when, ..pointer(1, 86) });
        modal(&mut loaded, PpcQueuedEvent { when: when + 5, ..pointer(1, 86) });
        assert_eq!(selection(&mut loaded), (0, 5));
        modal(&mut loaded, PpcQueuedEvent {
            when: when + 10, modifiers, message, ..pointer(3, 86)
        });
        assert_eq!(selection(&mut loaded), (edge, edge));
    }

    // A stationary Shift-click from the end selects the entire field.
    // A prompt plain click at the same point selects just the first word.
    modal(&mut loaded, PpcQueuedEvent { when: 5500, ..pointer(1, 200) });
    for (when, button, what) in [(5510, true, 1), (5512, true, 0), (5514, false, 2)] {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button, mouse_v: 62, mouse_h: 81, ..PpcInputSnapshot::default()
        });
        modal(&mut loaded, PpcQueuedEvent {
            when, modifiers: 0x0200, ..pointer(what, 81)
        });
        assert_eq!(selection(&mut loaded), (0, 11));
    }
    modal(&mut loaded, PpcQueuedEvent { when: 5520, ..pointer(1, 81) });
    assert_eq!(selection(&mut loaded), (0, 5));

    // Horizontal arrows move the caret without cancelling the pair
    // or restarting DoubleTime when the key is pressed.
    for (when, key_time, second, expected) in [
        (5600, 5603, 5606, (0, 5)),
        (5700, 5758, 5760, (0, 0)),
    ] {
        modal(&mut loaded, PpcQueuedEvent { when, ..pointer(1, 81) });
        assert_eq!(selection(&mut loaded), (0, 0));
        modal(&mut loaded, PpcQueuedEvent {
            when: key_time, message: (0x7c << 8) | 0x1d, ..pointer(3, 81)
        });
        assert_eq!(selection(&mut loaded), (1, 1));
        modal(&mut loaded, PpcQueuedEvent { when: second, ..pointer(1, 81) });
        assert_eq!(selection(&mut loaded), expected);
    }

    // Backspace at offset zero, Command-A and pasting an empty scrap leave the text intact.
    // The next click selects just the first word in "Pilot Pilot".
    for (when, message, modifiers, after_key) in [
        (5800, (0x33 << 8) | 0x08, 0, (0, 0)),
        (5900, u32::from(b'a'), 0x0100, (0, 0)),
        (5930, u32::from(b'v'), 0x0100, (0, 0)),
    ] {
        modal(&mut loaded, PpcQueuedEvent { when, ..pointer(1, 81) });
        assert_eq!(selection(&mut loaded), (0, 0));
        modal(&mut loaded, PpcQueuedEvent {
            when: when + 2, message, modifiers, ..pointer(3, 81)
        });
        assert_eq!(selection(&mut loaded), after_key);
        modal(&mut loaded, PpcQueuedEvent { when: when + 5, ..pointer(1, 81) });
        assert_eq!(selection(&mut loaded), (0, 5));
    }

    // Literal insertion breaks the click pair. Backspace restores the field.
    modal(&mut loaded, PpcQueuedEvent { when: 5950, ..pointer(1, 200) });
    assert_eq!(selection(&mut loaded), (11, 11));
    modal(&mut loaded, PpcQueuedEvent {
        when: 5952, message: (0x75 << 8) | 0x7f, ..pointer(3, 200)
    });
    assert_eq!(selection(&mut loaded), (12, 12));
    modal(&mut loaded, PpcQueuedEvent {
        when: 5954, message: 0x3308, ..pointer(3, 200)
    });
    modal(&mut loaded, PpcQueuedEvent { when: 5955, ..pointer(1, 200) });
    assert_eq!(selection(&mut loaded), (11, 11));

    // Typing breaks a double-click sequence even at the same insertion point.
    modal(&mut loaded, PpcQueuedEvent { when: 6000, ..pointer(1, 81) });
    assert_eq!(selection(&mut loaded), (0, 0));
    modal(&mut loaded, PpcQueuedEvent {
        when: 6002, message: u32::from(b'P'), ..pointer(3, 81)
    });
    assert_eq!(selection(&mut loaded), (1, 1));
    modal(&mut loaded, PpcQueuedEvent { when: 6005, ..pointer(1, 81) });
    assert_eq!(selection(&mut loaded), (0, 0));
    modal(&mut loaded, PpcQueuedEvent { when: 6010, ..pointer(1, 81) });
    assert_eq!(selection(&mut loaded), (0, 6));

    // Shift-drag from the end of "PPilot Pilot". Keep the original
    // caret fixed as the pointer moves back and forth before release.
    modal(&mut loaded, PpcQueuedEvent { when: 6100, ..pointer(1, 200) });
    assert_eq!(selection(&mut loaded), (12, 12));
    for (button, what, h, start) in [
        (true, 1, 81, 0),
        (true, 0, 200, 12),
        (false, 2, 81, 0),
    ] {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button, mouse_v: 62, mouse_h: h, ..PpcInputSnapshot::default()
        });
        modal(&mut loaded, PpcQueuedEvent {
            when: 6200, modifiers: 0x0200, ..pointer(what, h)
        });
        assert_eq!(selection(&mut loaded), (start, 12));
    }
    // Each new Shift-click uses the current selection, even after a backward drag.
    for (when, h, end) in [(6230, 90, 1), (6235, 91, 2), (6240, 200, 12)] {
        modal(&mut loaded, PpcQueuedEvent {
            when, modifiers: 0x0200, ..pointer(1, h)
        });
        assert_eq!(selection(&mut loaded), (0, end));
    }
    // Shift-Right steps from the right edge even after a backward drag.
    // Clicking outside the dialog leaves both selection endpoints in place.
    modal(&mut loaded, PpcQueuedEvent { when: 6250, ..pointer(1, 5) });
    assert_eq!(selection(&mut loaded), (0, 12));
    for (key, caret) in [(0x1d, 12), (0x1c, 11), (0x1d, 12)] {
        modal(&mut loaded, PpcQueuedEvent {
            when: 6300, modifiers: 0x0200, message: key, ..pointer(3, 81)
        });
        assert_eq!(selection(&mut loaded), (caret, caret));
    }
}

#[test]
fn get_new_dialog_opens_its_first_edit_text_item_with_a_borrowed_text_handle() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&260i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 42];
    ditl[0..2].copy_from_slice(&1u16.to_be_bytes());
    ditl[6..8].copy_from_slice(&12i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&32i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&220i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_EDIT_TEXT;
    ditl[15] = 5;
    ditl[16..21].copy_from_slice(b"Pilot");
    ditl[26..28].copy_from_slice(&40i16.to_be_bytes());
    ditl[28..30].copy_from_slice(&20i16.to_be_bytes());
    ditl[30..32].copy_from_slice(&60i16.to_be_bytes());
    ditl[32..34].copy_from_slice(&220i16.to_be_bytes());
    ditl[34] = PPC_DIALOG_ITEM_EDIT_TEXT;
    ditl[35] = 5;
    ditl[36..41].copy_from_slice(b"Alias");
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let item_text_handle = loaded.memory.read_u32_be(items_ptr + 2).unwrap();
    let second_item_text_handle = loaded.memory.read_u32_be(items_ptr + 22).unwrap();
    let te_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
        .unwrap();
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    assert_ne!(te_handle, 0);
    assert!(loaded
        .event_queue()
        .iter()
        .any(|event| event.what == 6 && event.message == dialog));
    assert_eq!(
        loaded.memory.read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET),
        Some(item_text_handle)
    );
    assert_eq!(
        ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle),
        Some(b"Pilot".to_vec())
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + PPC_DIALOG_EDIT_FIELD_OFFSET),
        Some(0)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + PPC_DIALOG_EDIT_OPEN_OFFSET),
        Some(1)
    );
    assert_eq!(
        loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET),
        Some(0)
    );
    assert_eq!(
        loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET),
        Some(5)
    );

    let item_hit_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(item_hit_ptr, vec![0; 2]);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ModalDialog;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0; // no filter proc
    loaded.cpu.gpr[4] = item_hit_ptr;
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = dialog);
    loaded.set_event_queue([PpcQueuedEvent {
        what: 1,
        message: 0,
        when: 10,
        where_v: 50,
        where_h: 30,
        modifiers: 0,
    }]);

    let probe = loaded.run_with_hle_imports(64);

    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    let second_te_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
        .unwrap();
    let second_te_ptr = loaded.memory.read_u32_be(second_te_handle).unwrap();
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + PPC_DIALOG_EDIT_FIELD_OFFSET),
        Some(1)
    );
    assert_eq!(
        loaded
            .memory
            .read_u32_be(second_te_ptr + PPC_TE_HTEXT_OFFSET),
        Some(second_item_text_handle)
    );
    loaded.set_event_queue([PpcQueuedEvent {
        what: 3,
        message: (2 << 8) | u32::from(b'D'),
        when: 0,
        where_v: 20,
        where_h: 30,
        modifiers: 0,
    }]);

    let probe = loaded.run_with_hle_imports(64);

    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(
        ppc_te_text_bytes(
            &mut loaded.memory,
            &test_handle_records!(loaded),
            second_te_handle
        ),
        Some(b"ADlias".to_vec())
    );
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));

    loaded.set_event_queue([PpcQueuedEvent {
        what: 3,
        message: (u32::from(PPC_KEY_RETURN) << 8) | 0x0d,
        when: 0,
        where_v: 20,
        where_h: 30,
        modifiers: 0,
    }]);
    let probe = loaded.run_with_hle_imports(64);

    assert!(matches!(
        probe.result,
        PpcRunResult::Halted {
            pc: PPC_HALT_PC,
            ..
        }
    ));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(1));

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DisposeDialog;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    let probe = loaded.run_with_hle_imports(128);

    assert_eq!(probe.unsupported_import_index, None);
    assert!(!loaded.gworlds.iter().any(|record| record.port == dialog));
    assert!(!test_handle_records!(loaded).iter().any(|record| {
        matches!(record.handle, h if h == te_handle
            || h == second_te_handle
            || h == item_text_handle
            || h == second_item_text_handle
            || h == items_handle)
    }));
    assert_eq!(loaded.memory.read_u32_be(te_handle), Some(0));
    assert!(loaded
        .free_ptr_blocks()
        .iter()
        .any(|record| record.ptr == dialog));
}

#[test]
fn import_bindings_classify_dialog_imports() {
    for (lib, symbol, expected_target) in [
        ("InterfaceLib", "GetNewDialog", PpcImportDispatcherTarget::GetNewDialog),
        ("AppearanceLib", "GetNewDialog", PpcImportDispatcherTarget::GetNewDialog),
        ("DialogsLib", "GetNewDialog", PpcImportDispatcherTarget::GetNewDialog),
        ("CarbonLib", "GetNewDialog", PpcImportDispatcherTarget::GetNewDialog),
        ("InterfaceLib", "NewDialog", PpcImportDispatcherTarget::NewDialog),
        ("AppearanceLib", "NewDialog", PpcImportDispatcherTarget::NewDialog),
        ("DialogsLib", "NewDialog", PpcImportDispatcherTarget::NewDialog),
        ("CarbonLib", "NewDialog", PpcImportDispatcherTarget::NewDialog),
        ("InterfaceLib", "NewColorDialog", PpcImportDispatcherTarget::NewDialog),
        ("AppearanceLib", "NewColorDialog", PpcImportDispatcherTarget::NewDialog),
        ("DialogsLib", "NewColorDialog", PpcImportDispatcherTarget::NewDialog),
        ("CarbonLib", "NewColorDialog", PpcImportDispatcherTarget::NewDialog),
        ("InterfaceLib", "NewCDialog", PpcImportDispatcherTarget::NewDialog),
        ("AppearanceLib", "NewCDialog", PpcImportDispatcherTarget::NewDialog),
        ("DialogsLib", "NewCDialog", PpcImportDispatcherTarget::NewDialog),
        ("CarbonLib", "NewCDialog", PpcImportDispatcherTarget::NewDialog),
        ("InterfaceLib", "NewFeaturesDialog", PpcImportDispatcherTarget::NewFeaturesDialog),
        ("AppearanceLib", "NewFeaturesDialog", PpcImportDispatcherTarget::NewFeaturesDialog),
        ("DialogsLib", "NewFeaturesDialog", PpcImportDispatcherTarget::NewFeaturesDialog),
        ("CarbonLib", "NewFeaturesDialog", PpcImportDispatcherTarget::NewFeaturesDialog),
    ] {
        assert_eq!(
            dispatcher_target_for_import(lib, symbol),
            expected_target,
        );
    }
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetDialogItem"),
        PpcImportDispatcherTarget::GetDialogItem
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetDialogItemText"),
        PpcImportDispatcherTarget::GetDialogItemText
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "getdialogitemtext"),
        PpcImportDispatcherTarget::GetDialogItemText
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetDialogItemText"),
        PpcImportDispatcherTarget::SetDialogItemText
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "setdialogitemtext"),
        PpcImportDispatcherTarget::SetDialogItemText
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetDialogTracksCursor"),
        PpcImportDispatcherTarget::SetDialogTracksCursor
    );
    for (lib, symbol, expected_target) in [
        ("InterfaceLib", "MoveDialogItem", PpcImportDispatcherTarget::MoveDialogItem),
        ("AppearanceLib", "MoveDialogItem", PpcImportDispatcherTarget::MoveDialogItem),
        ("DialogsLib", "MoveDialogItem", PpcImportDispatcherTarget::MoveDialogItem),
        ("CarbonLib", "MoveDialogItem", PpcImportDispatcherTarget::MoveDialogItem),
        ("InterfaceLib", "SizeDialogItem", PpcImportDispatcherTarget::SizeDialogItem),
        ("AppearanceLib", "SizeDialogItem", PpcImportDispatcherTarget::SizeDialogItem),
        ("DialogsLib", "SizeDialogItem", PpcImportDispatcherTarget::SizeDialogItem),
        ("CarbonLib", "SizeDialogItem", PpcImportDispatcherTarget::SizeDialogItem),
    ] {
        assert_eq!(
            dispatcher_target_for_import(lib, symbol),
            expected_target,
        );
    }
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "AppendDialogItemList"),
        PpcImportDispatcherTarget::AppendDialogItemList
    );
    assert_eq!(
        dispatcher_target_for_import("AppearanceLib", "AppendDialogItemList"),
        PpcImportDispatcherTarget::AppendDialogItemList
    );
    assert_eq!(
        dispatcher_target_for_import("DialogsLib", "AppendDialogItemList"),
        PpcImportDispatcherTarget::AppendDialogItemList
    );
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "AppendDialogItemList"),
        PpcImportDispatcherTarget::AppendDialogItemList
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "AutoSizeDialog"),
        PpcImportDispatcherTarget::AutoSizeDialog
    );
    assert_eq!(
        dispatcher_target_for_import("AppearanceLib", "AutoSizeDialog"),
        PpcImportDispatcherTarget::AutoSizeDialog
    );
    assert_eq!(
        dispatcher_target_for_import("DialogsLib", "AutoSizeDialog"),
        PpcImportDispatcherTarget::AutoSizeDialog
    );
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "AutoSizeDialog"),
        PpcImportDispatcherTarget::AutoSizeDialog
    );
    for (lib, symbol, expected_target) in [
        ("InterfaceLib", "CouldDialog", PpcImportDispatcherTarget::CouldDialog),
        ("AppearanceLib", "CouldDialog", PpcImportDispatcherTarget::CouldDialog),
        ("DialogsLib", "CouldDialog", PpcImportDispatcherTarget::CouldDialog),
        ("CarbonLib", "CouldDialog", PpcImportDispatcherTarget::CouldDialog),
        ("InterfaceLib", "FreeDialog", PpcImportDispatcherTarget::FreeDialog),
        ("AppearanceLib", "FreeDialog", PpcImportDispatcherTarget::FreeDialog),
        ("DialogsLib", "FreeDialog", PpcImportDispatcherTarget::FreeDialog),
        ("CarbonLib", "FreeDialog", PpcImportDispatcherTarget::FreeDialog),
        ("InterfaceLib", "CouldAlert", PpcImportDispatcherTarget::CouldAlert),
        ("AppearanceLib", "CouldAlert", PpcImportDispatcherTarget::CouldAlert),
        ("DialogsLib", "CouldAlert", PpcImportDispatcherTarget::CouldAlert),
        ("CarbonLib", "CouldAlert", PpcImportDispatcherTarget::CouldAlert),
        ("InterfaceLib", "FreeAlert", PpcImportDispatcherTarget::FreeAlert),
        ("AppearanceLib", "FreeAlert", PpcImportDispatcherTarget::FreeAlert),
        ("DialogsLib", "FreeAlert", PpcImportDispatcherTarget::FreeAlert),
        ("CarbonLib", "FreeAlert", PpcImportDispatcherTarget::FreeAlert),
        ("InterfaceLib", "ErrorSound", PpcImportDispatcherTarget::ErrorSound),
        ("AppearanceLib", "ErrorSound", PpcImportDispatcherTarget::ErrorSound),
        ("DialogsLib", "ErrorSound", PpcImportDispatcherTarget::ErrorSound),
        ("CarbonLib", "ErrorSound", PpcImportDispatcherTarget::ErrorSound),
        ("InterfaceLib", "StdFilterProc", PpcImportDispatcherTarget::StdFilterProc),
        ("AppearanceLib", "StdFilterProc", PpcImportDispatcherTarget::StdFilterProc),
        ("DialogsLib", "StdFilterProc", PpcImportDispatcherTarget::StdFilterProc),
        ("CarbonLib", "StdFilterProc", PpcImportDispatcherTarget::StdFilterProc),
        ("InterfaceLib", "GetStdFilterProc", PpcImportDispatcherTarget::GetStdFilterProc),
        ("AppearanceLib", "GetStdFilterProc", PpcImportDispatcherTarget::GetStdFilterProc),
        ("DialogsLib", "GetStdFilterProc", PpcImportDispatcherTarget::GetStdFilterProc),
        ("CarbonLib", "GetStdFilterProc", PpcImportDispatcherTarget::GetStdFilterProc),
        ("InterfaceLib", "InitDialogs", PpcImportDispatcherTarget::InitDialogs),
        ("AppearanceLib", "InitDialogs", PpcImportDispatcherTarget::InitDialogs),
        ("DialogsLib", "InitDialogs", PpcImportDispatcherTarget::InitDialogs),
        ("CarbonLib", "InitDialogs", PpcImportDispatcherTarget::InitDialogs),
        ("InterfaceLib", "GetAlertStage", PpcImportDispatcherTarget::GetAlertStage),
        ("AppearanceLib", "GetAlertStage", PpcImportDispatcherTarget::GetAlertStage),
        ("DialogsLib", "GetAlertStage", PpcImportDispatcherTarget::GetAlertStage),
        ("CarbonLib", "GetAlertStage", PpcImportDispatcherTarget::GetAlertStage),
        ("InterfaceLib", "SetDialogFont", PpcImportDispatcherTarget::SetDialogFont),
        ("AppearanceLib", "SetDialogFont", PpcImportDispatcherTarget::SetDialogFont),
        ("DialogsLib", "SetDialogFont", PpcImportDispatcherTarget::SetDialogFont),
        ("CarbonLib", "SetDialogFont", PpcImportDispatcherTarget::SetDialogFont),
        ("InterfaceLib", "SetDAFont", PpcImportDispatcherTarget::SetDialogFont),
        ("AppearanceLib", "SetDAFont", PpcImportDispatcherTarget::SetDialogFont),
        ("DialogsLib", "SetDAFont", PpcImportDispatcherTarget::SetDialogFont),
        ("CarbonLib", "SetDAFont", PpcImportDispatcherTarget::SetDialogFont),
    ] {
        assert_eq!(
            dispatcher_target_for_import(lib, symbol),
            expected_target,
        );
    }
    for (lib, symbol, expected_target) in [
        ("InterfaceLib", "DrawDialog", PpcImportDispatcherTarget::DrawDialog),
        ("AppearanceLib", "DrawDialog", PpcImportDispatcherTarget::DrawDialog),
        ("DialogsLib", "DrawDialog", PpcImportDispatcherTarget::DrawDialog),
        ("CarbonLib", "DrawDialog", PpcImportDispatcherTarget::DrawDialog),
        ("InterfaceLib", "ModalDialog", PpcImportDispatcherTarget::ModalDialog),
        ("AppearanceLib", "ModalDialog", PpcImportDispatcherTarget::ModalDialog),
        ("DialogsLib", "ModalDialog", PpcImportDispatcherTarget::ModalDialog),
        ("CarbonLib", "ModalDialog", PpcImportDispatcherTarget::ModalDialog),
    ] {
        assert_eq!(
            dispatcher_target_for_import(lib, symbol),
            expected_target,
        );
    }
    for (lib, symbol, expected_target) in [
        ("InterfaceLib", "CloseDialog", PpcImportDispatcherTarget::CloseDialog),
        ("AppearanceLib", "CloseDialog", PpcImportDispatcherTarget::CloseDialog),
        ("DialogsLib", "CloseDialog", PpcImportDispatcherTarget::CloseDialog),
        ("CarbonLib", "CloseDialog", PpcImportDispatcherTarget::CloseDialog),
        ("InterfaceLib", "DisposeDialog", PpcImportDispatcherTarget::DisposeDialog),
        ("AppearanceLib", "DisposeDialog", PpcImportDispatcherTarget::DisposeDialog),
        ("DialogsLib", "DisposeDialog", PpcImportDispatcherTarget::DisposeDialog),
        ("CarbonLib", "DisposeDialog", PpcImportDispatcherTarget::DisposeDialog),
        ("InterfaceLib", "DisposDialog", PpcImportDispatcherTarget::DisposeDialog),
        ("AppearanceLib", "DisposDialog", PpcImportDispatcherTarget::DisposeDialog),
        ("DialogsLib", "DisposDialog", PpcImportDispatcherTarget::DisposeDialog),
        ("CarbonLib", "DisposDialog", PpcImportDispatcherTarget::DisposeDialog),
    ] {
        assert_eq!(
            dispatcher_target_for_import(lib, symbol),
            expected_target,
        );
    }
    for (lib, symbol, expected_target) in [
        ("InterfaceLib", "GetDialogItem", PpcImportDispatcherTarget::GetDialogItem),
        ("AppearanceLib", "GetDialogItem", PpcImportDispatcherTarget::GetDialogItem),
        ("DialogsLib", "GetDialogItem", PpcImportDispatcherTarget::GetDialogItem),
        ("CarbonLib", "GetDialogItem", PpcImportDispatcherTarget::GetDialogItem),
        ("InterfaceLib", "GetDItem", PpcImportDispatcherTarget::GetDialogItem),
        ("AppearanceLib", "GetDItem", PpcImportDispatcherTarget::GetDialogItem),
        ("DialogsLib", "GetDItem", PpcImportDispatcherTarget::GetDialogItem),
        ("CarbonLib", "GetDItem", PpcImportDispatcherTarget::GetDialogItem),
        ("InterfaceLib", "SetDialogItem", PpcImportDispatcherTarget::SetDialogItem),
        ("AppearanceLib", "SetDialogItem", PpcImportDispatcherTarget::SetDialogItem),
        ("DialogsLib", "SetDialogItem", PpcImportDispatcherTarget::SetDialogItem),
        ("CarbonLib", "SetDialogItem", PpcImportDispatcherTarget::SetDialogItem),
        ("InterfaceLib", "SetDItem", PpcImportDispatcherTarget::SetDialogItem),
        ("AppearanceLib", "SetDItem", PpcImportDispatcherTarget::SetDialogItem),
        ("DialogsLib", "SetDItem", PpcImportDispatcherTarget::SetDialogItem),
        ("CarbonLib", "SetDItem", PpcImportDispatcherTarget::SetDialogItem),
        ("InterfaceLib", "GetDialogItemText", PpcImportDispatcherTarget::GetDialogItemText),
        ("AppearanceLib", "GetDialogItemText", PpcImportDispatcherTarget::GetDialogItemText),
        ("DialogsLib", "GetDialogItemText", PpcImportDispatcherTarget::GetDialogItemText),
        ("CarbonLib", "GetDialogItemText", PpcImportDispatcherTarget::GetDialogItemText),
        ("InterfaceLib", "GetIText", PpcImportDispatcherTarget::GetDialogItemText),
        ("AppearanceLib", "GetIText", PpcImportDispatcherTarget::GetDialogItemText),
        ("DialogsLib", "GetIText", PpcImportDispatcherTarget::GetDialogItemText),
        ("CarbonLib", "GetIText", PpcImportDispatcherTarget::GetDialogItemText),
        ("InterfaceLib", "SetDialogItemText", PpcImportDispatcherTarget::SetDialogItemText),
        ("AppearanceLib", "SetDialogItemText", PpcImportDispatcherTarget::SetDialogItemText),
        ("DialogsLib", "SetDialogItemText", PpcImportDispatcherTarget::SetDialogItemText),
        ("CarbonLib", "SetDialogItemText", PpcImportDispatcherTarget::SetDialogItemText),
        ("InterfaceLib", "SetIText", PpcImportDispatcherTarget::SetDialogItemText),
        ("AppearanceLib", "SetIText", PpcImportDispatcherTarget::SetDialogItemText),
        ("DialogsLib", "SetIText", PpcImportDispatcherTarget::SetDialogItemText),
        ("CarbonLib", "SetIText", PpcImportDispatcherTarget::SetDialogItemText),
        ("InterfaceLib", "SelectDialogItemText", PpcImportDispatcherTarget::SelectDialogItemText),
        ("AppearanceLib", "SelectDialogItemText", PpcImportDispatcherTarget::SelectDialogItemText),
        ("DialogsLib", "SelectDialogItemText", PpcImportDispatcherTarget::SelectDialogItemText),
        ("CarbonLib", "SelectDialogItemText", PpcImportDispatcherTarget::SelectDialogItemText),
        ("InterfaceLib", "SelIText", PpcImportDispatcherTarget::SelectDialogItemText),
        ("AppearanceLib", "SelIText", PpcImportDispatcherTarget::SelectDialogItemText),
        ("DialogsLib", "SelIText", PpcImportDispatcherTarget::SelectDialogItemText),
        ("CarbonLib", "SelIText", PpcImportDispatcherTarget::SelectDialogItemText),
    ] {
        assert_eq!(
            dispatcher_target_for_import(lib, symbol),
            expected_target,
        );
    }
    for (lib, symbol, expected_target) in [
        ("InterfaceLib", "SetDialogDefaultItem", PpcImportDispatcherTarget::SetDialogDefaultItem),
        ("AppearanceLib", "SetDialogDefaultItem", PpcImportDispatcherTarget::SetDialogDefaultItem),
        ("DialogsLib", "SetDialogDefaultItem", PpcImportDispatcherTarget::SetDialogDefaultItem),
        ("CarbonLib", "SetDialogDefaultItem", PpcImportDispatcherTarget::SetDialogDefaultItem),
        ("InterfaceLib", "GetDialogDefaultItem", PpcImportDispatcherTarget::GetDialogDefaultItem),
        ("AppearanceLib", "GetDialogDefaultItem", PpcImportDispatcherTarget::GetDialogDefaultItem),
        ("DialogsLib", "GetDialogDefaultItem", PpcImportDispatcherTarget::GetDialogDefaultItem),
        ("CarbonLib", "GetDialogDefaultItem", PpcImportDispatcherTarget::GetDialogDefaultItem),
        ("InterfaceLib", "SetDialogCancelItem", PpcImportDispatcherTarget::SetDialogCancelItem),
        ("AppearanceLib", "SetDialogCancelItem", PpcImportDispatcherTarget::SetDialogCancelItem),
        ("DialogsLib", "SetDialogCancelItem", PpcImportDispatcherTarget::SetDialogCancelItem),
        ("CarbonLib", "SetDialogCancelItem", PpcImportDispatcherTarget::SetDialogCancelItem),
        ("InterfaceLib", "GetDialogCancelItem", PpcImportDispatcherTarget::GetDialogCancelItem),
        ("AppearanceLib", "GetDialogCancelItem", PpcImportDispatcherTarget::GetDialogCancelItem),
        ("DialogsLib", "GetDialogCancelItem", PpcImportDispatcherTarget::GetDialogCancelItem),
        ("CarbonLib", "GetDialogCancelItem", PpcImportDispatcherTarget::GetDialogCancelItem),
        ("InterfaceLib", "SetDialogTracksCursor", PpcImportDispatcherTarget::SetDialogTracksCursor),
        ("AppearanceLib", "SetDialogTracksCursor", PpcImportDispatcherTarget::SetDialogTracksCursor),
        ("DialogsLib", "SetDialogTracksCursor", PpcImportDispatcherTarget::SetDialogTracksCursor),
        ("CarbonLib", "SetDialogTracksCursor", PpcImportDispatcherTarget::SetDialogTracksCursor),
    ] {
        assert_eq!(
            dispatcher_target_for_import(lib, symbol),
            expected_target,
        );
    }
    for (lib, symbol, expected_target) in [
        ("InterfaceLib", "ParamText", PpcImportDispatcherTarget::ParamText),
        ("AppearanceLib", "ParamText", PpcImportDispatcherTarget::ParamText),
        ("DialogsLib", "ParamText", PpcImportDispatcherTarget::ParamText),
        ("CarbonLib", "ParamText", PpcImportDispatcherTarget::ParamText),
        ("InterfaceLib", "paramtext", PpcImportDispatcherTarget::ParamTextCString),
        ("AppearanceLib", "paramtext", PpcImportDispatcherTarget::ParamTextCString),
        ("DialogsLib", "paramtext", PpcImportDispatcherTarget::ParamTextCString),
        ("CarbonLib", "paramtext", PpcImportDispatcherTarget::ParamTextCString),
        ("InterfaceLib", "Alert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Alert)),
        ("AppearanceLib", "Alert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Alert)),
        ("DialogsLib", "Alert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Alert)),
        ("CarbonLib", "Alert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Alert)),
        ("InterfaceLib", "StopAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Stop)),
        ("AppearanceLib", "StopAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Stop)),
        ("DialogsLib", "StopAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Stop)),
        ("CarbonLib", "StopAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Stop)),
        ("InterfaceLib", "NoteAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Note)),
        ("AppearanceLib", "NoteAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Note)),
        ("DialogsLib", "NoteAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Note)),
        ("CarbonLib", "NoteAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Note)),
        ("InterfaceLib", "CautionAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Caution)),
        ("AppearanceLib", "CautionAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Caution)),
        ("DialogsLib", "CautionAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Caution)),
        ("CarbonLib", "CautionAlert", PpcImportDispatcherTarget::AlertReturnDefault(crate::dialog_manager::AlertKind::Caution)),
        ("InterfaceLib", "StandardAlert", PpcImportDispatcherTarget::StandardAlert),
        ("AppearanceLib", "StandardAlert", PpcImportDispatcherTarget::StandardAlert),
        ("DialogsLib", "StandardAlert", PpcImportDispatcherTarget::StandardAlert),
        ("CarbonLib", "StandardAlert", PpcImportDispatcherTarget::StandardAlert),
        (
            "InterfaceLib",
            "ResetAlertStage",
            PpcImportDispatcherTarget::SystemCompatibility(
                PpcSystemCompatibilityOperation::ResetAlertStage,
            ),
        ),
        (
            "AppearanceLib",
            "ResetAlertStage",
            PpcImportDispatcherTarget::SystemCompatibility(
                PpcSystemCompatibilityOperation::ResetAlertStage,
            ),
        ),
        (
            "DialogsLib",
            "ResetAlertStage",
            PpcImportDispatcherTarget::SystemCompatibility(
                PpcSystemCompatibilityOperation::ResetAlertStage,
            ),
        ),
        (
            "CarbonLib",
            "ResetAlertStage",
            PpcImportDispatcherTarget::SystemCompatibility(
                PpcSystemCompatibilityOperation::ResetAlertStage,
            ),
        ),
    ] {
        assert_eq!(
            dispatcher_target_for_import(lib, symbol),
            expected_target,
        );
    }
    for lib in ["InterfaceLib", "AppearanceLib", "DialogsLib", "CarbonLib"] {
        for (symbol, expected_target) in [
            ("LMSetResumeProc", PpcImportDispatcherTarget::LMSetResumeProc),
            ("lmsetresumeproc", PpcImportDispatcherTarget::LMSetResumeProc),
            ("LMGetResumeProc", PpcImportDispatcherTarget::LMGetResumeProc),
            ("lmgetresumeproc", PpcImportDispatcherTarget::LMGetResumeProc),
            ("LMSetACount", PpcImportDispatcherTarget::LMSetACount),
            ("lmsetacount", PpcImportDispatcherTarget::LMSetACount),
            ("LMGetACount", PpcImportDispatcherTarget::LMGetACount),
            ("lmgetacount", PpcImportDispatcherTarget::LMGetACount),
            ("LMSetANumber", PpcImportDispatcherTarget::LMSetANumber),
            ("lmsetanumber", PpcImportDispatcherTarget::LMSetANumber),
            ("LMGetANumber", PpcImportDispatcherTarget::LMGetANumber),
            ("lmgetanumber", PpcImportDispatcherTarget::LMGetANumber),
            ("LMSetDABeeper", PpcImportDispatcherTarget::LMSetDABeeper),
            ("lmsetdabeeper", PpcImportDispatcherTarget::LMSetDABeeper),
            ("LMGetDABeeper", PpcImportDispatcherTarget::LMGetDABeeper),
            ("lmgetdabeeper", PpcImportDispatcherTarget::LMGetDABeeper),
            ("LMGetDAStrings", PpcImportDispatcherTarget::LMGetDAStrings),
            ("lmgetdastrings", PpcImportDispatcherTarget::LMGetDAStrings),
            ("LMSetDlgFont", PpcImportDispatcherTarget::LMSetDlgFont),
            ("lmsetdlgfont", PpcImportDispatcherTarget::LMSetDlgFont),
            ("LMGetDlgFont", PpcImportDispatcherTarget::LMGetDlgFont),
            ("lmgetdlgfont", PpcImportDispatcherTarget::LMGetDlgFont),
            (
                "GetDialogItemAsControl",
                PpcImportDispatcherTarget::GetDialogItemAsControl,
            ),
            (
                "getdialogitemascontrol",
                PpcImportDispatcherTarget::GetDialogItemAsControl,
            ),
        ] {
            assert_eq!(
                dispatcher_target_for_import(lib, symbol),
                expected_target,
                "classification failed for {lib}::{symbol}",
            );
        }
    }
    for (lib, symbol, expected_target) in [
        ("InterfaceLib", "GetDialogPort", PpcImportDispatcherTarget::GetDialogPort),
        ("AppearanceLib", "GetDialogPort", PpcImportDispatcherTarget::GetDialogPort),
        ("DialogsLib", "GetDialogPort", PpcImportDispatcherTarget::GetDialogPort),
        ("CarbonLib", "GetDialogPort", PpcImportDispatcherTarget::GetDialogPort),
        ("InterfaceLib", "GetDialogWindow", PpcImportDispatcherTarget::GetDialogWindow),
        ("AppearanceLib", "GetDialogWindow", PpcImportDispatcherTarget::GetDialogWindow),
        ("DialogsLib", "GetDialogWindow", PpcImportDispatcherTarget::GetDialogWindow),
        ("CarbonLib", "GetDialogWindow", PpcImportDispatcherTarget::GetDialogWindow),
        ("InterfaceLib", "GetDialogFromWindow", PpcImportDispatcherTarget::GetDialogFromWindow),
        ("AppearanceLib", "GetDialogFromWindow", PpcImportDispatcherTarget::GetDialogFromWindow),
        ("DialogsLib", "GetDialogFromWindow", PpcImportDispatcherTarget::GetDialogFromWindow),
        ("CarbonLib", "GetDialogFromWindow", PpcImportDispatcherTarget::GetDialogFromWindow),
        ("InterfaceLib", "SetPortDialogPort", PpcImportDispatcherTarget::SetPortDialogPort),
        ("AppearanceLib", "SetPortDialogPort", PpcImportDispatcherTarget::SetPortDialogPort),
        ("DialogsLib", "SetPortDialogPort", PpcImportDispatcherTarget::SetPortDialogPort),
        ("CarbonLib", "SetPortDialogPort", PpcImportDispatcherTarget::SetPortDialogPort),
        ("InterfaceLib", "DialogCut", PpcImportDispatcherTarget::TECopy { cut: true, dialog: true }),
        ("AppearanceLib", "DialogCut", PpcImportDispatcherTarget::TECopy { cut: true, dialog: true }),
        ("DialogsLib", "DialogCut", PpcImportDispatcherTarget::TECopy { cut: true, dialog: true }),
        ("CarbonLib", "DialogCut", PpcImportDispatcherTarget::TECopy { cut: true, dialog: true }),
        ("InterfaceLib", "DlgCut", PpcImportDispatcherTarget::TECopy { cut: true, dialog: true }),
        ("AppearanceLib", "DlgCut", PpcImportDispatcherTarget::TECopy { cut: true, dialog: true }),
        ("DialogsLib", "DlgCut", PpcImportDispatcherTarget::TECopy { cut: true, dialog: true }),
        ("CarbonLib", "DlgCut", PpcImportDispatcherTarget::TECopy { cut: true, dialog: true }),
        ("InterfaceLib", "DialogCopy", PpcImportDispatcherTarget::TECopy { cut: false, dialog: true }),
        ("AppearanceLib", "DialogCopy", PpcImportDispatcherTarget::TECopy { cut: false, dialog: true }),
        ("DialogsLib", "DialogCopy", PpcImportDispatcherTarget::TECopy { cut: false, dialog: true }),
        ("CarbonLib", "DialogCopy", PpcImportDispatcherTarget::TECopy { cut: false, dialog: true }),
        ("InterfaceLib", "DlgCopy", PpcImportDispatcherTarget::TECopy { cut: false, dialog: true }),
        ("AppearanceLib", "DlgCopy", PpcImportDispatcherTarget::TECopy { cut: false, dialog: true }),
        ("DialogsLib", "DlgCopy", PpcImportDispatcherTarget::TECopy { cut: false, dialog: true }),
        ("CarbonLib", "DlgCopy", PpcImportDispatcherTarget::TECopy { cut: false, dialog: true }),
        ("InterfaceLib", "DialogPaste", PpcImportDispatcherTarget::TEPaste { dialog: true }),
        ("AppearanceLib", "DialogPaste", PpcImportDispatcherTarget::TEPaste { dialog: true }),
        ("DialogsLib", "DialogPaste", PpcImportDispatcherTarget::TEPaste { dialog: true }),
        ("CarbonLib", "DialogPaste", PpcImportDispatcherTarget::TEPaste { dialog: true }),
        ("InterfaceLib", "DlgPaste", PpcImportDispatcherTarget::TEPaste { dialog: true }),
        ("AppearanceLib", "DlgPaste", PpcImportDispatcherTarget::TEPaste { dialog: true }),
        ("DialogsLib", "DlgPaste", PpcImportDispatcherTarget::TEPaste { dialog: true }),
        ("CarbonLib", "DlgPaste", PpcImportDispatcherTarget::TEPaste { dialog: true }),
        ("InterfaceLib", "DialogDelete", PpcImportDispatcherTarget::TEDelete { dialog: true }),
        ("AppearanceLib", "DialogDelete", PpcImportDispatcherTarget::TEDelete { dialog: true }),
        ("DialogsLib", "DialogDelete", PpcImportDispatcherTarget::TEDelete { dialog: true }),
        ("CarbonLib", "DialogDelete", PpcImportDispatcherTarget::TEDelete { dialog: true }),
        ("InterfaceLib", "DlgDelete", PpcImportDispatcherTarget::TEDelete { dialog: true }),
        ("AppearanceLib", "DlgDelete", PpcImportDispatcherTarget::TEDelete { dialog: true }),
        ("DialogsLib", "DlgDelete", PpcImportDispatcherTarget::TEDelete { dialog: true }),
        ("CarbonLib", "DlgDelete", PpcImportDispatcherTarget::TEDelete { dialog: true }),
    ] {
        assert_eq!(
            dispatcher_target_for_import(lib, symbol),
            expected_target,
        );
    }
    for (symbol, operation) in [
        ("AppendDITL", PpcDialogCompatibilityOperation::AppendDitl),
        ("CountDITL", PpcDialogCompatibilityOperation::CountDitl),
        (
            "DialogSelect",
            PpcDialogCompatibilityOperation::DialogSelect,
        ),
        (
            "FindDialogItem",
            PpcDialogCompatibilityOperation::FindDialogItem,
        ),
        (
            "HideDialogItem",
            PpcDialogCompatibilityOperation::HideDialogItem,
        ),
        (
            "IsDialogEvent",
            PpcDialogCompatibilityOperation::IsDialogEvent,
        ),
        ("ShortenDITL", PpcDialogCompatibilityOperation::ShortenDitl),
        (
            "ShowDialogItem",
            PpcDialogCompatibilityOperation::ShowDialogItem,
        ),
        (
            "UpdateDialog",
            PpcDialogCompatibilityOperation::UpdateDialog,
        ),
    ] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::DialogCompatibility(operation),
        );
    }
    for (lib, symbol, operation) in [
        ("InterfaceLib", "AppendDITL", PpcDialogCompatibilityOperation::AppendDitl),
        ("AppearanceLib", "AppendDITL", PpcDialogCompatibilityOperation::AppendDitl),
        ("DialogsLib", "AppendDITL", PpcDialogCompatibilityOperation::AppendDitl),
        ("CarbonLib", "AppendDITL", PpcDialogCompatibilityOperation::AppendDitl),
        ("InterfaceLib", "AppendDitl", PpcDialogCompatibilityOperation::AppendDitl),
        ("AppearanceLib", "AppendDitl", PpcDialogCompatibilityOperation::AppendDitl),
        ("DialogsLib", "AppendDitl", PpcDialogCompatibilityOperation::AppendDitl),
        ("CarbonLib", "AppendDitl", PpcDialogCompatibilityOperation::AppendDitl),
        ("InterfaceLib", "CountDITL", PpcDialogCompatibilityOperation::CountDitl),
        ("AppearanceLib", "CountDITL", PpcDialogCompatibilityOperation::CountDitl),
        ("DialogsLib", "CountDITL", PpcDialogCompatibilityOperation::CountDitl),
        ("CarbonLib", "CountDITL", PpcDialogCompatibilityOperation::CountDitl),
        ("InterfaceLib", "CountDitl", PpcDialogCompatibilityOperation::CountDitl),
        ("AppearanceLib", "CountDitl", PpcDialogCompatibilityOperation::CountDitl),
        ("DialogsLib", "CountDitl", PpcDialogCompatibilityOperation::CountDitl),
        ("CarbonLib", "CountDitl", PpcDialogCompatibilityOperation::CountDitl),
        ("InterfaceLib", "ShortenDITL", PpcDialogCompatibilityOperation::ShortenDitl),
        ("AppearanceLib", "ShortenDITL", PpcDialogCompatibilityOperation::ShortenDitl),
        ("DialogsLib", "ShortenDITL", PpcDialogCompatibilityOperation::ShortenDitl),
        ("CarbonLib", "ShortenDITL", PpcDialogCompatibilityOperation::ShortenDitl),
        ("InterfaceLib", "ShortenDitl", PpcDialogCompatibilityOperation::ShortenDitl),
        ("AppearanceLib", "ShortenDitl", PpcDialogCompatibilityOperation::ShortenDitl),
        ("DialogsLib", "ShortenDitl", PpcDialogCompatibilityOperation::ShortenDitl),
        ("CarbonLib", "ShortenDitl", PpcDialogCompatibilityOperation::ShortenDitl),
        ("InterfaceLib", "FindDialogItem", PpcDialogCompatibilityOperation::FindDialogItem),
        ("AppearanceLib", "FindDialogItem", PpcDialogCompatibilityOperation::FindDialogItem),
        ("DialogsLib", "FindDialogItem", PpcDialogCompatibilityOperation::FindDialogItem),
        ("CarbonLib", "FindDialogItem", PpcDialogCompatibilityOperation::FindDialogItem),
        ("InterfaceLib", "FindDItem", PpcDialogCompatibilityOperation::FindDialogItem),
        ("AppearanceLib", "FindDItem", PpcDialogCompatibilityOperation::FindDialogItem),
        ("DialogsLib", "FindDItem", PpcDialogCompatibilityOperation::FindDialogItem),
        ("CarbonLib", "FindDItem", PpcDialogCompatibilityOperation::FindDialogItem),
        ("InterfaceLib", "HideDialogItem", PpcDialogCompatibilityOperation::HideDialogItem),
        ("AppearanceLib", "HideDialogItem", PpcDialogCompatibilityOperation::HideDialogItem),
        ("DialogsLib", "HideDialogItem", PpcDialogCompatibilityOperation::HideDialogItem),
        ("CarbonLib", "HideDialogItem", PpcDialogCompatibilityOperation::HideDialogItem),
        ("InterfaceLib", "HideDItem", PpcDialogCompatibilityOperation::HideDialogItem),
        ("AppearanceLib", "HideDItem", PpcDialogCompatibilityOperation::HideDialogItem),
        ("DialogsLib", "HideDItem", PpcDialogCompatibilityOperation::HideDialogItem),
        ("CarbonLib", "HideDItem", PpcDialogCompatibilityOperation::HideDialogItem),
        ("InterfaceLib", "ShowDialogItem", PpcDialogCompatibilityOperation::ShowDialogItem),
        ("AppearanceLib", "ShowDialogItem", PpcDialogCompatibilityOperation::ShowDialogItem),
        ("DialogsLib", "ShowDialogItem", PpcDialogCompatibilityOperation::ShowDialogItem),
        ("CarbonLib", "ShowDialogItem", PpcDialogCompatibilityOperation::ShowDialogItem),
        ("InterfaceLib", "ShowDItem", PpcDialogCompatibilityOperation::ShowDialogItem),
        ("AppearanceLib", "ShowDItem", PpcDialogCompatibilityOperation::ShowDialogItem),
        ("DialogsLib", "ShowDItem", PpcDialogCompatibilityOperation::ShowDialogItem),
        ("CarbonLib", "ShowDItem", PpcDialogCompatibilityOperation::ShowDialogItem),
        ("InterfaceLib", "UpdateDialog", PpcDialogCompatibilityOperation::UpdateDialog),
        ("AppearanceLib", "UpdateDialog", PpcDialogCompatibilityOperation::UpdateDialog),
        ("DialogsLib", "UpdateDialog", PpcDialogCompatibilityOperation::UpdateDialog),
        ("CarbonLib", "UpdateDialog", PpcDialogCompatibilityOperation::UpdateDialog),
        ("InterfaceLib", "UpdtDialog", PpcDialogCompatibilityOperation::UpdateDialog),
        ("AppearanceLib", "UpdtDialog", PpcDialogCompatibilityOperation::UpdateDialog),
        ("DialogsLib", "UpdtDialog", PpcDialogCompatibilityOperation::UpdateDialog),
        ("CarbonLib", "UpdtDialog", PpcDialogCompatibilityOperation::UpdateDialog),
        ("InterfaceLib", "DialogSelect", PpcDialogCompatibilityOperation::DialogSelect),
        ("AppearanceLib", "DialogSelect", PpcDialogCompatibilityOperation::DialogSelect),
        ("DialogsLib", "DialogSelect", PpcDialogCompatibilityOperation::DialogSelect),
        ("CarbonLib", "DialogSelect", PpcDialogCompatibilityOperation::DialogSelect),
        ("InterfaceLib", "IsDialogEvent", PpcDialogCompatibilityOperation::IsDialogEvent),
        ("AppearanceLib", "IsDialogEvent", PpcDialogCompatibilityOperation::IsDialogEvent),
        ("DialogsLib", "IsDialogEvent", PpcDialogCompatibilityOperation::IsDialogEvent),
        ("CarbonLib", "IsDialogEvent", PpcDialogCompatibilityOperation::IsDialogEvent),
        ("InterfaceLib", "GetDialogKeyboardFocusItem", PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem),
        ("AppearanceLib", "GetDialogKeyboardFocusItem", PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem),
        ("DialogsLib", "GetDialogKeyboardFocusItem", PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem),
        ("CarbonLib", "GetDialogKeyboardFocusItem", PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem),
        ("InterfaceLib", "getdialogkeyboardfocusitem", PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem),
        ("AppearanceLib", "getdialogkeyboardfocusitem", PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem),
        ("DialogsLib", "getdialogkeyboardfocusitem", PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem),
        ("CarbonLib", "getdialogkeyboardfocusitem", PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem),
        ("InterfaceLib", "SetDialogKeyboardFocusItem", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("AppearanceLib", "SetDialogKeyboardFocusItem", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("DialogsLib", "SetDialogKeyboardFocusItem", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("CarbonLib", "SetDialogKeyboardFocusItem", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("InterfaceLib", "setdialogkeyboardfocusitem", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("AppearanceLib", "setdialogkeyboardfocusitem", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("DialogsLib", "setdialogkeyboardfocusitem", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("CarbonLib", "setdialogkeyboardfocusitem", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("InterfaceLib", "SetDialogKeyboardFocus", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("AppearanceLib", "SetDialogKeyboardFocus", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("DialogsLib", "SetDialogKeyboardFocus", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("CarbonLib", "SetDialogKeyboardFocus", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("InterfaceLib", "setdialogkeyboardfocus", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("AppearanceLib", "setdialogkeyboardfocus", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("DialogsLib", "setdialogkeyboardfocus", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("CarbonLib", "setdialogkeyboardfocus", PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem),
        ("InterfaceLib", "GetDialogTextEditHandle", PpcDialogCompatibilityOperation::GetDialogTextEditHandle),
        ("AppearanceLib", "GetDialogTextEditHandle", PpcDialogCompatibilityOperation::GetDialogTextEditHandle),
        ("DialogsLib", "GetDialogTextEditHandle", PpcDialogCompatibilityOperation::GetDialogTextEditHandle),
        ("CarbonLib", "GetDialogTextEditHandle", PpcDialogCompatibilityOperation::GetDialogTextEditHandle),
        ("InterfaceLib", "getdialogtextedithandle", PpcDialogCompatibilityOperation::GetDialogTextEditHandle),
        ("AppearanceLib", "getdialogtextedithandle", PpcDialogCompatibilityOperation::GetDialogTextEditHandle),
        ("DialogsLib", "getdialogtextedithandle", PpcDialogCompatibilityOperation::GetDialogTextEditHandle),
        ("CarbonLib", "getdialogtextedithandle", PpcDialogCompatibilityOperation::GetDialogTextEditHandle),
        ("InterfaceLib", "GetParamText", PpcDialogCompatibilityOperation::GetParamText),
        ("AppearanceLib", "GetParamText", PpcDialogCompatibilityOperation::GetParamText),
        ("DialogsLib", "GetParamText", PpcDialogCompatibilityOperation::GetParamText),
        ("CarbonLib", "GetParamText", PpcDialogCompatibilityOperation::GetParamText),
        ("InterfaceLib", "getparamtext", PpcDialogCompatibilityOperation::GetParamText),
        ("AppearanceLib", "getparamtext", PpcDialogCompatibilityOperation::GetParamText),
        ("DialogsLib", "getparamtext", PpcDialogCompatibilityOperation::GetParamText),
        ("CarbonLib", "getparamtext", PpcDialogCompatibilityOperation::GetParamText),
        ("InterfaceLib", "SetDialogTimeout", PpcDialogCompatibilityOperation::SetDialogTimeout),
        ("AppearanceLib", "SetDialogTimeout", PpcDialogCompatibilityOperation::SetDialogTimeout),
        ("DialogsLib", "SetDialogTimeout", PpcDialogCompatibilityOperation::SetDialogTimeout),
        ("CarbonLib", "SetDialogTimeout", PpcDialogCompatibilityOperation::SetDialogTimeout),
        ("InterfaceLib", "setdialogtimeout", PpcDialogCompatibilityOperation::SetDialogTimeout),
        ("AppearanceLib", "setdialogtimeout", PpcDialogCompatibilityOperation::SetDialogTimeout),
        ("DialogsLib", "setdialogtimeout", PpcDialogCompatibilityOperation::SetDialogTimeout),
        ("CarbonLib", "setdialogtimeout", PpcDialogCompatibilityOperation::SetDialogTimeout),
        ("InterfaceLib", "GetDialogTimeout", PpcDialogCompatibilityOperation::GetDialogTimeout),
        ("AppearanceLib", "GetDialogTimeout", PpcDialogCompatibilityOperation::GetDialogTimeout),
        ("DialogsLib", "GetDialogTimeout", PpcDialogCompatibilityOperation::GetDialogTimeout),
        ("CarbonLib", "GetDialogTimeout", PpcDialogCompatibilityOperation::GetDialogTimeout),
        ("InterfaceLib", "getdialogtimeout", PpcDialogCompatibilityOperation::GetDialogTimeout),
        ("AppearanceLib", "getdialogtimeout", PpcDialogCompatibilityOperation::GetDialogTimeout),
        ("DialogsLib", "getdialogtimeout", PpcDialogCompatibilityOperation::GetDialogTimeout),
        ("CarbonLib", "getdialogtimeout", PpcDialogCompatibilityOperation::GetDialogTimeout),
        ("InterfaceLib", "CloseStandardSheet", PpcDialogCompatibilityOperation::CloseStandardSheet),
        ("AppearanceLib", "CloseStandardSheet", PpcDialogCompatibilityOperation::CloseStandardSheet),
        ("DialogsLib", "CloseStandardSheet", PpcDialogCompatibilityOperation::CloseStandardSheet),
        ("CarbonLib", "CloseStandardSheet", PpcDialogCompatibilityOperation::CloseStandardSheet),
        ("InterfaceLib", "closestandardsheet", PpcDialogCompatibilityOperation::CloseStandardSheet),
        ("AppearanceLib", "closestandardsheet", PpcDialogCompatibilityOperation::CloseStandardSheet),
        ("DialogsLib", "closestandardsheet", PpcDialogCompatibilityOperation::CloseStandardSheet),
        ("CarbonLib", "closestandardsheet", PpcDialogCompatibilityOperation::CloseStandardSheet),
        ("InterfaceLib", "CreateStandardAlert", PpcDialogCompatibilityOperation::CreateStandardAlert),
        ("AppearanceLib", "CreateStandardAlert", PpcDialogCompatibilityOperation::CreateStandardAlert),
        ("DialogsLib", "CreateStandardAlert", PpcDialogCompatibilityOperation::CreateStandardAlert),
        ("CarbonLib", "CreateStandardAlert", PpcDialogCompatibilityOperation::CreateStandardAlert),
        ("InterfaceLib", "createstandardalert", PpcDialogCompatibilityOperation::CreateStandardAlert),
        ("AppearanceLib", "createstandardalert", PpcDialogCompatibilityOperation::CreateStandardAlert),
        ("DialogsLib", "createstandardalert", PpcDialogCompatibilityOperation::CreateStandardAlert),
        ("CarbonLib", "createstandardalert", PpcDialogCompatibilityOperation::CreateStandardAlert),
        ("InterfaceLib", "CreateStandardSheet", PpcDialogCompatibilityOperation::CreateStandardSheet),
        ("AppearanceLib", "CreateStandardSheet", PpcDialogCompatibilityOperation::CreateStandardSheet),
        ("DialogsLib", "CreateStandardSheet", PpcDialogCompatibilityOperation::CreateStandardSheet),
        ("CarbonLib", "CreateStandardSheet", PpcDialogCompatibilityOperation::CreateStandardSheet),
        ("InterfaceLib", "createstandardsheet", PpcDialogCompatibilityOperation::CreateStandardSheet),
        ("AppearanceLib", "createstandardsheet", PpcDialogCompatibilityOperation::CreateStandardSheet),
        ("DialogsLib", "createstandardsheet", PpcDialogCompatibilityOperation::CreateStandardSheet),
        ("CarbonLib", "createstandardsheet", PpcDialogCompatibilityOperation::CreateStandardSheet),
        ("InterfaceLib", "FlashDialogControl", PpcDialogCompatibilityOperation::FlashDialogControl),
        ("AppearanceLib", "FlashDialogControl", PpcDialogCompatibilityOperation::FlashDialogControl),
        ("DialogsLib", "FlashDialogControl", PpcDialogCompatibilityOperation::FlashDialogControl),
        ("CarbonLib", "FlashDialogControl", PpcDialogCompatibilityOperation::FlashDialogControl),
        ("InterfaceLib", "flashdialogcontrol", PpcDialogCompatibilityOperation::FlashDialogControl),
        ("AppearanceLib", "flashdialogcontrol", PpcDialogCompatibilityOperation::FlashDialogControl),
        ("DialogsLib", "flashdialogcontrol", PpcDialogCompatibilityOperation::FlashDialogControl),
        ("CarbonLib", "flashdialogcontrol", PpcDialogCompatibilityOperation::FlashDialogControl),
        ("InterfaceLib", "GetDialogItemInit", PpcDialogCompatibilityOperation::GetDialogItemInit),
        ("AppearanceLib", "GetDialogItemInit", PpcDialogCompatibilityOperation::GetDialogItemInit),
        ("DialogsLib", "GetDialogItemInit", PpcDialogCompatibilityOperation::GetDialogItemInit),
        ("CarbonLib", "GetDialogItemInit", PpcDialogCompatibilityOperation::GetDialogItemInit),
        ("InterfaceLib", "getdialogiteminit", PpcDialogCompatibilityOperation::GetDialogItemInit),
        ("AppearanceLib", "getdialogiteminit", PpcDialogCompatibilityOperation::GetDialogItemInit),
        ("DialogsLib", "getdialogiteminit", PpcDialogCompatibilityOperation::GetDialogItemInit),
        ("CarbonLib", "getdialogiteminit", PpcDialogCompatibilityOperation::GetDialogItemInit),
        ("InterfaceLib", "GetModalDialogEventMask", PpcDialogCompatibilityOperation::GetModalDialogEventMask),
        ("AppearanceLib", "GetModalDialogEventMask", PpcDialogCompatibilityOperation::GetModalDialogEventMask),
        ("DialogsLib", "GetModalDialogEventMask", PpcDialogCompatibilityOperation::GetModalDialogEventMask),
        ("CarbonLib", "GetModalDialogEventMask", PpcDialogCompatibilityOperation::GetModalDialogEventMask),
        ("InterfaceLib", "getmodaldialogeventmask", PpcDialogCompatibilityOperation::GetModalDialogEventMask),
        ("AppearanceLib", "getmodaldialogeventmask", PpcDialogCompatibilityOperation::GetModalDialogEventMask),
        ("DialogsLib", "getmodaldialogeventmask", PpcDialogCompatibilityOperation::GetModalDialogEventMask),
        ("CarbonLib", "getmodaldialogeventmask", PpcDialogCompatibilityOperation::GetModalDialogEventMask),
        ("InterfaceLib", "GetStandardAlertDefaultParams", PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams),
        ("AppearanceLib", "GetStandardAlertDefaultParams", PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams),
        ("DialogsLib", "GetStandardAlertDefaultParams", PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams),
        ("CarbonLib", "GetStandardAlertDefaultParams", PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams),
        ("InterfaceLib", "getstandardalertdefaultparams", PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams),
        ("AppearanceLib", "getstandardalertdefaultparams", PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams),
        ("DialogsLib", "getstandardalertdefaultparams", PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams),
        ("CarbonLib", "getstandardalertdefaultparams", PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams),
        ("InterfaceLib", "RunStandardAlert", PpcDialogCompatibilityOperation::RunStandardAlert),
        ("AppearanceLib", "RunStandardAlert", PpcDialogCompatibilityOperation::RunStandardAlert),
        ("DialogsLib", "RunStandardAlert", PpcDialogCompatibilityOperation::RunStandardAlert),
        ("CarbonLib", "RunStandardAlert", PpcDialogCompatibilityOperation::RunStandardAlert),
        ("InterfaceLib", "runstandardalert", PpcDialogCompatibilityOperation::RunStandardAlert),
        ("AppearanceLib", "runstandardalert", PpcDialogCompatibilityOperation::RunStandardAlert),
        ("DialogsLib", "runstandardalert", PpcDialogCompatibilityOperation::RunStandardAlert),
        ("CarbonLib", "runstandardalert", PpcDialogCompatibilityOperation::RunStandardAlert),
        ("InterfaceLib", "SetDialogFilter", PpcDialogCompatibilityOperation::SetDialogFilter),
        ("AppearanceLib", "SetDialogFilter", PpcDialogCompatibilityOperation::SetDialogFilter),
        ("DialogsLib", "SetDialogFilter", PpcDialogCompatibilityOperation::SetDialogFilter),
        ("CarbonLib", "SetDialogFilter", PpcDialogCompatibilityOperation::SetDialogFilter),
        ("InterfaceLib", "setdialogfilter", PpcDialogCompatibilityOperation::SetDialogFilter),
        ("AppearanceLib", "setdialogfilter", PpcDialogCompatibilityOperation::SetDialogFilter),
        ("DialogsLib", "setdialogfilter", PpcDialogCompatibilityOperation::SetDialogFilter),
        ("CarbonLib", "setdialogfilter", PpcDialogCompatibilityOperation::SetDialogFilter),
        ("InterfaceLib", "SetModalDialogEventMask", PpcDialogCompatibilityOperation::SetModalDialogEventMask),
        ("AppearanceLib", "SetModalDialogEventMask", PpcDialogCompatibilityOperation::SetModalDialogEventMask),
        ("DialogsLib", "SetModalDialogEventMask", PpcDialogCompatibilityOperation::SetModalDialogEventMask),
        ("CarbonLib", "SetModalDialogEventMask", PpcDialogCompatibilityOperation::SetModalDialogEventMask),
        ("InterfaceLib", "setmodaldialogeventmask", PpcDialogCompatibilityOperation::SetModalDialogEventMask),
        ("AppearanceLib", "setmodaldialogeventmask", PpcDialogCompatibilityOperation::SetModalDialogEventMask),
        ("DialogsLib", "setmodaldialogeventmask", PpcDialogCompatibilityOperation::SetModalDialogEventMask),
        ("CarbonLib", "setmodaldialogeventmask", PpcDialogCompatibilityOperation::SetModalDialogEventMask),
        ("InterfaceLib", "AutoPositionDialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("AppearanceLib", "AutoPositionDialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("DialogsLib", "AutoPositionDialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("CarbonLib", "AutoPositionDialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("InterfaceLib", "autopositiondialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("AppearanceLib", "autopositiondialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("DialogsLib", "autopositiondialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("CarbonLib", "autopositiondialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("InterfaceLib", "PositionDialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("AppearanceLib", "PositionDialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("DialogsLib", "PositionDialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("CarbonLib", "PositionDialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("InterfaceLib", "positiondialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("AppearanceLib", "positiondialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("DialogsLib", "positiondialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("CarbonLib", "positiondialog", PpcDialogCompatibilityOperation::AutoPositionDialog),
        ("InterfaceLib", "GetDialogTracksCursor", PpcDialogCompatibilityOperation::GetDialogTracksCursor),
        ("AppearanceLib", "GetDialogTracksCursor", PpcDialogCompatibilityOperation::GetDialogTracksCursor),
        ("DialogsLib", "GetDialogTracksCursor", PpcDialogCompatibilityOperation::GetDialogTracksCursor),
        ("CarbonLib", "GetDialogTracksCursor", PpcDialogCompatibilityOperation::GetDialogTracksCursor),
        ("InterfaceLib", "getdialogtrackscursor", PpcDialogCompatibilityOperation::GetDialogTracksCursor),
        ("AppearanceLib", "getdialogtrackscursor", PpcDialogCompatibilityOperation::GetDialogTracksCursor),
        ("DialogsLib", "getdialogtrackscursor", PpcDialogCompatibilityOperation::GetDialogTracksCursor),
        ("CarbonLib", "getdialogtrackscursor", PpcDialogCompatibilityOperation::GetDialogTracksCursor),
        ("InterfaceLib", "IsDialogTracksCursor", PpcDialogCompatibilityOperation::IsDialogTracksCursor),
        ("AppearanceLib", "IsDialogTracksCursor", PpcDialogCompatibilityOperation::IsDialogTracksCursor),
        ("DialogsLib", "IsDialogTracksCursor", PpcDialogCompatibilityOperation::IsDialogTracksCursor),
        ("CarbonLib", "IsDialogTracksCursor", PpcDialogCompatibilityOperation::IsDialogTracksCursor),
        ("InterfaceLib", "isdialogtrackscursor", PpcDialogCompatibilityOperation::IsDialogTracksCursor),
        ("AppearanceLib", "isdialogtrackscursor", PpcDialogCompatibilityOperation::IsDialogTracksCursor),
        ("DialogsLib", "isdialogtrackscursor", PpcDialogCompatibilityOperation::IsDialogTracksCursor),
        ("CarbonLib", "isdialogtrackscursor", PpcDialogCompatibilityOperation::IsDialogTracksCursor),
        ("InterfaceLib", "GetDialogFilter", PpcDialogCompatibilityOperation::GetDialogFilter),
        ("AppearanceLib", "GetDialogFilter", PpcDialogCompatibilityOperation::GetDialogFilter),
        ("DialogsLib", "GetDialogFilter", PpcDialogCompatibilityOperation::GetDialogFilter),
        ("CarbonLib", "GetDialogFilter", PpcDialogCompatibilityOperation::GetDialogFilter),
        ("InterfaceLib", "getdialogfilter", PpcDialogCompatibilityOperation::GetDialogFilter),
        ("AppearanceLib", "getdialogfilter", PpcDialogCompatibilityOperation::GetDialogFilter),
        ("DialogsLib", "getdialogfilter", PpcDialogCompatibilityOperation::GetDialogFilter),
        ("CarbonLib", "getdialogfilter", PpcDialogCompatibilityOperation::GetDialogFilter),
        ("InterfaceLib", "ShowSheetWindow", PpcDialogCompatibilityOperation::ShowSheetWindow),
        ("AppearanceLib", "ShowSheetWindow", PpcDialogCompatibilityOperation::ShowSheetWindow),
        ("DialogsLib", "ShowSheetWindow", PpcDialogCompatibilityOperation::ShowSheetWindow),
        ("CarbonLib", "ShowSheetWindow", PpcDialogCompatibilityOperation::ShowSheetWindow),
        ("InterfaceLib", "showsheetwindow", PpcDialogCompatibilityOperation::ShowSheetWindow),
        ("AppearanceLib", "showsheetwindow", PpcDialogCompatibilityOperation::ShowSheetWindow),
        ("DialogsLib", "showsheetwindow", PpcDialogCompatibilityOperation::ShowSheetWindow),
        ("CarbonLib", "showsheetwindow", PpcDialogCompatibilityOperation::ShowSheetWindow),
        ("InterfaceLib", "HideSheetWindow", PpcDialogCompatibilityOperation::HideSheetWindow),
        ("AppearanceLib", "HideSheetWindow", PpcDialogCompatibilityOperation::HideSheetWindow),
        ("DialogsLib", "HideSheetWindow", PpcDialogCompatibilityOperation::HideSheetWindow),
        ("CarbonLib", "HideSheetWindow", PpcDialogCompatibilityOperation::HideSheetWindow),
        ("InterfaceLib", "hidesheetwindow", PpcDialogCompatibilityOperation::HideSheetWindow),
        ("AppearanceLib", "hidesheetwindow", PpcDialogCompatibilityOperation::HideSheetWindow),
        ("DialogsLib", "hidesheetwindow", PpcDialogCompatibilityOperation::HideSheetWindow),
        ("CarbonLib", "hidesheetwindow", PpcDialogCompatibilityOperation::HideSheetWindow),
        ("InterfaceLib", "GetSheetWindowParent", PpcDialogCompatibilityOperation::GetSheetWindowParent),
        ("AppearanceLib", "GetSheetWindowParent", PpcDialogCompatibilityOperation::GetSheetWindowParent),
        ("DialogsLib", "GetSheetWindowParent", PpcDialogCompatibilityOperation::GetSheetWindowParent),
        ("CarbonLib", "GetSheetWindowParent", PpcDialogCompatibilityOperation::GetSheetWindowParent),
        ("InterfaceLib", "getsheetwindowparent", PpcDialogCompatibilityOperation::GetSheetWindowParent),
        ("AppearanceLib", "getsheetwindowparent", PpcDialogCompatibilityOperation::GetSheetWindowParent),
        ("DialogsLib", "getsheetwindowparent", PpcDialogCompatibilityOperation::GetSheetWindowParent),
        ("CarbonLib", "getsheetwindowparent", PpcDialogCompatibilityOperation::GetSheetWindowParent),
        ("InterfaceLib", "InsertDialogItem", PpcDialogCompatibilityOperation::InsertDialogItem),
        ("AppearanceLib", "InsertDialogItem", PpcDialogCompatibilityOperation::InsertDialogItem),
        ("DialogsLib", "InsertDialogItem", PpcDialogCompatibilityOperation::InsertDialogItem),
        ("CarbonLib", "InsertDialogItem", PpcDialogCompatibilityOperation::InsertDialogItem),
        ("InterfaceLib", "insertdialogitem", PpcDialogCompatibilityOperation::InsertDialogItem),
        ("AppearanceLib", "insertdialogitem", PpcDialogCompatibilityOperation::InsertDialogItem),
        ("DialogsLib", "insertdialogitem", PpcDialogCompatibilityOperation::InsertDialogItem),
        ("CarbonLib", "insertdialogitem", PpcDialogCompatibilityOperation::InsertDialogItem),
        ("InterfaceLib", "RemoveDialogItems", PpcDialogCompatibilityOperation::RemoveDialogItems),
        ("AppearanceLib", "RemoveDialogItems", PpcDialogCompatibilityOperation::RemoveDialogItems),
        ("DialogsLib", "RemoveDialogItems", PpcDialogCompatibilityOperation::RemoveDialogItems),
        ("CarbonLib", "RemoveDialogItems", PpcDialogCompatibilityOperation::RemoveDialogItems),
        ("InterfaceLib", "removedialogitems", PpcDialogCompatibilityOperation::RemoveDialogItems),
        ("AppearanceLib", "removedialogitems", PpcDialogCompatibilityOperation::RemoveDialogItems),
        ("DialogsLib", "removedialogitems", PpcDialogCompatibilityOperation::RemoveDialogItems),
        ("CarbonLib", "removedialogitems", PpcDialogCompatibilityOperation::RemoveDialogItems),
    ] {
        assert_eq!(
            dispatcher_target_for_import(lib, symbol),
            PpcImportDispatcherTarget::DialogCompatibility(operation),
        );
    }
}

#[test]
fn get_std_filter_proc_returns_a_guest_callable_standard_filter() {
    let pef = synthetic_pef_with_import(b"GetStdFilterProc");
    let mut loaded = load_pef_application(&pef).unwrap();
    let output = PPC_DATA_BASE + 0x5000;
    loaded.memory.add_region(output, vec![0; 4]);
    loaded.cpu.gpr[3] = output;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(output), Some(PPC_STD_FILTER_TVECTOR));
    let callback_pc = PPC_IMPORT_TRAP_BASE + PPC_STD_FILTER_IMPORT_INDEX * 4;
    assert_eq!(loaded.memory.read_u32_be(PPC_STD_FILTER_TVECTOR), Some(callback_pc));
    assert_eq!(loaded.memory.read_u32_be(PPC_STD_FILTER_TVECTOR + 4), Some(0));

    loaded.cpu.pc = callback_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0xdead_beef;
    let callback = loaded.run_with_hle_imports(64);
    assert_eq!(callback.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);

    let dialog = PPC_DATA_BASE + 0x5100;
    let event = PPC_DATA_BASE + 0x5300;
    let item_hit = PPC_DATA_BASE + 0x5400;
    loaded.memory.add_region(dialog, vec![0; PPC_DIALOG_RECORD_SIZE as usize]);
    loaded.memory.add_region(event, vec![0; 16]);
    loaded.memory.add_region(item_hit, vec![0; 2]);
    loaded
        .memory
        .write_u16_be(dialog + PPC_DIALOG_DEFAULT_ITEM_OFFSET, 2)
        .unwrap();
    loaded.memory.write_u16_be(event, 3).unwrap();
    loaded.memory.write_u32_be(event + 2, b'\r' as u32).unwrap();
    loaded.cpu.pc = callback_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = event;
    loaded.cpu.gpr[5] = item_hit;
    let callback = loaded.run_with_hle_imports(64);
    assert_eq!(callback.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u16_be(item_hit), Some(2));
}

#[test]
fn get_std_filter_proc_rejects_unwritable_output() {
    let pef = synthetic_pef_with_import(b"GetStdFilterProc");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn std_filter_proc_dispatches_with_canonical_evaluation() {
    let pef = synthetic_pef_with_import(b"StdFilterProc");
    let mut loaded = load_pef_application(&pef).unwrap();
    let dialog = PPC_DATA_BASE + 0x5100;
    let event = PPC_DATA_BASE + 0x5300;
    let item_hit = PPC_DATA_BASE + 0x5400;
    loaded.memory.add_region(dialog, vec![0; PPC_DIALOG_RECORD_SIZE as usize]);
    loaded.memory.add_region(event, vec![0; 16]);
    loaded.memory.add_region(item_hit, vec![0; 2]);

    let app_code_pc = loaded.cpu.pc;

    // 1. NIL parameters reject
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = event;
    loaded.cpu.gpr[5] = item_hit;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);

    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = item_hit;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);

    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = event;
    loaded.cpu.gpr[5] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 2. Return key with no default item (default_item == 0) returns FALSE (0)
    loaded.memory.write_u16_be(dialog + PPC_DIALOG_DEFAULT_ITEM_OFFSET, 0).unwrap();
    loaded.memory.write_u16_be(event, 3).unwrap(); // keyDown
    loaded.memory.write_u32_be(event + 2, b'\r' as u32).unwrap();
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = event;
    loaded.cpu.gpr[5] = item_hit;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 3. Return key with default item (e.g. 2) returns TRUE (1) and sets itemHit
    loaded.memory.write_u16_be(dialog + PPC_DIALOG_DEFAULT_ITEM_OFFSET, 2).unwrap();
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = event;
    loaded.cpu.gpr[5] = item_hit;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u16_be(item_hit), Some(2));

    // 4. Other key (e.g. Escape) returns FALSE (0)
    loaded.memory.write_u32_be(event + 2, 0x1B).unwrap();
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = event;
    loaded.cpu.gpr[5] = item_hit;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn find_dialog_item_falls_through_group_boxes_to_enclosed_controls() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&200i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&300i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let item = |rect: [i16; 4], item_type: u8, data: &[u8]| {
        let mut bytes = vec![0; 4];
        for value in rect {
            bytes.extend_from_slice(&value.to_be_bytes());
        }
        bytes.push(item_type);
        bytes.push(data.len() as u8);
        bytes.extend_from_slice(data);
        if !bytes.len().is_multiple_of(2) {
            bytes.push(0);
        }
        bytes
    };
    // Item 1: a kControlGroupBoxTextTitleProc group box around item 2.
    let mut ditl = 1i16.to_be_bytes().to_vec();
    ditl.extend(item([10, 10, 150, 250], PPC_DIALOG_ITEM_RESOURCE_CONTROL, &200i16.to_be_bytes()));
    ditl.extend(item([40, 30, 60, 110], PPC_DIALOG_ITEM_BUTTON, b"OK"));
    let mut cntl = vec![0; 23];
    for (index, value) in [10i16, 10, 150, 250].into_iter().enumerate() {
        cntl[index * 2..index * 2 + 2].copy_from_slice(&value.to_be_bytes());
    }
    cntl[10] = 1;
    cntl[16..18].copy_from_slice(&160i16.to_be_bytes());
    for (res_type, res_id, data) in [(*b"DLOG", 128, dlog), (*b"DITL", 128, ditl), (*b"CNTL", 200, cntl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: current_resource_refnum,
            path: String::new(),
            res_type: u32::from_be_bytes(res_type),
            res_id,
            name: Vec::new(),
            data: data.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
    }
    loaded.cpu.gpr[3] = 128;
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);

    loaded.imports[0].dispatcher_target =
        dispatcher_target_for_import("InterfaceLib", "FindDialogItem");
    for (point, expected) in [
        // Inside the button: the enclosing group box does not swallow it.
        ((50u32 << 16) | 70, 1),
        // Inside the group box but over no control: nothing is hit.
        ((120u32 << 16) | 200, u32::MAX),
    ] {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = dialog;
        loaded.cpu.gpr[4] = point;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.cpu.gpr[3], expected, "point {point:08X}");
    }
}

#[test]
fn set_dialog_cancel_item_dispatches_with_canonical_evaluation() {
    let pef = synthetic_pef_with_import(b"SetDialogCancelItem");
    let mut loaded = load_pef_application(&pef).unwrap();
    let dialog = PPC_DATA_BASE + 0x5100;
    loaded.memory.add_region(dialog, vec![0; PPC_DIALOG_RECORD_SIZE as usize]);

    let app_code_pc = loaded.cpu.pc;

    // 1. NIL dialog rejects with paramErr
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 2;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    // 2. Valid dialog writes cancel item to DIALOG_CANCEL_ITEM_OFFSET
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 2;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + crate::dialog_manager::DIALOG_CANCEL_ITEM_OFFSET),
        Some(2)
    );

    // 3. Test canonical evaluation against items
    let dummy_items: [(u8, &[u8]); 2] = [
        (crate::dialog_manager::DIALOG_ITEM_BUTTON, b"OK"),
        (crate::dialog_manager::DIALOG_ITEM_BUTTON, b"Cancel"),
    ];
    let eval = crate::dialog_manager::evaluate_dialog_cancel_item(
        loaded
            .memory
            .read_u16_be(dialog + crate::dialog_manager::DIALOG_CANCEL_ITEM_OFFSET)
            .map(|item| item as i16),
        dummy_items.iter().copied(),
    );
    assert_eq!(eval.item_no(), Some(2));
    assert_eq!(eval.to_u16(), Some(2));
    assert!(eval.has_item());
    assert!(eval.matches_item(2));
}

#[test]
fn reset_alert_stage_resets_acount_to_initial_stage() {
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"ResetAlertStage");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded
        .memory
        .write_u16_be(crate::memory::globals::addr::ALERT_STAGE, 2)
        .unwrap();
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(crate::memory::globals::addr::ALERT_STAGE),
        Some(crate::dialog_manager::INITIAL_ALERT_STAGE)
    );
}

#[test]
fn init_dialogs_initializes_dialog_globals_in_memory() {
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"InitDialogs");
    let mut loaded = load_pef_application(&pef).unwrap();
    use crate::memory::globals::addr;
    loaded.memory.write_u32_be(addr::RESUME_PROC, 0xDEAD_BEEF).unwrap();
    loaded.memory.write_u32_be(addr::DA_BEEPER, 0x00AA_BBCC).unwrap();
    loaded.memory.write_u16_be(addr::ALERT_STAGE, 3).unwrap();
    loaded.memory.write_u16_be(addr::DLG_FONT, 5).unwrap();
    for i in 0..4u32 {
        loaded.memory.write_u32_be(addr::DA_STRINGS + i * 4, 0x00D0_0000 | i).unwrap();
    }
    loaded.param_text.set_slot(0, b"InitialParamText".to_vec());
    loaded.cpu.gpr[3] = 0x1234_5678;

    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u32_be(addr::RESUME_PROC),
        Some(0x1234_5678)
    );
    assert_eq!(loaded.memory.read_u32_be(addr::DA_BEEPER), Some(0));
    assert_eq!(
        loaded.memory.read_u16_be(addr::ALERT_STAGE),
        Some(crate::dialog_manager::INITIAL_ALERT_STAGE)
    );
    assert_eq!(
        loaded.memory.read_u16_be(addr::DLG_FONT),
        Some(0)
    );
    for i in 0..4u32 {
        assert_eq!(loaded.memory.read_u32_be(addr::DA_STRINGS + i * 4), Some(0));
    }
    assert!(loaded.param_text.is_empty());
}

#[test]
fn alert_stage_progression_suppression_and_anumber_recording() {
    let pef = synthetic_pef_with_import(b"Alert");
    let mut loaded = load_pef_application(&pef).unwrap();
    let alert_id = 140i16;
    // Template with 4 stages:
    // Stage 0 (nibble 0): 0x4 -> box_drawn = true, default_item = 1
    // Stage 1 (nibble 1): 0xC -> box_drawn = true, default_item = 2
    // Stage 2 (nibble 2): 0x0 -> box_drawn = false (suppressed!)
    // Stage 3 (nibble 3): 0x4 -> box_drawn = true, default_item = 1
    // Word: (4 << 12) | (0 << 8) | (12 << 4) | 4 = 0x40C4
    let stages_word = 0x40C4u16;
    let mut alert = vec![0; 14];
    for (offset, value) in [(0, 130i16), (2, 150), (4, 260), (6, 450)] {
        alert[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    alert[8..10].copy_from_slice(&alert_id.to_be_bytes());
    alert[10..12].copy_from_slice(&stages_word.to_be_bytes());

    let mut ditl = vec![0; 38];
    ditl[0..2].copy_from_slice(&1i16.to_be_bytes());
    for (offset, value) in [(6, 20i16), (8, 20), (10, 70), (12, 280)] {
        ditl[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    ditl[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"OK");
    for (offset, value) in [(22, 90i16), (24, 210), (26, 110), (28, 280)] {
        ditl[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    ditl[30] = PPC_DIALOG_ITEM_BUTTON;
    ditl[31] = 6;
    ditl[32..38].copy_from_slice(b"Cancel");

    for (res_type, data) in [(*b"ALRT", alert), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: current_resource_refnum,
            path: String::new(),
            res_type: u32::from_be_bytes(res_type),
            res_id: alert_id,
            name: Vec::new(),
            data: data.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
    }

    use crate::memory::globals::addr;
    let app_code_pc = loaded.cpu.pc;

    // 1. Stage 2 in stages_word is nibble 0x0: suppressed!
    loaded.memory.write_u16_be(addr::ALERT_STAGE, 2).unwrap();
    loaded.memory.write_u16_be(addr::ANUMBER, 0xCAFE).unwrap();
    loaded.cpu.gpr[3] = alert_id as u16 as u32;
    loaded.cpu.gpr[4] = 0;

    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.cpu.gpr[3],
        ppc_i16_result(crate::dialog_manager::ALERT_SUPPRESSED_RESULT)
    );
    assert_eq!(
        loaded.memory.read_u16_be(addr::ALERT_STAGE),
        Some(3),
        "suppressed alert advances ALERT_STAGE to 3"
    );
    assert_eq!(
        loaded.memory.read_u16_be(addr::ANUMBER),
        Some(alert_id as u16),
        "suppressed alert records ANUMBER"
    );

    // 2. Stage 3 in stages_word is nibble 0x4: drawn! Next stage stays clamped at 3.
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = alert_id as u16 as u32;
    loaded.cpu.gpr[4] = 0;
    let probe = loaded.run_with_hle_imports(128);
    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(
        loaded.memory.read_u16_be(addr::ALERT_STAGE),
        Some(3),
        "clamped alert stage stays at 3"
    );
    assert_eq!(
        loaded.memory.read_u16_be(addr::ANUMBER),
        Some(alert_id as u16)
    );
    let dialog = *loaded.current_gworld;
    assert!(ppc_window_is_visible(&mut loaded.memory, dialog));
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + crate::dialog_manager::DIALOG_TX_FONT_OFFSET),
        Some(0)
    );
}

#[test]
fn dialog_and_alert_creation_initializes_tx_font_from_dlg_font() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    use crate::memory::globals::addr;
    loaded.memory.write_u16_be(addr::DLG_FONT, 4).unwrap(); // Monaco font (4)

    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
    dlog[10] = 1;
    dlog[12] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    dlog[20] = 1;
    dlog[21] = b'T';
    let mut ditl = vec![0; 22];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&26i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&190i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 4;
    ditl[16..20].copy_from_slice(b"Font");
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;

    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + crate::dialog_manager::DIALOG_TX_FONT_OFFSET),
        Some(4),
        "GetNewDialog must initialize txFont from low-memory DlgFont ($0AFA)"
    );
}

#[test]
fn error_sound_dispatches_with_canonical_evaluation() {
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"ErrorSound");
    let mut loaded = load_pef_application(&pef).unwrap();
    use crate::memory::globals::addr;

    let app_code_pc = loaded.cpu.pc;
    loaded
        .memory
        .write_u32_be(addr::DA_BEEPER, 0xDEAD_BEEF)
        .unwrap();

    // 1. ErrorSound with custom procedure pointer
    loaded.cpu.gpr[3] = 0x00AB_CDEF;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u32_be(addr::DA_BEEPER),
        Some(0x00AB_CDEF)
    );

    // 2. ErrorSound with NIL (silence)
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(addr::DA_BEEPER), Some(0));
}

#[test]
fn lm_dabeeper_accessors_manage_da_beeper_global() {
    use crate::memory::globals::addr;

    // LMSetDABeeper
    let pef_set = synthetic_pef_with_library_import(b"InterfaceLib", b"LMSetDABeeper");
    let mut loaded_set = load_pef_application(&pef_set).unwrap();
    loaded_set.cpu.gpr[3] = 0x0012_3456;
    let probe = loaded_set.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded_set.memory.read_u32_be(addr::DA_BEEPER),
        Some(0x0012_3456)
    );

    // LMGetDABeeper
    let pef_get = synthetic_pef_with_library_import(b"InterfaceLib", b"LMGetDABeeper");
    let mut loaded_get = load_pef_application(&pef_get).unwrap();
    loaded_get
        .memory
        .write_u32_be(addr::DA_BEEPER, 0x0012_3456)
        .unwrap();
    let probe = loaded_get.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_get.cpu.gpr[3], 0x0012_3456);
}

#[test]
fn lm_acount_and_anumber_accessors_manage_dialog_globals() {
    use crate::memory::globals::addr;

    // LMSetACount and LMGetACount
    let pef_set_acount = synthetic_pef_with_library_import(b"InterfaceLib", b"LMSetACount");
    let mut loaded_set_acount = load_pef_application(&pef_set_acount).unwrap();
    loaded_set_acount.cpu.gpr[3] = 2;
    let probe = loaded_set_acount.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded_set_acount.memory.read_u16_be(addr::ALERT_STAGE),
        Some(2)
    );

    let pef_get_acount = synthetic_pef_with_library_import(b"InterfaceLib", b"LMGetACount");
    let mut loaded_get_acount = load_pef_application(&pef_get_acount).unwrap();
    loaded_get_acount
        .memory
        .write_u16_be(addr::ALERT_STAGE, 3)
        .unwrap();
    let probe = loaded_get_acount.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_get_acount.cpu.gpr[3], 3);

    // LMSetANumber and LMGetANumber
    let pef_set_anumber = synthetic_pef_with_library_import(b"InterfaceLib", b"LMSetANumber");
    let mut loaded_set_anumber = load_pef_application(&pef_set_anumber).unwrap();
    loaded_set_anumber.cpu.gpr[3] = 128;
    let probe = loaded_set_anumber.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded_set_anumber.memory.read_u16_be(addr::ANUMBER),
        Some(128)
    );

    let pef_get_anumber = synthetic_pef_with_library_import(b"InterfaceLib", b"LMGetANumber");
    let mut loaded_get_anumber = load_pef_application(&pef_get_anumber).unwrap();
    loaded_get_anumber
        .memory
        .write_u16_be(addr::ANUMBER, 256)
        .unwrap();
    let probe = loaded_get_anumber.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_get_anumber.cpu.gpr[3], 256);

    let mut loaded_get_anumber_neg = load_pef_application(&pef_get_anumber).unwrap();
    loaded_get_anumber_neg
        .memory
        .write_u16_be(addr::ANUMBER, 0xFF80)
        .unwrap();
    let probe = loaded_get_anumber_neg.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_get_anumber_neg.cpu.gpr[3], ppc_i16_result(-128));
}

#[test]
fn lm_dlgfont_accessors_manage_dlg_font_global() {
    use crate::memory::globals::addr;

    let pef_set = synthetic_pef_with_library_import(b"InterfaceLib", b"LMSetDlgFont");
    let mut loaded_set = load_pef_application(&pef_set).unwrap();
    loaded_set.cpu.gpr[3] = 4;
    let probe = loaded_set.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_set.memory.read_u16_be(addr::DLG_FONT), Some(4));

    let pef_get = synthetic_pef_with_library_import(b"InterfaceLib", b"LMGetDlgFont");
    let mut loaded_get = load_pef_application(&pef_get).unwrap();
    loaded_get
        .memory
        .write_u16_be(addr::DLG_FONT, 7)
        .unwrap();
    let probe = loaded_get.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_get.cpu.gpr[3], 7);

    let mut loaded_get_neg = load_pef_application(&pef_get).unwrap();
    loaded_get_neg
        .memory
        .write_u16_be(addr::DLG_FONT, 0xFFFF)
        .unwrap();
    let probe = loaded_get_neg.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_get_neg.cpu.gpr[3], ppc_i16_result(-1));
}

#[test]
fn lm_resumeproc_and_dastrings_accessors_manage_dialog_globals() {
    use crate::memory::globals::addr;

    // LMSetResumeProc
    let pef_set = synthetic_pef_with_library_import(b"InterfaceLib", b"LMSetResumeProc");
    let mut loaded_set = load_pef_application(&pef_set).unwrap();
    loaded_set.cpu.gpr[3] = 0x0034_5678;
    let probe = loaded_set.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded_set.memory.read_u32_be(addr::RESUME_PROC),
        Some(0x0034_5678)
    );

    // LMGetResumeProc
    let pef_get = synthetic_pef_with_library_import(b"InterfaceLib", b"LMGetResumeProc");
    let mut loaded_get = load_pef_application(&pef_get).unwrap();
    loaded_get
        .memory
        .write_u32_be(addr::RESUME_PROC, 0x0034_5678)
        .unwrap();
    let probe = loaded_get.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_get.cpu.gpr[3], 0x0034_5678);

    // LMGetDAStrings
    let pef_dastrings = synthetic_pef_with_library_import(b"InterfaceLib", b"LMGetDAStrings");
    let mut loaded_dastrings = load_pef_application(&pef_dastrings).unwrap();
    let probe = loaded_dastrings.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_dastrings.cpu.gpr[3], addr::DA_STRINGS);
}

#[test]
fn get_dialog_default_item_reads_default_item_and_rejects_invalid_pointers() {
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"GetDialogDefaultItem");
    let mut loaded = load_pef_application(&pef).unwrap();
    let dialog = PPC_DATA_BASE + 0x1000;
    let out_ptr = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(dialog, vec![0; PPC_DIALOG_RECORD_SIZE as usize]);
    loaded.memory.add_region(out_ptr, vec![0; 4]);

    let app_code_pc = loaded.cpu.pc;

    // 1. Unset default item resolves to 1 (DEFAULT_DIALOG_ITEM)
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = out_ptr;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(out_ptr), Some(1));

    // 2. Explicitly configured default item (3) is returned
    loaded
        .memory
        .write_u16_be(dialog + PPC_DIALOG_DEFAULT_ITEM_OFFSET, 3)
        .unwrap();
    loaded.memory.write_u16_be(out_ptr, 0).unwrap();
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = out_ptr;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(out_ptr), Some(3));

    // 3. NIL dialog pointer returns paramErr
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = out_ptr;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    // 4. NIL out pointer returns paramErr
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn get_dialog_cancel_item_reads_cancel_item_and_rejects_invalid_pointers() {
    let pef = synthetic_pef_with_library_import(b"AppearanceLib", b"GetDialogCancelItem");
    let mut loaded = load_pef_application(&pef).unwrap();
    let dialog = PPC_DATA_BASE + 0x1000;
    let out_ptr = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(dialog, vec![0; PPC_DIALOG_RECORD_SIZE as usize]);
    loaded.memory.add_region(out_ptr, vec![0; 4]);

    // Build DITL with 2 buttons: item 1 "OK", item 2 "Cancel"
    let mut ditl = Vec::new();
    ditl.extend_from_slice(&1u16.to_be_bytes()); // 2 items (0-based count)
    // Item 1: OK
    ditl.extend_from_slice(&0u32.to_be_bytes());
    ditl.extend_from_slice(&[0, 10, 0, 10, 0, 30, 0, 80]);
    ditl.push(PPC_DIALOG_ITEM_BUTTON);
    ditl.push(2);
    ditl.extend_from_slice(b"OK");
    if ditl.len() % 2 != 0 {
        ditl.push(0);
    }
    // Item 2: Cancel
    ditl.extend_from_slice(&0u32.to_be_bytes());
    ditl.extend_from_slice(&[0, 10, 0, 90, 0, 30, 0, 160]);
    ditl.push(PPC_DIALOG_ITEM_BUTTON);
    ditl.push(6);
    ditl.extend_from_slice(b"Cancel");
    if ditl.len() % 2 != 0 {
        ditl.push(0);
    }

    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    loaded
        .memory
        .write_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();

    let app_code_pc = loaded.cpu.pc;

    // 1. Inferred cancel button titled "Cancel" (item 2)
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = out_ptr;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(out_ptr), Some(2));

    // 2. Explicitly configured cancel button (5) overrides title search
    loaded
        .memory
        .write_u16_be(dialog + PPC_DIALOG_CANCEL_ITEM_OFFSET, 5)
        .unwrap();
    loaded.memory.write_u16_be(out_ptr, 0).unwrap();
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = out_ptr;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(out_ptr), Some(5));

    // 3. NIL dialog pointer returns paramErr
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = out_ptr;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    // 4. NIL out pointer returns paramErr
    loaded.cpu.pc = app_code_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn could_dialog_and_free_dialog_dispatch_with_canonical_evaluation() {
    use crate::memory::globals::addr;

    let pef_could = synthetic_pef_with_library_import(b"InterfaceLib", b"CouldDialog");
    let mut loaded_could = load_pef_application(&pef_could).unwrap();
    loaded_could
        .memory
        .write_u16_be(addr::RES_ERR, 0xBEEF)
        .unwrap();
    loaded_could.cpu.gpr[3] = 128;
    assert_eq!(loaded_could.imports[0].dispatcher_target, PpcImportDispatcherTarget::CouldDialog);
    let probe = loaded_could.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_could.cpu.gpr[3], 128); // Preserved
    assert_eq!(loaded_could.memory.read_u16_be(addr::RES_ERR), Some(0));

    let pef_free = synthetic_pef_with_library_import(b"InterfaceLib", b"FreeDialog");
    let mut loaded_free = load_pef_application(&pef_free).unwrap();
    loaded_free
        .memory
        .write_u16_be(addr::RES_ERR, 0xCAFE)
        .unwrap();
    loaded_free.cpu.gpr[3] = 128;
    let probe = loaded_free.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_free.cpu.gpr[3], 128); // Preserved
    assert_eq!(loaded_free.memory.read_u16_be(addr::RES_ERR), Some(0));
}

#[test]
fn could_alert_and_free_alert_dispatch_with_canonical_evaluation() {
    use crate::memory::globals::addr;

    let pef_could = synthetic_pef_with_library_import(b"InterfaceLib", b"CouldAlert");
    let mut loaded_could = load_pef_application(&pef_could).unwrap();
    loaded_could
        .memory
        .write_u16_be(addr::RES_ERR, 0xBEEF)
        .unwrap();
    loaded_could.cpu.gpr[3] = 256;
    let probe = loaded_could.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_could.cpu.gpr[3], 256); // Preserved
    assert_eq!(loaded_could.memory.read_u16_be(addr::RES_ERR), Some(0));

    let pef_free = synthetic_pef_with_library_import(b"InterfaceLib", b"FreeAlert");
    let mut loaded_free = load_pef_application(&pef_free).unwrap();
    loaded_free
        .memory
        .write_u16_be(addr::RES_ERR, 0xCAFE)
        .unwrap();
    loaded_free.cpu.gpr[3] = 256;
    let probe = loaded_free.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_free.cpu.gpr[3], 256); // Preserved
    assert_eq!(loaded_free.memory.read_u16_be(addr::RES_ERR), Some(0));
}

#[test]
fn move_dialog_item_moves_ditl_item_and_control_and_rejects_invalid_params() {
    let pef = synthetic_pef_with_library_import(b"AppearanceLib", b"MoveDialogItem");
    let mut loaded = load_pef_application(&pef).unwrap();

    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&50i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&100i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"OK");

    let mut control_rec = vec![0u8; 40];
    control_rec[8..10].copy_from_slice(&10i16.to_be_bytes());
    control_rec[10..12].copy_from_slice(&20i16.to_be_bytes());
    control_rec[12..14].copy_from_slice(&50i16.to_be_bytes());
    control_rec[14..16].copy_from_slice(&100i16.to_be_bytes());
    let ctrl_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &control_rec,
    );
    ditl[2..6].copy_from_slice(&ctrl_handle.to_be_bytes());

    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();

    // 1. Move item 1 to inHoriz=150, inVert=120
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = 150;
    loaded.cpu.gpr[6] = 120;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    let ditl_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(ditl_ptr + 6), Some(120));
    assert_eq!(loaded.memory.read_u16_be(ditl_ptr + 8), Some(150));
    assert_eq!(loaded.memory.read_u16_be(ditl_ptr + 10), Some(160));
    assert_eq!(loaded.memory.read_u16_be(ditl_ptr + 12), Some(230));

    let ctrl_ptr = loaded.memory.read_u32_be(ctrl_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(ctrl_ptr + 8), Some(120));
    assert_eq!(loaded.memory.read_u16_be(ctrl_ptr + 10), Some(150));
    assert_eq!(loaded.memory.read_u16_be(ctrl_ptr + 12), Some(160));
    assert_eq!(loaded.memory.read_u16_be(ctrl_ptr + 14), Some(230));

    // 2. Reject NIL dialog
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = 100;
    loaded.cpu.gpr[6] = 100;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    // 3. Reject invalid item number
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 99;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn size_dialog_item_sizes_ditl_item_and_control_and_rejects_invalid_params() {
    let pef = synthetic_pef_with_library_import(b"AppearanceLib", b"SizeDialogItem");
    let mut loaded = load_pef_application(&pef).unwrap();

    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&50i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&100i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"OK");

    let mut control_rec = vec![0u8; 40];
    control_rec[8..10].copy_from_slice(&10i16.to_be_bytes());
    control_rec[10..12].copy_from_slice(&20i16.to_be_bytes());
    control_rec[12..14].copy_from_slice(&50i16.to_be_bytes());
    control_rec[14..16].copy_from_slice(&100i16.to_be_bytes());
    let ctrl_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &control_rec,
    );
    ditl[2..6].copy_from_slice(&ctrl_handle.to_be_bytes());

    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();

    // 1. Resize item 1 to inWidth=120, inHeight=70
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = 120;
    loaded.cpu.gpr[6] = 70;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    let ditl_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(ditl_ptr + 6), Some(10));
    assert_eq!(loaded.memory.read_u16_be(ditl_ptr + 8), Some(20));
    assert_eq!(loaded.memory.read_u16_be(ditl_ptr + 10), Some(80));
    assert_eq!(loaded.memory.read_u16_be(ditl_ptr + 12), Some(140));

    let ctrl_ptr = loaded.memory.read_u32_be(ctrl_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(ctrl_ptr + 8), Some(10));
    assert_eq!(loaded.memory.read_u16_be(ctrl_ptr + 10), Some(20));
    assert_eq!(loaded.memory.read_u16_be(ctrl_ptr + 12), Some(80));
    assert_eq!(loaded.memory.read_u16_be(ctrl_ptr + 14), Some(140));

    // 2. Reject NIL dialog
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = 80;
    loaded.cpu.gpr[6] = 80;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    // 3. Reject invalid item number
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 99;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn append_dialog_item_list_appends_items_and_rejects_missing_resources_and_invalid_params() {
    let pef = synthetic_pef_with_library_import(b"AppearanceLib", b"AppendDialogItemList");
    let mut loaded = load_pef_application(&pef).unwrap();

    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&50i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&100i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"OK");

    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();

    let mut ditl_res = vec![0; 20];
    ditl_res[0..2].copy_from_slice(&0i16.to_be_bytes());
    ditl_res[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl_res[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl_res[10..12].copy_from_slice(&30i16.to_be_bytes());
    ditl_res[12..14].copy_from_slice(&80i16.to_be_bytes());
    ditl_res[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl_res[15] = 4;
    ditl_res[16..20].copy_from_slice(b"More");

    let current_resource_refnum = *loaded.process_file_system.current_resource_file;
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: current_resource_refnum,
        path: String::new(),
        res_type: u32::from_be_bytes(*b"DITL"),
        res_id: 300,
        name: Vec::new(),
        data: ditl_res.into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    });

    // 1. Valid call: AppendDialogItemList(PPC_MAIN_GWORLD, 300, appendDITLBottom = 2)
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 300;
    loaded.cpu.gpr[5] = 2;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    // Live items count should now be 2 (count minus 1 = 1)
    let ditl_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(ditl_ptr), Some(1));

    // 2. Reject NIL dialog
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 300;
    loaded.cpu.gpr[5] = 2;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    // 3. Reject ditl_id == 0
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 2;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    // 4. Reject missing DITL resource
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 9999;
    loaded.cpu.gpr[5] = 2;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_RES_NOT_FOUND_ERR));
}

#[test]
fn auto_size_dialog_resizes_bounds_and_rejects_nil_dialog() {
    let pef = synthetic_pef_with_library_import(b"AppearanceLib", b"AutoSizeDialog");
    let mut loaded = load_pef_application(&pef).unwrap();

    let mut ditl = vec![0; 36];
    ditl[0..2].copy_from_slice(&1i16.to_be_bytes()); // 2 items (count - 1 = 1)
    // Item 1: rect (10, 20, 50, 100), Button "OK"
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&50i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&100i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"OK");
    // Item 2: rect (60, 20, 90, 180), Button "More"
    ditl[22..24].copy_from_slice(&60i16.to_be_bytes());
    ditl[24..26].copy_from_slice(&20i16.to_be_bytes());
    ditl[26..28].copy_from_slice(&90i16.to_be_bytes());
    ditl[28..30].copy_from_slice(&180i16.to_be_bytes());
    ditl[30] = PPC_DIALOG_ITEM_BUTTON;
    ditl[31] = 4;
    ditl[32..36].copy_from_slice(b"More");

    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();

    // Initial gworld dimensions: 300x400
    if let Some(gw) = loaded.gworlds.iter_mut().find(|gw| gw.port == PPC_MAIN_GWORLD) {
        gw.height = 300;
        gw.width = 400;
    }
    let _ = ppc_write_rect(&mut loaded.memory, PPC_MAIN_GWORLD + 16, 0, 0, 300, 400);

    // 1. Valid call: AutoSizeDialog(PPC_MAIN_GWORLD)
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    // Bounds tightened to enclosing items: bottom=90, right=180
    let gw = loaded.gworlds.iter().find(|gw| gw.port == PPC_MAIN_GWORLD).unwrap();
    assert_eq!(gw.height, 90);
    assert_eq!(gw.width, 180);

    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 20), Some(90));
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 22), Some(180));

    // 2. Reject NIL dialog
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn get_alert_stage_and_set_dialog_font_dispatch_with_canonical_evaluation() {
    use crate::memory::globals::addr;

    // 1. SetDialogFont writes DLG_FONT
    let pef_set = synthetic_pef_with_library_import(b"InterfaceLib", b"SetDialogFont");
    let mut loaded_set = load_pef_application(&pef_set).unwrap();
    loaded_set.cpu.gpr[3] = 4;
    let probe = loaded_set.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_set.memory.read_u16_be(addr::DLG_FONT), Some(4));

    // 2. SetDAFont writes DLG_FONT
    let pef_da = synthetic_pef_with_library_import(b"InterfaceLib", b"SetDAFont");
    let mut loaded_da = load_pef_application(&pef_da).unwrap();
    loaded_da.cpu.gpr[3] = 12;
    let probe = loaded_da.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_da.memory.read_u16_be(addr::DLG_FONT), Some(12));

    // 3. GetAlertStage reads ALERT_STAGE
    let pef_get_stage = synthetic_pef_with_library_import(b"InterfaceLib", b"GetAlertStage");
    let mut loaded_get_stage = load_pef_application(&pef_get_stage).unwrap();
    loaded_get_stage
        .memory
        .write_u16_be(addr::ALERT_STAGE, 2)
        .unwrap();
    let probe = loaded_get_stage.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_get_stage.cpu.gpr[3], 2);
}

#[test]
fn get_dialog_port_and_window_accessors_manage_dialog_references() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let window_ptr = PPC_DATA_BASE + 0x2000;

    // 1. GetDialogPort returns dialog pointer, or 0 for NULL
    let pef_port = synthetic_pef_with_library_import(b"InterfaceLib", b"GetDialogPort");
    let mut loaded_port = load_pef_application(&pef_port).unwrap();
    loaded_port.cpu.gpr[3] = dialog_ptr;
    let probe = loaded_port.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_port.cpu.gpr[3], dialog_ptr);

    let mut loaded_null_port = load_pef_application(&pef_port).unwrap();
    loaded_null_port.cpu.gpr[3] = 0;
    let probe = loaded_null_port.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_null_port.cpu.gpr[3], 0);

    // 2. GetDialogWindow returns dialog pointer, or 0 for NULL
    let pef_window = synthetic_pef_with_library_import(b"AppearanceLib", b"GetDialogWindow");
    let mut loaded_window = load_pef_application(&pef_window).unwrap();
    loaded_window.cpu.gpr[3] = dialog_ptr;
    let probe = loaded_window.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_window.cpu.gpr[3], dialog_ptr);

    let mut loaded_null_window = load_pef_application(&pef_window).unwrap();
    loaded_null_window.cpu.gpr[3] = 0;
    let probe = loaded_null_window.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_null_window.cpu.gpr[3], 0);

    // 3. GetDialogFromWindow: validates windowKind == dialogKind (2)
    let pef_from_window = synthetic_pef_with_library_import(b"CarbonLib", b"GetDialogFromWindow");

    // NULL window returns 0
    let mut loaded_null_win = load_pef_application(&pef_from_window).unwrap();
    loaded_null_win.cpu.gpr[3] = 0;
    let probe = loaded_null_win.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_null_win.cpu.gpr[3], 0);

    // Non-dialog window (windowKind == 8) returns 0
    let mut loaded_doc_win = load_pef_application(&pef_from_window).unwrap();
    loaded_doc_win.memory.add_region(window_ptr, vec![0; 256]);
    loaded_doc_win
        .memory
        .write_u16_be(
            window_ptr + crate::dialog_manager::DIALOG_WINDOW_KIND_OFFSET,
            8,
        )
        .unwrap();
    loaded_doc_win.cpu.gpr[3] = window_ptr;
    let probe = loaded_doc_win.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_doc_win.cpu.gpr[3], 0);

    // Dialog window (windowKind == 2) returns dialog pointer
    let mut loaded_dlg_win = load_pef_application(&pef_from_window).unwrap();
    loaded_dlg_win.memory.add_region(dialog_ptr, vec![0; 256]);
    loaded_dlg_win
        .memory
        .write_u16_be(
            dialog_ptr + crate::dialog_manager::DIALOG_WINDOW_KIND_OFFSET,
            crate::dialog_manager::DIALOG_WINDOW_KIND,
        )
        .unwrap();
    loaded_dlg_win.cpu.gpr[3] = dialog_ptr;
    let probe = loaded_dlg_win.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_dlg_win.cpu.gpr[3], dialog_ptr);

    // 4. SetPortDialogPort makes dialog port current
    let pef_set_port = synthetic_pef_with_library_import(b"DialogsLib", b"SetPortDialogPort");
    let mut loaded_set_port = load_pef_application(&pef_set_port).unwrap();
    loaded_set_port.cpu.gpr[3] = dialog_ptr;
    let probe = loaded_set_port.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(*loaded_set_port.current_gworld, dialog_ptr);
}

#[test]
fn dialog_clipboard_editing_commands_dispatch_with_canonical_evaluation() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let rects = PPC_DATA_BASE + 0x2000;

    // 1. Safe no-ops on NULL dialog, inactive edit field, and NULL text handle
    let pef_cut = synthetic_pef_with_library_import(b"InterfaceLib", b"DialogCut");
    let mut loaded_cut = load_pef_application(&pef_cut).unwrap();
    loaded_cut.memory.add_region(dialog_ptr, vec![0; 256]);
    loaded_cut.memory.add_region(rects, vec![0; 64]);
    ppc_write_rect(&mut loaded_cut.memory, rects, 0, 0, 80, 200).unwrap();
    ppc_write_rect(&mut loaded_cut.memory, rects + 8, 0, 0, 80, 200).unwrap();

    // 1a. NULL dialog pointer
    loaded_cut.cpu.gpr[3] = 0;
    let probe = loaded_cut.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    // 1b. Inactive edit field (editField == -1 / 0xFFFF)
    loaded_cut
        .memory
        .write_u16_be(dialog_ptr + PPC_DIALOG_EDIT_FIELD_OFFSET, 0xFFFF)
        .unwrap();
    loaded_cut.cpu.gpr[3] = dialog_ptr;
    let probe = loaded_cut.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    // 1c. Active edit field (editField == 0), but NULL text handle
    loaded_cut
        .memory
        .write_u16_be(dialog_ptr + PPC_DIALOG_EDIT_FIELD_OFFSET, 0)
        .unwrap();
    loaded_cut
        .memory
        .write_u32_be(dialog_ptr + PPC_DIALOG_TEXT_HANDLE_OFFSET, 0)
        .unwrap();
    loaded_cut.cpu.gpr[3] = dialog_ptr;
    let probe = loaded_cut.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    // 2. Active editing workflow: Copy, Paste, Cut, Delete with legacy aliases
    let mut last_mem_error = PPC_NO_ERR;
    let te_handle = ppc_te_initialize_record(
        None,
        &mut loaded_cut.memory,
        test_heap_cursor!(loaded_cut),
        test_heap_limit!(loaded_cut),
        &mut last_mem_error,
        test_handles!(loaded_cut),
        rects,
        rects + 8,
        PPC_MAIN_GWORLD,
        0,
        PPC_QD_TEXT_MODE_SRC_OR,
        12,
        PPC_RGB_BLACK,
        false,
    );
    ppc_te_set_text(
        None,
        &mut loaded_cut.memory,
        test_heap_cursor!(loaded_cut),
        test_heap_limit!(loaded_cut),
        &mut last_mem_error,
        test_handles!(loaded_cut),
        te_handle,
        b"Systemless",
    );
    loaded_cut
        .memory
        .write_u32_be(dialog_ptr + PPC_DIALOG_TEXT_HANDLE_OFFSET, te_handle)
        .unwrap();

    let te_ptr = loaded_cut.memory.read_u32_be(te_handle).unwrap();
    // Select first 6 bytes: "System"
    loaded_cut
        .memory
        .write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, 0)
        .unwrap();
    loaded_cut
        .memory
        .write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, 6)
        .unwrap();

    // 2a. DialogCopy copies selection to scrap without modifying text
    loaded_cut.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded_cut,
        PpcImportDispatcherTarget::TECopy {
            cut: false,
            dialog: true,
        },
    );
    assert_eq!(ppc_te_scrap_bytes(&mut loaded_cut.memory), b"System");
    assert_eq!(
        ppc_te_text_bytes(
            &mut loaded_cut.memory,
            &test_handle_records!(loaded_cut),
            te_handle
        ),
        Some(b"Systemless".to_vec())
    );

    // 2b. DialogCut removes selected text and copies to scrap
    loaded_cut.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded_cut,
        PpcImportDispatcherTarget::TECopy {
            cut: true,
            dialog: true,
        },
    );
    assert_eq!(ppc_te_scrap_bytes(&mut loaded_cut.memory), b"System");
    assert_eq!(
        ppc_te_text_bytes(
            &mut loaded_cut.memory,
            &test_handle_records!(loaded_cut),
            te_handle
        ),
        Some(b"less".to_vec())
    );

    // 2c. DialogPaste pastes scrap ("System") at insertion point
    loaded_cut
        .memory
        .write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, 0)
        .unwrap();
    loaded_cut
        .memory
        .write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, 0)
        .unwrap();
    loaded_cut.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded_cut,
        PpcImportDispatcherTarget::TEPaste { dialog: true },
    );
    assert_eq!(
        ppc_te_text_bytes(
            &mut loaded_cut.memory,
            &test_handle_records!(loaded_cut),
            te_handle
        ),
        Some(b"Systemless".to_vec())
    );

    // 2d. DialogDelete removes selection without modifying scrap
    loaded_cut
        .memory
        .write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, 6)
        .unwrap();
    loaded_cut
        .memory
        .write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, 10)
        .unwrap();
    loaded_cut.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded_cut,
        PpcImportDispatcherTarget::TEDelete { dialog: true },
    );
    assert_eq!(
        ppc_te_text_bytes(
            &mut loaded_cut.memory,
            &test_handle_records!(loaded_cut),
            te_handle
        ),
        Some(b"System".to_vec())
    );
    // Scrap still contains "System", untouched by DialogDelete!
    assert_eq!(ppc_te_scrap_bytes(&mut loaded_cut.memory), b"System");

    // 3. Verify PEF execution using legacy Dlg* aliases from AppearanceLib and CarbonLib
    let pef_dlg_delete = synthetic_pef_with_library_import(b"CarbonLib", b"DlgDelete");
    let mut loaded_dlg_del = load_pef_application(&pef_dlg_delete).unwrap();
    loaded_dlg_del.cpu.gpr[3] = 0;
    let probe = loaded_dlg_del.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_dlg_paste = synthetic_pef_with_library_import(b"AppearanceLib", b"DlgPaste");
    let mut loaded_dlg_paste = load_pef_application(&pef_dlg_paste).unwrap();
    loaded_dlg_paste.cpu.gpr[3] = 0;
    let probe = loaded_dlg_paste.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_dlg_copy = synthetic_pef_with_library_import(b"DialogsLib", b"DlgCopy");
    let mut loaded_dlg_copy = load_pef_application(&pef_dlg_copy).unwrap();
    loaded_dlg_copy.cpu.gpr[3] = 0;
    let probe = loaded_dlg_copy.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_dlg_cut = synthetic_pef_with_library_import(b"InterfaceLib", b"DlgCut");
    let mut loaded_dlg_cut = load_pef_application(&pef_dlg_cut).unwrap();
    loaded_dlg_cut.cpu.gpr[3] = 0;
    let probe = loaded_dlg_cut.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
}

pub(super) fn make_test_ditl_item_typed(
    top: i16,
    left: i16,
    bottom: i16,
    right: i16,
    item_type: u8,
    title: &[u8],
) -> Vec<u8> {
    let mut item = Vec::new();
    item.extend_from_slice(&0u32.to_be_bytes()); // handle placeholder
    item.extend_from_slice(&top.to_be_bytes());
    item.extend_from_slice(&left.to_be_bytes());
    item.extend_from_slice(&bottom.to_be_bytes());
    item.extend_from_slice(&right.to_be_bytes());
    item.push(item_type);
    item.push(title.len() as u8);
    item.extend_from_slice(title);
    if title.len() % 2 != 0 {
        item.push(0); // word alignment pad
    }
    item
}

fn make_test_ditl_item(top: i16, left: i16, bottom: i16, right: i16, title: &[u8]) -> Vec<u8> {
    make_test_ditl_item_typed(top, left, bottom, right, PPC_DIALOG_ITEM_BUTTON, title)
}

pub(super) fn make_test_ditl(items: &[Vec<u8>]) -> Vec<u8> {
    let count_minus_one = items.len().saturating_sub(1) as i16;
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&count_minus_one.to_be_bytes());
    for item in items {
        bytes.extend_from_slice(item);
    }
    bytes
}

#[test]
fn append_ditl_creates_controls_that_shorten_ditl_disposes() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"CountDITL");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(dialog_ptr, vec![0; 256]);
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: dialog_ptr,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: 0,
        gdevice: PPC_MAIN_GDEVICE,
        width: 300,
        height: 200,
        depth: 8,
        row_bytes: 300,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    let text = make_test_ditl_item_typed(10, 10, 26, 160, PPC_DIALOG_ITEM_STATIC_TEXT, b"Note");
    let ditl_bytes = make_test_ditl(&[text]);
    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl_bytes,
    );
    loaded
        .memory
        .write_u32_be(dialog_ptr + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();
    let append_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &make_test_ditl(&[make_test_ditl_item(40, 10, 60, 80, b"OK")]),
    );
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = append_handle;
    loaded.cpu.gpr[5] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::AppendDitl),
    );

    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let control_handle = loaded
        .memory
        .read_u32_be(items_ptr + ditl_bytes.len() as u32)
        .unwrap();
    assert_ne!(control_handle, 0);
    assert!(loaded
        .controls
        .records()
        .iter()
        .any(|record| record.handle == control_handle));

    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::ShortenDitl),
    );

    assert!(!loaded
        .controls
        .records()
        .iter()
        .any(|record| record.handle == control_handle));
}

#[test]
fn shorten_ditl_disposes_removed_text_and_clears_their_edit_field() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"CountDITL");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(dialog_ptr, vec![0; 256]);

    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: dialog_ptr,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: 0,
        gdevice: PPC_MAIN_GDEVICE,
        width: 300,
        height: 200,
        depth: 8,
        row_bytes: 300,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });

    let ok = make_test_ditl_item(10, 10, 30, 80, b"OK");
    let ditl_bytes = make_test_ditl(&[ok]);
    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl_bytes,
    );
    loaded
        .memory
        .write_u32_be(dialog_ptr + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();
    let text = make_test_ditl_item_typed(40, 10, 56, 160, PPC_DIALOG_ITEM_STATIC_TEXT, b"Note");
    let append_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &make_test_ditl(&[text]),
    );
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = append_handle;
    loaded.cpu.gpr[5] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::AppendDitl),
    );
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let text_handle = loaded
        .memory
        .read_u32_be(items_ptr + ditl_bytes.len() as u32)
        .unwrap();
    assert_ne!(text_handle, 0);
    assert!(test_handles!(loaded).iter().any(|record| record.handle == text_handle));
    loaded
        .memory
        .write_u16_be(dialog_ptr + PPC_DIALOG_EDIT_FIELD_OFFSET, 1)
        .unwrap();

    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::ShortenDitl),
    );

    assert!(!test_handles!(loaded).iter().any(|record| record.handle == text_handle));
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog_ptr + PPC_DIALOG_EDIT_FIELD_OFFSET),
        Some(u16::MAX)
    );
}

#[test]
fn ditl_manipulation_and_query_commands_dispatch_with_canonical_evaluation() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"CountDITL");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(dialog_ptr, vec![0; 256]);

    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: dialog_ptr,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: 0,
        gdevice: PPC_MAIN_GDEVICE,
        width: 300,
        height: 200,
        depth: 8,
        row_bytes: 300,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });

    // 1. Safe no-ops and zero counts on empty or NULL dialogs
    // 1a. NULL dialog pointer
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::CountDitl),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 1b. Non-null dialog, but items_handle == 0
    loaded.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::CountDitl),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 1c. AppendDITL with NULL dialog or NULL ditl_handle is a safe no-op
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::AppendDitl),
    );
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::AppendDitl),
    );

    // 1d. ShortenDITL with NULL dialog is a safe no-op
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::ShortenDitl),
    );

    // 2. Install initial DITL with 2 items ("OK", "Cancel")
    let item1 = make_test_ditl_item(10, 10, 30, 80, b"OK");
    let item2 = make_test_ditl_item(10, 90, 30, 160, b"Cancel");
    let ditl_bytes = make_test_ditl(&[item1, item2]);
    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl_bytes,
    );
    loaded
        .memory
        .write_u32_be(dialog_ptr + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();

    // 2a. CountDITL reports 2 items
    loaded.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::CountDitl),
    );
    assert_eq!(loaded.cpu.gpr[3], 2);

    // 3. AppendDITL: Append 1 item ("Help")
    let item3 = make_test_ditl_item(10, 170, 30, 240, b"Help");
    let append_ditl_bytes = make_test_ditl(&[item3]);
    let append_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &append_ditl_bytes,
    );

    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = append_handle;
    loaded.cpu.gpr[5] = 0; // overlayDITL
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::AppendDitl),
    );

    // 3a. CountDITL reports 3 items after AppendDITL
    loaded.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::CountDitl),
    );
    assert_eq!(loaded.cpu.gpr[3], 3);
    // 3b. The appended button has a live control, as if NewDialog had built it
    let appended_offset = ditl_bytes.len() as u32;
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let appended_control = loaded.memory.read_u32_be(items_ptr + appended_offset).unwrap();
    assert_ne!(appended_control, 0);
    assert!(with_test_controls!(loaded, |controls| controls
        .iter()
        .any(|record: &PpcControlRecord| record.handle == appended_control)));

    // 4. ShortenDITL: Remove 1 item from the end
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::ShortenDitl),
    );

    assert!(!with_test_controls!(loaded, |controls| controls
        .iter()
        .any(|record: &PpcControlRecord| record.handle == appended_control)));

    // 4a. CountDITL reports 2 items
    loaded.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::CountDitl),
    );
    assert_eq!(loaded.cpu.gpr[3], 2);

    // 4b. ShortenDITL: Remove remaining 2 items
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 2;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::ShortenDitl),
    );

    // 4c. CountDITL reports 0 items
    loaded.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::CountDitl),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 5. Verify PEF execution using mixed-case aliases from AppearanceLib, DialogsLib, and CarbonLib
    let pef_count = synthetic_pef_with_library_import(b"AppearanceLib", b"CountDitl");
    let mut loaded_count = load_pef_application(&pef_count).unwrap();
    loaded_count.cpu.gpr[3] = 0;
    let probe = loaded_count.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded_count.cpu.gpr[3], 0);

    let pef_append = synthetic_pef_with_library_import(b"DialogsLib", b"AppendDitl");
    let mut loaded_append = load_pef_application(&pef_append).unwrap();
    loaded_append.cpu.gpr[3] = 0;
    let probe = loaded_append.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_shorten = synthetic_pef_with_library_import(b"CarbonLib", b"ShortenDitl");
    let mut loaded_shorten = load_pef_application(&pef_shorten).unwrap();
    loaded_shorten.cpu.gpr[3] = 0;
    let probe = loaded_shorten.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
}

#[test]
fn dialog_item_visibility_query_and_update_commands_dispatch_with_canonical_evaluation() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"FindDialogItem");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(dialog_ptr, vec![0; 256]);

    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: dialog_ptr,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: 0,
        gdevice: PPC_MAIN_GDEVICE,
        width: 300,
        height: 200,
        depth: 8,
        row_bytes: 300,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });

    // 1. FindDialogItem: Safe no-op / miss on NULL dialog
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0x0014_0028; // pt (20, 40)
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::FindDialogItem),
    );
    assert_eq!(loaded.cpu.gpr[3], 0xFFFF_FFFF); // -1 as u32

    // 2. Set up dialog with 2 items:
    // item 1: rect (top: 10, left: 10, bottom: 30, right: 80), title "OK"
    // item 2: rect (top: 10, left: 90, bottom: 30, right: 160), title "Cancel"
    let item1 = make_test_ditl_item(10, 10, 30, 80, b"OK");
    let item2 = make_test_ditl_item(10, 90, 30, 160, b"Cancel");
    let ditl_bytes = make_test_ditl(&[item1, item2]);
    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl_bytes,
    );
    loaded
        .memory
        .write_u32_be(dialog_ptr + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();

    // 2a. FindDialogItem hit item 1 at point (20, 40) -> returns 0 (0-indexed)
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0x0014_0028; // (20, 40)
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::FindDialogItem),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 2b. FindDialogItem hit item 2 at point (20, 120) -> returns 1
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0x0014_0078; // (20, 120)
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::FindDialogItem),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);

    // 2c. FindDialogItem miss at point (200, 200) -> returns -1 (0xFFFF_FFFF)
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0x00C8_00C8; // (200, 200)
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::FindDialogItem),
    );
    assert_eq!(loaded.cpu.gpr[3], 0xFFFF_FFFF);

    // 3. HideDialogItem & ShowDialogItem
    // 3a. HideDialogItem(dialog_ptr, 1) moves item 1 offscreen
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    // In DITL: header is 2 bytes; item 1 starts at offset 2; rect is offset + 4..+ 12 (top, left, bottom, right)
    // So item 1 left is at items_ptr + 2 + 6 = items_ptr + 8
    assert_eq!(
        loaded.memory.read_u16_be(items_ptr + 8).map(|v| v as i16),
        Some(10)
    );
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1; // itemNo 1 (1-indexed)
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::HideDialogItem),
    );
    // After hiding, left is offset by +16384 (10 + 16384 = 16394)
    assert_eq!(
        loaded.memory.read_u16_be(items_ptr + 8).map(|v| v as i16),
        Some(16394)
    );

    // 3b. ShowDialogItem(dialog_ptr, 1) restores item 1 onscreen
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1; // itemNo 1
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::ShowDialogItem),
    );
    // After showing, left is restored to 10
    assert_eq!(
        loaded.memory.read_u16_be(items_ptr + 8).map(|v| v as i16),
        Some(10)
    );

    // 4. UpdateDialog redraws dialog cleanly
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0; // updateRgn
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::UpdateDialog),
    );

    // 5. Verify PEF execution using classic aliases across AppearanceLib, DialogsLib, and CarbonLib
    let pef_find = synthetic_pef_with_library_import(b"AppearanceLib", b"FindDItem");
    let mut loaded_find = load_pef_application(&pef_find).unwrap();
    loaded_find.cpu.gpr[3] = 0;
    let probe = loaded_find.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_hide = synthetic_pef_with_library_import(b"DialogsLib", b"HideDItem");
    let mut loaded_hide = load_pef_application(&pef_hide).unwrap();
    loaded_hide.cpu.gpr[3] = 0;
    let probe = loaded_hide.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_show = synthetic_pef_with_library_import(b"CarbonLib", b"ShowDItem");
    let mut loaded_show = load_pef_application(&pef_show).unwrap();
    loaded_show.cpu.gpr[3] = 0;
    let probe = loaded_show.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_updt = synthetic_pef_with_library_import(b"CarbonLib", b"UpdtDialog");
    let mut loaded_updt = load_pef_application(&pef_updt).unwrap();
    loaded_updt.cpu.gpr[3] = 0;
    let probe = loaded_updt.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
}

#[test]
fn dialog_event_loop_and_rendering_commands_dispatch_with_canonical_evaluation() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"DrawDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(dialog_ptr, vec![0; 256]);

    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: dialog_ptr,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: 0,
        gdevice: PPC_MAIN_GDEVICE,
        width: 300,
        height: 200,
        depth: 8,
        row_bytes: 300,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded.window_list.push(dialog_ptr);

    // 1. DrawDialog: Safe no-op on NULL dialog
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);

    // 1b. DrawDialog with valid dialog pointer
    loaded.cpu.gpr[3] = dialog_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);

    // 2. IsDialogEvent:
    // 2a. Safe false (0) on NULL event pointer
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::IsDialogEvent),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 2b. True (1) for event targeted at front dialog window
    let event_ptr = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(event_ptr, vec![0; 16]);
    loaded
        .memory
        .write_u16_be(dialog_ptr + PPC_CWINDOW_WINDOW_KIND_OFFSET, 2) // dialogKind
        .unwrap();
    loaded
        .memory
        .write_u8(dialog_ptr + PPC_CWINDOW_VISIBLE_OFFSET, 1)
        .unwrap();
    ppc_write_event_record(&mut loaded.memory, event_ptr, 3, b'A' as u32, 0, 20, 30, 0); // keyDown
    loaded.cpu.gpr[3] = event_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::IsDialogEvent),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);

    // 3. DialogSelect:
    // 3a. Safe false (0) on NULL event pointer
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::DialogSelect),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 4. ModalDialog:
    // Safe completion when item_hit pointer is NULL
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ModalDialog);

    // 5. Verify PEF execution using AppearanceLib, DialogsLib, and CarbonLib
    let pef_draw = synthetic_pef_with_library_import(b"AppearanceLib", b"DrawDialog");
    let mut loaded_draw = load_pef_application(&pef_draw).unwrap();
    loaded_draw.cpu.gpr[3] = 0;
    let probe = loaded_draw.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_modal = synthetic_pef_with_library_import(b"DialogsLib", b"ModalDialog");
    let mut loaded_modal = load_pef_application(&pef_modal).unwrap();
    let hit_ptr = PPC_DATA_BASE + 0x2100;
    loaded_modal.memory.add_region(hit_ptr, vec![0; 2]);
    loaded_modal.cpu.gpr[3] = 0;
    loaded_modal.cpu.gpr[4] = hit_ptr;
    let probe = loaded_modal.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_select = synthetic_pef_with_library_import(b"CarbonLib", b"DialogSelect");
    let mut loaded_select = load_pef_application(&pef_select).unwrap();
    loaded_select.cpu.gpr[3] = 0;
    let probe = loaded_select.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_is_dlg = synthetic_pef_with_library_import(b"CarbonLib", b"IsDialogEvent");
    let mut loaded_is_dlg = load_pef_application(&pef_is_dlg).unwrap();
    loaded_is_dlg.cpu.gpr[3] = 0;
    let probe = loaded_is_dlg.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
}

#[test]
fn dialog_teardown_commands_dispatch_with_canonical_evaluation() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"CloseDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(dialog_ptr, vec![0; 256]);

    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: dialog_ptr,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: 0,
        gdevice: PPC_MAIN_GDEVICE,
        width: 300,
        height: 200,
        depth: 8,
        row_bytes: 300,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded.window_list.push(dialog_ptr);

    // 1. CloseDialog: Safe no-op on NULL dialog pointer
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CloseDialog);
    assert!(loaded.window_list.contains(&dialog_ptr));

    // 2. DisposeDialog: Safe no-op on NULL dialog pointer
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeDialog);
    assert!(loaded.window_list.contains(&dialog_ptr));

    // 3. CloseDialog with valid dialog pointer removes from window_list
    loaded.cpu.gpr[3] = dialog_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CloseDialog);
    assert!(!loaded.window_list.contains(&dialog_ptr));

    // 4. DisposeDialog with second dialog removes from window_list and gworlds
    let dialog2_ptr = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(dialog2_ptr, vec![0; 256]);
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: dialog2_ptr,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: 0,
        gdevice: PPC_MAIN_GDEVICE,
        width: 300,
        height: 200,
        depth: 8,
        row_bytes: 300,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded.window_list.push(dialog2_ptr);
    assert!(loaded.window_list.contains(&dialog2_ptr));

    loaded.cpu.gpr[3] = dialog2_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeDialog);
    assert!(!loaded.window_list.contains(&dialog2_ptr));
    assert!(!loaded.gworlds.iter().any(|gw| gw.port == dialog2_ptr));

    // 5. Verify PEF execution using AppearanceLib, DialogsLib, and CarbonLib
    let pef_close = synthetic_pef_with_library_import(b"AppearanceLib", b"CloseDialog");
    let mut loaded_close = load_pef_application(&pef_close).unwrap();
    loaded_close.cpu.gpr[3] = 0;
    let probe = loaded_close.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_dispose = synthetic_pef_with_library_import(b"DialogsLib", b"DisposeDialog");
    let mut loaded_dispose = load_pef_application(&pef_dispose).unwrap();
    loaded_dispose.cpu.gpr[3] = 0;
    let probe = loaded_dispose.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_dispos = synthetic_pef_with_library_import(b"CarbonLib", b"DisposDialog");
    let mut loaded_dispos = load_pef_application(&pef_dispos).unwrap();
    loaded_dispos.cpu.gpr[3] = 0;
    let probe = loaded_dispos.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
}

#[test]
fn dialog_item_and_text_access_commands_dispatch_with_canonical_evaluation() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"GetDialogItem");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(dialog_ptr, vec![0; 1024]);

    // Memory layout for test buffers:
    // type_out: dialog_ptr + 0x200 (u16)
    // handle_out: dialog_ptr + 0x204 (u32)
    // rect_out: dialog_ptr + 0x208 (8 bytes: top, left, bottom, right)
    // text_out: dialog_ptr + 0x220 (Str255: 1 byte len + up to 255 bytes)
    // text_in: dialog_ptr + 0x330 (Str255)
    let type_out = dialog_ptr + 0x200;
    let handle_out = dialog_ptr + 0x204;
    let rect_out = dialog_ptr + 0x208;
    let text_out = dialog_ptr + 0x220;
    let text_in = dialog_ptr + 0x330;

    // 1. Create text handles:
    // text_handle for item 1 ("Systemless")
    // edit_text_handle for item 2 ("Edit")
    let text_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        b"Systemless",
    );
    let edit_text_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        b"Edit",
    );

    // 2. Set up dialog with 2 items:
    // Item 1: StatText, rect (10, 20, 30, 80), handle = text_handle
    // Item 2: EditText, rect (40, 20, 60, 180), handle = edit_text_handle
    let item1 = make_test_ditl_item_typed(10, 20, 30, 80, PPC_DIALOG_ITEM_STATIC_TEXT, b"OK");
    let item2 = make_test_ditl_item_typed(40, 20, 60, 180, PPC_DIALOG_ITEM_EDIT_TEXT, b"Edit");
    let ditl_bytes = make_test_ditl(&[item1, item2]);
    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl_bytes,
    );
    loaded
        .memory
        .write_u32_be(dialog_ptr + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();

    // Attach text handles to items in DITL:
    // Item 1 starts at offset 2; handle is at offset 2 + 0
    // Item 1 length = 4 + 8 + 1 + 1 + 2 = 16 bytes.
    // Item 2 starts at offset 2 + 16 = 18; handle is at offset 18 + 0
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    loaded.memory.write_u32_be(items_ptr + 2, text_handle).unwrap();
    loaded.memory.write_u32_be(items_ptr + 18, edit_text_handle).unwrap();

    // 3. Test GetDialogItem:
    // 3a. Safe no-op on NULL dialog
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = type_out;
    loaded.cpu.gpr[6] = handle_out;
    loaded.cpu.gpr[7] = rect_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItem);
    assert_eq!(loaded.memory.read_u16_be(type_out).unwrap(), 0);

    // 3b. Safe no-op on invalid item number 0
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItem);
    assert_eq!(loaded.memory.read_u16_be(type_out).unwrap(), 0);

    // 3c. Valid GetDialogItem for item 1
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItem);
    assert_eq!(
        loaded.memory.read_u16_be(type_out).unwrap(),
        u16::from(PPC_DIALOG_ITEM_STATIC_TEXT)
    );
    assert_eq!(loaded.memory.read_u32_be(handle_out).unwrap(), text_handle);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, rect_out),
        Some((10, 20, 30, 80))
    );

    // 4. Test SetDialogItem:
    // Write new rect into rect_out: (15, 25, 35, 85)
    let new_rect_ptr = rect_out;
    assert!(ppc_write_rect(&mut loaded.memory, new_rect_ptr, 15, 25, 35, 85).is_some());

    let new_handle = 0xABCD_1234;
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = u32::from(PPC_DIALOG_ITEM_BUTTON);
    loaded.cpu.gpr[6] = new_handle;
    loaded.cpu.gpr[7] = new_rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogItem);

    // Read back with GetDialogItem
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = type_out;
    loaded.cpu.gpr[6] = handle_out;
    loaded.cpu.gpr[7] = rect_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItem);
    assert_eq!(
        loaded.memory.read_u16_be(type_out).unwrap(),
        u16::from(PPC_DIALOG_ITEM_BUTTON)
    );
    assert_eq!(loaded.memory.read_u32_be(handle_out).unwrap(), new_handle);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, rect_out),
        Some((15, 25, 35, 85))
    );

    // 5. Test GetDialogItemText:
    // 5a. Safe no-op on NULL text_out_ptr
    loaded.cpu.gpr[3] = text_handle;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItemText);

    // 5b. Read text from text_handle ("Systemless") into text_out
    loaded.cpu.gpr[3] = text_handle;
    loaded.cpu.gpr[4] = text_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItemText);
    let out_len = loaded.memory.read_u8(text_out).unwrap() as usize;
    assert_eq!(out_len, 10);
    let mut out_str = vec![0u8; out_len];
    for (i, b) in out_str.iter_mut().enumerate() {
        *b = loaded.memory.read_u8(text_out + 1 + i as u32).unwrap();
    }
    assert_eq!(out_str.as_slice(), b"Systemless");

    // 6. Test SetDialogItemText:
    // Write Pascal string "\x07Classic" to text_in
    loaded.memory.write_u8(text_in, 7).unwrap();
    for (i, &b) in b"Classic".iter().enumerate() {
        loaded.memory.write_u8(text_in + 1 + i as u32, b).unwrap();
    }

    // SetDialogItemText on text_handle
    loaded.cpu.gpr[3] = text_handle;
    loaded.cpu.gpr[4] = text_in;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogItemText);

    // Read back with GetDialogItemText into text_out
    loaded.cpu.gpr[3] = text_handle;
    loaded.cpu.gpr[4] = text_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItemText);
    let out_len2 = loaded.memory.read_u8(text_out).unwrap() as usize;
    assert_eq!(out_len2, 7);
    let mut out_str2 = vec![0u8; out_len2];
    for (i, b) in out_str2.iter_mut().enumerate() {
        *b = loaded.memory.read_u8(text_out + 1 + i as u32).unwrap();
    }
    assert_eq!(out_str2.as_slice(), b"Classic");

    // 7. Test SelectDialogItemText:
    // 7a. Safe no-op on NULL dialog
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 2; // item 2
    loaded.cpu.gpr[5] = 0; // selStart
    loaded.cpu.gpr[6] = 3; // selEnd
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SelectDialogItemText);

    // 7b. Safe no-op on non-edit item (item 1 was changed to button)
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 3;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SelectDialogItemText);

    // 7c. Select item 2 (editText):
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 2; // item 2
    loaded.cpu.gpr[5] = 1;
    loaded.cpu.gpr[6] = 4;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SelectDialogItemText);
    // DialogRecord.editField at offset PPC_DIALOG_EDIT_FIELD_OFFSET is 0-indexed item index = 1
    assert_eq!(
        loaded.memory.read_u16_be(dialog_ptr + PPC_DIALOG_EDIT_FIELD_OFFSET).unwrap(),
        1
    );

    // 8. Verify PEF execution using AppearanceLib, DialogsLib, and CarbonLib
    let pef_get = synthetic_pef_with_library_import(b"AppearanceLib", b"GetDItem");
    let mut loaded_get = load_pef_application(&pef_get).unwrap();
    loaded_get.cpu.gpr[3] = 0;
    let probe = loaded_get.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_set = synthetic_pef_with_library_import(b"DialogsLib", b"SetDItem");
    let mut loaded_set = load_pef_application(&pef_set).unwrap();
    loaded_set.cpu.gpr[3] = 0;
    let probe = loaded_set.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_get_text = synthetic_pef_with_library_import(b"CarbonLib", b"GetIText");
    let mut loaded_get_text = load_pef_application(&pef_get_text).unwrap();
    loaded_get_text.cpu.gpr[3] = 0;
    let probe = loaded_get_text.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_set_text = synthetic_pef_with_library_import(b"CarbonLib", b"SetIText");
    let mut loaded_set_text = load_pef_application(&pef_set_text).unwrap();
    loaded_set_text.cpu.gpr[3] = 0;
    let probe = loaded_set_text.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_sel_text = synthetic_pef_with_library_import(b"CarbonLib", b"SelIText");
    let mut loaded_sel_text = load_pef_application(&pef_sel_text).unwrap();
    loaded_sel_text.cpu.gpr[3] = 0;
    let probe = loaded_sel_text.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
}

#[test]
fn dialog_default_cancel_and_cursor_tracking_commands_dispatch_with_canonical_evaluation() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"SetDialogDefaultItem");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(dialog_ptr, vec![0; 512]);

    let out_default_ptr = dialog_ptr + 0x180;
    let out_cancel_ptr = dialog_ptr + 0x184;

    // 1. Set up dialog with items:
    // item 1: "OK" (button)
    // item 2: "Cancel" (button)
    // item 3: "Help" (button)
    let item1 = make_test_ditl_item_typed(10, 10, 30, 80, PPC_DIALOG_ITEM_BUTTON, b"OK");
    let item2 = make_test_ditl_item_typed(10, 90, 30, 160, PPC_DIALOG_ITEM_BUTTON, b"Cancel");
    let item3 = make_test_ditl_item_typed(40, 10, 60, 80, PPC_DIALOG_ITEM_BUTTON, b"Help");
    let ditl_bytes = make_test_ditl(&[item1, item2, item3]);
    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl_bytes,
    );
    loaded
        .memory
        .write_u32_be(dialog_ptr + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();

    // 2. SetDialogDefaultItem:
    // 2a. Safe error on NULL dialog
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogDefaultItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 2b. Valid SetDialogDefaultItem to 3
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 3;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogDefaultItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(
        loaded.memory.read_u16_be(dialog_ptr + PPC_DIALOG_DEFAULT_ITEM_OFFSET).unwrap(),
        3
    );

    // 3. GetDialogDefaultItem:
    // 3a. Safe error on NULL dialog
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = out_default_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogDefaultItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 3b. Safe error on NULL output pointer
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogDefaultItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 3c. Valid GetDialogDefaultItem (returns configured 3)
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = out_default_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogDefaultItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u16_be(out_default_ptr).unwrap(), 3);

    // 3d. Clear default item via SetDialogDefaultItem(dialog, 0)
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogDefaultItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(
        loaded.memory.read_u16_be(dialog_ptr + PPC_DIALOG_DEFAULT_ITEM_OFFSET).unwrap(),
        0
    );

    // 3e. GetDialogDefaultItem when default is 0 falls back to item 1
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = out_default_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogDefaultItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u16_be(out_default_ptr).unwrap(), 1);

    // 4. SetDialogCancelItem:
    // 4a. Safe error on NULL dialog
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 2;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogCancelItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 4b. Valid SetDialogCancelItem to 3
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 3;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogCancelItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(
        loaded.memory.read_u16_be(dialog_ptr + PPC_DIALOG_CANCEL_ITEM_OFFSET).unwrap(),
        3
    );

    // 5. GetDialogCancelItem:
    // 5a. Safe error on NULL dialog
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = out_cancel_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogCancelItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 5b. Safe error on NULL out pointer
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogCancelItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 5c. Valid GetDialogCancelItem (returns configured 3)
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = out_cancel_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogCancelItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u16_be(out_cancel_ptr).unwrap(), 3);

    // 5d. Clear cancel item via SetDialogCancelItem(dialog, 0)
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogCancelItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(
        loaded.memory.read_u16_be(dialog_ptr + PPC_DIALOG_CANCEL_ITEM_OFFSET).unwrap(),
        0
    );

    // 5e. GetDialogCancelItem auto-resolves item with title "Cancel" (item 2)
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = out_cancel_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogCancelItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u16_be(out_cancel_ptr).unwrap(), 2);

    // 6. SetDialogTracksCursor:
    // 6a. Global cursor tracking with NULL dialog
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogTracksCursor);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    // 6b. Dialog-specific cursor tracking
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogTracksCursor);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    // 7. Verify PEF execution using AppearanceLib, DialogsLib, and CarbonLib
    let pef_set_def = synthetic_pef_with_library_import(b"DialogsLib", b"SetDialogDefaultItem");
    let mut loaded_set_def = load_pef_application(&pef_set_def).unwrap();
    loaded_set_def.cpu.gpr[3] = 0;
    let probe = loaded_set_def.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_get_def = synthetic_pef_with_library_import(b"CarbonLib", b"GetDialogDefaultItem");
    let mut loaded_get_def = load_pef_application(&pef_get_def).unwrap();
    loaded_get_def.cpu.gpr[3] = 0;
    let probe = loaded_get_def.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_set_can = synthetic_pef_with_library_import(b"CarbonLib", b"SetDialogCancelItem");
    let mut loaded_set_can = load_pef_application(&pef_set_can).unwrap();
    loaded_set_can.cpu.gpr[3] = 0;
    let probe = loaded_set_can.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_get_can = synthetic_pef_with_library_import(b"DialogsLib", b"GetDialogCancelItem");
    let mut loaded_get_can = load_pef_application(&pef_get_can).unwrap();
    loaded_get_can.cpu.gpr[3] = 0;
    let probe = loaded_get_can.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_tracks = synthetic_pef_with_library_import(b"AppearanceLib", b"SetDialogTracksCursor");
    let mut loaded_tracks = load_pef_application(&pef_tracks).unwrap();
    loaded_tracks.cpu.gpr[3] = 0;
    let probe = loaded_tracks.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
}

#[test]
fn dialog_item_positioning_and_geometry_commands_dispatch_with_canonical_evaluation() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"MoveDialogItem");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(dialog_ptr, vec![0; 512]);

    // Set up item 1 with control handle:
    // Initial rect: (top: 10, left: 20, bottom: 50, right: 100) -> width 80, height 40
    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&50i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&100i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"OK");

    let mut control_rec = vec![0u8; 40];
    control_rec[8..10].copy_from_slice(&10i16.to_be_bytes());
    control_rec[10..12].copy_from_slice(&20i16.to_be_bytes());
    control_rec[12..14].copy_from_slice(&50i16.to_be_bytes());
    control_rec[14..16].copy_from_slice(&100i16.to_be_bytes());
    let ctrl_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &control_rec,
    );
    ditl[2..6].copy_from_slice(&ctrl_handle.to_be_bytes());

    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    loaded
        .memory
        .write_u32_be(dialog_ptr + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();

    // 1. MoveDialogItem:
    // 1a. Safe error on NULL dialog
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = 150;
    loaded.cpu.gpr[6] = 120;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveDialogItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 1b. Safe error on invalid item 0
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 150;
    loaded.cpu.gpr[6] = 120;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveDialogItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 1c. Valid MoveDialogItem: move item 1 to inHoriz=150, inVert=120
    // Width was 80, height was 40.
    // New rect: top = 120, left = 150, bottom = 120 + 40 = 160, right = 150 + 80 = 230
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = 150;
    loaded.cpu.gpr[6] = 120;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveDialogItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    let ditl_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, ditl_ptr + 6),
        Some((120, 150, 160, 230))
    );
    let ctrl_ptr = loaded.memory.read_u32_be(ctrl_handle).unwrap();
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, ctrl_ptr + PPC_CONTROL_RECT_OFFSET),
        Some((120, 150, 160, 230))
    );

    // 2. SizeDialogItem:
    // 2a. Safe error on NULL dialog
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = 200;
    loaded.cpu.gpr[6] = 80;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SizeDialogItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 2b. Safe error on invalid item 2 (does not exist in 1-item DITL)
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 2;
    loaded.cpu.gpr[5] = 200;
    loaded.cpu.gpr[6] = 80;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SizeDialogItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 2c. Valid SizeDialogItem: resize item 1 to inWidth=200, inHeight=80
    // Origin was (120, 150).
    // New rect: top = 120, left = 150, bottom = 120 + 80 = 200, right = 150 + 200 = 350
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = 200;
    loaded.cpu.gpr[6] = 80;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SizeDialogItem);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    assert_eq!(
        ppc_read_rect(&mut loaded.memory, ditl_ptr + 6),
        Some((120, 150, 200, 350))
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, ctrl_ptr + PPC_CONTROL_RECT_OFFSET),
        Some((120, 150, 200, 350))
    );

    // 3. Verify PEF execution using DialogsLib and CarbonLib
    let pef_move_dlg = synthetic_pef_with_library_import(b"DialogsLib", b"MoveDialogItem");
    let mut loaded_move_dlg = load_pef_application(&pef_move_dlg).unwrap();
    loaded_move_dlg.cpu.gpr[3] = 0;
    let probe = loaded_move_dlg.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_move_carb = synthetic_pef_with_library_import(b"CarbonLib", b"MoveDialogItem");
    let mut loaded_move_carb = load_pef_application(&pef_move_carb).unwrap();
    loaded_move_carb.cpu.gpr[3] = 0;
    let probe = loaded_move_carb.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_size_dlg = synthetic_pef_with_library_import(b"DialogsLib", b"SizeDialogItem");
    let mut loaded_size_dlg = load_pef_application(&pef_size_dlg).unwrap();
    loaded_size_dlg.cpu.gpr[3] = 0;
    let probe = loaded_size_dlg.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);

    let pef_size_carb = synthetic_pef_with_library_import(b"CarbonLib", b"SizeDialogItem");
    let mut loaded_size_carb = load_pef_application(&pef_size_carb).unwrap();
    loaded_size_carb.cpu.gpr[3] = 0;
    let probe = loaded_size_carb.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
}

#[test]
fn dialog_alert_and_param_text_commands_dispatch_with_canonical_evaluation() {
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"ParamText");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_HEAP_BASE;
    loaded.memory.add_region(scratch, vec![0; 256]);

    // 1. ParamText:
    // 1a. Write 4 Pascal strings to scratch memory
    let strings: [&[u8]; 4] = [b"FirstParam", b"SecondParam", b"ThirdParam", b"FourthParam"];
    for (i, text) in strings.iter().enumerate() {
        let ptr = scratch + i as u32 * 32;
        write_ppc_pstring(&mut loaded.memory, ptr, text);
        loaded.cpu.gpr[3 + i] = ptr;
    }
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ParamText);
    assert_eq!(loaded.param_text.slot(0).as_deref(), Some(b"FirstParam".as_slice()));
    assert_eq!(loaded.param_text.slot(1).as_deref(), Some(b"SecondParam".as_slice()));
    assert_eq!(loaded.param_text.slot(2).as_deref(), Some(b"ThirdParam".as_slice()));
    assert_eq!(loaded.param_text.slot(3).as_deref(), Some(b"FourthParam".as_slice()));

    // 1b. Verify NULL pointer retains existing slot, and empty string updates to empty
    let empty_ptr = scratch + 128;
    write_ppc_pstring(&mut loaded.memory, empty_ptr, b"");
    loaded.cpu.gpr[3] = 0;         // NULL: preserves FirstParam
    loaded.cpu.gpr[4] = empty_ptr; // empty: updates to empty
    loaded.cpu.gpr[5] = 0;         // NULL: preserves ThirdParam
    loaded.cpu.gpr[6] = 0;         // NULL: preserves FourthParam
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ParamText);
    assert_eq!(loaded.param_text.slot(0).as_deref(), Some(b"FirstParam".as_slice()));
    assert_eq!(loaded.param_text.slot(1).as_deref(), Some(b"".as_slice()));
    assert_eq!(loaded.param_text.slot(2).as_deref(), Some(b"ThirdParam".as_slice()));
    assert_eq!(loaded.param_text.slot(3).as_deref(), Some(b"FourthParam".as_slice()));

    // 2. AlertReturnDefault (Alert, StopAlert, NoteAlert, CautionAlert) with missing resource ID:
    for kind in [
        crate::dialog_manager::AlertKind::Alert,
        crate::dialog_manager::AlertKind::Stop,
        crate::dialog_manager::AlertKind::Note,
        crate::dialog_manager::AlertKind::Caution,
    ] {
        loaded.cpu.gpr[3] = 999; // non-existent alert ID
        loaded.cpu.gpr[4] = 0;   // filterProc = NULL
        run_test_import(&mut loaded, PpcImportDispatcherTarget::AlertReturnDefault(kind));
        assert_eq!(loaded.cpu.gpr[3] as i16, -1);
    }

    // 3. StandardAlert:
    // Safe error on NULL outItemHit
    loaded.cpu.gpr[3] = 0; // kAlertStopAlert
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0; // NULL outItemHit
    run_test_import(&mut loaded, PpcImportDispatcherTarget::StandardAlert);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 4. ResetAlertStage:
    loaded
        .memory
        .write_u16_be(crate::memory::globals::addr::ALERT_STAGE, 3)
        .unwrap();
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::ResetAlertStage,
        ),
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(crate::memory::globals::addr::ALERT_STAGE),
        Some(crate::dialog_manager::INITIAL_ALERT_STAGE)
    );

    // 5. Verify PEF execution using DialogsLib and CarbonLib
    for (lib, symbol) in [
        (b"DialogsLib".as_slice(), b"ParamText".as_slice()),
        (b"CarbonLib".as_slice(), b"ParamText".as_slice()),
        (b"DialogsLib".as_slice(), b"paramtext".as_slice()),
        (b"CarbonLib".as_slice(), b"paramtext".as_slice()),
        (b"DialogsLib".as_slice(), b"Alert".as_slice()),
        (b"CarbonLib".as_slice(), b"Alert".as_slice()),
        (b"DialogsLib".as_slice(), b"StopAlert".as_slice()),
        (b"CarbonLib".as_slice(), b"StopAlert".as_slice()),
        (b"DialogsLib".as_slice(), b"NoteAlert".as_slice()),
        (b"CarbonLib".as_slice(), b"NoteAlert".as_slice()),
        (b"DialogsLib".as_slice(), b"CautionAlert".as_slice()),
        (b"CarbonLib".as_slice(), b"CautionAlert".as_slice()),
        (b"DialogsLib".as_slice(), b"StandardAlert".as_slice()),
        (b"CarbonLib".as_slice(), b"StandardAlert".as_slice()),
        (b"DialogsLib".as_slice(), b"ResetAlertStage".as_slice()),
        (b"CarbonLib".as_slice(), b"ResetAlertStage".as_slice()),
    ] {
        let pef = synthetic_pef_with_library_import(lib, symbol);
        let mut loaded_app = load_pef_application(&pef).unwrap();
        loaded_app.cpu.gpr[3] = 0;
        let probe = loaded_app.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
    }
}

#[test]
fn dialog_creation_commands_dispatch_with_canonical_evaluation() {
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 128]);

    // 1. GetNewDialog:
    // Safe return 0 (NULL) when DLOG resource does not exist
    loaded.cpu.gpr[3] = 999; // non-existent dialog ID
    loaded.cpu.gpr[4] = 0;   // storage = NULL
    loaded.cpu.gpr[5] = u32::MAX; // behind = -1
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 2. NewDialog:
    // Setup programmatic bounds, title, and empty items handle
    let bounds_ptr = scratch;
    let title_ptr = scratch + 8;
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 40, 60, 180, 300).unwrap();
    write_ppc_pstring(&mut loaded.memory, title_ptr, b"CreationTest");
    let items = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &[0xff, 0xff],
    );
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = bounds_ptr;
    loaded.cpu.gpr[5] = title_ptr;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = 5;
    loaded.cpu.gpr[8] = u32::MAX;
    loaded.cpu.gpr[9] = 1;
    loaded.cpu.gpr[10] = 0x1234_5678;
    loaded
        .memory
        .write_u32_be(
            ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT)
                .unwrap(),
            items,
        )
        .unwrap();

    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewDialog);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    assert_eq!(*loaded.current_gworld, dialog);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + PPC_CWINDOW_WINDOW_KIND_OFFSET),
        Some(2)
    );
    assert_eq!(
        loaded.memory.read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET),
        Some(items)
    );

    // 3. NewFeaturesDialog:
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewFeaturesDialog);
    let feat_dialog = loaded.cpu.gpr[3];
    assert_ne!(feat_dialog, 0);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(feat_dialog + PPC_CWINDOW_WINDOW_KIND_OFFSET),
        Some(2)
    );

    // 4. Verify PEF execution using DialogsLib and CarbonLib
    for (lib, symbol) in [
        (b"DialogsLib".as_slice(), b"GetNewDialog".as_slice()),
        (b"CarbonLib".as_slice(), b"GetNewDialog".as_slice()),
        (b"DialogsLib".as_slice(), b"NewDialog".as_slice()),
        (b"CarbonLib".as_slice(), b"NewDialog".as_slice()),
        (b"DialogsLib".as_slice(), b"NewColorDialog".as_slice()),
        (b"CarbonLib".as_slice(), b"NewColorDialog".as_slice()),
        (b"DialogsLib".as_slice(), b"NewCDialog".as_slice()),
        (b"CarbonLib".as_slice(), b"NewCDialog".as_slice()),
        (b"DialogsLib".as_slice(), b"NewFeaturesDialog".as_slice()),
        (b"CarbonLib".as_slice(), b"NewFeaturesDialog".as_slice()),
    ] {
        let pef = synthetic_pef_with_library_import(lib, symbol);
        let mut loaded_app = load_pef_application(&pef).unwrap();
        loaded_app.cpu.gpr[3] = 0;
        let probe = loaded_app.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
    }
}

#[test]
fn dialog_preloading_filter_sound_and_init_commands_dispatch_with_canonical_evaluation() {
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"InitDialogs");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 128]);

    // 1. CouldDialog and FreeDialog
    loaded.cpu.gpr[3] = 128;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CouldDialog);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FreeDialog);

    // 2. CouldAlert and FreeAlert
    loaded.cpu.gpr[3] = 128;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CouldAlert);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FreeAlert);

    // 3. ErrorSound:
    // 3a. Set sound procedure pointer
    loaded.cpu.gpr[3] = 0x1122_3344;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ErrorSound);
    assert_eq!(
        loaded
            .memory
            .read_u32_be(crate::memory::globals::addr::DA_BEEPER),
        Some(0x1122_3344)
    );

    // 3b. Set sound procedure pointer to 0 (silent)
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ErrorSound);
    assert_eq!(
        loaded
            .memory
            .read_u32_be(crate::memory::globals::addr::DA_BEEPER),
        Some(0)
    );

    // 4. GetStdFilterProc:
    loaded.cpu.gpr[3] = scratch;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetStdFilterProc);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(
        loaded.memory.read_u32_be(scratch),
        Some(PPC_STD_FILTER_TVECTOR)
    );

    // 5. StdFilterProc:
    run_test_import(&mut loaded, PpcImportDispatcherTarget::StdFilterProc);
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 6. InitDialogs:
    use crate::memory::globals::addr;
    loaded.memory.write_u32_be(addr::RESUME_PROC, 0xDEAD_BEEF).unwrap();
    loaded.memory.write_u32_be(addr::DA_BEEPER, 0x00AA_BBCC).unwrap();
    loaded.memory.write_u16_be(addr::ALERT_STAGE, 3).unwrap();
    loaded.memory.write_u16_be(addr::DLG_FONT, 5).unwrap();
    loaded.cpu.gpr[3] = 0x5566_7788;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InitDialogs);
    assert_eq!(loaded.memory.read_u32_be(addr::RESUME_PROC), Some(0x5566_7788));
    assert_eq!(loaded.memory.read_u32_be(addr::DA_BEEPER), Some(0));
    assert_eq!(
        loaded.memory.read_u16_be(addr::ALERT_STAGE),
        Some(crate::dialog_manager::INITIAL_ALERT_STAGE)
    );
    assert_eq!(loaded.memory.read_u16_be(addr::DLG_FONT), Some(0));

    // 7. Verify PEF execution using DialogsLib and CarbonLib
    for (lib, symbol) in [
        (b"DialogsLib".as_slice(), b"CouldDialog".as_slice()),
        (b"CarbonLib".as_slice(), b"CouldDialog".as_slice()),
        (b"DialogsLib".as_slice(), b"FreeDialog".as_slice()),
        (b"CarbonLib".as_slice(), b"FreeDialog".as_slice()),
        (b"DialogsLib".as_slice(), b"CouldAlert".as_slice()),
        (b"CarbonLib".as_slice(), b"CouldAlert".as_slice()),
        (b"DialogsLib".as_slice(), b"FreeAlert".as_slice()),
        (b"CarbonLib".as_slice(), b"FreeAlert".as_slice()),
        (b"DialogsLib".as_slice(), b"ErrorSound".as_slice()),
        (b"CarbonLib".as_slice(), b"ErrorSound".as_slice()),
        (b"DialogsLib".as_slice(), b"StdFilterProc".as_slice()),
        (b"CarbonLib".as_slice(), b"StdFilterProc".as_slice()),
        (b"DialogsLib".as_slice(), b"GetStdFilterProc".as_slice()),
        (b"CarbonLib".as_slice(), b"GetStdFilterProc".as_slice()),
        (b"DialogsLib".as_slice(), b"InitDialogs".as_slice()),
        (b"CarbonLib".as_slice(), b"InitDialogs".as_slice()),
    ] {
        let pef = synthetic_pef_with_library_import(lib, symbol);
        let mut loaded_app = load_pef_application(&pef).unwrap();
        loaded_app.cpu.gpr[3] = 0;
        let probe = loaded_app.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
    }
}

#[test]
fn dialog_control_conversion_and_lowmem_commands_dispatch_with_canonical_evaluation() {
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"GetDialogItemAsControl");
    let mut loaded = load_pef_application(&pef).unwrap();
    let output = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(output, vec![0; 4]);

    // Construct dialog DITL with 2 items:
    // Item 1: Button with control handle 0x1234
    // Item 2: StaticText (non-control)
    let mut ditl = 1i16.to_be_bytes().to_vec();
    let mut item1 = vec![0; 16];
    item1[0..4].copy_from_slice(&0x1234u32.to_be_bytes());
    item1[12] = PPC_DIALOG_ITEM_BUTTON;
    item1[13] = 2;
    item1[14..16].copy_from_slice(b"OK");
    ditl.extend(item1);

    let mut item2 = vec![0; 18];
    item2[0..4].copy_from_slice(&0u32.to_be_bytes());
    item2[12] = PPC_DIALOG_ITEM_STATIC_TEXT;
    item2[13] = 4;
    item2[14..18].copy_from_slice(b"Text");
    ditl.extend(item2);

    let items = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl,
    );
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_DIALOG_ITEMS_OFFSET, items)
        .unwrap();

    // 1. GetDialogItemAsControl on button item (item 1) -> success
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = output;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItemAsControl);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u32_be(output), Some(0x1234));

    // 2. GetDialogItemAsControl on static text item (item 2) -> paramErr
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 2;
    loaded.cpu.gpr[5] = output;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItemAsControl);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 3. GetDialogItemAsControl on invalid item (item 99) -> paramErr
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 99;
    loaded.cpu.gpr[5] = output;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItemAsControl);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 4. GetDialogItemAsControl with NULL dialog -> paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = output;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItemAsControl);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 5. LMSetResumeProc / LMGetResumeProc
    loaded.cpu.gpr[3] = 0x1122_3344;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMSetResumeProc);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMGetResumeProc);
    assert_eq!(loaded.cpu.gpr[3], 0x1122_3344);

    // 6. LMSetACount / LMGetACount
    loaded.cpu.gpr[3] = 3;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMSetACount);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMGetACount);
    assert_eq!(loaded.cpu.gpr[3] as i16, 3);

    // 7. LMSetANumber / LMGetANumber
    loaded.cpu.gpr[3] = 42;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMSetANumber);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMGetANumber);
    assert_eq!(loaded.cpu.gpr[3] as i16, 42);

    // 8. LMSetDABeeper / LMGetDABeeper
    loaded.cpu.gpr[3] = 0xAABB_CCDD;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMSetDABeeper);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMGetDABeeper);
    assert_eq!(loaded.cpu.gpr[3], 0xAABB_CCDD);

    // 9. LMGetDAStrings
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMGetDAStrings);
    assert_eq!(loaded.cpu.gpr[3], crate::memory::globals::addr::DA_STRINGS);

    // 10. LMSetDlgFont / LMGetDlgFont
    loaded.cpu.gpr[3] = 12;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMSetDlgFont);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LMGetDlgFont);
    assert_eq!(loaded.cpu.gpr[3] as i16, 12);

    // 11. Synthetic PEF execution for all 12 symbols across DialogsLib and CarbonLib
    for (lib, symbol) in [
        (b"DialogsLib".as_slice(), b"GetDialogItemAsControl".as_slice()),
        (b"CarbonLib".as_slice(), b"GetDialogItemAsControl".as_slice()),
        (b"DialogsLib".as_slice(), b"LMSetResumeProc".as_slice()),
        (b"CarbonLib".as_slice(), b"LMSetResumeProc".as_slice()),
        (b"DialogsLib".as_slice(), b"LMGetResumeProc".as_slice()),
        (b"CarbonLib".as_slice(), b"LMGetResumeProc".as_slice()),
        (b"DialogsLib".as_slice(), b"LMSetACount".as_slice()),
        (b"CarbonLib".as_slice(), b"LMSetACount".as_slice()),
        (b"DialogsLib".as_slice(), b"LMGetACount".as_slice()),
        (b"CarbonLib".as_slice(), b"LMGetACount".as_slice()),
        (b"DialogsLib".as_slice(), b"LMSetANumber".as_slice()),
        (b"CarbonLib".as_slice(), b"LMSetANumber".as_slice()),
        (b"DialogsLib".as_slice(), b"LMGetANumber".as_slice()),
        (b"CarbonLib".as_slice(), b"LMGetANumber".as_slice()),
        (b"DialogsLib".as_slice(), b"LMSetDABeeper".as_slice()),
        (b"CarbonLib".as_slice(), b"LMSetDABeeper".as_slice()),
        (b"DialogsLib".as_slice(), b"LMGetDABeeper".as_slice()),
        (b"CarbonLib".as_slice(), b"LMGetDABeeper".as_slice()),
        (b"DialogsLib".as_slice(), b"LMGetDAStrings".as_slice()),
        (b"CarbonLib".as_slice(), b"LMGetDAStrings".as_slice()),
        (b"DialogsLib".as_slice(), b"LMSetDlgFont".as_slice()),
        (b"CarbonLib".as_slice(), b"LMSetDlgFont".as_slice()),
        (b"DialogsLib".as_slice(), b"LMGetDlgFont".as_slice()),
        (b"CarbonLib".as_slice(), b"LMGetDlgFont".as_slice()),
    ] {
        let pef = synthetic_pef_with_library_import(lib, symbol);
        let mut loaded_app = load_pef_application(&pef).unwrap();
        loaded_app.cpu.gpr[3] = 0;
        let probe = loaded_app.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
    }
}

#[test]
fn dialog_keyboard_focus_textedit_paramtext_and_timeout_dispatch_with_canonical_evaluation() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"GetDialogKeyboardFocusItem");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(dialog_ptr, vec![0; 256]);

    // 1. GetDialogKeyboardFocusItem:
    // 1a. NULL dialog returns 0
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 1b. Dialog with editField = -1 (no field active) returns 0
    loaded
        .memory
        .write_u16_be(dialog_ptr + PPC_DIALOG_EDIT_FIELD_OFFSET, (-1i16) as u16)
        .unwrap();
    loaded.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 1c. Dialog with editField = 0 (item 1 has focus) returns 1
    loaded
        .memory
        .write_u16_be(dialog_ptr + PPC_DIALOG_EDIT_FIELD_OFFSET, 0)
        .unwrap();
    loaded.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);

    // 1d. Dialog with editField = 2 (item 3 has focus) returns 3
    loaded
        .memory
        .write_u16_be(dialog_ptr + PPC_DIALOG_EDIT_FIELD_OFFSET, 2)
        .unwrap();
    loaded.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogKeyboardFocusItem,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 3);

    // 2. SetDialogKeyboardFocusItem:
    // 2a. NULL dialog returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 2b. Setting item 2 sets editField = 1 and returns noErr
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 2;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog_ptr + PPC_DIALOG_EDIT_FIELD_OFFSET),
        Some(1)
    );

    // 2c. Clearing focus with item 0 sets editField = -1 and returns noErr
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::SetDialogKeyboardFocusItem,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog_ptr + PPC_DIALOG_EDIT_FIELD_OFFSET)
            .map(|f| f as i16),
        Some(-1)
    );

    // 3. GetDialogTextEditHandle:
    // 3a. NULL dialog returns 0
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogTextEditHandle,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 3b. Dialog with textH returns textH handle
    let fake_te_handle = 0x55AA_1234;
    loaded
        .memory
        .write_u32_be(dialog_ptr + PPC_DIALOG_TEXT_HANDLE_OFFSET, fake_te_handle)
        .unwrap();
    loaded.cpu.gpr[3] = dialog_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogTextEditHandle,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], fake_te_handle);

    // 4. GetParamText:
    let out_buf0 = PPC_DATA_BASE + 0x2000;
    let out_buf1 = PPC_DATA_BASE + 0x2100;
    let out_buf3 = PPC_DATA_BASE + 0x2200;
    loaded.memory.add_region(out_buf0, vec![0; 256]);
    loaded.memory.add_region(out_buf1, vec![0; 256]);
    loaded.memory.add_region(out_buf3, vec![0; 256]);

    loaded.param_text.set_slot(0, b"First".to_vec());
    loaded.param_text.set_slot(1, b"SecondParam".to_vec());
    loaded.param_text.set_slot(2, b"ThirdUnqueried".to_vec());
    loaded.param_text.set_slot(3, b"FourthParamText".to_vec());

    loaded.cpu.gpr[3] = out_buf0;
    loaded.cpu.gpr[4] = out_buf1;
    loaded.cpu.gpr[5] = 0; // NULL pointer for param2
    loaded.cpu.gpr[6] = out_buf3;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetParamText,
        ),
    );
    // Verify Pascal strings written to out_buf0, out_buf1, out_buf3
    assert_eq!(loaded.memory.read_u8(out_buf0), Some(5));
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, out_buf0),
        Some(b"First".to_vec())
    );
    assert_eq!(loaded.memory.read_u8(out_buf1), Some(11));
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, out_buf1),
        Some(b"SecondParam".to_vec())
    );
    assert_eq!(loaded.memory.read_u8(out_buf3), Some(15));
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, out_buf3),
        Some(b"FourthParamText".to_vec())
    );

    // 5. SetDialogTimeout & GetDialogTimeout:
    // 5a. SetDialogTimeout with NULL dialog returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = 45;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::SetDialogTimeout,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 5b. SetDialogTimeout with valid dialog records button and duration
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 2; // button 2 (Cancel)
    loaded.cpu.gpr[5] = 60; // 60 seconds
    loaded.set_tick_count(1200);
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::SetDialogTimeout,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    // 5c. GetDialogTimeout with NULL dialog returns paramErr
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogTimeout,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 5d. GetDialogTimeout reads back button, seconds, and remaining duration
    let out_btn = PPC_DATA_BASE + 0x2300;
    let out_secs = PPC_DATA_BASE + 0x2304;
    let out_rem = PPC_DATA_BASE + 0x2308;
    loaded.memory.add_region(out_btn, vec![0; 16]);

    // Advance 600 ticks (10 seconds elapsed out of 60)
    loaded.set_tick_count(1800);
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = out_btn;
    loaded.cpu.gpr[5] = out_secs;
    loaded.cpu.gpr[6] = out_rem;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogTimeout,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u16_be(out_btn), Some(2));
    assert_eq!(loaded.memory.read_u32_be(out_secs), Some(60));
    assert_eq!(loaded.memory.read_u32_be(out_rem), Some(50));

    // 5e. GetDialogTimeout with NULL out pointers succeeds without writing
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogTimeout,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    // 6. Synthetic PEF execution for all 6 routines across all four libraries
    for (lib, symbol) in [
        (
            b"InterfaceLib".as_slice(),
            b"GetDialogKeyboardFocusItem".as_slice(),
        ),
        (
            b"AppearanceLib".as_slice(),
            b"GetDialogKeyboardFocusItem".as_slice(),
        ),
        (
            b"DialogsLib".as_slice(),
            b"GetDialogKeyboardFocusItem".as_slice(),
        ),
        (
            b"CarbonLib".as_slice(),
            b"GetDialogKeyboardFocusItem".as_slice(),
        ),
        (
            b"InterfaceLib".as_slice(),
            b"SetDialogKeyboardFocusItem".as_slice(),
        ),
        (
            b"AppearanceLib".as_slice(),
            b"SetDialogKeyboardFocusItem".as_slice(),
        ),
        (
            b"DialogsLib".as_slice(),
            b"SetDialogKeyboardFocusItem".as_slice(),
        ),
        (
            b"CarbonLib".as_slice(),
            b"SetDialogKeyboardFocusItem".as_slice(),
        ),
        (
            b"InterfaceLib".as_slice(),
            b"GetDialogTextEditHandle".as_slice(),
        ),
        (
            b"AppearanceLib".as_slice(),
            b"GetDialogTextEditHandle".as_slice(),
        ),
        (
            b"DialogsLib".as_slice(),
            b"GetDialogTextEditHandle".as_slice(),
        ),
        (
            b"CarbonLib".as_slice(),
            b"GetDialogTextEditHandle".as_slice(),
        ),
        (b"InterfaceLib".as_slice(), b"GetParamText".as_slice()),
        (b"AppearanceLib".as_slice(), b"GetParamText".as_slice()),
        (b"DialogsLib".as_slice(), b"GetParamText".as_slice()),
        (b"CarbonLib".as_slice(), b"GetParamText".as_slice()),
        (b"InterfaceLib".as_slice(), b"SetDialogTimeout".as_slice()),
        (b"AppearanceLib".as_slice(), b"SetDialogTimeout".as_slice()),
        (b"DialogsLib".as_slice(), b"SetDialogTimeout".as_slice()),
        (b"CarbonLib".as_slice(), b"SetDialogTimeout".as_slice()),
        (b"InterfaceLib".as_slice(), b"GetDialogTimeout".as_slice()),
        (b"AppearanceLib".as_slice(), b"GetDialogTimeout".as_slice()),
        (b"DialogsLib".as_slice(), b"GetDialogTimeout".as_slice()),
        (b"CarbonLib".as_slice(), b"GetDialogTimeout".as_slice()),
    ] {
        let pef = synthetic_pef_with_library_import(lib, symbol);
        let mut loaded_app = load_pef_application(&pef).unwrap();
        loaded_app.cpu.gpr[3] = 0;
        let probe = loaded_app.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
    }
}

#[test]
fn standard_alert_sheet_and_event_mask_dispatch_with_canonical_evaluation() {
    let dialog_ptr = PPC_DATA_BASE + 0x1000;
    let out_buf = PPC_DATA_BASE + 0x2000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"GetModalDialogEventMask");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(dialog_ptr, vec![0; 256]);
    loaded.memory.add_region(out_buf, vec![0; 256]);

    // 1. GetModalDialogEventMask and SetModalDialogEventMask
    // 1a. NULL dialog returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetModalDialogEventMask,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 1b. NULL outMask returns paramErr
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetModalDialogEventMask,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 1c. Valid dialog returns default event mask (0xFFFF)
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetModalDialogEventMask,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u16_be(out_buf), Some(0xFFFF));

    // 1d. SetModalDialogEventMask: NULL dialog returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0x01FF;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::SetModalDialogEventMask,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 1e. SetModalDialogEventMask: sets mask to 0x01FF
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0x01FF;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::SetModalDialogEventMask,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    // 1f. GetModalDialogEventMask reads back 0x01FF
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetModalDialogEventMask,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u16_be(out_buf), Some(0x01FF));

    // 2. GetStandardAlertDefaultParams
    // 2a. NULL param_ptr returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 2b. Unsupported version != 1 returns paramErr
    loaded.cpu.gpr[3] = out_buf;
    loaded.cpu.gpr[4] = 2;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 2c. Valid param_ptr with version 1 populates record
    loaded.cpu.gpr[3] = out_buf;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetStandardAlertDefaultParams,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u32_be(out_buf), Some(1)); // version 1
    assert_eq!(loaded.memory.read_u16_be(out_buf + 20), Some(1)); // defaultButton = 1 (OK)
    assert_eq!(loaded.memory.read_u16_be(out_buf + 22), Some(0)); // cancelButton = 0

    // 3. FlashDialogControl
    // 3a. NULL dialog returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::FlashDialogControl,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 3b. item <= 0 returns paramErr
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::FlashDialogControl,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 3c. Valid dialog and item returns preserve (gpr[3] unchanged)
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 2;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::FlashDialogControl,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], dialog_ptr);

    // 4. SetDialogFilter
    // 4a. NULL dialog returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0x1234;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::SetDialogFilter,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 4b. Valid dialog returns noErr
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0x1234;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::SetDialogFilter,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    // 5. CreateStandardAlert & CreateStandardSheet validation
    // 5a. NULL outAlert returns paramErr
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::CreateStandardAlert,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    loaded.cpu.gpr[7] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::CreateStandardSheet,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 6. RunStandardAlert
    // 6a. NULL dialog returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::RunStandardAlert,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 6b. NULL outItemHit returns paramErr
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::RunStandardAlert,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 6c. Valid dialog returns hit item
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::RunStandardAlert,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u16_be(out_buf), Some(1));

    // 7. CloseStandardSheet
    // 7a. NULL sheet returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 100;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::CloseStandardSheet,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 7b. Valid sheet writes result command and returns noErr
    let sheet_ptr = PPC_DATA_BASE + 0x3000;
    loaded.memory.add_region(sheet_ptr, vec![0; 256]);
    loaded.cpu.gpr[3] = sheet_ptr;
    loaded.cpu.gpr[4] = 42;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::CloseStandardSheet,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(
        loaded
            .memory
            .read_u32_be(sheet_ptr + crate::dialog_manager::DIALOG_STANDARD_SHEET_COMMAND_OFFSET),
        Some(42)
    );

    // 8. GetDialogItemInit
    // 8a. NULL dialog returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = out_buf;
    loaded.cpu.gpr[6] = out_buf + 4;
    loaded.cpu.gpr[7] = out_buf + 8;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogItemInit,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 8b. item <= 0 returns paramErr
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = out_buf;
    loaded.cpu.gpr[6] = out_buf + 4;
    loaded.cpu.gpr[7] = out_buf + 8;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogItemInit,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 8c. Item not found on empty dialog returns paramErr
    loaded.cpu.gpr[3] = dialog_ptr;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = out_buf;
    loaded.cpu.gpr[6] = out_buf + 4;
    loaded.cpu.gpr[7] = out_buf + 8;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogItemInit,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 9. All 10 operations bind cleanly across InterfaceLib, AppearanceLib, DialogsLib, and CarbonLib
    for (lib, symbol) in [
        (b"InterfaceLib".as_slice(), b"CloseStandardSheet".as_slice()),
        (b"AppearanceLib".as_slice(), b"CloseStandardSheet".as_slice()),
        (b"DialogsLib".as_slice(), b"CloseStandardSheet".as_slice()),
        (b"CarbonLib".as_slice(), b"CloseStandardSheet".as_slice()),
        (b"InterfaceLib".as_slice(), b"CreateStandardAlert".as_slice()),
        (b"AppearanceLib".as_slice(), b"CreateStandardAlert".as_slice()),
        (b"DialogsLib".as_slice(), b"CreateStandardAlert".as_slice()),
        (b"CarbonLib".as_slice(), b"CreateStandardAlert".as_slice()),
        (b"InterfaceLib".as_slice(), b"CreateStandardSheet".as_slice()),
        (b"AppearanceLib".as_slice(), b"CreateStandardSheet".as_slice()),
        (b"DialogsLib".as_slice(), b"CreateStandardSheet".as_slice()),
        (b"CarbonLib".as_slice(), b"CreateStandardSheet".as_slice()),
        (b"InterfaceLib".as_slice(), b"FlashDialogControl".as_slice()),
        (b"AppearanceLib".as_slice(), b"FlashDialogControl".as_slice()),
        (b"DialogsLib".as_slice(), b"FlashDialogControl".as_slice()),
        (b"CarbonLib".as_slice(), b"FlashDialogControl".as_slice()),
        (b"InterfaceLib".as_slice(), b"GetDialogItemInit".as_slice()),
        (b"AppearanceLib".as_slice(), b"GetDialogItemInit".as_slice()),
        (b"DialogsLib".as_slice(), b"GetDialogItemInit".as_slice()),
        (b"CarbonLib".as_slice(), b"GetDialogItemInit".as_slice()),
        (b"InterfaceLib".as_slice(), b"GetModalDialogEventMask".as_slice()),
        (b"AppearanceLib".as_slice(), b"GetModalDialogEventMask".as_slice()),
        (b"DialogsLib".as_slice(), b"GetModalDialogEventMask".as_slice()),
        (b"CarbonLib".as_slice(), b"GetModalDialogEventMask".as_slice()),
        (b"InterfaceLib".as_slice(), b"GetStandardAlertDefaultParams".as_slice()),
        (b"AppearanceLib".as_slice(), b"GetStandardAlertDefaultParams".as_slice()),
        (b"DialogsLib".as_slice(), b"GetStandardAlertDefaultParams".as_slice()),
        (b"CarbonLib".as_slice(), b"GetStandardAlertDefaultParams".as_slice()),
        (b"InterfaceLib".as_slice(), b"RunStandardAlert".as_slice()),
        (b"AppearanceLib".as_slice(), b"RunStandardAlert".as_slice()),
        (b"DialogsLib".as_slice(), b"RunStandardAlert".as_slice()),
        (b"CarbonLib".as_slice(), b"RunStandardAlert".as_slice()),
        (b"InterfaceLib".as_slice(), b"SetDialogFilter".as_slice()),
        (b"AppearanceLib".as_slice(), b"SetDialogFilter".as_slice()),
        (b"DialogsLib".as_slice(), b"SetDialogFilter".as_slice()),
        (b"CarbonLib".as_slice(), b"SetDialogFilter".as_slice()),
        (b"InterfaceLib".as_slice(), b"SetModalDialogEventMask".as_slice()),
        (b"AppearanceLib".as_slice(), b"SetModalDialogEventMask".as_slice()),
        (b"DialogsLib".as_slice(), b"SetModalDialogEventMask".as_slice()),
        (b"CarbonLib".as_slice(), b"SetModalDialogEventMask".as_slice()),
    ] {
        let pef = synthetic_pef_with_library_import(lib, symbol);
        let mut loaded_app = load_pef_application(&pef).unwrap();
        loaded_app.cpu.gpr[3] = 0;
        let probe = loaded_app.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
    }
}

#[test]
fn dialog_auto_positioning_and_cursor_tracking_dispatch_with_canonical_evaluation() {
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    let parent_bounds_ptr = PPC_DATA_BASE + 0x1100;
    let out_buf = PPC_DATA_BASE + 0x2000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"AutoPositionDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    loaded.memory.add_region(parent_bounds_ptr, vec![0; 32]);
    loaded.memory.add_region(out_buf, vec![0; 256]);

    let dialog = window_manager::create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (40, 50, 140, 250),
        0,
        true,
        u32::MAX,
    );
    let parent_window = window_manager::create_test_cwindow(
        &mut loaded,
        parent_bounds_ptr,
        (100, 150, 400, 550),
        0,
        true,
        u32::MAX,
    );

    // 1. AutoPositionDialog validation
    // 1a. NULL dialog returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::AutoPositionDialog,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 1b. Invalid position method 0 returns paramErr
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::AutoPositionDialog,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 1c. Invalid position method > 9 returns paramErr
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 10;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::AutoPositionDialog,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 1d. Valid AutoPositionDialog centering on main screen (method 1 / kWindowCenterOnMainScreen)
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::AutoPositionDialog,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    let centered_bounds =
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    assert_eq!(centered_bounds, (260, 300, 360, 500));

    // 1e. Classic position code 0x280A (center main screen) also centers on main screen
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0x280A;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::AutoPositionDialog,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog),
        Some((260, 300, 360, 500))
    );

    // 1f. AutoPositionDialog staggering relative to parent window (method 6 / kWindowStaggerParentWindow)
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = parent_window;
    loaded.cpu.gpr[5] = 6;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::AutoPositionDialog,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    let staggered_bounds =
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    assert_eq!(staggered_bounds, (128, 178, 228, 378));

    // 1g. Classic position code 0xB80A (stagger parent window)
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = parent_window;
    loaded.cpu.gpr[5] = 0xB80A;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::AutoPositionDialog,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog),
        Some((128, 178, 228, 378))
    );

    // 2. Cursor tracking: SetDialogTracksCursor, GetDialogTracksCursor, IsDialogTracksCursor
    let cursor_dialog = PPC_DATA_BASE + 0x3000;
    loaded.memory.add_region(cursor_dialog, vec![0; 256]);

    // 2a. IsDialogTracksCursor on NULL returns 0 (false)
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::IsDialogTracksCursor,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 2b. IsDialogTracksCursor initially returns 0 (false)
    loaded.cpu.gpr[3] = cursor_dialog;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::IsDialogTracksCursor,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // 2c. GetDialogTracksCursor on NULL dialog returns noErr (global setting)
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogTracksCursor,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u8(out_buf), Some(0));

    // 2d. GetDialogTracksCursor with unwritable output pointer returns paramErr
    loaded.cpu.gpr[3] = cursor_dialog;
    loaded.cpu.gpr[4] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogTracksCursor,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 2e. GetDialogTracksCursor initially returns noErr with 0 (false)
    loaded.cpu.gpr[3] = cursor_dialog;
    loaded.cpu.gpr[4] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogTracksCursor,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u8(out_buf), Some(0));

    // 2f. SetDialogTracksCursor on NULL returns noErr (sets tracking for all dialogs)
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogTracksCursor);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    // 2g. SetDialogTracksCursor to true
    loaded.cpu.gpr[3] = cursor_dialog;
    loaded.cpu.gpr[4] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogTracksCursor);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    // 2h. IsDialogTracksCursor now returns 1 (true)
    loaded.cpu.gpr[3] = cursor_dialog;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::IsDialogTracksCursor,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);

    // 2i. GetDialogTracksCursor now writes 1 (true)
    loaded.cpu.gpr[3] = cursor_dialog;
    loaded.cpu.gpr[4] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogTracksCursor,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u8(out_buf), Some(1));

    // 2j. SetDialogTracksCursor to false
    loaded.cpu.gpr[3] = cursor_dialog;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogTracksCursor);
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    // 2k. IsDialogTracksCursor and GetDialogTracksCursor reflect false again
    loaded.cpu.gpr[3] = cursor_dialog;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::IsDialogTracksCursor,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    loaded.cpu.gpr[3] = cursor_dialog;
    loaded.cpu.gpr[4] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogTracksCursor,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u8(out_buf), Some(0));

    // 3. Synthetic PEF binding across InterfaceLib, AppearanceLib, DialogsLib, and CarbonLib
    for (lib, symbol) in [
        (b"InterfaceLib".as_slice(), b"AutoPositionDialog".as_slice()),
        (b"AppearanceLib".as_slice(), b"AutoPositionDialog".as_slice()),
        (b"DialogsLib".as_slice(), b"AutoPositionDialog".as_slice()),
        (b"CarbonLib".as_slice(), b"AutoPositionDialog".as_slice()),
        (b"InterfaceLib".as_slice(), b"PositionDialog".as_slice()),
        (b"AppearanceLib".as_slice(), b"PositionDialog".as_slice()),
        (b"DialogsLib".as_slice(), b"PositionDialog".as_slice()),
        (b"CarbonLib".as_slice(), b"PositionDialog".as_slice()),
        (b"InterfaceLib".as_slice(), b"GetDialogTracksCursor".as_slice()),
        (b"AppearanceLib".as_slice(), b"GetDialogTracksCursor".as_slice()),
        (b"DialogsLib".as_slice(), b"GetDialogTracksCursor".as_slice()),
        (b"CarbonLib".as_slice(), b"GetDialogTracksCursor".as_slice()),
        (b"InterfaceLib".as_slice(), b"IsDialogTracksCursor".as_slice()),
        (b"AppearanceLib".as_slice(), b"IsDialogTracksCursor".as_slice()),
        (b"DialogsLib".as_slice(), b"IsDialogTracksCursor".as_slice()),
        (b"CarbonLib".as_slice(), b"IsDialogTracksCursor".as_slice()),
    ] {
        let pef = synthetic_pef_with_library_import(lib, symbol);
        let mut loaded_app = load_pef_application(&pef).unwrap();
        loaded_app.cpu.gpr[3] = 0;
        let probe = loaded_app.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
    }
}

/// Expected bounds under the 68K Dialog Manager rule: auto-position against
/// the main screen minus the live MBarHeight.
fn expected_auto_position(
    loaded: &PpcLoadedApp,
    content: (i16, i16, i16, i16),
    position: u16,
    menu_bar_height: i32,
) -> (i16, i16, i16, i16) {
    let screen = loaded
        .gworlds
        .iter()
        .find(|record| record.port == PPC_MAIN_GWORLD);
    crate::dialog_manager::evaluate_dialog_position_bounds(
        content,
        position,
        Some(crate::dialog_manager::dialog_dbox_frame_rect(content)),
        None,
        screen.map_or(ppc_main_screen_width(), |record| record.width) as i32,
        screen.map_or(ppc_main_screen_height(), |record| record.height) as i32,
        menu_bar_height,
    )
}

#[test]
fn get_new_dialog_auto_positions_against_the_live_menu_bar_height() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    // A hidden menu bar: the application zeroed MBarHeight.
    loaded.memory.write_u16_be(PPC_MBAR_HEIGHT_ADDR, 0).unwrap();
    let mut dlog = vec![0; 24];
    dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    dlog[20] = 1;
    dlog[21] = b'T';
    // alertPositionMainScreen
    dlog[22..24].copy_from_slice(&0x300Au16.to_be_bytes());
    let mut ditl = vec![0; 22];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&26i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&190i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 5;
    ditl[16..21].copy_from_slice(b"Hello");
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    let expected = expected_auto_position(&loaded, (0, 0, 100, 200), 0x300A, 0);
    assert_ne!(
        expected,
        expected_auto_position(&loaded, (0, 0, 100, 200), 0x300A, 20),
        "the alert position must depend on the menu bar height"
    );
    assert_eq!(
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog),
        Some(expected)
    );
}

#[test]
fn get_new_dialog_alert_positions_on_the_front_parent_window() {
    // Xenia's key-assignment DLOG uses alertPositionParentWindow ($B00A)
    // over its "Xenia Controls" dialog. It must land over that window (as on
    // 68K), not near the top of the screen where it left a stale white hole.
    let parent_bounds_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(parent_bounds_ptr, vec![0; 32]);
    window_manager::create_test_cwindow(
        &mut loaded,
        parent_bounds_ptr,
        (180, 200, 420, 600),
        0,
        true,
        u32::MAX,
    );
    let mut dlog = vec![0; 24];
    for (offset, value) in [(0, 80i16), (2, 60), (4, 130), (6, 388)] {
        dlog[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    dlog[8..10].copy_from_slice(&1i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    dlog[20] = 1;
    dlog[21] = b'K';
    dlog[22..24].copy_from_slice(&0xB00Au16.to_be_bytes());
    let mut ditl = vec![0; 22];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&26i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&190i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 5;
    ditl[16..21].copy_from_slice(b"Hello");
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::MAX;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);

    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    // Centred horizontally on the parent; the 8px dBox frame's top sits a
    // fifth of the way down the parent's spare height. Same as 68K.
    assert_eq!(
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog),
        Some((222, 236, 272, 564))
    );
}

#[test]
fn get_new_dialog_uses_the_bounds_of_an_already_loaded_dlog() {
    // Five Stones loads its registration 'DLOG' with Get1Resource, centres
    // the template's rect on the screen with OffsetRect, then calls
    // GetNewDialog. GetNewDialog must see that edit, and must still read the
    // file once the block has been purged.
    let handle = PPC_DATA_BASE + 0x1000;
    let template = PPC_DATA_BASE + 0x1010;
    for (master_pointer, expected) in [(template, (80, 130, 180, 330)), (0, (20, 30, 120, 230))] {
        let pef = synthetic_pef_with_import(b"GetNewDialog");
        let mut loaded = load_pef_application(&pef).unwrap();
        let mut dlog = vec![0; 21];
        dlog[0..2].copy_from_slice(&20i16.to_be_bytes());
        dlog[2..4].copy_from_slice(&30i16.to_be_bytes());
        dlog[4..6].copy_from_slice(&120i16.to_be_bytes());
        dlog[6..8].copy_from_slice(&230i16.to_be_bytes());
        dlog[8..10].copy_from_slice(&1i16.to_be_bytes());
        dlog[10] = 1;
        dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
        let mut edited = dlog.clone();
        for (offset, value) in [(0, 80i16), (2, 130), (4, 180), (6, 330)] {
            edited[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
        }
        let mut region = vec![0; 0x40];
        region[0..4].copy_from_slice(&master_pointer.to_be_bytes());
        region[0x10..0x10 + edited.len()].copy_from_slice(&edited);
        loaded.memory.add_region(handle, region);
        let mut ditl = vec![0; 22];
        ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
        ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
        ditl[10..12].copy_from_slice(&26i16.to_be_bytes());
        ditl[12..14].copy_from_slice(&190i16.to_be_bytes());
        ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
        ditl[15] = 5;
        ditl[16..21].copy_from_slice(b"Hello");
        for (res_type, data, resource_handle) in [(*b"DLOG", dlog, handle), (*b"DITL", ditl, 0)] {
            let current_resource_refnum = *loaded.process_file_system.current_resource_file;
            loaded
                .process_file_system
                .push_vfs_resource(PpcVfsResourceRecord {
                    ref_num: current_resource_refnum,
                    path: String::new(),
                    res_type: u32::from_be_bytes(res_type),
                    res_id: 128,
                    name: Vec::new(),
                    data: data.into(),
                    raw_data: None,
                    raw_attrs: None,
                    attrs: 0,
                    handle: resource_handle,
                });
        }
        loaded.cpu.gpr[3] = 128;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        let dialog = loaded.cpu.gpr[3];
        assert_ne!(dialog, 0);
        assert_eq!(
            ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog),
            Some(expected),
            "master pointer ${master_pointer:08X}"
        );
    }
}

#[test]
fn auto_position_dialog_uses_the_live_menu_bar_height() {
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"AutoPositionDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let dialog = window_manager::create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (40, 50, 140, 250),
        0,
        true,
        u32::MAX,
    );
    // A taller-than-default menu bar.
    loaded
        .memory
        .write_u16_be(PPC_MBAR_HEIGHT_ADDR, 44)
        .unwrap();
    let content = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();

    // kWindowAlertPositionOnMainScreen
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 2;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::AutoPositionDialog,
        ),
    );

    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    let expected = expected_auto_position(&loaded, content, 2, 44);
    assert_ne!(expected, expected_auto_position(&loaded, content, 2, 20));
    assert_eq!(
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog),
        Some(expected)
    );
}

#[test]
fn dialog_sheet_window_filter_and_item_insertion_dispatch_with_canonical_evaluation() {
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    let parent_bounds_ptr = PPC_DATA_BASE + 0x1100;
    let out_buf = PPC_DATA_BASE + 0x2000;
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"ShowSheetWindow");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    loaded.memory.add_region(parent_bounds_ptr, vec![0; 32]);
    loaded.memory.add_region(out_buf, vec![0; 256]);

    let sheet_dialog = window_manager::create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (0, 0, 100, 200),
        0,
        false,
        u32::MAX,
    );
    let parent_window = window_manager::create_test_cwindow(
        &mut loaded,
        parent_bounds_ptr,
        (100, 100, 500, 700),
        0,
        true,
        u32::MAX,
    );

    // 1. GetDialogFilter & SetDialogFilter
    // 1a. GetDialogFilter error cases
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogFilter,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    loaded.cpu.gpr[3] = sheet_dialog;
    loaded.cpu.gpr[4] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogFilter,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 1b. SetDialogFilter stores filter and GetDialogFilter reads it back
    loaded.cpu.gpr[3] = sheet_dialog;
    loaded.cpu.gpr[4] = 0x1122_3344;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::SetDialogFilter,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    loaded.cpu.gpr[3] = sheet_dialog;
    loaded.cpu.gpr[4] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetDialogFilter,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u32_be(out_buf), Some(0x1122_3344));

    // 2. Sheet window routines
    // 2a. ShowSheetWindow NULL sheet returns paramErr
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = parent_window;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::ShowSheetWindow,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_PARAM_ERR);

    // 2b. ShowSheetWindow positions sheet and makes it visible
    loaded.cpu.gpr[3] = sheet_dialog;
    loaded.cpu.gpr[4] = parent_window;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::ShowSheetWindow,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u8(sheet_dialog + 104), Some(1));
    assert_eq!(
        loaded.memory.read_u32_be(sheet_dialog + crate::dialog_manager::DIALOG_SHEET_PARENT_OFFSET),
        Some(parent_window)
    );

    // 2c. GetSheetWindowParent reads parent window
    loaded.cpu.gpr[3] = sheet_dialog;
    loaded.cpu.gpr[4] = out_buf;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::GetSheetWindowParent,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u32_be(out_buf), Some(parent_window));

    // 2d. HideSheetWindow hides sheet
    loaded.cpu.gpr[3] = sheet_dialog;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::HideSheetWindow,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u8(sheet_dialog + 104), Some(0));

    // 3. InsertDialogItem & RemoveDialogItems
    let item1 = make_test_ditl_item(10, 10, 30, 80, b"OK");
    let ditl_bytes = make_test_ditl(&[item1]);
    let items_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &ditl_bytes,
    );
    loaded
        .memory
        .write_u32_be(sheet_dialog + PPC_DIALOG_ITEMS_OFFSET, items_handle)
        .unwrap();

    // 3a. CountDITL initially reports 1
    loaded.cpu.gpr[3] = sheet_dialog;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::CountDitl,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);

    // 3b. InsertDialogItem adds a second item
    let box_ptr = PPC_DATA_BASE + 0x3000;
    loaded.memory.add_region(box_ptr, vec![0; 16]);
    loaded.memory.write_u16_be(box_ptr, 10).unwrap();
    loaded.memory.write_u16_be(box_ptr + 2, 90).unwrap();
    loaded.memory.write_u16_be(box_ptr + 4, 30).unwrap();
    loaded.memory.write_u16_be(box_ptr + 6, 160).unwrap();

    loaded.cpu.gpr[3] = sheet_dialog;
    loaded.cpu.gpr[4] = 1; // after item 1
    loaded.cpu.gpr[5] = 4; // button
    loaded.cpu.gpr[6] = 0; // handle
    loaded.cpu.gpr[7] = box_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::InsertDialogItem,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    loaded.cpu.gpr[3] = sheet_dialog;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::CountDitl,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 2);

    // 3c. RemoveDialogItems removes the second item
    loaded.cpu.gpr[3] = sheet_dialog;
    loaded.cpu.gpr[4] = 2; // item 2
    loaded.cpu.gpr[5] = 1; // amount 1
    loaded.cpu.gpr[6] = 0; // dispose_data = false
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::RemoveDialogItems,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, PPC_NO_ERR);

    loaded.cpu.gpr[3] = sheet_dialog;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::CountDitl,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);

    // 4. Synthetic PEF binding across InterfaceLib, AppearanceLib, DialogsLib, and CarbonLib
    for (lib, symbol) in [
        (b"InterfaceLib".as_slice(), b"GetDialogFilter".as_slice()),
        (b"AppearanceLib".as_slice(), b"GetDialogFilter".as_slice()),
        (b"DialogsLib".as_slice(), b"GetDialogFilter".as_slice()),
        (b"CarbonLib".as_slice(), b"GetDialogFilter".as_slice()),
        (b"InterfaceLib".as_slice(), b"ShowSheetWindow".as_slice()),
        (b"AppearanceLib".as_slice(), b"ShowSheetWindow".as_slice()),
        (b"DialogsLib".as_slice(), b"ShowSheetWindow".as_slice()),
        (b"CarbonLib".as_slice(), b"ShowSheetWindow".as_slice()),
        (b"InterfaceLib".as_slice(), b"HideSheetWindow".as_slice()),
        (b"AppearanceLib".as_slice(), b"HideSheetWindow".as_slice()),
        (b"DialogsLib".as_slice(), b"HideSheetWindow".as_slice()),
        (b"CarbonLib".as_slice(), b"HideSheetWindow".as_slice()),
        (b"InterfaceLib".as_slice(), b"GetSheetWindowParent".as_slice()),
        (b"AppearanceLib".as_slice(), b"GetSheetWindowParent".as_slice()),
        (b"DialogsLib".as_slice(), b"GetSheetWindowParent".as_slice()),
        (b"CarbonLib".as_slice(), b"GetSheetWindowParent".as_slice()),
        (b"InterfaceLib".as_slice(), b"InsertDialogItem".as_slice()),
        (b"AppearanceLib".as_slice(), b"InsertDialogItem".as_slice()),
        (b"DialogsLib".as_slice(), b"InsertDialogItem".as_slice()),
        (b"CarbonLib".as_slice(), b"InsertDialogItem".as_slice()),
        (b"InterfaceLib".as_slice(), b"RemoveDialogItems".as_slice()),
        (b"AppearanceLib".as_slice(), b"RemoveDialogItems".as_slice()),
        (b"DialogsLib".as_slice(), b"RemoveDialogItems".as_slice()),
        (b"CarbonLib".as_slice(), b"RemoveDialogItems".as_slice()),
    ] {
        let pef = synthetic_pef_with_library_import(lib, symbol);
        let mut loaded_app = load_pef_application(&pef).unwrap();
        loaded_app.cpu.gpr[3] = 0;
        let probe = loaded_app.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
    }
}
#[test]
fn dialog_static_text_without_item_styles_uses_the_dialog_port_font() {
    // Antibody calls SetDialogFont and sizes its registration dialog's port
    // text; without an ictb its statText labels are drawn in that port font.
    let rightmost_ink = |port_font: Option<(i16, i16)>| {
        let mut loaded = load_pef_application_with_config(
            &synthetic_pef_with_import(b"GetNewDialog"),
            PpcLoadConfig {
                screen_depth: 16,
                ..PpcLoadConfig::default()
            },
        )
        .unwrap();
        let mut dlog = vec![0; 22];
        dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
        dlog[6..8].copy_from_slice(&300i16.to_be_bytes());
        dlog[10] = 1;
        dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
        let mut ditl = vec![0; 28];
        ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
        ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
        ditl[10..12].copy_from_slice(&30i16.to_be_bytes());
        ditl[12..14].copy_from_slice(&290i16.to_be_bytes());
        ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
        ditl[15] = 12;
        ditl[16..28].copy_from_slice(b"Organization");
        for (kind, data) in [
            (*b"DLOG", dlog),
            (*b"dctb", vec![0, 0, 0, 0, 0, 0, 0xff, 0xff]),
            (*b"DITL", ditl),
        ] {
            loaded
                .process_file_system
                .push_vfs_resource(PpcVfsResourceRecord {
                    ref_num: *loaded.process_file_system.current_resource_file,
                    path: String::new(),
                    res_type: u32::from_be_bytes(kind),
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
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
        let dialog = loaded.cpu.gpr[3];
        assert_ne!(dialog, 0);
        if let Some((font, size)) = port_font {
            loaded
                .memory
                .write_u16_be(dialog + PPC_CGRAF_PORT_TX_FONT_OFFSET, font as u16)
                .unwrap();
            loaded
                .memory
                .write_u16_be(dialog + PPC_CGRAF_PORT_TX_SIZE_OFFSET, size as u16)
                .unwrap();
        }
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        let white = PpcRgbColor {
            red: 0xffff,
            green: 0xffff,
            blue: 0xffff,
        };
        for y in 0..40 {
            for x in 0..300 {
                ppc_quickdraw_write_pixel(
                    &mut loaded.memory,
                    front,
                    (i32::from(bounds.1) + x, i32::from(bounds.0) + y),
                    white,
                );
            }
        }
        loaded.cpu.gpr[3] = dialog;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);
        let mut rightmost = None;
        for y in 10..30 {
            for x in 10..290 {
                if ppc_quickdraw_read_pixel(
                    &mut loaded.memory,
                    front,
                    (i32::from(bounds.1) + x, i32::from(bounds.0) + y),
                )
                .is_some_and(|pixel| pixel != 0x7fff)
                {
                    rightmost = rightmost.max(Some(x));
                }
            }
        }
        rightmost.expect("label ink")
    };

    let system = rightmost_ink(None);
    let geneva_9 = rightmost_ink(Some((3, 9)));
    assert!(
        geneva_9 + 10 < system,
        "Geneva 9 label ends at {geneva_9}, system font label at {system}"
    );
}

#[test]
fn dialog_item_styles_copy_named_font_resource_render_short_labels_and_dispose() {
    for caller_owned in [false, true] {
        let mut loaded = load_pef_application_with_config(
            &synthetic_pef_with_import(b"GetNewDialog"),
            PpcLoadConfig {
                screen_depth: 16,
                ..PpcLoadConfig::default()
            },
        )
        .unwrap();
        let mut dlog = vec![0; 22];
        dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
        dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
        dlog[10] = 1;
        // The item table follows DITL ID 129, not DLOG ID 128.
        dlog[18..20].copy_from_slice(&129i16.to_be_bytes());
        let mut ditl = vec![0; 20];
        ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
        ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
        ditl[10..12].copy_from_slice(&22i16.to_be_bytes());
        ditl[12..14].copy_from_slice(&100i16.to_be_bytes());
        ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
        ditl[15] = 4;
        ditl[16..20].copy_from_slice(b"Font");
        let mut styles = vec![0; 31];
        styles[0..2].copy_from_slice(&0xa00fu16.to_be_bytes());
        styles[2..4].copy_from_slice(&4u16.to_be_bytes());
        styles[4..6].copy_from_slice(&24u16.to_be_bytes());
        styles[7] = 1; // low byte of the resource font-style word
        styles[8..10].copy_from_slice(&9u16.to_be_bytes());
        styles[10..12].copy_from_slice(&0xffffu16.to_be_bytes()); // red text
        styles[16..22].fill(0xff); // white background
        styles[24..31].copy_from_slice(b"\x06Geneva");
        for (kind, id, data) in [
            (*b"DLOG", 128, dlog),
            (*b"dctb", 128, vec![0, 0, 0, 0, 0, 0, 0xff, 0xff]),
            (*b"DITL", 129, ditl),
            (*b"ictb", 129, styles.clone()),
        ] {
            loaded
                .process_file_system
                .push_vfs_resource(PpcVfsResourceRecord {
                    ref_num: *loaded.process_file_system.current_resource_file,
                    path: String::new(),
                    res_type: u32::from_be_bytes(kind),
                    res_id: id,
                    name: Vec::new(),
                    data: data.into(),
                    raw_data: None,
                    raw_attrs: None,
                    attrs: 0,
                    handle: 0,
                });
        }
        let storage = if caller_owned {
            let storage = PPC_DATA_BASE + 0x4000;
            loaded.memory.add_region(storage, vec![0xa5; 170 + 64]);
            storage
        } else {
            0
        };
        loaded.cpu.gpr[3] = 128;
        loaded.cpu.gpr[4] = storage;
        loaded.cpu.gpr[5] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
        let dialog = loaded.cpu.gpr[3];
        assert_ne!(dialog, 0);
        let owned = loaded
            .memory
            .read_u32_be(loaded.window_list.dialog_private_address(
                dialog,
                crate::dialog_manager::DIALOG_ITEM_STYLE_HANDLE_OFFSET,
            ))
            .unwrap();
        assert_ne!(owned, 0);
        assert_eq!(
            ppc_handle_bytes(&mut loaded.memory, &test_handle_records!(loaded), owned),
            Some(styles)
        );
        // A later resource-file change and original resource removal must not
        // alter the dialog-owned style table.
        loaded
            .process_file_system
            .with_resource_manager_mut(|manager| {
                manager
                    .vfs_resources
                    .retain(|r| r.res_type != u32::from_be_bytes(*b"ictb"));
                manager
                    .current_resource_file
                    .with_mut(|current| *current = 999);
            });
        loaded.cpu.gpr[3] = dialog;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        let red = 0x7c00;
        let mut red_pixels = 0;
        for y in 0..40 {
            for x in 0..120 {
                if ppc_quickdraw_read_pixel(
                    &mut loaded.memory,
                    front,
                    (i32::from(bounds.1) + x, i32::from(bounds.0) + y),
                ) == Some(red)
                {
                    assert!(
                        (10..22).contains(&y) && (10..100).contains(&x),
                        "styled text must remain clipped to its item"
                    );
                    red_pixels += 1;
                }
            }
        }
        assert!(
            red_pixels > 10,
            "9-point styled text must fit a 12-pixel-high item"
        );
        loaded.cpu.gpr[3] = dialog;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeDialog);
        assert!(!test_handle_records!(loaded)
            .iter()
            .any(|record| record.handle == owned));

        if caller_owned {
            assert_eq!(dialog, storage);
            assert!(!loaded.window_list.has_caller_dialog_private_storage(dialog));
            for offset in 170..234 {
                assert_eq!(loaded.memory.read_u8(storage + offset), Some(0xa5));
            }
        }
    }
}


#[test]
fn show_window_paints_a_revealed_dialog_with_its_dctb_content_color() {
    // Macintosh Toolbox Essentials (1992), pp. 4-91 and 6-159: a dctb with
    // the DLOG's ID becomes the dialog's window color table, and PaintOne
    // erases the revealed content with its wContentColor entry. Pro Pinball
    // shows a hidden plainDBox language dialog whose dctb content is #DDDDDD.
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"GetNewDialog"),
        PpcLoadConfig {
            screen_depth: 16,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&60i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&40i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&160i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&240i16.to_be_bytes());
    dlog[8..10].copy_from_slice(&2i16.to_be_bytes());
    dlog[10] = 0; // hidden until ShowWindow
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 20];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&22i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&100i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 4;
    ditl[16..20].copy_from_slice(b"Text");
    let dctb = vec![
        0, 0, 0, 0, // ctSeed
        0, 0, // ctFlags
        0, 0, // one entry
        0, 0, // wContentColor
        0xdd, 0xdd, 0xdd, 0xdd, 0xdd, 0xdd,
    ];
    for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl), (*b"dctb", dctb)] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: *loaded.process_file_system.current_resource_file,
                path: String::new(),
                res_type: u32::from_be_bytes(kind),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::MAX;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    let color_table = loaded
        .memory
        .read_u32_be(loaded.window_list.dialog_private_address(
            dialog,
            crate::dialog_manager::DIALOG_COLOR_TABLE_HANDLE_OFFSET,
        ))
        .unwrap();
    assert_ne!(color_table, 0);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let probe = (i32::from(bounds.1) + 150, i32::from(bounds.0) + 70);
    ppc_quickdraw_write_pixel(&mut loaded.memory, front, probe, PPC_RGB_BLACK);
    // The table follows the window even after the application changes
    // windowKind (WarCraft II's Startup Options sets its own kind).
    loaded
        .memory
        .write_u16_be(dialog + PPC_CWINDOW_WINDOW_KIND_OFFSET, 8)
        .unwrap();

    loaded.cpu.gpr[3] = dialog;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ShowWindow);

    let gray = 0xddu16 >> 3;
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, probe),
        Some((gray << 10) | (gray << 5) | gray)
    );
    loaded
        .memory
        .write_u16_be(
            dialog + PPC_CWINDOW_WINDOW_KIND_OFFSET,
            crate::dialog_manager::DIALOG_WINDOW_KIND,
        )
        .unwrap();
    loaded.cpu.gpr[3] = dialog;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeDialog);
    assert!(!test_handle_records!(loaded)
        .iter()
        .any(|record| record.handle == color_table));
}

#[test]
fn get_new_dialog_paints_a_visible_dialog_with_its_dctb_content_color() {
    // DialogMgr.a GetNewDialog (setUpCDialog) creates a dialog that has a
    // dctb invisible, calls SetWinColor, then ShowWindow, so a dialog whose
    // DLOG is visible appears already erased with the dctb content color.
    // Frog Xing's PPC shareware notice (altDBoxProc, content #FFFFCCCC)
    // came up white because the content was painted before the table was
    // attached.
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"GetNewDialog"),
        PpcLoadConfig {
            screen_depth: 16,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&60i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&40i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&160i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&240i16.to_be_bytes());
    dlog[8..10].copy_from_slice(&3i16.to_be_bytes()); // altDBoxProc
    dlog[10] = 1; // visible
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 20];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&22i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&100i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 4;
    ditl[16..20].copy_from_slice(b"Text");
    let dctb = vec![
        0, 0, 0, 0, // ctSeed
        0, 0, // ctFlags
        0, 0, // one entry
        0, 0, // wContentColor
        0xff, 0xff, 0xff, 0xff, 0xcc, 0xcc,
    ];
    for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl), (*b"dctb", dctb)] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: *loaded.process_file_system.current_resource_file,
                path: String::new(),
                res_type: u32::from_be_bytes(kind),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::MAX;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let probe = (i32::from(bounds.1) + 150, i32::from(bounds.0) + 70);
    let blue = 0xccu16 >> 3;
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, probe),
        Some((0x1f << 10) | (0x1f << 5) | blue)
    );
    // SetWinColor (WindowMgr.a) also makes the content color the port's
    // RGBBackColor, so the app's TETextBox/EraseRect calls erase to it.
    let (_, back) = ppc_port_rgb_colors(&mut loaded.memory, dialog).unwrap();
    assert_eq!((back.red, back.green, back.blue), (0xffff, 0xffff, 0xcccc));
}

#[test]
fn get_new_dialog_draws_a_visible_movable_modal_frame_and_erases_its_content() {
    // NewDialog builds its window with NewCWindow, so a dialog created visible
    // is framed by its WDEF and erased by PaintOne before the application
    // draws. Wumpus' PPC High Scores (movableDBoxProc, no dctb) answers the
    // update in its modal filter with UpdateDialog, which left its items over
    // the stale desktop with no frame or title bar.
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"GetNewDialog"),
        PpcLoadConfig {
            screen_depth: 16,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&60i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&40i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&160i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&240i16.to_be_bytes());
    dlog[8..10].copy_from_slice(&5i16.to_be_bytes()); // movableDBoxProc
    dlog[10] = 1; // visible
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 20];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&22i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&100i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 4;
    ditl[16..20].copy_from_slice(b"Text");
    for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: *loaded.process_file_system.current_resource_file,
                path: String::new(),
                res_type: u32::from_be_bytes(kind),
                res_id: 128,
                name: Vec::new(),
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let red = 0x1fu16 << 10;
    for y in 0..240 {
        for x in 0..320 {
            ppc_quickdraw_write_pixel(&mut loaded.memory, front, (x, y), PpcRgbColor { red: 0xffff, green: 0, blue: 0 });
        }
    }
    loaded.cpu.gpr[3] = 128;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::MAX;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let (top, left) = (i32::from(bounds.0), i32::from(bounds.1));
    // PaintOne erased the content to white.
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (left + 150, top + 70)),
        Some(0x7fff)
    );
    // The WDEF drew the frame just outside the content and a title bar above.
    assert_ne!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (left - 1, top + 50)),
        Some(red)
    );
    assert_ne!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (left + 100, top - 10)),
        Some(red)
    );
}

#[test]
fn set_dialog_item_text_erases_with_the_dctb_content_color() {
    // DialogMgr.a SetIText erases the replaced item through the dialog port,
    // whose RGBBackColor SetWinColor set to the dctb content color. Antibody's
    // PPC Registration dialog showed white boxes behind its grey "20.00"
    // totals because the erase used the theme's white.
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"GetNewDialog"),
        PpcLoadConfig {
            screen_depth: 16,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&60i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&40i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&160i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&240i16.to_be_bytes());
    dlog[8..10].copy_from_slice(&1i16.to_be_bytes()); // dBoxProc
    dlog[10] = 1; // visible
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 20];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&40i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&150i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 4;
    ditl[16..20].copy_from_slice(b"WIDE");
    let dctb = vec![
        0, 0, 0, 0, // ctSeed
        0, 0, // ctFlags
        0, 0, // one entry
        0, 0, // wContentColor
        0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc,
    ];
    for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl), (*b"dctb", dctb)] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: *loaded.process_file_system.current_resource_file,
                path: String::new(),
                res_type: u32::from_be_bytes(kind),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::MAX;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    let handles = test_handle_records!(loaded);
    let items = ppc_dialog_items_for_dialog(&mut loaded.memory, &handles, dialog).unwrap();
    let handle = items[0].handle;
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let text_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(text_ptr, vec![0; 256]);
    write_ppc_pstring(&mut loaded.memory, text_ptr, b"I");
    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = text_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogItemText);
    let grey = 0xccu16 >> 3;
    // A cell inside the item rect but right of the one-glyph replacement.
    let probe = (i32::from(bounds.1) + 120, i32::from(bounds.0) + 25);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, probe),
        Some((grey << 10) | (grey << 5) | grey)
    );
}

#[test]
fn shorten_ditl_erases_removed_items_with_the_dctb_content_color() {
    // Quake's PPC Options dialog swaps tab panes with ShortenDITL/AppendDITL;
    // removed items were erased in white, leaving white boxes on its grey
    // dctb content.
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"GetNewDialog"),
        PpcLoadConfig {
            screen_depth: 16,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&60i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&40i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&160i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&240i16.to_be_bytes());
    dlog[8..10].copy_from_slice(&1i16.to_be_bytes()); // dBoxProc
    dlog[10] = 1; // visible
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 20];
    ditl[1] = 1; // two items
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&40i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&150i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 4;
    ditl[16..20].copy_from_slice(b"WIDE");
    ditl.extend_from_slice(&[0; 18]);
    ditl[24..26].copy_from_slice(&50i16.to_be_bytes());
    ditl[26..28].copy_from_slice(&10i16.to_be_bytes());
    ditl[28..30].copy_from_slice(&80i16.to_be_bytes());
    ditl[30..32].copy_from_slice(&150i16.to_be_bytes());
    ditl[32] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[33] = 4;
    ditl[34..38].copy_from_slice(b"WIDE");
    let dctb = vec![
        0, 0, 0, 0, // ctSeed
        0, 0, // ctFlags
        0, 0, // one entry
        0, 0, // wContentColor
        0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc,
    ];
    for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl), (*b"dctb", dctb)] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: *loaded.process_file_system.current_resource_file,
                path: String::new(),
                res_type: u32::from_be_bytes(kind),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::MAX;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::ShortenDitl),
    );
    let grey = 0xccu16 >> 3;
    // A cell inside the removed second item's rect.
    let probe = (i32::from(bounds.1) + 100, i32::from(bounds.0) + 65);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, probe),
        Some((grey << 10) | (grey << 5) | grey)
    );
}

#[test]
fn shorten_ditl_invalidates_the_erased_area_of_removed_items() {
    // Marathon 2's Preferences frames each pane with an application user
    // item. Switching panes with ShortenDITL/AppendDITL erased the removed
    // items over that frame without invalidating, so the frame never redrew.
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"GetNewDialog"),
        PpcLoadConfig {
            screen_depth: 16,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&60i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&40i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&160i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&240i16.to_be_bytes());
    dlog[8..10].copy_from_slice(&1i16.to_be_bytes()); // dBoxProc
    dlog[10] = 1; // visible
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 20];
    ditl[1] = 1; // two items
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&40i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&150i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 4;
    ditl[16..20].copy_from_slice(b"KEEP");
    ditl.extend_from_slice(&[0; 18]);
    ditl[24..26].copy_from_slice(&50i16.to_be_bytes());
    ditl[26..28].copy_from_slice(&20i16.to_be_bytes());
    ditl[28..30].copy_from_slice(&80i16.to_be_bytes());
    ditl[30..32].copy_from_slice(&150i16.to_be_bytes());
    ditl[32] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[33] = 4;
    ditl[34..38].copy_from_slice(b"GONE");
    for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: *loaded.process_file_system.current_resource_file,
                path: String::new(),
                res_type: u32::from_be_bytes(kind),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::MAX;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let update_rgn = loaded
        .memory
        .read_u32_be(dialog + PPC_CWINDOW_UPDATE_RGN_OFFSET)
        .unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, update_rgn, 0, 0, 0, 0);
    loaded.set_event_queue([]);
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::ShortenDitl),
    );
    // The removed item's rect plus the 4-pixel erase margin, in global
    // coordinates.
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, update_rgn),
        Some((
            bounds.0 + 46,
            bounds.1 + 16,
            bounds.0 + 84,
            bounds.1 + 154
        ))
    );
    assert!(loaded
        .event_queue()
        .iter()
        .any(|queued| queued.what == 6 && queued.message == dialog));
}

#[test]
fn select_dialog_item_text_highlights_only_in_a_visible_dialog() {
    for visible in [true, false] {
        let mut loaded = load_pef_application_with_config(
            &synthetic_pef_with_import(b"GetNewDialog"),
            PpcLoadConfig {
                screen_depth: 16,
                ..PpcLoadConfig::default()
            },
        )
        .unwrap();
        let mut dlog = vec![0; 22];
        dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
        dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
        dlog[10] = u8::from(visible);
        dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
        let mut ditl = vec![0; 20];
        ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
        ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
        ditl[10..12].copy_from_slice(&40i16.to_be_bytes());
        ditl[12..14].copy_from_slice(&150i16.to_be_bytes());
        ditl[14] = PPC_DIALOG_ITEM_EDIT_TEXT;
        ditl[15] = 4;
        ditl[16..20].copy_from_slice(b"WIDE");
        ditl[1] = 1;
        ditl.extend_from_slice(&[0; 18]);
        ditl[24..26].copy_from_slice(&50i16.to_be_bytes());
        ditl[26..28].copy_from_slice(&10i16.to_be_bytes());
        ditl[28..30].copy_from_slice(&80i16.to_be_bytes());
        ditl[30..32].copy_from_slice(&150i16.to_be_bytes());
        ditl[32] = PPC_DIALOG_ITEM_EDIT_TEXT;
        ditl[33] = 4;
        ditl[34..38].copy_from_slice(b"WIDE");
        for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
            loaded
                .process_file_system
                .push_vfs_resource(PpcVfsResourceRecord {
                    ref_num: *loaded.process_file_system.current_resource_file,
                    path: String::new(),
                    res_type: u32::from_be_bytes(kind),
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
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
        let dialog = loaded.cpu.gpr[3];
        if visible {
            loaded.cpu.gpr[3] = dialog;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);
        }
        let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        // Right of the second field's text, inside the row the selection fills.
        let point = (i32::from(bounds.1) + 140, i32::from(bounds.0) + 55);
        let before = ppc_quickdraw_read_pixel(&mut loaded.memory, front, point);

        loaded.cpu.gpr[3] = dialog;
        loaded.cpu.gpr[4] = 2;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = i16::MAX as u32;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SelectDialogItemText);

        let after = ppc_quickdraw_read_pixel(&mut loaded.memory, front, point);
        assert_eq!(after != before, visible, "visible={visible}");
    }
}

#[test]
fn hide_dialog_item_erases_a_visible_checkbox_and_moves_its_control_offscreen() {
    // Blizzard Startup Options tabs hide one pane's checkboxes and show the
    // next; leftover labels overprinted the new pane (StarCraft PPC).
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"GetNewDialog"),
        PpcLoadConfig {
            screen_depth: 16,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let mut dlog = vec![0; 22];
    // Below the 20-pixel menu bar, which windows cannot draw over.
    dlog[0..2].copy_from_slice(&40i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&140i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 20];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&28i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&150i16.to_be_bytes());
    ditl[14] = 5; // ctrlItem + chkCtrl
    ditl[15] = 4;
    ditl[16..20].copy_from_slice(b"WIDE");
    for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: *loaded.process_file_system.current_resource_file,
                path: String::new(),
                res_type: u32::from_be_bytes(kind),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
    let dialog = loaded.cpu.gpr[3];
    loaded.cpu.gpr[3] = dialog;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);
    let handles = test_handle_records!(loaded);
    let items = ppc_dialog_items_for_dialog(&mut loaded.memory, &handles, dialog).unwrap();
    let control_handle = items[0].handle;
    assert_ne!(control_handle, 0);
    let control = loaded.memory.read_u32_be(control_handle).unwrap();
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let rect = (bounds.0 + 10, bounds.1 + 10, bounds.0 + 28, bounds.1 + 150);
    let ink = |loaded: &mut PpcLoadedApp| {
        let mut count = 0;
        for y in rect.0..rect.2 {
            for x in rect.1..rect.3 {
                if ppc_quickdraw_read_pixel(&mut loaded.memory, front, (i32::from(x), i32::from(y)))
                    != Some(0x7fff)
                {
                    count += 1;
                }
            }
        }
        count
    };
    assert!(ink(&mut loaded) > 0, "checkbox must draw before hiding");

    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::HideDialogItem),
    );
    assert_eq!(ink(&mut loaded), 0, "hidden checkbox must be erased");
    let left = |loaded: &mut PpcLoadedApp| {
        loaded
            .memory
            .read_u16_be(control + PPC_CONTROL_RECT_OFFSET + 2)
            .map(|v| v as i16)
    };
    assert_eq!(left(&mut loaded), Some(10 + 16384));

    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::ShowDialogItem),
    );
    assert_eq!(left(&mut loaded), Some(10));
}

#[test]
fn set_dialog_item_text_redraws_only_its_visible_item_and_erases_shorter_text() {
    for item_type in [PPC_DIALOG_ITEM_STATIC_TEXT, PPC_DIALOG_ITEM_EDIT_TEXT] {
        let mut loaded = load_pef_application_with_config(
            &synthetic_pef_with_import(b"GetNewDialog"),
            PpcLoadConfig {
                screen_depth: 16,
                ..PpcLoadConfig::default()
            },
        )
        .unwrap();
        let mut dlog = vec![0; 22];
        // Below the 20-pixel menu bar, which windows cannot draw over.
        dlog[0..2].copy_from_slice(&40i16.to_be_bytes());
        dlog[4..6].copy_from_slice(&140i16.to_be_bytes());
        dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
        dlog[10] = 1;
        dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
        let mut ditl = vec![0; 20];
        ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
        ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
        ditl[10..12].copy_from_slice(&40i16.to_be_bytes());
        ditl[12..14].copy_from_slice(&150i16.to_be_bytes());
        ditl[14] = item_type;
        ditl[15] = 4;
        ditl[16..20].copy_from_slice(b"WIDE");
        for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
            loaded
                .process_file_system
                .push_vfs_resource(PpcVfsResourceRecord {
                    ref_num: *loaded.process_file_system.current_resource_file,
                    path: String::new(),
                    res_type: u32::from_be_bytes(kind),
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
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
        let dialog = loaded.cpu.gpr[3];
        loaded.cpu.gpr[3] = dialog;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);
        let handles = test_handle_records!(loaded);
        let items = ppc_dialog_items_for_dialog(&mut loaded.memory, &handles, dialog).unwrap();
        let handle = items[0].handle;
        let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        let rect = (bounds.0 + 10, bounds.1 + 10, bounds.0 + 40, bounds.1 + 150);
        // Guest-owned artwork elsewhere in the dialog must survive the update.
        let sentinel = (bounds.0 + 60, bounds.1 + 60, bounds.0 + 65, bounds.1 + 65);
        ppc_fill_front_rect(
            &mut loaded.memory,
            front,
            sentinel,
            PpcRgbColor {
                red: 0xffff,
                green: 0,
                blue: 0,
            },
        );
        let text_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(text_ptr, vec![0; 256]);
        for replacement in [b"I".as_slice(), b"".as_slice()] {
            write_ppc_pstring(&mut loaded.memory, text_ptr, replacement);
            loaded.cpu.gpr[3] = handle;
            loaded.cpu.gpr[4] = text_ptr;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogItemText);
            let mut ink = 0;
            for y in rect.0..rect.2 {
                for x in rect.1..rect.3 {
                    let pixel = ppc_quickdraw_read_pixel(
                        &mut loaded.memory,
                        front,
                        (i32::from(x), i32::from(y)),
                    )
                    .unwrap();
                    if pixel == 0 {
                        ink += 1;
                    }
                    if x >= rect.1 + 20 || replacement.is_empty() {
                        assert_eq!(pixel, 0x7fff, "old text must be erased");
                    }
                }
            }
            assert_eq!(ink > 0, !replacement.is_empty());
            assert_eq!(
                ppc_quickdraw_read_pixel(
                    &mut loaded.memory,
                    front,
                    (i32::from(sentinel.1), i32::from(sentinel.0))
                ),
                Some(0x7c00)
            );
        }
        let clip = loaded
            .memory
            .read_u32_be(dialog + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
            .unwrap();
        ppc_write_rgn_bbox(&mut loaded.memory, clip, 10, 10, 40, 20).unwrap();
        ppc_fill_front_rect(
            &mut loaded.memory,
            front,
            rect,
            PpcRgbColor {
                red: 0xffff,
                green: 0,
                blue: 0,
            },
        );
        write_ppc_pstring(&mut loaded.memory, text_ptr, b"");
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = text_ptr;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogItemText);
        for y in rect.0..rect.2 {
            for x in rect.1..rect.3 {
                let expected = if x < rect.1 + 10 { 0x7fff } else { 0x7c00 };
                assert_eq!(
                    ppc_quickdraw_read_pixel(
                        &mut loaded.memory,
                        front,
                        (i32::from(x), i32::from(y))
                    ),
                    Some(expected),
                    "text replacement must respect the dialog clip region"
                );
            }
        }
        ppc_write_rgn_bbox(&mut loaded.memory, clip, 0, 0, 100, 200).unwrap();
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = text_ptr;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogItemText);
        loaded
            .memory
            .write_u8(dialog + PPC_CWINDOW_VISIBLE_OFFSET, 0)
            .unwrap();
        write_ppc_pstring(&mut loaded.memory, text_ptr, b"Hidden");
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = text_ptr;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogItemText);
        assert_eq!(
            loaded.memory.read_u8(dialog + PPC_CWINDOW_VISIBLE_OFFSET),
            Some(0)
        );
        for y in rect.0..rect.2 {
            for x in rect.1..rect.3 {
                assert_eq!(
                    ppc_quickdraw_read_pixel(
                        &mut loaded.memory,
                        front,
                        (i32::from(x), i32::from(y))
                    ),
                    Some(0x7fff)
                );
            }
        }
    }
}


#[test]
fn param_text_is_applied_at_draw_time_without_changing_dialog_item_text() {
    fn render(
        item_type: u8,
        initial: &[u8],
        replacement: &[u8],
        next_param: &[u8],
    ) -> (Vec<u16>, Vec<u16>, Vec<u16>) {
        let mut loaded = load_pef_application_with_config(
            &synthetic_pef_with_import(b"GetNewDialog"),
            PpcLoadConfig {
                screen_depth: 16,
                ..PpcLoadConfig::default()
            },
        )
        .unwrap();
        let mut dlog = vec![0; 22];
        dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
        dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
        dlog[10] = 1;
        dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
        let mut ditl = vec![0; 16];
        ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
        ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
        ditl[10..12].copy_from_slice(&40i16.to_be_bytes());
        ditl[12..14].copy_from_slice(&150i16.to_be_bytes());
        ditl[14] = item_type;
        ditl[15] = initial.len() as u8;
        ditl.extend_from_slice(initial);
        if ditl.len() % 2 != 0 {
            ditl.push(0);
        }
        for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
            loaded
                .process_file_system
                .push_vfs_resource(PpcVfsResourceRecord {
                    ref_num: *loaded.process_file_system.current_resource_file,
                    path: String::new(),
                    res_type: u32::from_be_bytes(kind),
                    res_id: 128,
                    name: Vec::new(),
                    data: data.into(),
                    raw_data: None,
                    raw_attrs: None,
                    attrs: 0,
                    handle: 0,
                });
        }
        loaded.param_text.set_slot(0, b"FIRST".to_vec());
        loaded.cpu.gpr[3] = 128;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
        let dialog = loaded.cpu.gpr[3];
        loaded.cpu.gpr[3] = dialog;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);
        let handles = test_handle_records!(loaded);
        let items = ppc_dialog_items_for_dialog(&mut loaded.memory, &handles, dialog).unwrap();
        let handle = items[0].handle;
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        let capture = |loaded: &mut PpcLoadedApp| {
            let mut pixels = Vec::new();
            for y in bounds.0 + 10..bounds.0 + 40 {
                for x in bounds.1 + 10..bounds.1 + 150 {
                    pixels.push(
                        ppc_quickdraw_read_pixel(
                            &mut loaded.memory,
                            front,
                            (i32::from(x), i32::from(y)),
                        )
                        .unwrap(),
                    );
                }
            }
            pixels
        };
        let created = capture(&mut loaded);
        let text_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(text_ptr, vec![0; 512]);
        write_ppc_pstring(&mut loaded.memory, text_ptr, replacement);
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = text_ptr;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDialogItemText);
        let replaced = capture(&mut loaded);
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = text_ptr + 256;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItemText);
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, text_ptr + 256),
            Some(replacement.to_vec())
        );
        write_ppc_pstring(&mut loaded.memory, text_ptr, next_param);
        loaded.cpu.gpr[3] = text_ptr;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::ParamText);
        // DrawDialog redraws items without erasing the port; supply the clean
        // update region an application's update handler would provide.
        ppc_fill_front_rect(
            &mut loaded.memory,
            front,
            (bounds.0 + 10, bounds.1 + 10, bounds.0 + 40, bounds.1 + 150),
            PpcRgbColor {
                red: 0xffff,
                green: 0xffff,
                blue: 0xffff,
            },
        );
        loaded.cpu.gpr[3] = dialog;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);
        let changed = capture(&mut loaded);
        assert_eq!(
            ppc_handle_bytes(&mut loaded.memory, &test_handle_records!(loaded), handle),
            Some(replacement.to_vec())
        );
        (created, replaced, changed)
    }
    let templated = render(
        PPC_DIALOG_ITEM_STATIC_TEXT,
        b"Initial ^0",
        b"Replaced ^0",
        b"SECOND",
    );
    let first = render(
        PPC_DIALOG_ITEM_STATIC_TEXT,
        b"Initial FIRST",
        b"Replaced FIRST",
        b"SECOND",
    );
    let second = render(
        PPC_DIALOG_ITEM_STATIC_TEXT,
        b"Initial SECOND",
        b"Replaced SECOND",
        b"SECOND",
    );
    assert_eq!(
        templated.0, first.0,
        "creation keeps placeholders but draws their values"
    );
    assert_eq!(
        templated.1, first.1,
        "SetDialogItemText draws substituted static text"
    );
    assert_eq!(
        templated.2, second.2,
        "later ParamText changes the existing item's rendering"
    );
    assert_ne!(
        templated.1, templated.2,
        "the fixture must distinguish parameter values"
    );
    let edit = render(
        PPC_DIALOG_ITEM_EDIT_TEXT,
        b"Initial ^0",
        b"Replaced ^0",
        b"SECOND",
    );
    let edit_unchanged = render(
        PPC_DIALOG_ITEM_EDIT_TEXT,
        b"Initial ^0",
        b"Replaced ^0",
        b"FIRST",
    );
    assert_eq!(
        edit.2, edit_unchanged.2,
        "edit text stays literal after ParamText changes"
    );
    assert_ne!(edit.1, first.1, "edit text must not be substituted");
}

#[test]
fn shorten_ditl_removing_the_active_edit_item_releases_the_dialog_text_record() {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&260i16.to_be_bytes());
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 16];
    ditl[8..10].copy_from_slice(&20i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&32i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&120i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_EDIT_TEXT;
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let item_text_handle = loaded.memory.read_u32_be(items_ptr + 2).unwrap();
    let te_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
        .unwrap();
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    assert_eq!(
        loaded.memory.read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET),
        Some(item_text_handle)
    );

    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(
            PpcDialogCompatibilityOperation::ShortenDitl,
        ),
    );

    assert!(!test_handles!(loaded)
        .iter()
        .any(|record| record.handle == item_text_handle));
    // The dialog's TERec must not keep borrowing the disposed item handle.
    let te_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
        .unwrap();
    if let Some(te_ptr) = ppc_te_record_ptr(&mut loaded.memory, te_handle) {
        assert_ne!(
            loaded.memory.read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET),
            Some(item_text_handle)
        );
    }
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + PPC_DIALOG_EDIT_OPEN_OFFSET),
        Some(0)
    );

    // A later AppendDITL opens its edit field instead of keeping the stale record.
    let append_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &make_test_ditl(&[make_test_ditl_item_typed(
            20,
            32,
            36,
            120,
            PPC_DIALOG_ITEM_EDIT_TEXT,
            b"",
        )]),
    );
    loaded.cpu.gpr[3] = dialog;
    loaded.cpu.gpr[4] = append_handle;
    loaded.cpu.gpr[5] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DialogCompatibility(PpcDialogCompatibilityOperation::AppendDitl),
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(dialog + PPC_DIALOG_EDIT_OPEN_OFFSET),
        Some(1)
    );
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let field = loaded
        .memory
        .read_u16_be(dialog + PPC_DIALOG_EDIT_FIELD_OFFSET)
        .unwrap();
    let new_text_handle = loaded
        .memory
        .read_u32_be(items_ptr + 2 + u32::from(field) * 14)
        .unwrap();
    let te_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_TEXT_HANDLE_OFFSET)
        .unwrap();
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    assert_eq!(
        loaded.memory.read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET),
        Some(new_text_handle)
    );
}

#[test]
fn append_ditl_draws_its_items_only_in_a_visible_dialog() {
    for visible in [true, false] {
        let mut loaded = load_pef_application_with_config(
            &synthetic_pef_with_import(b"GetNewDialog"),
            PpcLoadConfig {
                screen_depth: 16,
                ..PpcLoadConfig::default()
            },
        )
        .unwrap();
        let mut dlog = vec![0; 22];
        dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
        dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
        dlog[10] = u8::from(visible);
        dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
        let ditl = make_test_ditl(&[make_test_ditl_item_typed(
            10,
            10,
            26,
            160,
            PPC_DIALOG_ITEM_STATIC_TEXT,
            b"Note",
        )]);
        for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl)] {
            loaded
                .process_file_system
                .push_vfs_resource(PpcVfsResourceRecord {
                    ref_num: *loaded.process_file_system.current_resource_file,
                    path: String::new(),
                    res_type: u32::from_be_bytes(kind),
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
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
        let dialog = loaded.cpu.gpr[3];
        if visible {
            loaded.cpu.gpr[3] = dialog;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);
        }
        let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        // Every pixel of the appended edit field, including its outset frame.
        let points: Vec<_> = (36..64)
            .flat_map(|v| (6..84).map(move |h| (i32::from(bounds.1) + h, i32::from(bounds.0) + v)))
            .collect();
        let read = |loaded: &mut PpcLoadedApp| {
            points
                .iter()
                .map(|&point| ppc_quickdraw_read_pixel(&mut loaded.memory, front, point))
                .collect::<Vec<_>>()
        };
        let before = read(&mut loaded);

        let append_handle = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            &make_test_ditl(&[make_test_ditl_item_typed(
                40,
                10,
                60,
                80,
                PPC_DIALOG_ITEM_EDIT_TEXT,
                b"WWWWWW",
            )]),
        );
        loaded.cpu.gpr[3] = dialog;
        loaded.cpu.gpr[4] = append_handle;
        loaded.cpu.gpr[5] = 0;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::DialogCompatibility(
                PpcDialogCompatibilityOperation::AppendDitl,
            ),
        );

        assert_eq!(read(&mut loaded) != before, visible, "visible={visible}");
    }
}

#[test]
fn draw_dialog_clips_picture_items_to_the_dialog_port() {
    // Candy Crisis's shareware notice places its header picture at local
    // left -84; DrawPicture clips to the dialog port, so only the part
    // inside the window may reach the screen.
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&40i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&60i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&140i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&260i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&(-30i16).to_be_bytes());
    ditl[10..12].copy_from_slice(&20i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&30i16.to_be_bytes());
    ditl[14] = crate::dialog_manager::DIALOG_ITEM_PICTURE;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(&128i16.to_be_bytes());
    // Version 1 picture: frame (0,0)-(10,60), PaintRect over the frame.
    let mut pict = vec![0, 0];
    for value in [0i16, 0, 10, 60] {
        pict.extend_from_slice(&value.to_be_bytes());
    }
    pict.extend_from_slice(&[0x11, 0x01, 0x31]);
    for value in [0i16, 0, 10, 60] {
        pict.extend_from_slice(&value.to_be_bytes());
    }
    pict.push(0xFF);
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl), (*b"PICT", pict)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    loaded.run_with_hle_imports(128);
    let dialog = loaded.cpu.gpr[3];

    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert!(ppc_fill_front_rect(
        &mut loaded.memory,
        front,
        (40, 0, 140, 260),
        PPC_RGB_WHITE,
    ));
    assert!(ppc_draw_dialog(
        &loaded.window_list,
        &loaded.param_text,
        &mut loaded.memory,
        &test_handle_records!(loaded),
        &loaded.controls.records(),
        &loaded.gworlds,
        &loaded.screen_clut,
        &loaded.process_file_system.vfs_resources,
        *loaded.process_file_system.current_resource_file,
        dialog,
    ));

    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let black =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK).unwrap();
    let white =
        ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_WHITE).unwrap();
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (70, 55)),
        Some(black),
        "picture item did not draw inside the dialog"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (50, 55)),
        Some(white),
        "picture item drew outside the dialog's port"
    );
}

#[test]
fn draw_dialog_draws_picture_items_over_controls() {
    // Lode Runner 2's About alert (DITL 1100) covers PICT 1000 with an
    // untitled push button of the same rect so any click dismisses it.
    // DialogMgr.a DrawDialog/UpdtDialog run _DrawControls first and then
    // ScanAD the remaining items, so the picture must end up on top.
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&40i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&60i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&140i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&260i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let full = [0i16, 0, 100, 200];
    let mut ditl = 1i16.to_be_bytes().to_vec();
    for (item_type, data) in [
        (crate::dialog_manager::DIALOG_ITEM_BUTTON, Vec::new()),
        (crate::dialog_manager::DIALOG_ITEM_PICTURE, 128i16.to_be_bytes().to_vec()),
    ] {
        ditl.extend_from_slice(&[0; 4]);
        for value in full {
            ditl.extend_from_slice(&value.to_be_bytes());
        }
        ditl.push(item_type);
        ditl.push(data.len() as u8);
        ditl.extend_from_slice(&data);
    }
    // Version 1 picture: frame (0,0)-(100,200), PaintRect over the frame.
    let mut pict = vec![0, 0];
    for value in full {
        pict.extend_from_slice(&value.to_be_bytes());
    }
    pict.extend_from_slice(&[0x11, 0x01, 0x31]);
    for value in full {
        pict.extend_from_slice(&value.to_be_bytes());
    }
    pict.push(0xFF);
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", ditl), (*b"PICT", pict)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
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
    loaded.run_with_hle_imports(128);
    let dialog = loaded.cpu.gpr[3];
    assert_eq!(loaded.controls.records().len(), 1);

    assert!(ppc_draw_dialog(
        &loaded.window_list,
        &loaded.param_text,
        &mut loaded.memory,
        &test_handle_records!(loaded),
        &loaded.controls.records(),
        &loaded.gworlds,
        &loaded.screen_clut,
        &loaded.process_file_system.vfs_resources,
        *loaded.process_file_system.current_resource_file,
        dialog,
    ));

    let black = dialog_color_pixel(&mut loaded, dialog, PPC_RGB_BLACK);
    for point in [(100, 50), (20, 20), (180, 80)] {
        assert_eq!(
            dialog_icon_pixel(&mut loaded, dialog, point),
            black,
            "button face drawn over the picture at {point:?}"
        );
    }
}

/// Build a 60x80 dialog holding one icon item at local (10,20)-(42,52) and
/// draw it over a white screen, returning the loaded app and dialog.
fn draw_dialog_with_icon_item(
    icon_id: i16,
    resources: Vec<([u8; 4], i16, Vec<u8>)>,
) -> (PpcLoadedApp, u32) {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&40i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&60i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&100i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&140i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 18];
    for (offset, value) in [(6, 10i16), (8, 20), (10, 42), (12, 52)] {
        ditl[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    ditl[14] = PPC_DIALOG_ITEM_ICON | crate::dialog_manager::DIALOG_ITEM_DISABLED_FLAG;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(&icon_id.to_be_bytes());
    let mut all = vec![(*b"DLOG", 128, dlog), (*b"DITL", 128, ditl)];
    all.extend(resources);
    for (res_type, res_id, data) in all {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
                res_type: u32::from_be_bytes(res_type),
                res_id,
                name: Vec::new(),
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
    loaded.cpu.gpr[3] = 128;
    loaded.run_with_hle_imports(128);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert!(ppc_fill_front_rect(
        &mut loaded.memory,
        front,
        (40, 60, 100, 140),
        PPC_RGB_WHITE,
    ));
    assert!(ppc_draw_dialog(
        &loaded.window_list,
        &loaded.param_text,
        &mut loaded.memory,
        &test_handle_records!(loaded),
        &loaded.controls.records(),
        &loaded.gworlds,
        &loaded.screen_clut,
        &loaded.process_file_system.vfs_resources,
        *loaded.process_file_system.current_resource_file,
        dialog,
    ));
    (loaded, dialog)
}

fn dialog_icon_pixel(loaded: &mut PpcLoadedApp, dialog: u32, local: (i32, i32)) -> u16 {
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    // The dialog's content origin is global (60, 40); item rect is local.
    ppc_quickdraw_read_pixel(
        &mut loaded.memory,
        surface.front_buffer,
        (60 + local.0, 40 + local.1),
    )
    .unwrap()
}

fn dialog_color_pixel(loaded: &mut PpcLoadedApp, dialog: u32, color: PpcRgbColor) -> u16 {
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, color).unwrap()
}

#[test]
fn draw_dialog_plots_icon_items_from_their_icon_resource() {
    // Meteor Storm's display-change alert names ICON 1; its registration
    // dialog names colour cicn items. Icon items must show the resource,
    // not an empty placeholder frame.
    let mut icon = vec![0u8; 128];
    for row in 0..32 {
        icon[row * 4] = 0xF0; // columns 0-3 set
    }
    let (mut loaded, dialog) = draw_dialog_with_icon_item(300, vec![(*b"ICON", 300, icon)]);
    let black = dialog_color_pixel(&mut loaded, dialog, PPC_RGB_BLACK);
    let white = dialog_color_pixel(&mut loaded, dialog, PPC_RGB_WHITE);
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (22, 20)), black);
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (22, 41)), black);
    // Clear bits, including the item rect's edge, stay unframed and white.
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (40, 20)), white);
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (51, 30)), white);
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (35, 10)), white);
}

#[test]
fn draw_dialog_prefers_a_masked_cicn_for_icon_items() {
    // 16x16 8-bit cicn, every pixel index 1 (pure red), mask on the left half.
    let (width, height) = (16usize, 16usize);
    let mut cicn = vec![0u8; 82];
    cicn[4..6].copy_from_slice(&(0x8000u16 | width as u16).to_be_bytes());
    cicn[10..12].copy_from_slice(&(height as u16).to_be_bytes());
    cicn[12..14].copy_from_slice(&(width as u16).to_be_bytes());
    cicn[32..34].copy_from_slice(&8u16.to_be_bytes());
    cicn[54..56].copy_from_slice(&2u16.to_be_bytes()); // mask rowBytes
    cicn[68..70].copy_from_slice(&2u16.to_be_bytes()); // 1-bit bitmap rowBytes
    for _ in 0..height {
        cicn.extend_from_slice(&[0xFF, 0x00]); // mask
    }
    cicn.extend(std::iter::repeat_n(0xFF, 2 * height)); // 1-bit bitmap
    cicn.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1]); // ctSeed, ctFlags, ctSize=1
    cicn.extend_from_slice(&[0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
    cicn.extend_from_slice(&[0, 1, 0xFF, 0xFF, 0, 0, 0, 0]);
    cicn.extend(std::iter::repeat_n(1u8, width * height));
    let mut icon = vec![0u8; 128];
    icon.fill(0xFF);
    let (mut loaded, dialog) =
        draw_dialog_with_icon_item(2005, vec![(*b"ICON", 2005, icon), (*b"cicn", 2005, cicn)]);
    let red = dialog_color_pixel(
        &mut loaded,
        dialog,
        PpcRgbColor {
            red: 0xFFFF,
            green: 0,
            blue: 0,
        },
    );
    let white = dialog_color_pixel(&mut loaded, dialog, PPC_RGB_WHITE);
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (22, 12)), red);
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (35, 40)), red);
    // The mask, not the all-black ICON, governs the right half.
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (40, 12)), white);
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (51, 40)), white);
}

#[test]
fn draw_dialog_falls_back_to_the_system_note_icon() {
    // No application ICON 1: the Resource Manager would find the System
    // file's Note icon. Its second row is 0x807FFFFF: column 8 is clear and
    // column 9 set, which no placeholder frame could produce.
    let (mut loaded, dialog) = draw_dialog_with_icon_item(1, Vec::new());
    let black = dialog_color_pixel(&mut loaded, dialog, PPC_RGB_BLACK);
    let white = dialog_color_pixel(&mut loaded, dialog, PPC_RGB_WHITE);
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (29, 11)), black);
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (40, 11)), black);
    assert_eq!(dialog_icon_pixel(&mut loaded, dialog, (28, 11)), white);
}

#[test]
fn draw_dialog_leaves_missing_icon_items_blank() {
    let (mut loaded, dialog) = draw_dialog_with_icon_item(2012, Vec::new());
    let white = dialog_color_pixel(&mut loaded, dialog, PPC_RGB_WHITE);
    for point in [(20, 10), (51, 10), (20, 41), (35, 25)] {
        assert_eq!(dialog_icon_pixel(&mut loaded, dialog, point), white);
    }
}

const CONTROL_DEFINITION_LOG: u32 = 0x0180_0080;
const CONTROL_DEFINITION_RECTS: [[i16; 4]; 3] =
    [[10, 10, 30, 150], [40, 10, 60, 150], [70, 10, 90, 150]];

/// Loads a visible dialog with a control in each of `rects`, drawn by a native
/// PowerPC definition. The definition counts its calls at `CONTROL_DEFINITION_LOG +
/// 16`, records its last message at `+ 8` and each control handle from `+ 32`,
/// and sets r3 with the instruction `result`.
fn load_custom_definition_dialog(result: u32, rects: [[i16; 4]; 3]) -> (PpcLoadedApp, u32) {
    const VECTOR: u32 = 0x0180_0000;
    const DEFINITION_ID: i16 = 1002;
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(VECTOR, vec![0; 0x100]);
    loaded.memory.write_u32_be(VECTOR, VECTOR + 8).unwrap();
    loaded.memory.write_u32_be(VECTOR + 4, PPC_DATA_BASE).unwrap();
    // r12 addresses CONTROL_DEFINITION_LOG.
    for (index, word) in [
        0x3d80_0180u32, // lis r12, VECTOR@h
        0x618c_0080,    // ori r12, r12, 0x80
        0x90ac_0008,    // stw r5, 8(r12)
        0x816c_0010,    // lwz r11, 16(r12)
        0x556a_103a,    // slwi r10, r11, 2
        0x7d4a_6214,    // add r10, r10, r12
        0x908a_0020,    // stw r4, 32(r10)
        0x396b_0001,    // addi r11, r11, 1
        0x916c_0010,    // stw r11, 16(r12)
        result,
        0x4e80_0020, // blr
    ]
    .into_iter()
    .enumerate()
    {
        loaded
            .memory
            .write_u32_be(VECTOR + 8 + index as u32 * 4, word)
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
    descriptor[record + 8..record + 12].copy_from_slice(&VECTOR.to_be_bytes());

    let mut dlog = vec![0; 22];
    dlog[4..6].copy_from_slice(&200i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&300i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let item = |rect: [i16; 4], data: &[u8]| {
        let mut bytes = vec![0; 4];
        for value in rect {
            bytes.extend_from_slice(&value.to_be_bytes());
        }
        bytes.push(PPC_DIALOG_ITEM_RESOURCE_CONTROL);
        bytes.push(data.len() as u8);
        bytes.extend_from_slice(data);
        bytes
    };
    let mut ditl = (rects.len() as i16 - 1).to_be_bytes().to_vec();
    let mut resources = vec![(*b"CDEF", DEFINITION_ID, descriptor)];
    for (index, rect) in rects.into_iter().enumerate() {
        let id = 200 + index as i16;
        ditl.extend(item(rect, &id.to_be_bytes()));
        let mut cntl = vec![0; 23];
        for (field, value) in rect.into_iter().enumerate() {
            cntl[field * 2..field * 2 + 2].copy_from_slice(&value.to_be_bytes());
        }
        cntl[10] = 1;
        cntl[12..14].copy_from_slice(&1i16.to_be_bytes());
        cntl[16..18].copy_from_slice(&(DEFINITION_ID * 16).to_be_bytes());
        resources.push((*b"CNTL", id, cntl));
    }
    resources.push((*b"DLOG", 128, dlog));
    resources.push((*b"DITL", 128, ditl));
    for (res_type, res_id, data) in resources {
        let ref_num = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num,
                path: String::new(),
                res_type: u32::from_be_bytes(res_type),
                res_id,
                name: Vec::new(),
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
    loaded.cpu.gpr[3] = 128;
    let probe = loaded.run_with_hle_imports(512);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    assert_eq!(loaded.controls.records().len(), rects.len());
    (loaded, dialog)
}

#[test]
fn dialog_select_update_sends_draw_to_every_custom_definition_control() {
    // WarCraft II's Startup Options dialog: DialogSelect handles the update
    // event by queueing drawCntl for each CDEF-backed item. A definition that
    // returns re-enters DialogSelect with its own registers, and its result in
    // r3 can address a zero word that reads like a null event. The Control
    // Manager still sends drawCntl to every visible control. Inside
    // Macintosh: Macintosh Toolbox Essentials (1992), pp. 5-109--5-112.
    const MARKER: u32 = CONTROL_DEFINITION_LOG;
    // addi r3, r12, 0x70: a pointer to a zero word.
    let (mut loaded, dialog) = load_custom_definition_dialog(0x386c_0070, CONTROL_DEFINITION_RECTS);
    let controls = loaded.controls.records().len();
    let calls_before_update = loaded.memory.read_u32_be(MARKER + 16).unwrap();

    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    loaded.set_event_queue([PpcQueuedEvent {
        what: 6,
        message: dialog,
        when: 0,
        where_v: 0,
        where_h: 0,
        modifiers: 0,
    }]);
    ppc_write_event_record(&mut loaded.memory, scratch, 6, dialog, 0, 0, 0, 0);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DialogCompatibility(
        PpcDialogCompatibilityOperation::DialogSelect,
    );
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 20;
    loaded.cpu.gpr[5] = scratch + 24;
    let probe = loaded.run_with_hle_imports(1024);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.pc, loaded.halt_pc);
    assert_eq!(
        loaded.memory.read_u32_be(MARKER + 16),
        Some(calls_before_update + controls as u32),
        "every control must receive drawCntl"
    );
    assert_eq!(loaded.memory.read_u32_be(MARKER + 8), Some(0));
    assert_eq!(loaded.cpu.gpr[3], 0);
    // DrawControls order: reverse creation, so the first item is frontmost.
    let drawn = (calls_before_update..calls_before_update + controls as u32)
        .map(|call| loaded.memory.read_u32_be(MARKER + 32 + call * 4).unwrap())
        .collect::<Vec<_>>();
    let created = loaded
        .controls
        .records()
        .iter()
        .map(|record| record.handle)
        .rev()
        .collect::<Vec<_>>();
    assert_eq!(drawn, created);
}

#[test]
fn modal_dialog_lets_an_application_definition_track_its_control() {
    // PageMaker 7's Page size pop-up is a control whose own definition opens
    // the menu when it receives autoTrack. ModalDialog tracks a control item
    // with TrackControl and then reports the item. When testCntl reports no
    // part, the press goes to the item underneath, if there is one. A press
    // that testCntl accepts never does, even if autoTrack cannot be sent.
    // Macintosh Toolbox Essentials (1992), pp. 5-109 and 6-82.
    const TEST_CNTL: u32 = 1;
    const AUTO_TRACK: u32 = 8;
    let [first, second, third] = CONTROL_DEFINITION_RECTS;
    // (li r3, part; third item; autoTrack can be sent; definition calls; last
    // message; item hit)
    for (result, third, callable, calls, message, item) in [
        (0x3860_000a, third, true, 2, AUTO_TRACK, Some(2)),
        (0x3860_0000, third, true, 1, TEST_CNTL, None),
        (0x3860_000a, second, true, 2, AUTO_TRACK, Some(2)),
        (0x3860_0000, second, true, 1, TEST_CNTL, Some(3)),
        (0x3860_000a, second, false, 1, TEST_CNTL, None),
    ] {
        let (mut loaded, _dialog) = load_custom_definition_dialog(result, [first, second, third]);
        let handle = loaded.controls.records()[1].handle;
        let control = loaded.memory.read_u32_be(handle).unwrap();
        loaded
            .memory
            .write_u32_be(control + PPC_CONTROL_ACTION_OFFSET, u32::MAX)
            .unwrap();
        if !callable {
            super::control_manager::make_definition_uncallable_after_next_message(
                &mut loaded,
                control,
            );
        }
        let before = loaded
            .memory
            .read_u32_be(CONTROL_DEFINITION_LOG + 16)
            .unwrap();
        let item_hit = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(item_hit, vec![0; 16]);
        loaded.set_event_queue([PpcQueuedEvent {
            what: 1,
            message: 0,
            when: 0,
            where_v: 50,
            where_h: 40,
            modifiers: 0,
        }]);
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: true,
            mouse_v: 50,
            mouse_h: 40,
            ..PpcInputSnapshot::default()
        });
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ModalDialog;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = item_hit;

        let probe = loaded.run_with_hle_imports(1024);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.pc == loaded.halt_pc, item.is_some());
        assert_eq!(loaded.memory.read_u16_be(item_hit), Some(item.unwrap_or(0)));
        assert_eq!(
            loaded.memory.read_u32_be(CONTROL_DEFINITION_LOG + 16),
            Some(before + calls)
        );
        assert_eq!(
            loaded.memory.read_u32_be(CONTROL_DEFINITION_LOG + 8),
            Some(message)
        );
        assert_eq!(
            loaded
                .memory
                .read_u32_be(CONTROL_DEFINITION_LOG + 32 + before * 4),
            Some(handle)
        );
        assert!(loaded
            .toolbox_startup
            .control_definition_tracking
            .is_empty());
    }
}

/// Diablo II's Options dialog ('dlgx' kDialogFlagsUseControlHierarchy) reads
/// its "%s" statText items with GetDialogItemAsControl + GetControlData and
/// writes the formatted renderer and depth with SetControlData('text').
#[test]
fn control_hierarchy_dialog_static_text_items_are_text_controls() {
    for hierarchy in [true, false] {
        let mut loaded = load_pef_application_with_config(
            &synthetic_pef_with_import(b"GetNewDialog"),
            PpcLoadConfig {
                screen_depth: 16,
                ..PpcLoadConfig::default()
            },
        )
        .unwrap();
        let mut dlog = vec![0; 22];
        // Below the 20-pixel menu bar, which windows cannot draw over.
        dlog[0..2].copy_from_slice(&40i16.to_be_bytes());
        dlog[4..6].copy_from_slice(&140i16.to_be_bytes());
        dlog[6..8].copy_from_slice(&200i16.to_be_bytes());
        dlog[10] = 1;
        dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
        let mut ditl = vec![0; 18];
        ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
        ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
        ditl[10..12].copy_from_slice(&24i16.to_be_bytes());
        ditl[12..14].copy_from_slice(&150i16.to_be_bytes());
        ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT | 0x80;
        ditl[15] = 2;
        ditl[16..18].copy_from_slice(b"%s");
        // 'dlgx': version 0, flags kDialogFlagsUseControlHierarchy (1 << 1).
        let flags: u32 = if hierarchy { 1 << 1 } else { 0 };
        let mut dlgx = vec![0; 2];
        dlgx.extend_from_slice(&flags.to_be_bytes());
        for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl), (*b"dlgx", dlgx)] {
            loaded
                .process_file_system
                .push_vfs_resource(PpcVfsResourceRecord {
                    ref_num: *loaded.process_file_system.current_resource_file,
                    path: String::new(),
                    res_type: u32::from_be_bytes(kind),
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
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
        let dialog = loaded.cpu.gpr[3];
        loaded.cpu.gpr[3] = dialog;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);

        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0; 256]);
        let control_out = scratch;
        let size_out = scratch + 4;
        let buffer = scratch + 16;
        loaded.cpu.gpr[3] = dialog;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = control_out;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItemAsControl);
        let control = loaded.memory.read_u32_be(control_out).unwrap();
        if !hierarchy {
            // Without an embedding hierarchy a statText item is no control.
            assert_ne!(loaded.cpu.gpr[3], 0);
            assert_eq!(control, 0);
            continue;
        }
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_ne!(control, 0);
        // Asking again returns the same control.
        loaded.cpu.gpr[3] = dialog;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = control_out;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetDialogItemAsControl);
        assert_eq!(loaded.memory.read_u32_be(control_out), Some(control));

        let text_tag = u32::from_be_bytes(*b"text");
        loaded.cpu.gpr[3] = control;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = text_tag;
        loaded.cpu.gpr[6] = 64;
        loaded.cpu.gpr[7] = buffer;
        loaded.cpu.gpr[8] = size_out;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::LegacyControl(PpcLegacyControlOperation::GetControlData),
        );
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.memory.read_u32_be(size_out), Some(2));
        assert_eq!(loaded.memory.read_u16_be(buffer), Some(u16::from_be_bytes(*b"%s")));

        let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        let rect = (bounds.0 + 10, bounds.1 + 10, bounds.0 + 24, bounds.1 + 150);
        ppc_fill_front_rect(
            &mut loaded.memory,
            front,
            rect,
            PpcRgbColor {
                red: 0xffff,
                green: 0,
                blue: 0,
            },
        );
        loaded.memory.write_bytes(buffer, b"Software").unwrap();
        loaded.cpu.gpr[3] = control;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = text_tag;
        loaded.cpu.gpr[6] = 8;
        loaded.cpu.gpr[7] = buffer;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::LegacyControl(PpcLegacyControlOperation::SetControlData),
        );
        assert_eq!(loaded.cpu.gpr[3], 0);
        let handles = test_handle_records!(loaded);
        let items = ppc_dialog_items_for_dialog(&mut loaded.memory, &handles, dialog).unwrap();
        assert_eq!(
            ppc_handle_bytes(&mut loaded.memory, &handles, items[0].handle).as_deref(),
            Some(b"Software".as_slice())
        );
        // SetControlData redraws the item: erased, then the new text inked.
        let (mut ink, mut white) = (0, 0);
        for y in rect.0..rect.2 {
            for x in rect.1..rect.3 {
                match ppc_quickdraw_read_pixel(&mut loaded.memory, front, (i32::from(x), i32::from(y)))
                {
                    Some(0) => ink += 1,
                    Some(0x7fff) => white += 1,
                    other => panic!("unexpected pixel {other:?} at ({x}, {y})"),
                }
            }
        }
        assert!(ink > 0 && white > 0, "ink={ink} white={white}");
    }
}

/// Run a resource alert of `kind` whose DITL holds only an OK button, leaving
/// it modal, and return whether the alert icon's top-row pixel at local
/// (32, 10) is black and its corner at (20, 10) is still white.
fn alert_icon_corner_pixels(name: &[u8], kind: crate::dialog_manager::AlertKind) -> (bool, bool) {
    let pef = synthetic_pef_with_import(name);
    let mut loaded = load_pef_application(&pef).unwrap();
    assert!(matches!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::AlertReturnDefault(found) if found == kind
    ));
    let alert_id = 200i16;
    let mut alert = vec![0; 12];
    for (offset, value) in [(0, 100i16), (2, 120), (4, 220), (6, 420)] {
        alert[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    alert[8..10].copy_from_slice(&alert_id.to_be_bytes());
    alert[10..12].copy_from_slice(&0x4444u16.to_be_bytes());
    let mut ditl = vec![0; 18];
    for (offset, value) in [(6, 90i16), (8, 210), (10, 110), (12, 280)] {
        ditl[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    ditl[14] = PPC_DIALOG_ITEM_BUTTON;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"OK");
    for (res_type, data) in [(*b"ALRT", alert), (*b"DITL", ditl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: current_resource_refnum,
            path: String::new(),
            res_type: u32::from_be_bytes(res_type),
            res_id: alert_id,
            name: Vec::new(),
            data: data.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
    }
    loaded.cpu.gpr[3] = alert_id as u16 as u32;
    loaded.cpu.gpr[4] = 0;

    let probe = loaded.run_with_hle_imports(128);

    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    let dialog = *loaded.current_gworld;
    let (top, left, _, _) =
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let black = ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK).unwrap();
    let mut pixel = |h: i32, v: i32| {
        ppc_quickdraw_read_pixel(
            &mut loaded.memory,
            surface.front_buffer,
            (i32::from(left) + h, i32::from(top) + v),
        )
        .unwrap()
    };
    (pixel(32, 10) == black, pixel(20, 10) != black)
}

#[test]
fn stop_note_and_caution_alerts_plot_their_standard_icon() {
    use crate::dialog_manager::AlertKind;
    // ROM DialogMgr.a DoAlert plots icon 0/1/2 at ICRect (10,20,42,52);
    // Inside Macintosh Volume I, I-418. The Stop octagon's top row is set
    // at h=32 but clear at its corner; the Note icon's top row is solid.
    assert_eq!(
        alert_icon_corner_pixels(b"StopAlert", AlertKind::Stop),
        (true, true),
        "StopAlert drew no Stop icon"
    );
    assert_eq!(
        alert_icon_corner_pixels(b"NoteAlert", AlertKind::Note),
        (true, false),
        "NoteAlert drew no Note icon"
    );
    // Plain Alert plots no icon.
    assert_eq!(alert_icon_corner_pixels(b"Alert", AlertKind::Alert).0, false);
}

#[test]
fn styled_dialog_text_lines_are_spaced_by_the_fonts_classic_line_height() {
    // TETextBox spaces lines by ascent + descent + leading (Inside
    // Macintosh: Text (1993), pp. 2-26 and 2-89). Mac OS 9.0 reports
    // 12 + 3 + 1 for the 12-point system font, so the second line's ink
    // starts 16 rows below the first's, as on the 68K side.
    use crate::loader::ppc::dispatch_dialog::{ppc_draw_styled_dialog_text, PpcDialogItemTextStyle};
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"DrawText")).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let rect = (10i16, 10i16, 70i16, 90i16);
    let before: Vec<u8> = (0..70u32)
        .flat_map(|row| {
            (0..100u32).map(move |x| front.base_addr + row * front.row_bytes + x)
        })
        .map(|address| loaded.memory.read_u8(address).unwrap())
        .collect();
    let style = PpcDialogItemTextStyle {
        font: PPC_QD_TEXT_FONT_DEFAULT,
        size: PPC_QD_TEXT_SIZE_SYSTEM,
        face: 0,
        mode: PPC_QD_TEXT_MODE_SRC_OR,
        foreground: PpcRgbColor { red: 0, green: 0, blue: 0 },
        background: None,
    };
    ppc_draw_styled_dialog_text(&mut loaded.memory, &loaded.gworlds, rect, b"H\rH", style, PPC_DIALOG_ITEM_STATIC_TEXT, None);
    let mut first_ink = |rows: std::ops::Range<u32>| {
        rows.into_iter().find(|&row| {
            (0..100u32).any(|x| {
                loaded.memory.read_u8(front.base_addr + row * front.row_bytes + x)
                    != Some(before[(row * 100 + x) as usize])
            })
        })
    };
    let line_one = first_ink(0..30).unwrap();
    let line_two = first_ink(line_one + 13..70).unwrap();
    assert_eq!(line_two - line_one, 16);
}

/// A visible dialog whose only item is a pop-up control (menu 300: Red,
/// Orange, Yellow; value 1). Returns the app, dialog, ControlRecord pointer
/// and a global point inside the pop-up box. Menu flashing is off so a
/// release chooses immediately.
fn popup_dialog_fixture() -> (PpcLoadedApp, u32, u32, (i16, i16)) {
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    for (offset, value) in [(0, 60i16), (2, 80), (4, 240), (6, 400)] {
        dlog[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 18];
    for (offset, value) in [(6, 38i16), (8, 126), (10, 58), (12, 226)] {
        ditl[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    ditl[14] = PPC_DIALOG_ITEM_RESOURCE_CONTROL;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(&200i16.to_be_bytes());
    let mut cntl = vec![0; 23];
    cntl[4..6].copy_from_slice(&20i16.to_be_bytes());
    cntl[6..8].copy_from_slice(&100i16.to_be_bytes());
    cntl[10] = 1;
    cntl[14..16].copy_from_slice(&300i16.to_be_bytes());
    cntl[16..18].copy_from_slice(&1008i16.to_be_bytes());
    let mut menu = vec![0; 15];
    menu[0..2].copy_from_slice(&300i16.to_be_bytes());
    menu[10..14].copy_from_slice(&u32::MAX.to_be_bytes());
    for title in [b"Red".as_slice(), b"Orange".as_slice(), b"Yellow".as_slice()] {
        menu.push(title.len() as u8);
        menu.extend_from_slice(title);
        menu.extend_from_slice(&[0; 4]);
    }
    menu.push(0);
    for (res_type, res_id, data) in [
        (*b"DLOG", 128, dlog),
        (*b"DITL", 128, ditl),
        (*b"CNTL", 200, cntl),
        (*b"MENU", 300, menu),
    ] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
                res_type: u32::from_be_bytes(res_type),
                res_id,
                name: Vec::new(),
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
    loaded.cpu.gpr[3] = 128;
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let control_handle = loaded.memory.read_u32_be(items_ptr + 2).unwrap();
    let control = loaded.memory.read_u32_be(control_handle).unwrap();
    assert_eq!(
        loaded.memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET),
        Some(1)
    );
    // Choose immediately on release so the test needs no tick advance.
    loaded
        .memory
        .write_u16_be(crate::memory::globals::addr::MENU_FLASH, 0)
        .unwrap();
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let (press_v, press_h) = (bounds.0 + 48, bounds.1 + 176);

    (loaded, dialog, control, (press_v, press_h))
}

#[test]
fn popup_box_height_comes_from_the_font_not_a_short_control_rect() {
    // Seismic Duck's View > Color... dialog gives its pop-up items
    // 12-pixel DITL rectangles. The System 7 pop-up CDEF (PopupCDEF.c
    // ResizeControl) sizes the box from the menu item height plus
    // popupSlopV and centres it on the rectangle, so the selected item
    // ("Linear") fits. Deriving the box from the short rectangle clipped
    // the text through the box's bottom edge.
    let (mut loaded, dialog, control, _) = popup_dialog_fixture();
    let control_handle = loaded.controls.records()[0].handle;
    ppc_write_rect(&mut loaded.memory, control + PPC_CONTROL_RECT_OFFSET, 38, 126, 50, 226)
        .unwrap();
    let handles = loaded.handles();
    ppc_draw_control_inner(
        &mut loaded.memory,
        &handles,
        &loaded.controls.records(),
        &loaded.gworlds,
        &loaded.process_file_system.vfs_resources,
        *loaded.process_file_system.current_resource_file,
        control_handle,
        true,
    );
    let (box_top, box_bottom) = ppc_popup_box_vertical_bounds(
        38,
        50,
        (PPC_QD_TEXT_FONT_DEFAULT, PPC_QD_TEXT_SIZE_SYSTEM),
    );
    let metrics = get_font_metrics(PPC_QD_TEXT_FONT_DEFAULT, PPC_QD_TEXT_SIZE_SYSTEM);
    assert_eq!(
        box_bottom - box_top,
        metrics.ascent + metrics.descent + metrics.leading + 3
    );
    assert!(box_top < 38 && box_bottom > 50);
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let front = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
        .unwrap()
        .front_buffer;
    let column: Vec<_> = (box_top - 2..box_bottom + 2)
        .map(|v| {
            ppc_quickdraw_read_pixel(
                &mut loaded.memory,
                front,
                (i32::from(bounds.1) + 150, i32::from(bounds.0 + v)),
            )
        })
        .collect();
    let background = column[0];
    assert_ne!(column[2], background, "box top edge sits above the short rect: {column:?}");
    assert_ne!(
        column[(box_bottom - 1 - (box_top - 2)) as usize],
        background,
        "box bottom edge sits below the short rect: {column:?}"
    );
    assert_eq!(column[(box_bottom + 1 - (box_top - 2)) as usize], background);
}

#[test]
fn modal_dialog_slider_thumb_follows_the_held_mouse_to_the_release_point() {
    // Reckless Drivin's Preferences dialog has a Sound Volume slider (CNTL
    // procID 50) and no filter, so ModalDialog tracks it. ModalDialog only
    // tracked pop-up controls: it reported the item at mouse-down without
    // moving the thumb, so the volume could never change. Like TrackControl
    // (Mac OS 8 Control Manager Reference), the thumb follows the mouse
    // while the button is held and settles at the release point.
    let pef = synthetic_pef_with_import(b"GetNewDialog");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut dlog = vec![0; 22];
    for (offset, value) in [(0, 60i16), (2, 80), (4, 240), (6, 400)] {
        dlog[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 18];
    for (offset, value) in [(6, 38i16), (8, 20), (10, 62), (12, 131)] {
        ditl[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    ditl[14] = PPC_DIALOG_ITEM_RESOURCE_CONTROL;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(&200i16.to_be_bytes());
    let mut cntl = vec![0; 23];
    cntl[4..6].copy_from_slice(&24i16.to_be_bytes());
    cntl[6..8].copy_from_slice(&111i16.to_be_bytes());
    cntl[8..10].copy_from_slice(&5i16.to_be_bytes());
    cntl[10] = 1;
    cntl[12..14].copy_from_slice(&10i16.to_be_bytes());
    cntl[16..18].copy_from_slice(&50i16.to_be_bytes());
    for (res_type, res_id, data) in [(*b"DLOG", 128, dlog), (*b"DITL", 128, ditl), (*b"CNTL", 200, cntl)] {
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: String::new(),
                res_type: u32::from_be_bytes(res_type),
                res_id,
                name: Vec::new(),
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
    loaded.cpu.gpr[3] = 128;
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.unsupported_import_index, None);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let control_handle = loaded.memory.read_u32_be(items_ptr + 2).unwrap();
    let control = loaded.memory.read_u32_be(control_handle).unwrap();
    let value = |loaded: &mut PpcLoadedApp| {
        loaded.memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)
    };
    assert_eq!(value(&mut loaded), Some(5));
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    // The thumb centre travels 111 - 11 = 100 pixels from h = 20 + 5.
    let press_v = bounds.0 + 50;
    let at_value = |value: i16| bounds.1 + 25 + value * 10;

    let item_hit_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(item_hit_ptr, vec![0; 2]);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ModalDialog;
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = dialog);
    let run_modal = |loaded: &mut PpcLoadedApp, button: bool, h: i16| {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button,
            mouse_v: press_v,
            mouse_h: h,
            ..PpcInputSnapshot::default()
        });
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = item_hit_ptr;
        loaded.run_with_hle_imports(64)
    };
    // Grabbing the last pixel must not round up to the next value.
    // Drag one step and release back at the original position.
    let edge = at_value(5) + 5;
    loaded.set_event_queue([modal_filter_mouse_down(press_v, edge)]);
    let held = run_modal(&mut loaded, true, edge);
    assert!(matches!(held.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(value(&mut loaded), Some(5));
    let dragged = run_modal(&mut loaded, true, edge + 10);
    assert!(matches!(dragged.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(value(&mut loaded), Some(6));
    let released = run_modal(&mut loaded, false, edge);
    assert!(matches!(released.result, PpcRunResult::Halted { .. }));
    assert_eq!(value(&mut loaded), Some(5));
    loaded.memory.write_u16_be(item_hit_ptr, 0).unwrap();

    loaded.set_event_queue([PpcQueuedEvent {
        what: 1,
        message: 0,
        when: 0,
        where_v: press_v,
        where_h: at_value(5),
        modifiers: 0,
    }]);

    // Mouse-down on the thumb, already dragged to 8 with the button held:
    // the thumb follows and ModalDialog keeps tracking.
    let probe = run_modal(&mut loaded, true, at_value(8));
    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
    assert_eq!(value(&mut loaded), Some(8));

    // Still held, dragged to 2.
    let probe = run_modal(&mut loaded, true, at_value(2));
    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(value(&mut loaded), Some(2));

    // Released past the right end: the thumb pins to the maximum and
    // ModalDialog reports the slider item.
    loaded.set_event_queue([PpcQueuedEvent {
        what: 2,
        message: 0,
        when: 10,
        where_v: press_v,
        where_h: bounds.1 + 300,
        modifiers: 0,
    }]);
    // The pointer has moved back to the middle since mouse-up.
    let probe = run_modal(&mut loaded, false, at_value(5));
    assert!(loaded.event_queue().is_empty());
    assert!(!matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(1));
    assert_eq!(value(&mut loaded), Some(10));
}

/// A visible dialog whose only item is a horizontal scroll bar: 16-pixel
/// arrows, a 100-pixel track, range 0 to 100 and value 50. Its box covers
/// local h 78..94 and travels 84 pixels.
fn scroll_bar_dialog_fixture() -> (PpcLoadedApp, u32, u32) {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetNewDialog")).unwrap();
    let mut dlog = vec![0; 22];
    for (offset, value) in [(0, 60i16), (2, 80), (4, 240), (6, 400)] {
        dlog[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 18];
    for (offset, value) in [(6, 40i16), (8, 20), (10, 56), (12, 152)] {
        ditl[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    ditl[14] = PPC_DIALOG_ITEM_RESOURCE_CONTROL;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(&200i16.to_be_bytes());
    let mut cntl = vec![0; 23];
    for (offset, value) in [(4, 16i16), (6, 132), (8, 50), (12, 100), (16, 16)] {
        cntl[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    cntl[10] = 1;
    for (res_type, res_id, data) in [
        (*b"DLOG", 128, dlog),
        (*b"DITL", 128, ditl),
        (*b"CNTL", 200, cntl),
    ] {
        let ref_num = *loaded.process_file_system.current_resource_file;
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num,
                path: String::new(),
                res_type: u32::from_be_bytes(res_type),
                res_id,
                name: Vec::new(),
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
    loaded.cpu.gpr[3] = 128;
    loaded.run_with_hle_imports(128);
    let dialog = loaded.cpu.gpr[3];
    let items_handle = loaded
        .memory
        .read_u32_be(dialog + PPC_DIALOG_ITEMS_OFFSET)
        .unwrap();
    let items_ptr = loaded.memory.read_u32_be(items_handle).unwrap();
    let control_handle = loaded.memory.read_u32_be(items_ptr + 2).unwrap();
    let control = loaded.memory.read_u32_be(control_handle).unwrap();
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = dialog);
    (loaded, dialog, control)
}

fn scroll_bar_value(loaded: &mut PpcLoadedApp, control: u32) -> Option<u16> {
    loaded
        .memory
        .read_u16_be(control + PPC_CONTROL_VALUE_OFFSET)
}

#[test]
fn modal_dialog_drags_a_scroll_box_until_release() {
    let (mut loaded, dialog, control) = scroll_bar_dialog_fixture();
    assert_eq!(scroll_bar_value(&mut loaded, control), Some(50));
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let press = (bounds.0 + 48, bounds.1 + 85);
    let item_hit_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(item_hit_ptr, vec![0; 2]);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ModalDialog;
    let run_modal = |loaded: &mut PpcLoadedApp, button: bool, (v, h): (i16, i16)| {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button,
            mouse_v: v,
            mouse_h: h,
            ..PpcInputSnapshot::default()
        });
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = item_hit_ptr;
        let probe = loaded.run_with_hle_imports(64);
        matches!(probe.result, PpcRunResult::Halted { .. })
    };

    // Held, the bar keeps its value; a quarter of the travel is 21 pixels.
    loaded.set_event_queue([modal_filter_mouse_down(press.0, press.1)]);
    assert!(!run_modal(&mut loaded, true, press));
    assert!(!run_modal(&mut loaded, true, (press.0, press.1 + 21)));
    assert_eq!(scroll_bar_value(&mut loaded, control), Some(50));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
    assert!(loaded.toolbox_startup.scroll_outline.is_some());

    // Dropped, it takes the new value and ModalDialog reports the item.
    assert!(run_modal(&mut loaded, false, (press.0, press.1 + 21)));
    assert_eq!(scroll_bar_value(&mut loaded, control), Some(75));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(1));
    assert!(loaded.toolbox_startup.scroll_outline.is_none());

    // Released far from the bar, nothing changes and nothing is reported.
    loaded.memory.write_u16_be(item_hit_ptr, 0).unwrap();
    let press = (press.0, press.1 + 21);
    loaded.set_event_queue([modal_filter_mouse_down(press.0, press.1)]);
    assert!(!run_modal(&mut loaded, true, press));
    assert!(!run_modal(&mut loaded, false, (press.0 + 80, press.1 - 21)));
    assert_eq!(scroll_bar_value(&mut loaded, control), Some(75));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
    assert!(loaded.toolbox_startup.scroll_outline.is_none());
    assert!(loaded.toolbox_startup.modal_dialog_scroll_box.is_none());
}

#[test]
fn dialog_select_drags_a_scroll_box_until_release() {
    let (mut loaded, dialog, control) = scroll_bar_dialog_fixture();
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let press = (bounds.0 + 48, bounds.1 + 85);
    let event_ptr = PPC_DATA_BASE + 0x1000;
    let dialog_out = event_ptr + 0x20;
    let item_hit_ptr = event_ptr + 0x24;
    loaded.memory.add_region(event_ptr, vec![0; 0x28]);
    ppc_write_event_record(&mut loaded.memory, event_ptr, 1, 0, 0, press.0, press.1, 0);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DialogCompatibility(
        PpcDialogCompatibilityOperation::DialogSelect,
    );
    let run_select = |loaded: &mut PpcLoadedApp, button: bool, (v, h): (i16, i16)| {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button,
            mouse_v: v,
            mouse_h: h,
            ..PpcInputSnapshot::default()
        });
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = event_ptr;
        loaded.cpu.gpr[4] = dialog_out;
        loaded.cpu.gpr[5] = item_hit_ptr;
        let probe = loaded.run_with_hle_imports(64);
        matches!(probe.result, PpcRunResult::Halted { .. })
    };

    assert!(!run_select(&mut loaded, true, press));
    assert!(!run_select(&mut loaded, true, (press.0, press.1 + 21)));
    assert_eq!(scroll_bar_value(&mut loaded, control), Some(50));
    assert!(run_select(&mut loaded, false, (press.0, press.1 + 21)));
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(1));
    assert_eq!(scroll_bar_value(&mut loaded, control), Some(75));

    // Released far from the bar, nothing changes and nothing is reported.
    let press = (press.0, press.1 + 21);
    ppc_write_event_record(&mut loaded.memory, event_ptr, 1, 0, 0, press.0, press.1, 0);
    assert!(!run_select(&mut loaded, true, press));
    assert!(run_select(&mut loaded, false, (press.0 + 80, press.1)));
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
    assert_eq!(scroll_bar_value(&mut loaded, control), Some(75));
}

#[test]
fn modal_dialog_tracks_popup_control_menu_until_release() {
    // StarCraft's Startup Options and other PPC dialogs leave pop-up controls
    // to ModalDialog. ModalDialog tracks the control like TrackControl: the
    // menu opens at mouse-down, follows the mouse while the button is held,
    // and the release row becomes the control value. Picking the row under
    // the mouse-down point instead always re-chose the current item, so the
    // value could never change.
    let (mut loaded, dialog, control, (press_v, press_h)) = popup_dialog_fixture();
    let item_hit_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(item_hit_ptr, vec![0; 2]);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ModalDialog;
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = dialog);
    let run_modal = |loaded: &mut PpcLoadedApp, button: bool, v: i16| {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button,
            mouse_v: v,
            mouse_h: press_h,
            ..PpcInputSnapshot::default()
        });
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = item_hit_ptr;
        loaded.run_with_hle_imports(64)
    };

    loaded.set_event_queue([PpcQueuedEvent {
        what: 1,
        message: 0,
        when: 0,
        where_v: press_v,
        where_h: press_h,
        modifiers: 0,
    }]);
    let probe = run_modal(&mut loaded, true, press_v);
    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));
    assert!(
        loaded
            .toolbox_startup
            .execution
            .menu()
            .context()
            .native_popup()
            .is_some(),
        "the mouse-down opens the pop-up menu"
    );

    // Drag down two rows with the button held: still tracking.
    let probe = run_modal(&mut loaded, true, press_v + 36);
    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(0));

    // Release over the third row: ModalDialog reports the pop-up item.
    let probe = run_modal(&mut loaded, false, press_v + 36);
    assert!(!matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(1));
    assert_eq!(
        loaded.memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET),
        Some(3)
    );
    assert!(loaded
        .toolbox_startup
        .execution
        .menu()
        .context()
        .native_popup()
        .is_none());
}

#[test]
fn dialog_select_tracks_popup_control_menu_until_release() {
    // StarCraft's Startup Options runs its own WaitNextEvent loop and hands
    // mouse-downs to DialogSelect, which tracks controls with TrackControl
    // (Macintosh Toolbox Essentials (1992), p. 6-128). DialogSelect stays on
    // the same event while the pop-up menu is open and returns true with the
    // item once a menu item is chosen.
    let (mut loaded, dialog, control, (press_v, press_h)) = popup_dialog_fixture();
    let event_ptr = PPC_DATA_BASE + 0x1000;
    let dialog_out = event_ptr + 0x20;
    let item_hit_ptr = event_ptr + 0x24;
    loaded.memory.add_region(event_ptr, vec![0; 0x28]);
    ppc_write_event_record(&mut loaded.memory, event_ptr, 1, 0, 0, press_v, press_h, 0);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DialogCompatibility(
        PpcDialogCompatibilityOperation::DialogSelect,
    );
    let run_select = |loaded: &mut PpcLoadedApp, button: bool, v: i16| {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button: button,
            mouse_v: v,
            mouse_h: press_h,
            ..PpcInputSnapshot::default()
        });
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = event_ptr;
        loaded.cpu.gpr[4] = dialog_out;
        loaded.cpu.gpr[5] = item_hit_ptr;
        loaded.run_with_hle_imports(64)
    };

    let probe = run_select(&mut loaded, true, press_v);
    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert!(
        loaded
            .toolbox_startup
            .execution
            .menu()
            .context()
            .native_popup()
            .is_some(),
        "the mouse-down opens the pop-up menu"
    );
    let probe = run_select(&mut loaded, true, press_v + 36);
    assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));

    let probe = run_select(&mut loaded, false, press_v + 36);
    assert!(!matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u32_be(dialog_out), Some(dialog));
    assert_eq!(loaded.memory.read_u16_be(item_hit_ptr), Some(1));
    assert_eq!(
        loaded.memory.read_u16_be(control + PPC_CONTROL_VALUE_OFFSET),
        Some(3)
    );
}

#[test]
fn modal_dialog_tracks_push_button_until_release_and_allows_drag_cancel() {
    assert_modal_button_tracking(PPC_DIALOG_ITEM_BUTTON);
}

#[test]
fn modal_dialog_tracks_options_until_release_and_allows_drag_cancel() {
    assert_modal_button_tracking(PPC_DIALOG_ITEM_CHECKBOX);
    assert_modal_button_tracking(crate::dialog_manager::DIALOG_ITEM_RADIO);
}

fn assert_modal_button_tracking(item_type: u8) {
    let (mut loaded, _, hit) = modal_dialog_with_button_type(0, item_type);
    let click = modal_filter_mouse_down(80, 130);
    let step = |loaded: &mut PpcLoadedApp, mouse_button, mouse_h| {
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_button,
            mouse_v: 80,
            mouse_h,
            ..PpcInputSnapshot::default()
        });
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = hit;
        loaded.run_with_hle_imports(64).result
    };
    loaded.set_event_queue([click]);
    for (down, h) in [(true, 130), (true, 190), (false, 190)] {
        assert!(matches!(step(&mut loaded, down, h), PpcRunResult::CycleLimit { .. }));
        assert_eq!(loaded.memory.read_u16_be(hit), Some(0));
    }
    loaded.set_event_queue([click]);
    for h in [130, 190, 130] {
        assert!(matches!(step(&mut loaded, true, h), PpcRunResult::CycleLimit { .. }));
    }
    assert!(matches!(step(&mut loaded, false, 130), PpcRunResult::Halted { .. }));
    assert_eq!(loaded.memory.read_u16_be(hit), Some(1));
}

#[test]
fn modal_radio_uses_mouse_up_before_later_pointer_motion() {
    for (release_h, live_h, expected) in [(190, 130, 0), (130, 190, 1)] {
        let (mut loaded, _, hit) =
            modal_dialog_with_button_type(0, crate::dialog_manager::DIALOG_ITEM_RADIO);
        loaded.set_event_queue([modal_filter_mouse_down(80, 130)]);
        for down in [true, false] {
            if !down {
                loaded.set_event_queue([PpcQueuedEvent {
                    what: 2,
                    ..modal_filter_mouse_down(80, release_h)
                }]);
            }
            loaded.set_input_snapshot(PpcInputSnapshot {
                mouse_button: down,
                mouse_v: 80,
                mouse_h: if down { 130 } else { live_h },
                ..PpcInputSnapshot::default()
            });
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = hit;
            let result = loaded.run_with_hle_imports(64).result;
            if down || expected == 0 {
                assert!(matches!(result, PpcRunResult::CycleLimit { .. }));
            } else {
                assert!(matches!(result, PpcRunResult::Halted { .. }));
            }
            assert_eq!(loaded.memory.read_u16_be(hit), Some(if down { 0 } else { expected }));
        }
    }
}

#[test]
fn double_click_selects_the_entire_space_run_without_adjacent_words() {
    for offset in 1..=2 {
        assert_eq!(ppc_te_word_bounds(b"a  c", offset), (1, 3));
    }
    assert_eq!(ppc_te_word_bounds(b"  a", 0), (0, 2));
    assert_eq!(ppc_te_word_bounds(b"a  ", 3), (1, 3));
    assert_eq!(ppc_te_word_bounds(b"a  c", 3), (3, 4));
}

#[test]
fn modal_chicago_braces_have_mirrored_ink_and_five_pixel_cells() {
    for size in [0, 12] {
        for (ch, inset, tip) in [('{', 1, 0b1100), ('}', 0, 0b0011)] {
            let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, ch).unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.advance), (4, 11, 5));
            assert_eq!((glyph.origin_x, glyph.origin_y), (inset, -9));
            let rows: Vec<_> = data[glyph.data_offset..][..44]
                .chunks_exact(4)
                .map(|row| row.iter().fold(0u8, |bits, &p| (bits << 1) | u8::from(p != 0)))
                .collect();
            assert_eq!(rows[4], tip);
            assert_eq!(rows[0], tip ^ 0b1111);
            assert_eq!(rows[10], rows[0]);
            assert_eq!(rows[5], 0b0110);
        }
    }
}

#[test]
fn modal_chicago_asterisk_keeps_six_arms_in_a_seven_pixel_cell() {
    for size in [0, 12] {
        let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, '*').unwrap();
        assert_eq!((glyph.width, glyph.height, glyph.advance), (6, 5, 7));
        assert_eq!((glyph.origin_x, glyph.origin_y), (0, -8));
        let rows: Vec<_> = data[glyph.data_offset..][..30]
            .chunks_exact(6)
            .map(|row| row.iter().fold(0u8, |bits, &p| (bits << 1) | u8::from(p != 0)))
            .collect();
        assert_eq!(rows, [0b010010, 0b001100, 0b111111, 0b001100, 0b010010]);
    }
}

#[test]
fn modal_chicago_plus_centers_two_pixel_strokes_in_a_seven_pixel_cell() {
    for size in [0, 12] {
        let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, '+').unwrap();
        assert_eq!((glyph.width, glyph.height, glyph.advance), (6, 6, 7));
        assert_eq!((glyph.origin_x, glyph.origin_y), (0, -7));
        for y in 0..6 {
            for x in 0..6 {
                let ink = matches!(x, 2 | 3) || matches!(y, 2 | 3);
                assert_eq!(data[glyph.data_offset + y * 6 + x], if ink { 255 } else { 0 });
            }
        }
    }
}

#[test]
fn modal_chicago_equals_draws_two_heavy_bars() {
    for size in [0, 12] {
        let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, '=').unwrap();
        assert_eq!((glyph.width, glyph.height), (5, 5));
        assert_eq!((glyph.origin_x, glyph.origin_y), (0, -6));
        for y in 0..5 {
            let start = glyph.data_offset + y * 5;
            assert_eq!(&data[start..start + 5], &[if y == 2 { 0 } else { 255 }; 5]);
        }
    }
}

#[test]
fn modal_chicago_number_sign_has_two_staggered_double_bars() {
    let rows = [
        "....#.#..", "....#.#..", ".########", ".########", "...#.#...",
        "########.", "########.", "..#.#....", "..#.#....",
    ];
    for size in [0, 12] {
        let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, '#').unwrap();
        assert_eq!((glyph.width, glyph.height, glyph.advance), (9, 9, 10));
        assert_eq!((glyph.origin_x, glyph.origin_y), (0, -9));
        for (y, row) in rows.iter().enumerate() {
            for (x, pixel) in row.bytes().enumerate() {
                let expected = if pixel == b'#' { 255 } else { 0 };
                assert_eq!(data[glyph.data_offset + y * 9 + x], expected);
            }
        }
    }
}

#[test]
fn modal_chicago_at_sign_matches_mac_os_edit_field() {
    let rows = [
        "....####...", "..##....##.", "..#......#.", ".#..##.#..#",
        ".#.##.##..#", ".#.##.##..#", ".#.##.##..#", ".#..##.###.",
        "..#........", "..##.......", "....####...",
    ];
    for size in [0, 12] {
        let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, '@').unwrap();
        assert_eq!(glyph.advance, 11);
        assert_eq!((glyph.width, glyph.height, glyph.origin_x, glyph.origin_y), (10, 11, 1, -9));
        for (y, row) in rows.iter().enumerate() {
            for (x, pixel) in row.bytes().skip(1).enumerate() {
                let expected = if pixel == b'#' { 255 } else { 0 };
                assert_eq!(data[glyph.data_offset + y * 10 + x], expected);
            }
        }
    }
}

#[test]
fn modal_chicago_square_brackets_frame_two_pixel_stems() {
    // Mac OS 8.1 edit field, measured from the start of "[]{}".
    for size in [0, 12] {
        for (ch, stem) in [('[', [255, 255, 0]), (']', [0, 255, 255])] {
            let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, ch).unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.origin_x, glyph.origin_y, glyph.advance), (3, 11, 1, -9, 5));
            for y in 0..11 {
                let start = glyph.data_offset + 3 * y;
                let expected = if y == 0 || y == 10 { [255; 3] } else { stem };
                assert_eq!(data[start..start + 3], expected, "{ch} row {y}");
            }
        }
    }
}

#[test]
fn modal_chicago_dollar_sign_matches_mac_os_edit_field() {
    // Chicago 12 in a Mac OS 8.1 NewDialog field, including both ends of the stroke.
    let rows = [
        "...#..", ".#####", "##.#..", "##.#..", "####..", ".####.",
        "..####", "..#.##", "..#.##", "#####.", "..#...",
    ];
    for size in [0, 12] {
        let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, '$').unwrap();
        assert_eq!((glyph.width, glyph.height, glyph.origin_x, glyph.origin_y, glyph.advance), (6, 11, 1, -10, 7));
        for (y, row) in rows.iter().enumerate() {
            for (x, pixel) in row.bytes().enumerate() {
                let expected = if pixel == b'#' { 255 } else { 0 };
                assert_eq!(data[glyph.data_offset + y * 6 + x], expected, "pixel ({x}, {y})");
            }
        }
    }
}

#[test]
fn modal_chicago_percent_and_ampersand_match_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog, including the left bearing and space to the next glyph.
    let percent = [
        ".###...#...", "##.##..#...", "##.##.#....",
        ".###.#.....", ".....#.....", "....#..###.",
        "....#.##.##", "...#..##.##", "...#...###.",
    ];
    let ampersand = [
        "..###...", ".##.##..", ".##.##..",
        "..###...", ".###..##", "##.##.##",
        "##..###.", "##..###.", ".####.##",
    ];
    for size in [0, 12] {
        for (ch, left, advance, rows) in [('%', 0, 11, percent), ('&', 1, 9, ampersand)] {
            let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, ch).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (left, -9, advance));
            assert_eq!((glyph.width as usize, glyph.height), (rows[0].len(), 9));
            for (y, row) in rows.iter().enumerate() {
                for (x, pixel) in row.bytes().enumerate() {
                    let expected = if pixel == b'#' { 255 } else { 0 };
                    assert_eq!(data[glyph.data_offset + y * row.len() + x], expected, "{ch} ({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn modal_chicago_comparison_signs_match_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog, including both bearings in each six-pixel cell.
    for size in [0, 12] {
        for (ch, rows) in [
            ('<', ["...##.", "..##..", ".##...", ".##...", "..##..", "...##."]),
            ('>', [".##...", "..##..", "...##.", "...##.", "..##..", ".##..."]),
        ] {
            let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, ch).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (1, -6, 6));
            assert_eq!((glyph.width, glyph.height), (4, 6));
            for (y, row) in rows.iter().enumerate() {
                for (x, pixel) in row.bytes().skip(1).take(4).enumerate() {
                    let expected = if pixel == b'#' { 255 } else { 0 };
                    assert_eq!(data[glyph.data_offset + y * 4 + x], expected, "{ch} ({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn modal_chicago_underscore_matches_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog shows three five-pixel strokes in 18 pixels.
    for size in [0, 12] {
        assert_eq!(ppc_text_width_bytes(PPC_QD_TEXT_FONT_DEFAULT, size, 0, b"___"), 18);
        let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, '_').unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (1, 1, 6));
        assert_eq!((glyph.width, glyph.height), (5, 1));
        assert_eq!(&data[glyph.data_offset..][..5], &[255; 5]);
    }
}

#[test]
fn modal_chicago_vertical_bar_matches_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog draws two columns in each five-pixel cell.
    for size in [0, 12] {
        assert_eq!(ppc_text_width_bytes(PPC_QD_TEXT_FONT_DEFAULT, size, 0, b"|||"), 15);
        let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, size, '|').unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (2, -9, 5));
        assert_eq!((glyph.width, glyph.height), (2, 11));
        assert_eq!(&data[glyph.data_offset..][..22], &[255; 22]);
    }
}

#[test]
fn modal_chicago_slashes_match_mac_os_edit_fields() {
    // Six-pixel cells from a Mac OS 8.1 NewDialog editText capture.
    for size in [0, 12] {
        let font = PPC_QD_TEXT_FONT_DEFAULT;
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"/\\/@"), 29);
        for (ch, rows) in [
            ('/', [1, 3, 2, 6, 4, 12, 8, 24, 16]),
            ('\\', [32, 48, 16, 24, 8, 12, 4, 6, 2]),
        ] {
            let (glyph, data) = get_glyph(font, size, ch).unwrap();
            assert_eq!((glyph.origin_y, glyph.height, glyph.advance), (-9, 9, 6));
            let ink = &data[glyph.data_offset..][..glyph.width as usize * 9];
            for (row, expected) in ink.chunks_exact(glyph.width as usize).zip(rows) {
                let mut bits = 0;
                for (x, &pixel) in row.iter().enumerate() {
                    if pixel != 0 {
                        bits |= 32 >> (glyph.origin_x as usize + x);
                    }
                }
                assert_eq!(bits, expected, "{ch}");
            }
        }
    }
}

#[test]
fn modal_chicago_question_mark_matches_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog capture, including the leading blank column.
    let rows = [".####.", "....##", "....##", "...##.", "..##..", "..##..", "......", "..##..", "..##.."];
    for size in [0, 12] {
        let font = PPC_QD_TEXT_FONT_DEFAULT;
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"???@"), 29);
        let (glyph, data) = get_glyph(font, size, '?').unwrap();
        assert_eq!((glyph.origin_y, glyph.height, glyph.advance), (-9, 9, 6));
        let width = glyph.width as usize;
        let ink = &data[glyph.data_offset..][..width * rows.len()];
        for (row, expected) in ink.chunks_exact(width).zip(rows) {
            let mut cell = [b'.'; 6];
            for (x, &pixel) in row.iter().enumerate() {
                if pixel != 0 {
                    cell[glyph.origin_x as usize + x] = b'#';
                }
            }
            assert_eq!(cell, expected.as_bytes());
        }
    }
}

#[test]
fn modal_chicago_circumflex_matches_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog shows six ink columns after one blank column.
    for size in [0, 12] {
        let font = PPC_QD_TEXT_FONT_DEFAULT;
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"^^^@"), 32);
        let (glyph, data) = get_glyph(font, size, '^').unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (1, -9, 7));
        assert_eq!((glyph.width, glyph.height), (6, 5));
        let ink = &data[glyph.data_offset..][..30];
        for (row, expected) in ink.chunks_exact(6).zip(["..##..", ".####.", ".####.", "##..##", "##..##"]) {
            assert_eq!(row, expected.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect::<Vec<_>>());
        }
    }
}

#[test]
fn modal_chicago_section_sign_matches_mac_os_edit_fields() {
    // MacRoman 0xA4 in a Mac OS 8.1 NewDialog field.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xA4\xA4\xA4@"), 26);
        let (glyph, data) = get_glyph(font, size, char::from(0xA4u8)).unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (1, -9, 5));
        assert_eq!((glyph.width, glyph.height), (4, 9));
        let rows = [".###", "#...", "##..", "###.", "#..#", ".###", "..##", "...#", "###."];
        let expected: Vec<u8> = rows.concat().bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
        assert_eq!(&data[glyph.data_offset..][..36], expected);
    }
}

#[test]
fn modal_chicago_plus_minus_matches_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xB1\xB1\xB1@"), 32);
        let (glyph, data) = get_glyph(font, size, char::from(0xB1u8)).unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (1, -8, 7));
        assert_eq!((glyph.width, glyph.height), (6, 9));
        let rows = [
            "..##..", "..##..", "######", "######", "..##..", "..##..", "......", "######", "######",
        ];
        let expected: Vec<u8> = rows.concat().bytes()
            .map(|b| if b == b'#' { 255 } else { 0 })
            .collect();
        assert_eq!(&data[glyph.data_offset..][..54], expected);
    }
}

#[test]
fn modal_chicago_pilcrow_matches_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xA6\xA6\xA6@"), 32);
        let (glyph, data) = get_glyph(font, size, char::from(0xA6u8)).unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (0, -9, 7));
        assert_eq!((glyph.width, glyph.height), (6, 9));
        let rows = [
            ".#####", "##.#.#", "##.#.#", "##.#.#", ".###.#", "...#.#", "...#.#", "...#.#", "...#.#",
        ];
        let expected: Vec<u8> = rows.concat().bytes()
            .map(|b| if b == b'#' { 255 } else { 0 })
            .collect();
        assert_eq!(&data[glyph.data_offset..][..54], expected);
    }
}

#[test]
fn modal_chicago_trademark_matches_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xAA\xAA\xAA@"), 35);
        let (glyph, data) = get_glyph(font, size, char::from(0xAAu8)).unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (0, -9, 8));
        assert_eq!((glyph.width, glyph.height), (8, 4));
        let rows = ["####...#", ".#.##.##", ".#.#.#.#", ".#.#.#.#"];
        let expected: Vec<u8> = rows.concat().bytes()
            .map(|b| if b == b'#' { 255 } else { 0 })
            .collect();
        assert_eq!(&data[glyph.data_offset..][..32], expected);
    }
}

#[test]
fn modal_chicago_spacing_accents_match_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        for (byte, x, y, rows) in [
            (0xABu8, 2, -10, [".##", "##."]),
            (0xACu8, 1, -11, ["#..#", "#..#"]),
        ] {
            let text = [byte, byte, byte, b'@'];
            assert_eq!(ppc_text_width_bytes(font, size, 0, &text), 29);
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (x, y, 6));
            assert_eq!((glyph.width as usize, glyph.height), (rows[0].len(), 2));
            let expected: Vec<u8> = rows.concat().bytes()
                .map(|b| if b == b'#' { 255 } else { 0 })
                .collect();
            assert_eq!(&data[glyph.data_offset..][..expected.len()], expected);
        }
    }
}

#[test]
fn modal_chicago_not_equal_matches_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xAD\xAD\xAD@"), 32);
        let (glyph, data) = get_glyph(font, size, char::from(0xAD)).unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (1, -7, 7));
        assert_eq!((glyph.width, glyph.height), (5, 7));
        let rows = ["...#.", "#####", "#####", "..#..", "#####", "#####", ".#..."];
        let expected: Vec<u8> = rows.concat().bytes()
            .map(|b| if b == b'#' { 255 } else { 0 })
            .collect();
        assert_eq!(&data[glyph.data_offset..][..35], expected);
    }
}

#[test]
fn modal_chicago_micro_and_partial_match_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    // Chicago 12 in a Mac OS 8.1 NewDialog edit field.
    for (byte, top, rows) in [
        (0xB5, -7, [
            "##..##", "##..##", "##..##", "##..##", "##..##",
            "##.###", "###.##", "##....", "##....",
        ]),
        (0xB6, -9, [
            ".###..", "...##.", "....##", ".#####", "##..##",
            "##..##", "##..##", "##..##", ".####.",
        ]),
    ] {
        for size in [0, 12] {
            assert_eq!(ppc_text_width_bytes(font, size, 0, &[byte, byte, byte, b'@']), 35);
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (1, top, 8));
            assert_eq!((glyph.width, glyph.height), (6, 9));
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * 6;
                let expected: Vec<_> = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
                assert_eq!(&data[start..start + 6], expected);
            }
        }
    }
}

#[test]
fn modal_chicago_sum_and_product_match_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    // Chicago 12 in a Mac OS 8.1 NewDialog edit field.
    for (byte, left, advance, rows) in [
        (0xB7, 1, 7, [
            "######", "###...", ".###..", "..###.", "...##.", "..##..", ".##...", "######", "######",
        ]),
        (0xB8, 0, 8, [
            "########", ".##..##.", ".##..##.", ".##..##.", ".##..##.",
            ".##..##.", ".##..##.", ".##..##.", ".##..##.",
        ]),
    ] {
        for size in [0, 12] {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (left, -9, advance));
            let width = rows[0].len();
            assert_eq!((glyph.width as usize, glyph.height), (width, 9));
            assert_eq!(
                ppc_text_width_bytes(font, size, 0, &[byte, byte, byte, b'@']),
                if byte == 0xB7 { 32 } else { 35 }
            );
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * width;
                let expected: Vec<_> = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
                assert_eq!(&data[start..start + width], expected);
            }
        }
    }
}

#[test]
fn modal_chicago_inequalities_match_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    // Chicago 12 in a Mac OS 8.1 NewDialog edit field.
    for (byte, rows) in [
        (0xB2, ["..##.", ".##..", "##...", "##...", ".##..", "..##.", ".....", "#####", "#####"]),
        (0xB3, [".##..", "..##.", "...##", "...##", "..##.", ".##..", ".....", "#####", "#####"]),
    ] {
        for size in [0, 12] {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (1, -8, 6));
            assert_eq!((glyph.width, glyph.height), (5, 9));
            assert_eq!(ppc_text_width_bytes(font, size, 0, &[byte, byte, byte, b'@']), 29);
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * 5;
                let expected: Vec<_> = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
                assert_eq!(&data[start..start + 5], expected);
            }
        }
    }
}

#[test]
fn modal_chicago_infinity_matches_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let rows = [".##.##.", "#.##..#", "#..##.#", ".##.##."];
    for size in [0, 12] {
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xB0\xB0\xB0@"), 38);
        let (glyph, data) = get_glyph(font, size, char::from(0xB0)).unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (1, -6, 9));
        assert_eq!((glyph.width, glyph.height), (7, 4));
        for (y, row) in rows.iter().enumerate() {
            let start = glyph.data_offset + y * 7;
            let expected: Vec<_> = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
            assert_eq!(&data[start..start + 7], expected);
        }
    }
}

#[test]
fn modal_chicago_capital_slashed_o_matches_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let rows = [
        "..###..#",
        ".##.###.",
        "##...##.",
        "##..###.",
        "##.#.##.",
        "##.#.##.",
        "###..##.",
        ".##.##..",
        "#.###...",
    ];
    for size in [0, 12] {
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xAF\xAF\xAF@"), 35);
        let (glyph, data) = get_glyph(font, size, char::from(0xAF)).unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (1, -9, 8));
        assert_eq!((glyph.width, glyph.height), (8, 9));
        for (y, row) in rows.iter().enumerate() {
            let start = glyph.data_offset + y * 8;
            let expected: Vec<_> = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
            assert_eq!(&data[start..start + 8], expected);
        }
    }
}

#[test]
fn modal_chicago_capital_ae_matches_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let rows = [
        "....######",
        "...####...",
        "...####...",
        "..##.##...",
        "..##.####.",
        ".##..##...",
        ".######...",
        "##...##...",
        "##...#####",
    ];
    for size in [0, 12] {
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xAE\xAE\xAE@"), 41);
        let (glyph, data) = get_glyph(font, size, char::from(0xAE)).unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (0, -9, 10));
        assert_eq!((glyph.width, glyph.height), (10, 9));
        for (y, row) in rows.iter().enumerate() {
            let start = glyph.data_offset + y * 10;
            let expected: Vec<_> = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
            assert_eq!(&data[start..start + 10], expected);
        }
    }
}

#[test]
fn modal_chicago_pi_and_integral_match_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    // Chicago 12 in a Mac OS 8.1 NewDialog field, including the integral's descender.
    for (byte, top, width, rows) in [
        (0xB9, -7, 8, &[
            "########", ".##..##.", ".##..##.", ".##..##.", ".##..##.", ".##..##.", ".##..##.",
        ][..]),
        (0xBA, -9, 6, &[
            "...###", "..##..", "..##..", "..##..", "..##..", "..##..",
            "..##..", "..##..", "..##..", "..##..", "###...",
        ][..]),
    ] {
        for size in [0, 12] {
            assert_eq!(ppc_text_width_bytes(font, size, 0, &[byte, byte, byte, b'@']), 3 * width + 11);
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y), (0, top));
            assert_eq!(i16::from(glyph.advance), width);
            assert_eq!((glyph.width as usize, glyph.height as usize), (width as usize, rows.len()));
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * row.len();
                let expected: Vec<_> = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
                assert_eq!(&data[start..start + row.len()], expected);
            }
        }
    }
}

#[test]
fn modal_chicago_math_signs_match_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog. The radical extends one pixel beyond its advance.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for (byte, advance, left, top, rows) in [
        (0xC4, 6, 0, -9, &[
            "...###", "..##..", "..##..", "..##..", ".####.", "..##..",
            "..##..", "..##..", "..##..", "..##..", "###...",
        ][..]),
        (0xC5, 7, 1, -6, &[".##.#", "#.##.", ".....", ".##.#", "#.##."][..]),
        (0xC6, 8, 0, -9, &[
            "...##...", "...##...", "..###...", "..#.##..", "..#.##..",
            ".##.###.", ".#...##.", "##...##.", "########",
        ][..]),
        (0xC2, 7, 1, -5, &["#####", "#####", "....#"][..]),
        (0xC3, 7, 0, -9, &[
            ".......#", "......##", "......#.", ".....##.", ".....#..",
            "##..##..", "###.#...", ".####...", "..##....",
        ][..]),
    ] {
        for size in [0, 12] {
            assert_eq!(ppc_text_width_bytes(font, size, 0, &[byte, byte, byte, b'@']), 3 * advance + 11);
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y), (left, top));
            assert_eq!(glyph.width as usize, rows[0].len());
            assert_eq!(glyph.height as usize, rows.len());
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * row.len();
                let expected: Vec<_> = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
                assert_eq!(&data[start..start + row.len()], expected);
            }
        }
    }
}

#[test]
fn modal_chicago_inverted_punctuation_matches_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog, three identical marks followed by @.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for (byte, advance, left, rows) in [
        (0xC0, 6, 1, ["..##.", "..##.", ".....", "..##.", "..##.", ".##..", "##...", "##...", ".####"]),
        (0xC1, 5, 2, ["##", "##", "..", "##", "##", "##", "##", "##", "##"]),
    ] {
        for size in [0, 12] {
            let sample = [byte, byte, byte, b'@'];
            assert_eq!(ppc_text_width_bytes(font, size, 0, &sample), 3 * advance + 11);
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y), (left, -9));
            assert_eq!(glyph.width as usize, rows[0].len());
            assert_eq!(glyph.height as usize, rows.len());
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * row.len();
                let expected: Vec<_> = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
                assert_eq!(&data[start..start + row.len()], expected);
            }
        }
    }
}

#[test]
fn modal_chicago_small_ae_and_slashed_o_match_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog, three identical letters followed by @.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for (byte, advance, top, rows) in [
        (0xBE, 12, -7, &[
            ".####.###.", "....##..##", ".#####..##", "##..######", "##..##....", "##.###....", ".##...####",
        ][..]),
        (0xBF, 8, -8, &[
            ".....#", ".####.", "##..##", "##.###", "###.##", "###.##", "##..##", ".####.", "#.....",
        ][..]),
    ] {
        for size in [0, 12] {
            let sample = [byte, byte, byte, b'@'];
            assert_eq!(ppc_text_width_bytes(font, size, 0, &sample), 3 * advance + 11);
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y), (1, top));
            assert_eq!(glyph.width as usize, rows[0].len());
            assert_eq!(glyph.height as usize, rows.len());
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * row.len();
                let expected: Vec<_> = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
                assert_eq!(&data[start..start + row.len()], expected);
            }
        }
    }
}

#[test]
fn modal_chicago_ordinal_indicators_match_mac_os_edit_fields() {
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    // Mac OS 8.1 NewDialog, Chicago 12. Both indicators have a raised underline.
    for (byte, rows) in [
        (0xBB, [".###.", "...##", ".####", "##.##", ".####", ".....", "#####"]),
        (0xBC, [".###.", "##.##", "##.##", "##.##", ".###.", ".....", "#####"]),
    ] {
        for size in [0, 12] {
            assert_eq!(ppc_text_width_bytes(font, size, 0, &[byte, byte, byte, b'@']), 29);
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (1, -9, 6));
            assert_eq!((glyph.width, glyph.height), (5, 7));
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * row.len();
                let expected: Vec<_> = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
                assert_eq!(&data[start..start + row.len()], expected);
            }
        }
    }
}

#[test]
fn modal_chicago_division_and_lozenge_match_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog, MacRoman ÷÷÷@ and ◊◊◊@.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let cases: [(u8, u8, &[&str]); 2] = [
        (0xD6, 7, &[
            "..##..", "..##..", "......", "######", "######", "......", "..##..", "..##..",
        ]),
        (0xD7, 8, &[
            "...#...", "..#.#..", ".#...#.", "#.....#", ".#...#.", "..#.#..", "...#...",
        ]),
    ];
    for size in [0, 12] {
        for (byte, advance, rows) in cases {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!(glyph.advance, advance);
            assert_eq!((glyph.width, glyph.height), (rows[0].len() as u8, rows.len() as u8));
            assert_eq!((glyph.origin_x, glyph.origin_y), (1, -(rows.len() as i8)));
            let expected: Vec<_> = rows.iter().flat_map(|row| row.bytes())
                .map(|b| if b == b'#' { 255 } else { 0 }).collect();
            let start = glyph.data_offset;
            assert_eq!(&data[start..start + expected.len()], expected, "byte {byte:#x}");
            let text = [byte, byte, byte, b'@'];
            assert_eq!(ppc_text_width_bytes(font, size, 0, &text), 3 * i16::from(advance) + 11);
        }
    }
}

#[test]
fn modal_chicago_nonbreaking_space_matches_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog places @ 24 pixels after three MacRoman nonbreaking spaces.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        let (glyph, _) = get_glyph(font, size, char::from(0xCA)).unwrap();
        assert_eq!((glyph.width, glyph.height, glyph.advance), (0, 0, 8));
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xCA\xCA\xCA@"), 35);
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"@\xCA@"), 30);
    }
}

#[test]
fn modal_chicago_accented_capital_o_matches_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog, ÓÔÒ.
    let text = b"\xEE\xEF\xF1";
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let accents = [(".....##.", "....##.."), ("....##..", "...#..#."), ("...##...", "....##..")];
    for size in [0, 12] {
        for (&byte, (top, bottom)) in text.iter().zip(accents) {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.advance), (8, 12, 8));
            assert_eq!((glyph.origin_x, glyph.origin_y), (0, -12));
            let rows = [
                top, bottom, "........", "...###..", "..##.##.", ".##...##",
                ".##...##", ".##...##", ".##...##", ".##...##", "..##.##.", "...###..",
            ];
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * 8;
                for (x, pixel) in row.bytes().enumerate() {
                    let expected = if pixel == b'#' { 255 } else { 0 };
                    assert_eq!(data[start + x], expected, "byte {byte:#x} at ({x},{y})");
                }
            }
        }
        assert_eq!(ppc_text_width_bytes(font, size, 0, text), 24);
    }
}

#[test]
fn modal_chicago_dotless_i_and_spacing_accents_match_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog editText, MacRoman ıˆ˜¯˘˙˚¸˝˛ˇ.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        for (byte, left, top, advance, rows) in [
            (0xF5u8, 1, -7, 4, &["##"; 7][..]),
            (0xF6, 1, -10, 6, &[".##.", "#..#"][..]),
            (0xF7, 1, -11, 6, &[".##.#", "#.##."][..]),
            (0xF8, 1, -9, 6, &["####"][..]),
            (0xF9, 1, -11, 6, &["#..#", ".##."][..]),
            (0xFA, 2, -11, 6, &["##", "##"][..]),
            (0xFB, 1, -12, 6, &[".##.", "#..#", ".##."][..]),
            (0xFC, 2, 0, 6, &[".#.", "..#", "##."][..]),
            (0xFD, 1, -10, 6, &[".##.##", "##.##."][..]),
            (0xFE, 2, 0, 6, &[".#", "#.", "##"][..]),
            (0xFF, 1, -10, 6, &["#..#", ".##."][..]),
        ] {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y, glyph.advance), (left, top, advance));
            assert_eq!(glyph.width as usize, rows[0].len());
            assert_eq!(glyph.height as usize, rows.len());
            for (i, pixel) in rows.concat().bytes().enumerate() {
                let expected = if pixel == b'#' { 255 } else { 0 };
                assert_eq!(data[glyph.data_offset + i], expected, "byte {byte:#x}, pixel {i}");
            }
        }
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xF5\xF6\xF7\xF8\xF9\xFA"), 34);
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xFB\xFC\xFD\xFE\xFF"), 30);
    }
}

#[test]
fn modal_chicago_accented_capital_u_matches_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog, ÚÛÙ.
    let text = b"\xF2\xF3\xF4";
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let accents = [(".....##.", "....##.."), ("....##..", "...#..#."), ("...##...", "....##..")];
    for size in [0, 12] {
        for (&byte, (top, bottom)) in text.iter().zip(accents) {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.advance), (8, 12, 8));
            assert_eq!((glyph.origin_x, glyph.origin_y), (0, -12));
            let rows = [
                top, bottom, "........", ".##....#", ".##....#", ".##....#",
                ".##....#", ".##....#", ".##....#", ".##....#", "..##..#.", "...###..",
            ];
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * 8;
                for (x, pixel) in row.bytes().enumerate() {
                    let expected = if pixel == b'#' { 255 } else { 0 };
                    assert_eq!(data[start + x], expected, "byte {byte:#x} at ({x},{y})");
                }
            }
        }
        assert_eq!(ppc_text_width_bytes(font, size, 0, text), 24);
    }
}

#[test]
fn modal_chicago_accented_capital_i_matches_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog, ÍÎÏÌ. Each five-pixel cell has nine stem rows.
    let text = b"\xEA\xEB\xEC\xED";
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let accents = [("...##", "..##."), ("..##.", ".#..#"), (".#..#", ".#..#"), (".##..", "..##.")];
    for size in [0, 12] {
        for (&byte, (top, bottom)) in text.iter().zip(accents) {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.advance), (5, 12, 5));
            assert_eq!((glyph.origin_x, glyph.origin_y), (0, -12));
            let mut rows = ["..##."; 12];
            rows[..3].copy_from_slice(&[top, bottom, "....."]);
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * 5;
                for (x, pixel) in row.bytes().enumerate() {
                    let expected = if pixel == b'#' { 255 } else { 0 };
                    assert_eq!(data[start + x], expected, "byte {byte:#x} at ({x},{y})");
                }
            }
        }
        assert_eq!(ppc_text_width_bytes(font, size, 0, text), 20);
    }
}

#[test]
fn modal_chicago_accented_capitals_match_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog cells for ÊÁËÈ, aligned at the baseline.
    let rows = [
        "...##......##....#..#...##...",
        "..#..#....##.....#..#....##..",
        ".............................",
        ".######...##....######.######",
        ".##.......##....##.....##....",
        ".##......####...##.....##....",
        ".##......####...##.....##....",
        ".#####...#..##..#####..#####.",
        ".##.....##..##..##.....##....",
        ".##.....######..##.....##....",
        ".##....##....##.##.....##....",
        ".########....##.######.######",
    ];
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let text = b"\xE6\xE7\xE8\xE9";
    for size in [0, 12] {
        let mut x = 0;
        for (&byte, width) in text.iter().zip([7, 8, 7, 7]) {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.advance), (width, 12, width));
            assert_eq!((glyph.origin_x, glyph.origin_y), (0, -12));
            let w = width as usize;
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * w;
                let expected: Vec<u8> = row[x..x + w].bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
                assert_eq!(&data[start..start + w], expected, "byte {byte:#x}, row {y}");
            }
            x += w;
        }
        assert_eq!(ppc_text_width_bytes(font, size, 0, text), 29);
    }
}

#[test]
fn modal_chicago_capital_a_circumflex_matches_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog, two Â characters followed by @.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let rows = [
        "...##...",
        "..#..#..",
        "........",
        "...##...",
        "...##...",
        "..####..",
        "..####..",
        "..#..##.",
        ".##..##.",
        ".######.",
        "##....##",
        "##....##",
    ];
    for size in [0, 12] {
        let (glyph, data) = get_glyph(font, size, char::from(0xE5)).unwrap();
        assert_eq!((glyph.width, glyph.height, glyph.advance), (8, 12, 8));
        assert_eq!((glyph.origin_x, glyph.origin_y), (0, -12));
        let expected: Vec<u8> = rows.concat().bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
        assert_eq!(&data[glyph.data_offset..][..expected.len()], expected);
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xE5\xE5@"), 27);
    }
}

#[test]
fn modal_chicago_per_mille_matches_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog, two per mille signs followed by @.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let rows = [
        ".###...#.......",
        "##.##..#.......",
        "##.##.#........",
        ".###..#........",
        ".....#.........",
        "....#.###..###.",
        "....###.####.##",
        "...#.##.####.##",
        "...#..###..###.",
    ];
    for size in [0, 12] {
        let (glyph, data) = get_glyph(font, size, char::from(0xE4)).unwrap();
        assert_eq!((glyph.width, glyph.height, glyph.advance), (15, 9, 15));
        assert_eq!((glyph.origin_x, glyph.origin_y), (0, -9));
        let expected: Vec<u8> = rows.concat().bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
        assert_eq!(&data[glyph.data_offset..][..expected.len()], expected);
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xE4\xE4@"), 41);
    }
}

#[test]
fn modal_chicago_low_quotes_match_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog, measured from repeated quotes followed by @.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        for (byte, width, advance, rows) in [
            (0xE2, 2, 4, ["##", "##", ".#", "#."]),
            (0xE3, 5, 7, ["##.##", "##.##", ".#..#", "#..#."]),
        ] {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.advance), (width, 4, advance));
            assert_eq!((glyph.origin_x, glyph.origin_y), (1, -2));
            let expected: Vec<u8> = rows.concat().bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect();
            assert_eq!(&data[glyph.data_offset..][..expected.len()], expected);
        }
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xE2\xE3@"), 22);
    }
}

#[test]
fn modal_chicago_double_dagger_and_middle_dot_match_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog, measured between repeated marks and a following @.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        let (dagger, data) = get_glyph(font, size, char::from(0xE0)).unwrap();
        assert_eq!((dagger.width, dagger.height, dagger.advance), (4, 11, 5));
        assert_eq!((dagger.origin_x, dagger.origin_y), (1, -9));
        let start = dagger.data_offset;
        for (y, row) in data[start..start + 44].chunks_exact(4).enumerate() {
            let edge = if matches!(y, 2 | 4) { 255 } else { 0 };
            assert_eq!(row, [edge, 255, 255, edge]);
        }

        let (dot, data) = get_glyph(font, size, char::from(0xE1)).unwrap();
        assert_eq!((dot.width, dot.height, dot.advance), (2, 2, 4));
        assert_eq!((dot.origin_x, dot.origin_y), (1, -5));
        assert_eq!(&data[dot.data_offset..dot.data_offset + 4], &[255; 4]);
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xE0\xE1@"), 20);
    }
}

#[test]
fn modal_chicago_f_ligatures_match_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog repeats ﬁ every eight pixels and ﬂ every seven.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        for (byte, advance, top) in [
            (0xDE, 8, ["..###..", ".##....", "#######"]),
            (0xDF, 7, ["..#####", ".##..##", "####.##"]),
        ] {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.advance), (7, 9, advance));
            assert_eq!((glyph.origin_x, glyph.origin_y), (0, -9));
            let expected: Vec<_> = top.into_iter().chain([".##..##"; 6])
                .flat_map(str::bytes).map(|b| if b == b'#' { 255 } else { 0 }).collect();
            let start = glyph.data_offset;
            assert_eq!(&data[start..start + expected.len()], expected);
        }
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xDE\xDF@"), 26);
    }
}

#[test]
fn modal_chicago_single_guillemets_match_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog repeats ‹ every five pixels and › every four.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        for (byte, bearing, advance, rows) in [
            (0xDC, 0, 5, ["..#", ".##", "##.", "##.", ".##", "..#"]),
            (0xDD, 1, 4, ["#..", "##.", ".##", ".##", "##.", "#.."]),
        ] {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.advance), (3, 6, advance));
            assert_eq!((glyph.origin_x, glyph.origin_y), (bearing, -6));
            let expected: Vec<_> = rows.iter().flat_map(|row| row.bytes())
                .map(|b| if b == b'#' { 255 } else { 0 }).collect();
            let start = glyph.data_offset;
            assert_eq!(&data[start..start + expected.len()], expected);
        }
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xDC\xDD@"), 20);
    }
}

#[test]
fn modal_chicago_omega_matches_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog, MacRoman ΩΩΩ@. Each cell starts with a blank column.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let rows = [
        "..####..", ".##..##.", "##....##", "##....##", "##....##",
        "##....##", ".##..##.", "..#..#..", "###..###",
    ];
    for size in [0, 12] {
        let (glyph, data) = get_glyph(font, size, char::from(0xBD)).unwrap();
        assert_eq!((glyph.width, glyph.height, glyph.advance), (8, 9, 9));
        assert_eq!((glyph.origin_x, glyph.origin_y), (1, -9));
        let expected: Vec<_> = rows.iter().flat_map(|row| row.bytes())
            .map(|b| if b == b'#' { 255 } else { 0 }).collect();
        let start = glyph.data_offset;
        assert_eq!(&data[start..start + expected.len()], expected);
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xBD\xBD\xBD@"), 38);
    }
}

#[test]
fn modal_chicago_y_diaeresis_match_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog, MacRoman ÿÿÿ@ and ŸŸŸ@.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let cases: [(u8, u8, &[&str]); 2] = [
        (0xD8, 7, &[
            ".#...#.", ".#...#.", ".......", "##...##", "##...##", ".##..#.",
            ".##.##.", "..###..", "..###..", "...#...", "..##...", ".##....",
        ]),
        (0xD9, 8, &[
            "..#...#.", "..#...#.", "........", "###...##", ".##...#.", ".##..##.",
            "..##.#..", "..####..", "...##...", "...##...", "...##...", "...##...",
        ]),
    ];
    for size in [0, 12] {
        for (byte, advance, rows) in cases {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!(glyph.advance, advance);
            assert_eq!((glyph.width, glyph.height), (rows[0].len() as u8, rows.len() as u8));
            assert_eq!((glyph.origin_x, glyph.origin_y), (0, if byte == 0xD8 { -10 } else { -12 }));
            let expected: Vec<_> = rows.iter().flat_map(|row| row.bytes())
                .map(|b| if b == b'#' { 255 } else { 0 }).collect();
            let start = glyph.data_offset;
            assert_eq!(&data[start..start + expected.len()], expected, "byte {byte:#x}");
            let text = [byte, byte, byte, b'@'];
            assert_eq!(ppc_text_width_bytes(font, size, 0, &text), 3 * i16::from(advance) + 11);
        }
    }
}

#[test]
fn modal_chicago_oe_ligatures_match_mac_os_edit_fields() {
    // Mac OS 8.1 NewDialog, MacRoman ŒŒŒ@ and œœœ@.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let cases: [(u8, u8, &[&str]); 2] = [
        (0xCE, 11, &[
            "..#########", ".##..##....", "##...##....", "##...##....", "##...#####.",
            "##...##....", "##...##....", ".##..##....", "..#########",
        ]),
        (0xCF, 12, &[
            "..####.###..", ".##..##..##.", ".##..##..##.", ".##..######.",
            ".##..##.....", ".##..##.....", "..####.####.",
        ]),
    ];
    for size in [0, 12] {
        for (byte, width, rows) in cases {
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.advance), (width, rows.len() as u8, width));
            assert_eq!((glyph.origin_x, glyph.origin_y), (0, -(rows.len() as i8)));
            let expected: Vec<_> = rows.iter().flat_map(|row| row.bytes())
                .map(|b| if b == b'#' { 255 } else { 0 }).collect();
            let start = glyph.data_offset;
            assert_eq!(&data[start..start + expected.len()], expected, "byte {byte:#x}");
            let text = [byte, byte, byte, b'@'];
            assert_eq!(ppc_text_width_bytes(font, size, 0, &text), 3 * i16::from(width) + 11);
        }
    }
}

#[test]
fn modal_chicago_tildes_match_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog, MacRoman ÃÃÃ@ and ÕÕÕ@.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let cases = [
        (0xCC, [
            "..##.#..", ".#.##...", "........", "...##...", "...##...", "..####..",
            "..####..", "..#..##.", ".##..##.", ".######.", "##....##", "##....##",
        ]),
        (0xCD, [
            "....##.#", "...#.##.", "........", "...###..", "..##.##.", ".##...##",
            ".##...##", ".##...##", ".##...##", ".##...##", "..##.##.", "...###..",
        ]),
    ];
    for size in [0, 12] {
        for (byte, rows) in cases {
            assert_eq!(ppc_text_width_bytes(font, size, 0, &[byte, byte, byte, b'@']), 35);
            let (glyph, data) = get_glyph(font, size, char::from(byte)).unwrap();
            assert_eq!((glyph.origin_x, glyph.origin_y), (0, -12));
            assert_eq!((glyph.width, glyph.height, glyph.advance), (8, 12, 8));
            for (y, row) in rows.iter().enumerate() {
                let start = glyph.data_offset + y * 8;
                let expected = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect::<Vec<_>>();
                assert_eq!(&data[start..start + 8], expected, "byte {byte:#x}, row {y}");
            }
        }
    }
}

#[test]
fn modal_chicago_a_grave_matches_mac_os_edit_field() {
    // Mac OS 8.1 NewDialog, MacRoman ÀÀÀ@.
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    for size in [0, 12] {
        assert_eq!(ppc_text_width_bytes(font, size, 0, b"\xCB\xCB\xCB@"), 35);
        let (glyph, data) = get_glyph(font, size, char::from(0xCB)).unwrap();
        assert_eq!((glyph.origin_x, glyph.origin_y), (0, -12));
        assert_eq!((glyph.width, glyph.height, glyph.advance), (8, 12, 8));
        let rows = [
            "..##....", "...##...", "........", "...##...", "...##...", "..####..",
            "..####..", "..#..##.", ".##..##.", ".######.", "##....##", "##....##",
        ];
        for (y, row) in rows.iter().enumerate() {
            let start = glyph.data_offset + y * 8;
            let expected = row.bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect::<Vec<_>>();
            assert_eq!(&data[start..start + 8], expected);
        }
    }
}

#[test]
fn draw_dialog_before_show_window_preserves_hidden_visibility_for_reveal() {
    // Macintosh Toolbox Essentials (1992), pp. 6-142--6-143: DrawDialog draws
    // items without changing WindowRecord.visible. Applications commonly
    // create a DLOG invisible, populate and draw it, then call ShowWindow
    // (QuickShot Deluxe 2.03's Standard Level Setup dialog, DLOG 224). If
    // DrawDialog flips visible to true early, ShowWindow treats the dialog as
    // already visible and skips painting its frame and dctb content color.
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"GetNewDialog"),
        PpcLoadConfig {
            screen_depth: 16,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let black = PpcRgbColor {
        red: 0,
        green: 0,
        blue: 0,
    };
    let _ = ppc_fill_front_rect(
        &mut loaded.memory,
        front,
        (0, 0, front.height as i16, front.width as i16),
        black,
    );

    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&80i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&60i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&200i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&300i16.to_be_bytes());
    dlog[8..10].copy_from_slice(&5i16.to_be_bytes()); // movableDBoxProc
    dlog[10] = 0; // invisible
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 20];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&26i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&120i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 4;
    ditl[16..20].copy_from_slice(b"Text");
    let dctb = vec![
        0, 0, 0, 0, // ctSeed
        0, 0, // ctFlags
        0, 0, // one entry
        0, 0, // wContentColor
        0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb,
    ];
    for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl), (*b"dctb", dctb)] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: *loaded.process_file_system.current_resource_file,
                path: String::new(),
                res_type: u32::from_be_bytes(kind),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::MAX;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);
    assert_eq!(
        loaded.memory.read_u8(dialog + PPC_CWINDOW_VISIBLE_OFFSET),
        Some(0)
    );

    loaded.cpu.gpr[3] = dialog;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);
    assert_eq!(
        loaded.memory.read_u8(dialog + PPC_CWINDOW_VISIBLE_OFFSET),
        Some(0),
        "DrawDialog must not mark an invisible dialog visible"
    );

    loaded.cpu.gpr[3] = dialog;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ShowWindow);
    assert_eq!(
        loaded.memory.read_u8(dialog + PPC_CWINDOW_VISIBLE_OFFSET),
        Some(1)
    );

    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let content_probe = (i32::from(bounds.1) + 180, i32::from(bounds.0) + 60);
    let expected_grey = ppc_rgb_color_to_rgb555(PpcRgbColor {
        red: 0xbbbb,
        green: 0xbbbb,
        blue: 0xbbbb,
    });
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, content_probe),
        Some(expected_grey),
        "ShowWindow must paint the dctb content color when revealing the dialog"
    );
    let title_bar_has_non_black = (i32::from(bounds.0) - 18..i32::from(bounds.0) - 2).any(|y| {
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (i32::from(bounds.1) + 40, y))
            .is_some_and(|pixel| pixel != 0)
    });
    assert!(
        title_bar_has_non_black,
        "ShowWindow must draw the movableDBoxProc title bar when revealing the dialog"
    );
}

#[test]
fn draw_dialog_erases_static_text_item_with_dctb_background_before_redraw() {
    // DialogMgr.a draws statText items with TETextBox, which calls EraseRect on
    // the item rectangle using the dialog port's background (set to dctb's
    // wContentColor by SetWinColor) before drawing text (Inside Macintosh: Text
    // (1993), p. 2-116). Without erasing, updating ParamText and redrawing the
    // dialog (QuickShot Deluxe 2.03's Next/Previous level briefing buttons)
    // overprints the new level title and description onto the old text.
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"GetNewDialog"),
        PpcLoadConfig {
            screen_depth: 16,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let mut dlog = vec![0; 22];
    dlog[0..2].copy_from_slice(&60i16.to_be_bytes());
    dlog[2..4].copy_from_slice(&40i16.to_be_bytes());
    dlog[4..6].copy_from_slice(&160i16.to_be_bytes());
    dlog[6..8].copy_from_slice(&280i16.to_be_bytes());
    dlog[8..10].copy_from_slice(&1i16.to_be_bytes()); // dBoxProc
    dlog[10] = 1; // visible
    dlog[18..20].copy_from_slice(&128i16.to_be_bytes());
    let mut ditl = vec![0; 18];
    ditl[6..8].copy_from_slice(&10i16.to_be_bytes());
    ditl[8..10].copy_from_slice(&10i16.to_be_bytes());
    ditl[10..12].copy_from_slice(&30i16.to_be_bytes());
    ditl[12..14].copy_from_slice(&200i16.to_be_bytes());
    ditl[14] = PPC_DIALOG_ITEM_STATIC_TEXT;
    ditl[15] = 2;
    ditl[16..18].copy_from_slice(b"^0");
    let dctb = vec![
        0, 0, 0, 0, // ctSeed
        0, 0, // ctFlags
        0, 0, // one entry
        0, 0, // wContentColor
        0xbb, 0xbb, 0xbb, 0xbb, 0xbb, 0xbb,
    ];
    for (kind, data) in [(*b"DLOG", dlog), (*b"DITL", ditl), (*b"dctb", dctb)] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: *loaded.process_file_system.current_resource_file,
                path: String::new(),
                res_type: u32::from_be_bytes(kind),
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
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::MAX;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetNewDialog);
    let dialog = loaded.cpu.gpr[3];
    assert_ne!(dialog, 0);

    loaded.param_text.set_slot(0, b"WWWWWWWWWWWW".to_vec());
    loaded.cpu.gpr[3] = dialog;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);

    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let bounds = ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog).unwrap();
    let expected_grey = ppc_rgb_color_to_rgb555(PpcRgbColor {
        red: 0xbbbb,
        green: 0xbbbb,
        blue: 0xbbbb,
    });
    let trailing_x0 = i32::from(bounds.1) + 50;
    let trailing_x1 = i32::from(bounds.1) + 150;
    let y0 = i32::from(bounds.0) + 10;
    let y1 = i32::from(bounds.0) + 30;
    let had_initial_ink = (y0..y1).any(|y| {
        (trailing_x0..trailing_x1).any(|x| {
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) != Some(expected_grey)
        })
    });
    assert!(had_initial_ink, "initial ParamText string must draw ink in the trailing region");

    loaded.param_text.set_slot(0, b"I".to_vec());
    loaded.cpu.gpr[3] = dialog;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawDialog);

    for y in y0..y1 {
        for x in trailing_x0..trailing_x1 {
            assert_eq!(
                ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)),
                Some(expected_grey),
                "stale statText ink at ({x}, {y}) must be erased to the dctb content colour"
            );
        }
    }
}
