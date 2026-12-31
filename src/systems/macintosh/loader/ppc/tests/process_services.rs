use super::*;

#[test]
fn ppc_script_manager_caches_kchr_for_keytranslate() {
    let pef = synthetic_pef_with_import(b"GetScriptManagerVariable");
    let mut loaded = load_pef_application(&pef).unwrap();
    let script_variable = PpcImportDispatcherTarget::SystemCompatibility(
        PpcSystemCompatibilityOperation::GetScriptManagerVariable,
    );
    loaded.cpu.gpr[3] = 38; // smKCHRCache
    run_test_import(&mut loaded, script_variable.clone());
    let kchr = loaded.cpu.gpr[3];
    assert_ne!(kchr, 0);
    assert_eq!(loaded.memory.read_u16_be(kchr), Some(0));
    assert_eq!(loaded.memory.read_u16_be(kchr + 258), Some(2));

    loaded.cpu.gpr[3] = 38;
    run_test_import(&mut loaded, script_variable);
    assert_eq!(loaded.cpu.gpr[3], kchr);

    let state = PPC_DATA_BASE + 0x3200;
    loaded.memory.add_region(state, vec![0; 4]);
    let key_translate = PpcImportDispatcherTarget::SystemCompatibility(
        PpcSystemCompatibilityOperation::KeyTranslate,
    );
    for (keycode, expected) in [(0x00AD, b'n'), (0x02AD, b'N')] {
        loaded.memory.write_u32_be(state, 0x1234).unwrap();
        loaded.cpu.gpr[3] = kchr;
        loaded.cpu.gpr[4] = keycode;
        loaded.cpu.gpr[5] = state;
        run_test_import(&mut loaded, key_translate.clone());
        assert_eq!(loaded.cpu.gpr[3], u32::from(expected));
        assert_eq!(loaded.memory.read_u32_be(state), Some(0));
    }
}

#[test]
fn attached_68k_and_powerpc_event_adapters_share_fifo_and_menu_bar_invalidation() {
    let (mut classic, _, _) = setup_with_port();
    let pef = synthetic_pef_with_import(b"InvalMenuBar");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();

    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);

    assert!(!context.event_queue().menu_bar_is_invalid());

    classic.event_queue.push_back(QueuedEvent {
        what: 1,
        message: 0x1111,
        when: 0,
        where_v: 10,
        where_h: 20,
        modifiers: 0,
    });
    native.event_queue.push_back(QueuedEvent {
        what: 2,
        message: 0x2222,
        when: 0,
        where_v: 30,
        where_h: 40,
        modifiers: 0,
    });
    classic.event_queue.invalidate_menu_bar();

    assert_eq!(context.event_queue().len(), 2);
    assert_eq!(native.event_queue.get(0).unwrap().message, 0x1111);
    assert_eq!(native.event_queue.get(1).unwrap().message, 0x2222);
    assert!(context.event_queue().menu_bar_is_invalid());

    assert_eq!(native.event_queue.pop_front().unwrap().message, 0x1111);
    assert_eq!(classic.event_queue.front().unwrap().message, 0x2222);
    assert!(native.event_queue.take_menu_bar_invalidation());

    assert_eq!(context.event_queue().len(), 1);
    assert!(!context.event_queue().menu_bar_is_invalid());
}

#[test]
fn attached_event_launch_state_shares_native_first_and_classic_first_oapp_once() {
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let pef = synthetic_pef_with_import(b"GetNextEvent");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);
    assert!(classic
        .apple_event_launch_state
        .ptr_eq(&native.apple_events.apple_event_launch_state));
    let low_memory = classic_bus
        .shared_ram_region(0, 0x0010_0000)
        .expect("classic adapter owns low memory");
    context.attach_memory(0, low_memory, &mut native.memory);

    let native_event = PPC_DATA_BASE + 0x3000;
    native.memory.add_region(native_event, vec![0; 16]);
    let classic_event = 0x0020_0000;
    let detached = native.apple_events.apple_event_launch_state.clone();

    // Native-first: the classic gateway must observe the same claimed
    // OAPP after native GetNextEvent consumes it.
    classic.apple_event_launch_state.reset_for_launch(true);
    native.cpu.gpr[3] = u32::from(PPC_HIGH_LEVEL_EVENT_MASK);
    native.cpu.gpr[4] = native_event;
    run_test_import(
        &mut native,
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::GetNextEvent),
    );
    assert_eq!(native.cpu.gpr[3], 1);
    assert!(context.event_queue().is_empty());
    assert!(classic
        .apple_event_launch_state
        .is_open_application_event_sent());

    classic_cpu.write_reg(Register::A7, TEST_SP);
    classic_bus.write_long(TEST_SP, classic_event);
    classic_bus.write_word(TEST_SP + 4, u32::from(PPC_HIGH_LEVEL_EVENT_MASK) as u16);
    classic_bus.write_word(TEST_SP + 6, 0xbeef);
    assert!(classic
        .dispatch_toolbox(true, 0x170, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(classic_bus.read_word(TEST_SP + 6), 0);
    assert_eq!(classic_bus.read_word(classic_event), 0);
    assert!(context.event_queue().is_empty());

    // Classic-first: reset only the process launch state, then make the
    // native gateway poll after classic GetNextEvent consumed OAPP.
    classic.apple_event_launch_state.reset_for_launch(true);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    classic_bus.write_long(TEST_SP, classic_event);
    classic_bus.write_word(TEST_SP + 4, u32::from(PPC_HIGH_LEVEL_EVENT_MASK) as u16);
    classic_bus.write_word(TEST_SP + 6, 0);
    assert!(classic
        .dispatch_toolbox(true, 0x170, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(classic_bus.read_word(TEST_SP + 6), 0x0100);
    assert_eq!(classic_bus.read_word(classic_event), 23);
    assert!(context.event_queue().is_empty());

    native.cpu.gpr[3] = u32::from(PPC_HIGH_LEVEL_EVENT_MASK);
    native.cpu.gpr[4] = native_event;
    run_test_import(
        &mut native,
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::GetNextEvent),
    );
    assert_eq!(native.cpu.gpr[3], 0);
    assert_eq!(native.memory.read_u16_be(native_event), Some(0));
    assert!(context.event_queue().is_empty());

    assert!(!detached.is_high_level_event_aware());
    assert!(!detached.is_open_application_event_sent());
}

#[test]
fn attached_event_launch_state_shares_eventavail_peek_without_duplicate_oapp() {
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let pef = synthetic_pef_with_import(b"EventAvail");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);
    let low_memory = classic_bus
        .shared_ram_region(0, 0x0010_0000)
        .expect("classic adapter owns low memory");
    context.attach_memory(0, low_memory, &mut native.memory);

    let native_event = PPC_DATA_BASE + 0x3100;
    native.memory.add_region(native_event, vec![0; 16]);
    let classic_event = 0x0020_0000;
    classic.apple_event_launch_state.reset_for_launch(true);

    native.cpu.gpr[3] = u32::from(PPC_HIGH_LEVEL_EVENT_MASK);
    native.cpu.gpr[4] = native_event;
    run_test_import(&mut native, PpcImportDispatcherTarget::EventAvail);
    assert_eq!(native.cpu.gpr[3], 1);
    assert_eq!(context.event_queue().len(), 1);
    assert_eq!(native.memory.read_u16_be(native_event), Some(23));

    classic_cpu.write_reg(Register::A7, TEST_SP);
    classic_bus.write_long(TEST_SP, classic_event);
    classic_bus.write_word(TEST_SP + 4, u32::from(PPC_HIGH_LEVEL_EVENT_MASK) as u16);
    classic_bus.write_word(TEST_SP + 6, 0);
    assert!(classic
        .dispatch_toolbox(true, 0x171, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(classic_bus.read_word(TEST_SP + 6), 0x0100);
    assert_eq!(classic_bus.read_word(classic_event), 23);
    assert_eq!(context.event_queue().len(), 1);

    native.cpu.gpr[3] = u32::from(PPC_HIGH_LEVEL_EVENT_MASK);
    native.cpu.gpr[4] = native_event;
    run_test_import(&mut native, PpcImportDispatcherTarget::EventAvail);
    assert_eq!(native.cpu.gpr[3], 1);
    assert_eq!(context.event_queue().len(), 1);
    assert!(native
        .apple_events
        .apple_event_launch_state
        .is_open_application_event_sent());
}

#[test]
fn attached_event_launch_state_requires_awareness_and_high_level_mask() {
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let pef = synthetic_pef_with_import(b"GetNextEvent");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);
    let low_memory = classic_bus
        .shared_ram_region(0, 0x0010_0000)
        .expect("classic adapter owns low memory");
    context.attach_memory(0, low_memory, &mut native.memory);

    let native_event = PPC_DATA_BASE + 0x3200;
    native.memory.add_region(native_event, vec![0; 16]);
    let classic_event = 0x0020_0000;

    classic.apple_event_launch_state.reset_for_launch(false);
    native.cpu.gpr[3] = u32::from(PPC_HIGH_LEVEL_EVENT_MASK);
    native.cpu.gpr[4] = native_event;
    run_test_import(
        &mut native,
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::GetNextEvent),
    );
    assert_eq!(native.cpu.gpr[3], 0);
    assert!(!native
        .apple_events
        .apple_event_launch_state
        .is_open_application_event_sent());
    assert!(context.event_queue().is_empty());

    classic.apple_event_launch_state.reset_for_launch(true);
    native.cpu.gpr[3] = 0x0008;
    native.cpu.gpr[4] = native_event;
    run_test_import(
        &mut native,
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::GetNextEvent),
    );
    assert_eq!(native.cpu.gpr[3], 0);
    assert!(!native
        .apple_events
        .apple_event_launch_state
        .is_open_application_event_sent());
    assert!(context.event_queue().is_empty());

    classic_cpu.write_reg(Register::A7, TEST_SP);
    classic_bus.write_long(TEST_SP, classic_event);
    classic_bus.write_word(TEST_SP + 4, 0x0008);
    classic_bus.write_word(TEST_SP + 6, 0xbeef);
    assert!(classic
        .dispatch_toolbox(true, 0x170, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(classic_bus.read_word(TEST_SP + 6), 0);
    assert!(!classic
        .apple_event_launch_state
        .is_open_application_event_sent());
    assert!(context.event_queue().is_empty());
}

#[test]
fn attached_68k_and_powerpc_adapters_share_live_input_without_runner_copy() {
    let (mut classic, _, _) = setup_with_port();
    let pef = synthetic_pef_with_import(b"Button");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();

    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);
    let detached = native.clone();

    classic.input_state.set_mouse_position_for_test((123, 456));
    classic.input_state.set_mouse_button_for_test(true);
    classic.input_state.set_key_map_byte_for_test(6, 0x20);

    assert_eq!(
        native.current_input_snapshot(),
        PpcInputSnapshot {
            key_map: {
                let mut key_map = [0; 16];
                key_map[6] = 0x20;
                key_map
            },
            mouse_button: true,
            mouse_v: 123,
            mouse_h: 456,
        }
    );
    let probe = native.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(native.cpu.gpr[3], 1);

    native.process_input.set_mouse_position_for_test((-20, 99));
    native.process_input.set_mouse_button_for_test(false);
    native.process_input.set_key_map_byte_for_test(1, 0x08);

    assert!(classic.input_state.ptr_eq(&native.process_input));
    assert_eq!(classic.input_state.mouse_position(), (-20, 99));
    assert!(!classic.input_state.mouse_button_pressed());
    assert_eq!(classic.input_state.key_map_snapshot()[1], 0x08);
    assert!(!native.process_input.ptr_eq(&detached.process_input));
    assert_eq!(
        detached.current_input_snapshot(),
        PpcInputSnapshot::default()
    );
}

#[test]
fn attached_68k_and_powerpc_adapters_share_display_color_state_without_runner_copy() {
    let (mut classic, _, _) = setup_with_port();
    let pef = synthetic_pef_with_import(b"GetCTable");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();

    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);
    let detached = native.clone();

    native.screen_clut.set_entry(7, [0x1111, 0x2222, 0x3333]);
    native
        .color_manager_clut
        .set_entry(9, [0x4444, 0x5555, 0x6666]);
    let mut native_gamma = native.display_gamma.table();
    native_gamma[1][42] = 0x7f;
    native.display_gamma.install(native_gamma);

    assert!(classic.device_clut.ptr_eq(&native.screen_clut));
    assert!(classic
        .color_manager_clut
        .ptr_eq(&native.color_manager_clut));
    assert!(classic.display_gamma.ptr_eq(&native.display_gamma));
    assert_eq!(classic.device_clut[7], [0x1111, 0x2222, 0x3333]);
    assert_eq!(classic.color_manager_clut[9], [0x4444, 0x5555, 0x6666]);
    assert_eq!(classic.display_gamma.table()[1][42], 0x7f);
    assert!(classic.display_gamma.is_explicit());

    classic.device_clut.set_entry(3, [0xaaaa, 0xbbbb, 0xcccc]);
    let mut classic_gamma = classic.display_gamma.table();
    classic_gamma[2][99] = 0x55;
    classic.display_gamma.install(classic_gamma);
    assert_eq!(native.screen_clut[3], [0xaaaa, 0xbbbb, 0xcccc]);
    assert_eq!(native.display_gamma.table()[2][99], 0x55);

    assert!(!native.screen_clut.ptr_eq(&detached.screen_clut));
    assert!(!native.display_gamma.ptr_eq(&detached.display_gamma));
    assert_eq!(
        detached.screen_clut,
        crate::display::standard_mac_8bpp_clut()
    );
    assert_eq!(
        detached.display_gamma.table(),
        crate::display::default_display_gamma()
    );
    assert!(!detached.display_gamma.is_explicit());
}

#[test]
fn attached_68k_and_powerpc_adapters_share_quickdraw_selection_without_runner_copy() {
    let (mut classic, _, mut classic_bus) = setup_with_port();
    let pef = synthetic_pef_with_import(b"GetGWorld");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();

    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);
    let detached = native.clone();

    assert!(classic.current_port.ptr_eq(&native.current_gworld));
    assert!(classic.current_gdevice.ptr_eq(&native.current_gdevice));
    assert_eq!(*classic.current_port, PPC_MAIN_GWORLD);
    assert_eq!(*classic.current_gdevice, PPC_MAIN_GDEVICE);

    classic.main_gdevice_handle = 0;
    let classic_main_gdevice = classic.ensure_main_gdevice(&mut classic_bus);
    assert_ne!(classic_main_gdevice, PPC_MAIN_GDEVICE);
    assert_eq!(*classic.current_gdevice, PPC_MAIN_GDEVICE);

    native
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = 0x0030_0000);
    native
        .current_gdevice
        .with_mut(|current_gdevice| *current_gdevice = 0x0030_1000);
    assert_eq!(*classic.current_port, 0x0030_0000);
    assert_eq!(*classic.current_gdevice, 0x0030_1000);

    classic
        .current_port
        .with_mut(|current_port| *current_port = 0x0040_0000);
    classic
        .current_gdevice
        .with_mut(|current_gdevice| *current_gdevice = 0x0040_1000);
    assert_eq!(*native.current_gworld, 0x0040_0000);
    assert_eq!(*native.current_gdevice, 0x0040_1000);

    assert!(!native.current_gworld.ptr_eq(&detached.current_gworld));
    assert!(!native.current_gdevice.ptr_eq(&detached.current_gdevice));
    assert_eq!(*detached.current_gworld, PPC_MAIN_GWORLD);
    assert_eq!(*detached.current_gdevice, PPC_MAIN_GDEVICE);
}

#[test]
fn attached_quickdraw_port_draw_state_crosses_isa_immediately() {
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let mut native = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);
    let low_memory = classic_bus
        .shared_ram_region(0, 0x0010_0000)
        .expect("classic adapter owns low memory");
    context.attach_memory(0, low_memory, &mut native.memory);
    let process_port = 0x0003_0000;
    initialize_test_cgraf_port(&mut classic_bus, process_port);
    native
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = process_port);

    let classic_color = 0x0002_8000;
    classic_bus.write_word(classic_color, 0x1111);
    classic_bus.write_word(classic_color + 2, 0x2222);
    classic_bus.write_word(classic_color + 4, 0x3333);
    classic_bus.write_word(TEST_SP, 23);
    classic_bus.write_word(TEST_SP + 2, 17);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_quickdraw(true, 0x093, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    classic_bus.write_word(TEST_SP, 2);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_quickdraw(true, 0x089, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    classic_bus.write_word(TEST_SP, 18);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_quickdraw(true, 0x08a, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    classic_bus.write_long(TEST_SP, classic_color);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_quickdraw(true, 0x214, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());

    let native_output = PPC_DATA_BASE + 0x2800;
    native.memory.add_region(native_output, vec![0; 16]);
    native.cpu.gpr[3] = native_output;
    run_test_import(&mut native, PpcImportDispatcherTarget::GetPen);
    assert_eq!(native.memory.read_u16_be(native_output), Some(23));
    assert_eq!(native.memory.read_u16_be(native_output + 2), Some(17));
    native.cpu.gpr[3] = native_output;
    run_test_import(&mut native, PpcImportDispatcherTarget::GetForeColor);
    assert_eq!(
        ppc_read_rgb_color(&mut native.memory, native_output),
        Some(PpcRgbColor {
            red: 0x1111,
            green: 0x2222,
            blue: 0x3333,
        })
    );
    assert_eq!(native.quickdraw_text_mode, 2);
    assert_eq!(native.quickdraw_text_size, 18);

    native.cpu.gpr[3] = 41;
    native.cpu.gpr[4] = 29;
    run_test_import(&mut native, PpcImportDispatcherTarget::MoveTo);
    let native_color = PpcRgbColor {
        red: 0xaaaa,
        green: 0xbbbb,
        blue: 0xcccc,
    };
    ppc_write_rgb_color(&mut native.memory, native_output, native_color).unwrap();
    native.cpu.gpr[3] = native_output;
    run_test_import(&mut native, PpcImportDispatcherTarget::RGBForeColor);
    native.cpu.gpr[3] = 4;
    run_test_import(&mut native, PpcImportDispatcherTarget::TextMode);

    let classic_output = 0x0002_8100;
    classic_bus.write_long(TEST_SP, classic_output);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_quickdraw(true, 0x09a, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(classic_bus.read_word(classic_output), 29);
    assert_eq!(classic_bus.read_word(classic_output + 2), 41);
    classic_bus.write_long(TEST_SP, classic_output);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_quickdraw(true, 0x219, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(classic_bus.read_word(classic_output), native_color.red);
    assert_eq!(
        classic_bus.read_word(classic_output + 2),
        native_color.green
    );
    assert_eq!(classic_bus.read_word(classic_output + 4), native_color.blue);
    assert_eq!(classic.tx_mode, 4);
}

#[test]
fn attached_quickdraw_port_state_is_per_port_and_detaches_with_clone() {
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let mut native = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);
    let low_memory = classic_bus
        .shared_ram_region(0, 0x0010_0000)
        .expect("classic adapter owns low memory");
    context.attach_memory(0, low_memory, &mut native.memory);
    let main_port = 0x0003_0000;
    let second_port = 0x0003_1000;
    initialize_test_cgraf_port(&mut classic_bus, main_port);
    initialize_test_cgraf_port(&mut classic_bus, second_port);
    classic.cport_ports.insert(main_port);
    classic.cport_ports.insert(second_port);
    native
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = main_port);
    native.cpu.gpr[3] = second_port;
    run_test_import(&mut native, PpcImportDispatcherTarget::SetPort);
    native.cpu.gpr[3] = 71;
    native.cpu.gpr[4] = 53;
    run_test_import(&mut native, PpcImportDispatcherTarget::MoveTo);

    native.cpu.gpr[3] = main_port;
    run_test_import(&mut native, PpcImportDispatcherTarget::SetPort);
    native.cpu.gpr[3] = 19;
    native.cpu.gpr[4] = 11;
    run_test_import(&mut native, PpcImportDispatcherTarget::MoveTo);

    classic_bus.write_long(TEST_SP, second_port);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_quickdraw(true, 0x073, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    let classic_output = 0x0002_8200;
    classic_bus.write_long(TEST_SP, classic_output);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_quickdraw(true, 0x09a, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(classic_bus.read_word(classic_output), 53);
    assert_eq!(classic_bus.read_word(classic_output + 2), 71);

    let mut detached = native.clone();
    detached
        .memory
        .write_u16_be(second_port + PPC_CGRAF_PORT_PN_LOC_OFFSET, 101)
        .unwrap();
    detached
        .memory
        .write_u16_be(second_port + PPC_CGRAF_PORT_PN_LOC_OFFSET + 2, 103)
        .unwrap();
    let detached_output = PPC_DATA_BASE + 0x2a00;
    detached.memory.add_region(detached_output, vec![0; 4]);
    detached.cpu.gpr[3] = detached_output;
    run_test_import(&mut detached, PpcImportDispatcherTarget::GetPen);
    assert_eq!(detached.memory.read_u16_be(detached_output), Some(101));
    assert_eq!(detached.memory.read_u16_be(detached_output + 2), Some(103));

    native.cpu.gpr[3] = detached_output;
    native.memory.add_region(detached_output, vec![0; 4]);
    run_test_import(&mut native, PpcImportDispatcherTarget::GetPen);
    assert_eq!(native.memory.read_u16_be(detached_output), Some(53));
    assert_eq!(native.memory.read_u16_be(detached_output + 2), Some(71));
}

#[test]
fn attached_quickdraw_pixel_states_cross_isa_and_detach_with_clone() {
    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 6-32--6-38:
    // the PixMapHandle state word is process-visible independently of
    // which CPU gateway performs LockPixels or SetPixelsState.
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let mut native = load_pef_application(&synthetic_pef_with_import(b"GetPixelsState")).unwrap();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);

    assert!(classic
        .gworld_pixel_states
        .ptr_eq(&native.gworld_pixel_states));
    let detached = native.clone();
    assert!(!native
        .gworld_pixel_states
        .ptr_eq(&detached.gworld_pixel_states));

    let pmh = PPC_MAIN_PIXMAP_HANDLE;
    assert_eq!(native.gworld_pixel_states.quickdraw_pixel_state(pmh), 0);

    // Classic SetPixelsState publishes keepLocal + pixelsPurgeable to
    // the process registry; native GetPixelsState must observe both bits.
    classic_cpu.write_reg(Register::A7, TEST_SP);
    classic_cpu.write_reg(Register::D0, 0x0008_000E);
    classic_bus.write_long(TEST_SP, (1 << 3) | (1 << 6));
    classic_bus.write_long(TEST_SP + 4, pmh);
    assert!(classic
        .dispatch_quickdraw(true, 0x31D, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(native.gworld_pixel_states.quickdraw_pixel_state(pmh), 0x48);

    native.cpu.gpr[3] = pmh;
    run_test_import(&mut native, PpcImportDispatcherTarget::LockPixels);
    assert_eq!(native.cpu.gpr[3], 1);
    assert_eq!(native.gworld_pixel_states.quickdraw_pixel_state(pmh), 0xc8);

    // The classic selector sees the native LockPixels transition through
    // the same attached process handle.
    classic_cpu.write_reg(Register::A7, TEST_SP);
    classic_cpu.write_reg(Register::D0, 0x0004_000D);
    classic_bus.write_long(TEST_SP, pmh);
    classic_bus.write_long(TEST_SP + 4, 0);
    assert!(classic
        .dispatch_quickdraw(true, 0x31D, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(classic_bus.read_long(TEST_SP + 4), 0xc8);

    native.cpu.gpr[3] = pmh;
    run_test_import(&mut native, PpcImportDispatcherTarget::NoPurgePixels);
    assert_eq!(native.gworld_pixel_states.quickdraw_pixel_state(pmh), 0x88);
    assert_eq!(detached.gworld_pixel_states.quickdraw_pixel_state(pmh), 0);
}

#[test]
fn attached_quickdraw_error_crosses_isa_and_detaches_with_clone() {
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let mut native = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);
    let mut detached = native.clone();

    assert!(classic
        .quickdraw_error
        .ptr_eq(&native.toolbox_startup.last_quickdraw_error));
    assert!(!classic
        .quickdraw_error
        .ptr_eq(&detached.toolbox_startup.last_quickdraw_error));

    native
        .toolbox_startup
        .last_quickdraw_error
        .with_mut(|error| *error = PPC_PARAM_ERR);
    classic_bus.write_word(TEST_SP, 0);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_quickdraw(true, 0x240, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(classic_bus.read_word(TEST_SP) as i16, PPC_PARAM_ERR);

    classic
        .quickdraw_error
        .with_mut(|error| *error = PPC_C_RES_ERR);
    run_test_import(&mut native, PpcImportDispatcherTarget::QDError);
    assert_eq!(native.cpu.gpr[3], ppc_i16_result(PPC_C_RES_ERR));

    run_test_import(&mut detached, PpcImportDispatcherTarget::QDError);
    assert_eq!(detached.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    detached
        .toolbox_startup
        .last_quickdraw_error
        .with_mut(|error| *error = PPC_MEM_FULL_ERR);
    assert_eq!(*classic.quickdraw_error, PPC_C_RES_ERR);
    assert_eq!(*native.toolbox_startup.last_quickdraw_error, PPC_C_RES_ERR);
}

#[test]
fn attached_ppc_event_queue_remains_shared_through_panic() {
    let pef = synthetic_pef_with_import(b"InvalMenuBar");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();
    context.shared_event_queue().push_back(QueuedEvent {
        what: 1,
        message: 0x1111,
        when: 0,
        where_v: 10,
        where_h: 20,
        modifiers: 0,
    });
    native.attach_unconverted_process_services(&mut context);

    let panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        native.event_queue.push_back(QueuedEvent {
            what: 2,
            message: 0x2222,
            when: 0,
            where_v: 30,
            where_h: 40,
            modifiers: 0,
        });
        native.event_queue.invalidate_menu_bar();
        panic!("simulated panic inside PPC guest execution");
    }));

    assert!(panic_result.is_err());
    assert_eq!(context.event_queue().len(), 2);
    assert_eq!(context.event_queue().get(0).unwrap().message, 0x1111);
    assert_eq!(context.event_queue().get(1).unwrap().message, 0x2222);
    assert!(context.event_queue().menu_bar_is_invalid());
    assert_eq!(native.event_queue.len(), 2);
    assert!(native.event_queue.menu_bar_is_invalid());
}

#[test]
fn attached_native_adapters_share_process_file_mutations_immediately() {
    let pef = synthetic_pef_with_import(b"GetEOF");
    let mut first = load_pef_application(&pef).unwrap();
    first.push_test_vfs_file(PpcVfsFileRecord {
        path: "Shared Data".to_string(),
        data: (b"first".to_vec()).into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    let mut second = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();

    first.attach_unconverted_process_services(&mut context);
    second.attach_unconverted_process_services(&mut context);
    assert!(first
        .process_file_system
        .ptr_eq(&second.process_file_system));

    second
        .with_test_vfs_file_mut(0, |file| {
            file.data
                .with_mut(|data| data.extend_from_slice(b"-second"));
        })
        .expect("seeded shared file");
    second.push_test_deleted_vfs_file_path("Obsolete Data".to_string());
    second.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: 128,
        path: "Shared Data".to_string(),
        res_type: u32::from_be_bytes(*b"TEST"),
        res_id: 1,
        name: b"Shared".to_vec(),
        data: b"resource".to_vec().into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    });
    second.vfs_directories.push(PpcVfsDirectory {
        dir_id: PPC_FIRST_DYNAMIC_DIR_ID,
        parent_dir_id: PPC_ROOT_DIR_ID,
        path: "Shared Folder".to_string(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"fold"),
        finder_flags: 0x0400,
        dirty: true,
    });
    second
        .next_vfs_dir_id
        .with_mut(|next_dir_id| *next_dir_id = PPC_FIRST_DYNAMIC_DIR_ID + 1);
    second
        .default_dir_id
        .with_mut(|default_dir_id| *default_dir_id = PPC_FIRST_DYNAMIC_DIR_ID);

    assert_eq!(first.vfs_files[0].data, b"first-second");
    assert_eq!(first.deleted_vfs_file_paths, ["Obsolete Data"]);
    assert_eq!(first.vfs_resources[0].data, b"resource");
    assert_eq!(first.vfs_directories.last().unwrap().path, "Shared Folder");
    assert_eq!(first.next_vfs_dir_id, PPC_FIRST_DYNAMIC_DIR_ID + 1);
    assert_eq!(first.default_dir_id, PPC_FIRST_DYNAMIC_DIR_ID);
}

#[test]
fn process_file_records_remain_canonical_during_native_execution_panic_cross_isa() {
    let pef = synthetic_pef_with_import(b"TestImport");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    let mut classic = TrapDispatcher::new();
    classic.attach_unconverted_process_services(&mut context);

    native.push_test_open_file(crate::process_context::ProcessOpenFileRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Shared/Native.bin".to_string(),
        position: 4,
    });
    native.insert_test_stdio_stream(
        0x2200,
        crate::process_context::ProcessStdioStreamRecord {
            pushback: None,
            ref_num: Some(PPC_FIRST_FILE_REF_NUM),
            path: Some("Shared/Native.bin".to_string()),
            position: 4,
            standard: false,
            readable: true,
            writable: true,
            append: false,
            closed: false,
            eof: false,
            error: false,
        },
    );
    native.push_test_vfs_file(PpcVfsFileRecord {
        path: "Shared/Native.bin".to_string(),
        data: b"native".to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    native.push_test_deleted_vfs_file_path("Shared/Deleted.bin".to_string());

    assert_eq!(
        classic
            .open_files
            .get(&(PPC_FIRST_FILE_REF_NUM as u16))
            .map(String::as_str),
        Some("Shared/Native.bin")
    );
    assert_eq!(
        classic.vfs.get("Shared/Native.bin").map(<[u8]>::as_ref),
        Some(b"native".as_slice())
    );

    // Drive the native return-import path with an intentionally empty
    // process Memory Manager. The return handler expects a native heap,
    // so this reliably unwinds execution after the file records have
    // been made live. A process-owned collection must remain populated
    // even when a native execution slice exits abnormally.
    let action = GuestCallEffect::call_guest(
        GuestCallRequest::new(GuestCallTarget {
            isa: GuestIsa::PowerPc,
            entry: native.entry_pc,
            rtoc: native.rtoc,
        }),
        GuestCallContinuation::to_powerpc(
            PPC_GUEST_CALL_RETURN_PC,
            native.entry_pc,
            native.rtoc,
            PpcNativeReturnGpr3::Preserve,
        ),
    )
    .into_ppc_import_action()
    .expect("native test request should adapt to the PPC ABI");
    assert!(matches!(
        native
            .toolbox_startup
            .execution
            .calls()
            .externalize_powerpc_action(&mut native.cpu, action),
        PpcImportAction::Continue
    ));
    native.cpu.pc = PPC_GUEST_CALL_RETURN_PC;
    let mut empty_memory_manager = ProcessMemoryManager::default();
    let panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        native.run_with_process_memory_manager(64, false, false, &mut empty_memory_manager);
    }));
    assert!(panic_result.is_err());

    assert_eq!(native.files.len(), 1);
    assert_eq!(
        native.process_file_system.stdio_streams[&0x2200].position,
        4
    );
    assert_eq!(native.vfs_files[0].data, b"native");
    assert_eq!(native.deleted_vfs_file_paths, ["Shared/Deleted.bin"]);
    assert_eq!(
        classic
            .open_files
            .get(&(PPC_FIRST_FILE_REF_NUM as u16))
            .map(String::as_str),
        Some("Shared/Native.bin")
    );
}

#[test]
fn attached_native_adapters_share_process_resource_mutations_immediately() {
    let pef = synthetic_pef_with_import(b"TestImport");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    let mut classic = TrapDispatcher::new();
    classic.attach_unconverted_process_services(&mut context);

    native.push_resource_file(PpcResourceFileRecord {
        writable: None,
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Shared/Native.rsrc".to_string(),
    });
    native.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: "Shared/Native.rsrc".to_string(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"rsrc"),
        finder_flags: 0x0200,
        resource_len: 4,
        raw_data: Some(b"fork".to_vec().into()),
        map_attrs: 0,
        dirty: true,
    });
    native.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Shared/Native.rsrc".to_string(),
        res_type: u32::from_be_bytes(*b"TEST"),
        res_id: 128,
        name: b"Shared".to_vec(),
        data: b"resource".to_vec().into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0x2200,
    });
    native.set_test_next_file_ref_num(PPC_FIRST_FILE_REF_NUM + 1);

    assert_eq!(classic.resource_files[0].path, "Shared/Native.rsrc");
    assert_eq!(classic.vfs_resource_files[0].finder_flags, 0x0200);
    assert_eq!(
        classic
            .vfs_resource_files
            .fork("Shared/Native.rsrc")
            .map(AsRef::<[u8]>::as_ref),
        Some(b"fork".as_slice())
    );
    assert_eq!(classic.vfs_resources[0].data, b"resource");
    assert_eq!(
        classic.allocate_process_file_refnum(),
        (PPC_FIRST_FILE_REF_NUM + 1) as u16
    );
    assert_eq!(native.next_file_ref_num, PPC_FIRST_FILE_REF_NUM + 2);

    classic.with_resource_manager_mut(|resource_manager| {
        resource_manager.vfs_resources[0].attrs = 0x0040;
        resource_manager.vfs_resource_files[0].dirty = false;
    });
    assert_eq!(native.vfs_resources[0].attrs, 0x0040);
    assert!(!native.vfs_resource_files[0].dirty);
}

#[test]
fn launched_application_path_crosses_adapters_and_native_imports_without_clone_aliasing() {
    let pef = synthetic_pef_with_import(b"LMGetCurApName");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    let mut classic = TrapDispatcher::new();
    classic.attach_unconverted_process_services(&mut context);

    classic.set_launched_app_path("Apps/Classic App");
    assert_eq!(native.launched_app_path(), Some("Apps/Classic App"));
    run_test_import(
        &mut native,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::LmGetCurApName,
        ),
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut native.memory, PPC_IMPORT_CUR_AP_NAME),
        Some(b"Classic App".to_vec())
    );

    native.set_launched_app_path("Apps/Native App");
    assert_eq!(classic.launched_app_path(), Some("Apps/Native App"));
    run_test_import(
        &mut native,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::LmGetCurApName,
        ),
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut native.memory, PPC_IMPORT_CUR_AP_NAME),
        Some(b"Native App".to_vec())
    );

    let detached_clone = native.clone();
    native.set_launched_app_path("Apps/Current App");
    assert_eq!(classic.launched_app_path(), Some("Apps/Current App"));
    assert_eq!(detached_clone.launched_app_path(), Some("Apps/Native App"));
}

#[test]
fn process_resource_records_remain_canonical_during_native_execution_panic_cross_isa() {
    let pef = synthetic_pef_with_import(b"TestImport");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    let mut classic = TrapDispatcher::new();
    classic.attach_unconverted_process_services(&mut context);

    native.push_resource_file(PpcResourceFileRecord {
        writable: None,
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Shared/Native.rsrc".to_string(),
    });
    native.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: "Shared/Native.rsrc".to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        resource_len: 0,
        raw_data: None,
        map_attrs: 0,
        dirty: false,
    });
    native.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Shared/Native.rsrc".to_string(),
        res_type: u32::from_be_bytes(*b"TEST"),
        res_id: 128,
        name: b"Shared".to_vec(),
        data: b"resource".to_vec().into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    });
    native.set_test_next_file_ref_num(PPC_FIRST_FILE_REF_NUM + 1);

    assert_eq!(classic.resource_files.len(), 1);
    assert_eq!(classic.vfs_resource_files.len(), 1);
    assert_eq!(classic.vfs_resources.len(), 1);
    assert_eq!(native.next_file_ref_num, PPC_FIRST_FILE_REF_NUM + 1);

    // The return handler expects a native heap. Running it with an empty
    // process Memory Manager reliably unwinds execution after the native
    // records are live. Process-owned Resource Manager records must stay
    // visible to the classic adapter even on this early exit.
    let action = GuestCallEffect::call_guest(
        GuestCallRequest::new(GuestCallTarget {
            isa: GuestIsa::PowerPc,
            entry: native.entry_pc,
            rtoc: native.rtoc,
        }),
        GuestCallContinuation::to_powerpc(
            PPC_GUEST_CALL_RETURN_PC,
            native.entry_pc,
            native.rtoc,
            PpcNativeReturnGpr3::Preserve,
        ),
    )
    .into_ppc_import_action()
    .expect("native test request should adapt to the PPC ABI");
    assert!(matches!(
        native
            .toolbox_startup
            .execution
            .calls()
            .externalize_powerpc_action(&mut native.cpu, action),
        PpcImportAction::Continue
    ));
    native.cpu.pc = PPC_GUEST_CALL_RETURN_PC;
    let mut empty_memory_manager = ProcessMemoryManager::default();
    struct ResourceRecordProbe<'a> {
        classic: &'a TrapDispatcher,
        observed: &'a std::cell::Cell<bool>,
    }
    impl Drop for ResourceRecordProbe<'_> {
        fn drop(&mut self) {
            self.observed.set(
                self.classic.resource_files.len() == 1
                    && self.classic.vfs_resource_files.len() == 1
                    && self.classic.vfs_resources.len() == 1
                    && self.classic.vfs_resources[0].data == b"resource",
            );
        }
    }
    let observed_during_unwind = std::cell::Cell::new(false);
    let panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _probe = ResourceRecordProbe {
            classic: &classic,
            observed: &observed_during_unwind,
        };
        native.run_with_process_memory_manager(64, false, false, &mut empty_memory_manager);
    }));
    assert!(panic_result.is_err());
    assert!(
        observed_during_unwind.get(),
        "classic Resource Manager lost native records during unwind"
    );

    assert_eq!(native.resource_files.len(), 1);
    assert_eq!(native.vfs_resource_files.len(), 1);
    assert_eq!(native.vfs_resources.len(), 1);
    assert_eq!(native.next_file_ref_num, PPC_FIRST_FILE_REF_NUM + 1);
    assert_eq!(classic.resource_files[0].path, "Shared/Native.rsrc");
    assert_eq!(classic.vfs_resource_files[0].path, "Shared/Native.rsrc");
    assert_eq!(classic.vfs_resources[0].data, b"resource");
    assert_eq!(
        classic.allocate_process_file_refnum(),
        (PPC_FIRST_FILE_REF_NUM + 1) as u16
    );
    assert_eq!(native.next_file_ref_num, PPC_FIRST_FILE_REF_NUM + 2);
}

#[test]
fn classic_fcb_info_identifies_native_application_resource_fork() {
    let mut native = load_pef_application(&synthetic_pef_with_import(b"GetEOF")).unwrap();
    native.seed_vfs_files_and_resources(Vec::new(), vec![PpcVfsResourceFileRecord {
        path: "Games/Test App".to_string(), creator: 0, file_type: 0, finder_flags: 0,
        resource_len: 4, raw_data: Some(vec![1, 2, 3, 4].into()), map_attrs: 0, dirty: false,
    }], Vec::new());
    native.set_launched_app_path("Games/Test App");
    native.initialize_application_resource_reference().unwrap();
    let app_ref = native.memory.read_u16_be(crate::memory::globals::addr::CUR_APREF_NUM).unwrap();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    let (mut classic, mut cpu, mut bus) = crate::trap::test_helpers::setup();
    classic.attach_unconverted_process_services(&mut context);
    let pb = 0x300000;
    let name = 0x310000;
    cpu.write_reg(Register::A0, pb);
    bus.write_word(pb + 24, app_ref);
    bus.write_long(pb + 32, name);
    bus.write_long(pb + 36, 4);
    bus.write_word(pb + 44, 0);
    classic.dispatch_resource(false, 0x02, &mut cpu, &mut bus).unwrap().unwrap();
    assert_eq!(cpu.read_reg(Register::D0), 0);
    assert_eq!(bus.read_bytes(name, 4), vec![1, 2, 3, 4]);

    cpu.write_reg(Register::D0, 8);
    bus.write_long(pb + 18, name);
    bus.write_word(pb + 24, app_ref);
    bus.write_word(pb + 28, 0);
    classic.dispatch_resource(false, 0x60, &mut cpu, &mut bus).unwrap().unwrap();
    assert_eq!(cpu.read_reg(Register::D0), 0);
    assert_eq!(bus.read_word(pb + 36) & 0x0200, 0x0200);
    assert_eq!(bus.read_pstring(name), b"Test App");
    assert_eq!(bus.read_long(pb + 40), 4);
    assert_eq!(bus.read_long(pb + 48), 4);
}

#[test]
fn open_file_sessions_cross_cpu_adapters_and_detach_with_clone() {
    let pef = synthetic_pef_with_import(b"GetEOF");
    let mut native = load_pef_application(&pef).unwrap();
    native.push_test_open_file(crate::process_context::ProcessOpenFileRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Shared Data".to_string(),
        position: 4,
    });
    native
        .process_file_system
        .writable_refnums
        .insert(PPC_FIRST_FILE_REF_NUM as u16);
    native.set_test_next_file_ref_num(PPC_FIRST_FILE_REF_NUM + 1);

    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    let detached = native.clone();
    let mut classic = TrapDispatcher::new();
    classic.attach_unconverted_process_services(&mut context);

    assert!(classic.open_files.ptr_eq(&native.files));
    assert!(classic
        .write_refnums
        .ptr_eq(&native.process_file_system.writable_refnums));
    assert_eq!(
        classic
            .open_files
            .get(&(PPC_FIRST_FILE_REF_NUM as u16))
            .map(String::as_str),
        Some("Shared Data")
    );

    classic
        .file_positions
        .insert(PPC_FIRST_FILE_REF_NUM as u16, 9);
    assert_eq!(native.files[0].position, 9);

    classic
        .write_refnums
        .remove(&(PPC_FIRST_FILE_REF_NUM as u16));
    assert!(!native
        .process_file_system
        .writable_refnums
        .contains(&(PPC_FIRST_FILE_REF_NUM as u16)));

    native
        .with_test_open_file_mut(0, |file| file.position = 12)
        .expect("seeded native open file");
    assert_eq!(
        classic.file_positions.get(&(PPC_FIRST_FILE_REF_NUM as u16)),
        Some(&12)
    );

    let next_refnum = classic.allocate_process_file_refnum();
    assert_eq!(next_refnum, (PPC_FIRST_FILE_REF_NUM + 1) as u16);
    assert_eq!(native.next_file_ref_num, PPC_FIRST_FILE_REF_NUM + 2);
    classic
        .open_files
        .insert(next_refnum, "Classic Data".to_string());
    classic.file_positions.insert(next_refnum, 3);
    native
        .process_file_system
        .writable_refnums
        .insert(next_refnum);
    assert_eq!(native.files.last().unwrap().path, "Classic Data");
    assert_eq!(native.files.last().unwrap().position, 3);
    assert!(classic.write_refnums.contains(&next_refnum));

    assert_eq!(detached.files.len(), 1);
    assert_eq!(detached.files[0].position, 4);
    assert!(detached
        .process_file_system
        .writable_refnums
        .contains(&(PPC_FIRST_FILE_REF_NUM as u16)));
    assert!(!detached
        .process_file_system
        .writable_refnums
        .contains(&next_refnum));
    assert_eq!(detached.next_file_ref_num, PPC_FIRST_FILE_REF_NUM + 1);
}

#[test]
fn catalogue_mutations_cross_cpu_adapters_without_runner_sync() {
    let pef = synthetic_pef_with_import(b"GetEOF");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    let executing_directories = native.vfs_directories.shared_handle();
    let executing_volumes = native.vfs_volumes.shared_handle();
    let executing_next_volume_ref_num = native.next_vfs_volume_ref_num.shared_handle();
    let executing_next_dir_id = native.next_vfs_dir_id.shared_handle();
    let executing_default_dir_id = native.default_dir_id.shared_handle();
    let executing_working_directories = native.working_directories.shared_handle();
    let executing_application_wd_ref_num =
        native.application_working_directory_ref_num.shared_handle();
    let detached = native.clone();
    let mut classic = TrapDispatcher::new();
    classic.attach_unconverted_process_services(&mut context);
    assert!(classic.vfs_directories.ptr_eq(&executing_directories));
    assert!(classic.next_vfs_dir_id.ptr_eq(&executing_next_dir_id));

    native.vfs_directories.push(PpcVfsDirectory {
        dir_id: PPC_FIRST_DYNAMIC_DIR_ID,
        parent_dir_id: PPC_ROOT_DIR_ID,
        path: "Shared Folder".to_string(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"fold"),
        finder_flags: 0x0400,
        dirty: true,
    });
    native.push_test_vfs_file(PpcVfsFileRecord {
        path: "Shared Folder/Native Data".to_string(),
        data: b"native".to_vec().into(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"DATA"),
        finder_flags: 0x0200,
        dirty: true,
    });
    native.vfs_volumes.push(PpcVfsVolumeRecord {
        ref_num: -2,
        name: "Read Only".to_string(),
        root_dir_id: PPC_FIRST_DYNAMIC_DIR_ID,
        attributes: 0x0080,
        file_count: 1,
        allocation_block_count: 16,
        allocation_block_size: 4096,
        clump_size: 4096,
        free_blocks: 0,
        bitmap_start: 3,
        allocation_pointer: 4,
        allocation_start: 5,
        next_catalog_id: PPC_FIRST_DYNAMIC_DIR_ID + 1,
        created_date: 1,
        modified_date: 2,
    });
    native
        .next_vfs_dir_id
        .with_mut(|next_dir_id| *next_dir_id = PPC_FIRST_DYNAMIC_DIR_ID + 1);
    native
        .default_dir_id
        .with_mut(|default_dir_id| *default_dir_id = PPC_FIRST_DYNAMIC_DIR_ID);

    // Directory records are canonical process state, so the classic
    // adapter observes native mutations before any file compatibility
    // publication pass.
    let shared_directory = classic
        .directory_entry_for_id(PPC_FIRST_DYNAMIC_DIR_ID)
        .cloned()
        .expect("native directory should be visible to classic adapter");
    assert_eq!(shared_directory.path, "Shared Folder");
    assert_eq!(shared_directory.parent_dir_id, PPC_ROOT_DIR_ID);
    assert_eq!(shared_directory.creator, u32::from_be_bytes(*b"TEST"));
    assert_eq!(shared_directory.file_type, u32::from_be_bytes(*b"fold"));
    assert_eq!(shared_directory.finder_flags, 0x0400);
    assert!(shared_directory.dirty);

    // Volume records are canonical process state, so the classic adapter
    // observes this native mutation before any catalogue publication pass.
    assert_eq!(
        classic
            .vfs_volume_for_ref_num(-2)
            .map(|volume| volume.name.as_str()),
        Some("Read Only")
    );
    native.publish_test_native_vfs_catalogue();

    assert_eq!(
        classic.directory_path_for_id(PPC_FIRST_DYNAMIC_DIR_ID),
        Some("Shared Folder")
    );
    let metadata = classic
        .vfs_file_metadata("Shared Folder/Native Data")
        .unwrap();
    assert_eq!(metadata.parent_dir_id, PPC_FIRST_DYNAMIC_DIR_ID);
    assert_eq!(metadata.creator, u32::from_be_bytes(*b"TEST"));
    assert_eq!(metadata.file_type, u32::from_be_bytes(*b"DATA"));
    assert_eq!(metadata.finder_flags, 0x0200);
    assert_eq!(*classic.default_dir_id, PPC_FIRST_DYNAMIC_DIR_ID);
    assert_eq!(
        classic.vfs_volume_for_ref_num(-2).unwrap().name,
        "Read Only"
    );

    let classic_dir_id = classic.ensure_vfs_directory("Classic Folder");
    let classic_directory = native
        .vfs_directories
        .iter()
        .find(|directory| directory.dir_id == classic_dir_id)
        .cloned()
        .expect("classic-created directory should be visible to native adapter");
    assert_eq!(classic_directory.path, "Classic Folder");
    assert_eq!(classic_directory.parent_dir_id, PPC_ROOT_DIR_ID);
    assert_eq!(classic_directory.creator, u32::from_be_bytes(*b"MACS"));
    assert_eq!(classic_directory.file_type, u32::from_be_bytes(*b"fold"));
    assert!(classic_directory.dirty);
    let classic_volume_ref = classic.mount_vfs_volume(
        "Classic Disk",
        0,
        0,
        16,
        4096,
        4096,
        8,
        3,
        4,
        5,
        PPC_FIRST_DYNAMIC_DIR_ID + 3,
        10,
        11,
    );
    assert_eq!(
        native
            .process_file_system
            .vfs_volumes
            .iter()
            .find(|volume| volume.ref_num == classic_volume_ref)
            .map(|volume| volume.name.as_str()),
        Some("Classic Disk")
    );
    classic.vfs.insert(
        "Classic Folder/Classic Data".to_string(),
        b"classic".to_vec(),
    );
    classic.set_vfs_entry_metadata("Classic Folder/Classic Data", *b"TEXT", *b"ttxt", 0x0100);
    classic.set_launched_app_path("Classic Folder/Classic Data");
    let classic_wd_ref_num = *classic.app_wd_refnum;
    assert!(classic
        .working_directories
        .ptr_eq(&native.working_directories));
    assert!(classic
        .app_wd_refnum
        .ptr_eq(&native.application_working_directory_ref_num));
    assert_eq!(*executing_application_wd_ref_num, classic_wd_ref_num);
    assert_eq!(
        executing_working_directories[&classic_wd_ref_num].dir_id,
        classic_dir_id
    );

    let wd_vref_ptr = PPC_DATA_BASE + 0x2800;
    let wd_dir_id_ptr = wd_vref_ptr + 4;
    let wd_proc_id_ptr = wd_vref_ptr + 8;
    native.memory.add_region(wd_vref_ptr, vec![0; 12]);
    native.cpu.gpr[3] = classic_wd_ref_num as u16 as u32;
    native.cpu.gpr[4] = wd_vref_ptr;
    native.cpu.gpr[5] = wd_dir_id_ptr;
    native.cpu.gpr[6] = wd_proc_id_ptr;
    native
        .memory
        .write_u32_be(crate::memory::globals::addr::CUR_DIR_STORE, classic_dir_id)
        .unwrap();
    run_test_import(&mut native, PpcImportDispatcherTarget::GetWDInfo);
    assert_eq!(native.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        native.memory.read_u16_be(wd_vref_ptr),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(
        native.memory.read_u32_be(wd_dir_id_ptr),
        Some(classic_dir_id)
    );
    assert_eq!(native.memory.read_u32_be(wd_proc_id_ptr), Some(0));
    assert!(native.vfs_directories.iter().any(|directory| {
        directory.dir_id == classic_dir_id && directory.path == "Classic Folder"
    }));
    assert!(executing_directories.iter().any(|directory| {
        directory.dir_id == classic_dir_id && directory.path == "Classic Folder"
    }));
    assert!(executing_volumes
        .iter()
        .any(|volume| { volume.ref_num == classic_volume_ref && volume.name == "Classic Disk" }));
    assert_eq!(*executing_next_volume_ref_num, classic_volume_ref - 1);
    assert_eq!(*executing_next_dir_id, *classic.next_vfs_dir_id);
    assert_eq!(*executing_default_dir_id, classic_dir_id);
    assert_eq!(*detached.next_vfs_volume_ref_num, -2);
    assert!(!detached
        .vfs_directories
        .iter()
        .any(|directory| directory.path == "Classic Folder"));
    assert!(!detached
        .vfs_volumes
        .iter()
        .any(|volume| volume.name == "Classic Disk"));
    assert_ne!(*detached.next_vfs_dir_id, *executing_next_dir_id);
    assert_ne!(*detached.default_dir_id, *executing_default_dir_id);
    assert!(detached.working_directories.is_empty());
    assert_eq!(*detached.application_working_directory_ref_num, -1);
    assert!(!detached
        .working_directories
        .ptr_eq(&executing_working_directories));
    run_test_import(&mut native, PpcImportDispatcherTarget::GetEOF);
    assert!(native.vfs_directories.ptr_eq(&executing_directories));
    assert!(native.vfs_volumes.ptr_eq(&executing_volumes));
    assert!(native
        .next_vfs_volume_ref_num
        .ptr_eq(&executing_next_volume_ref_num));
    assert!(native.next_vfs_dir_id.ptr_eq(&executing_next_dir_id));
    assert!(native.default_dir_id.ptr_eq(&executing_default_dir_id));
    let classic_file = native
        .vfs_files
        .iter()
        .find(|file| file.path == "Classic Folder/Classic Data")
        .unwrap();
    assert_eq!(classic_file.data, b"classic");
    assert_eq!(classic_file.file_type, u32::from_be_bytes(*b"TEXT"));
    assert_eq!(classic_file.creator, u32::from_be_bytes(*b"ttxt"));
    assert_eq!(classic_file.finder_flags, 0x0100);
    classic
        .vfs
        .with_entry_mut("Classic Folder/Classic Data", |bytes| {
            bytes.extend_from_slice(b"-shared");
        })
        .unwrap();
    assert_eq!(
        native
            .vfs_files
            .iter()
            .find(|file| file.path == "Classic Folder/Classic Data")
            .unwrap()
            .data,
        b"classic-shared"
    );

    native.cpu.gpr[3] = 0;
    native.cpu.gpr[4] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
    native.cpu.gpr[5] = PPC_FIRST_DYNAMIC_DIR_ID;
    run_test_import(&mut native, PpcImportDispatcherTarget::HSetVol);
    assert_eq!(native.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(*classic.default_dir_id, PPC_FIRST_DYNAMIC_DIR_ID);
    let native_wd_ref_num = *classic.app_wd_refnum;
    assert_eq!(
        classic.working_directories[&native_wd_ref_num].dir_id,
        PPC_FIRST_DYNAMIC_DIR_ID
    );
    assert_eq!(
        *native.application_working_directory_ref_num,
        native_wd_ref_num
    );

    classic
        .locked_files
        .insert("Shared Folder/Native Data".to_string());
    // Native Delete removes the canonical record before queueing its notice.
    native.process_file_system.with_mut(|file_system| {
        file_system
            .vfs_files
            .retain(|file| file.path != "Shared Folder/Native Data");
    });
    native.push_test_deleted_vfs_file_path("Shared Folder/Native Data".to_string());
    native.publish_test_native_vfs_catalogue();
    assert!(!classic
        .vfs_metadata
        .contains_key("Shared Folder/Native Data"));
    assert!(!classic.locked_files.contains("Shared Folder/Native Data"));

    assert!(classic.remove_vfs_path("Classic Folder/Classic Data"));
    assert!(!native
        .vfs_files
        .iter()
        .any(|file| file.path == "Classic Folder/Classic Data"));
}

#[test]
fn detached_native_app_clones_keep_independent_file_systems() {
    let pef = synthetic_pef_with_import(b"GetEOF");
    let mut original = load_pef_application(&pef).unwrap();
    original.push_test_vfs_file(PpcVfsFileRecord {
        path: "Detached Data".to_string(),
        data: (b"before".to_vec()).into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    original.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: 128,
        path: "Detached Data".to_string(),
        res_type: u32::from_be_bytes(*b"TEST"),
        res_id: 1,
        name: Vec::new(),
        data: b"resource".to_vec().into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    });
    original.vfs_directories.push(PpcVfsDirectory {
        dir_id: PPC_FIRST_DYNAMIC_DIR_ID,
        parent_dir_id: PPC_ROOT_DIR_ID,
        path: "Detached Folder".to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    let detached = original.clone();

    original
        .with_test_vfs_file_mut(0, |file| {
            file.data.with_mut(|data| data.copy_from_slice(b"change"));
        })
        .expect("seeded detached file");
    original.with_resource_manager_mut(|resource_manager| {
        resource_manager.vfs_resources[0]
            .data
            .copy_from_slice(b"changed!");
    });
    original.vfs_directories.with_mut(|directories| {
        directories.last_mut().unwrap().path = "Changed Folder".to_string();
    });
    original
        .next_vfs_dir_id
        .with_mut(|next_dir_id| *next_dir_id += 1);

    assert!(!original
        .process_file_system
        .ptr_eq(&detached.process_file_system));
    assert_eq!(original.vfs_files[0].data, b"change");
    assert_eq!(detached.vfs_files[0].data, b"before");
    assert_eq!(original.vfs_resources[0].data, b"changed!");
    assert_eq!(detached.vfs_resources[0].data, b"resource");
    assert_eq!(
        original.vfs_directories.last().unwrap().path,
        "Changed Folder"
    );
    assert_eq!(
        detached.vfs_directories.last().unwrap().path,
        "Detached Folder"
    );
    assert_eq!(*original.next_vfs_dir_id, *detached.next_vfs_dir_id + 1);
}

#[test]
fn adopted_ppc_execution_pair_shares_and_snapshot_detaches_coherently() {
    let pef = synthetic_pef_with_import(b"MenuSelect");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();
    context.set_menu_tracking(Some(crate::menu_manager::test_process_menu_tracking(
        0x0012_3456,
    )));
    let plan = native.preflight_migrated_services(&context, 0).unwrap();
    native.commit_migrated_services(&context, plan);
    let detached = native.clone();

    native
        .toolbox_startup
        .execution
        .with_menu_state_mut(|tracking| tracking.highlighted_item = 3)
        .unwrap();

    assert_eq!(
        context
            .menu_tracking()
            .map(|tracking| tracking.highlighted_item),
        Some(3)
    );
    assert_eq!(
        native
            .toolbox_startup
            .execution
            .menu()
            .as_ref()
            .unwrap()
            .highlighted_item,
        3
    );
    assert!(!native
        .toolbox_startup
        .execution
        .menu()
        .ptr_eq(detached.toolbox_startup.execution.menu()));
    assert_eq!(
        detached
            .toolbox_startup
            .execution
            .menu()
            .as_ref()
            .unwrap()
            .highlighted_item,
        1
    );
}

#[test]
fn adopted_ppc_execution_pair_remains_shared_through_panic() {
    let pef = synthetic_pef_with_import(b"MenuSelect");
    let mut native = load_pef_application(&pef).unwrap();
    let mut context = ProcessContext::default();
    context.set_menu_tracking(Some(crate::menu_manager::test_process_menu_tracking(
        0x0012_3456,
    )));
    let plan = native.preflight_migrated_services(&context, 0).unwrap();
    native.commit_migrated_services(&context, plan);

    let panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        native
            .toolbox_startup
            .execution
            .with_menu_state_mut(|tracking| tracking.highlighted_item = 5)
            .unwrap();
        panic!("simulated panic inside PPC guest execution");
    }));

    assert!(panic_result.is_err());
    assert_eq!(
        context
            .menu_tracking()
            .map(|tracking| tracking.highlighted_item),
        Some(5)
    );
    assert_eq!(
        native
            .toolbox_startup
            .execution
            .menu()
            .as_ref()
            .unwrap()
            .highlighted_item,
        5
    );
}

#[test]
fn attached_resource_policy_mutations_cross_isa_immediately() {
    let mut native = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);
    assert_eq!(
        native
            .memory
            .read_u16_be(crate::memory::globals::addr::RES_LOAD),
        Some(0x0100),
    );

    classic_bus.write_word(TEST_SP, 0x00ff);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_toolbox(true, 0x19b, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert!(!native.policy.res_load());

    native.cpu.gpr[3] = 0;
    run_test_import(&mut native, PpcImportDispatcherTarget::SetResLoad);
    assert_eq!(
        native
            .memory
            .read_u16_be(crate::memory::globals::addr::RES_LOAD),
        Some(0),
    );
    native.cpu.gpr[3] = 1;
    run_test_import(&mut native, PpcImportDispatcherTarget::SetResLoad);
    assert!(classic.policy.res_load());
    assert_eq!(
        native
            .memory
            .read_u16_be(crate::memory::globals::addr::RES_LOAD),
        Some(0x0100),
    );

    classic_bus.write_word(TEST_SP, 0x0100);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_toolbox(true, 0x193, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert!(native.policy.res_purge());
}

#[test]
fn attached_application_limit_mutations_cross_isa_immediately() {
    // Inside Macintosh: Memory (1992), pp. 2-83--2-85: SetApplLimit
    // changes the guest-visible application boundary without changing
    // the allocator's physical heap ceiling.
    let mut native = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    let low_memory = classic_bus
        .shared_ram_region(0, 0x0010_0000)
        .expect("classic adapter owns low memory");
    context.attach_memory(0, low_memory, &mut native.memory);
    native.attach_unconverted_process_services(&mut context);

    let native_heap_ceiling = native.heap_limit();
    assert_eq!(
        classic_bus.read_long(crate::memory::globals::addr::APPL_LIMIT),
        native.application_heap_limit(),
        "native attachment must synchronize the initial low-memory projection"
    );
    let requested = native.heap_cursor() + 0x1000;
    assert!(requested < native_heap_ceiling);
    native.cpu.gpr[3] = requested;
    run_test_import(&mut native, PpcImportDispatcherTarget::SetApplLimit);
    assert_eq!(native.application_heap_limit(), requested);
    assert_eq!(
        classic_bus.read_long(crate::memory::globals::addr::APPL_LIMIT),
        requested,
        "native SetApplLimit must publish the process value through low memory"
    );

    let classic_requested = requested + 0x1000;
    classic_bus.write_long(crate::memory::globals::addr::HEAP_END, native.heap_cursor());
    classic_bus.write_long(crate::memory::globals::addr::APPL_LIMIT, requested);
    classic_cpu.write_reg(Register::A0, classic_requested);
    assert!(classic
        .dispatch_memory(false, 0x2D, &mut classic_cpu, &mut classic_bus)
        .expect("SetApplLimit should be handled")
        .is_ok());

    // The immediately following native import is the nested cross-ISA
    // observation point: it must read process state, not a stale adapter
    // snapshot or the native allocator ceiling.
    assert_eq!(native.application_heap_limit(), classic_requested);
    native.cpu.gpr[3] = 0;
    run_test_import(&mut native, PpcImportDispatcherTarget::GetApplLimit);
    assert_eq!(native.cpu.gpr[3], classic_requested);
    assert_eq!(native.heap_limit(), native_heap_ceiling);
}

#[test]
fn attached_resource_errors_use_canonical_low_memory_cross_isa() {
    let mut native = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);
    let low_memory = classic_bus
        .shared_ram_region(0, 0x0010_0000)
        .expect("classic adapter owns low memory");
    context.attach_memory(0, low_memory, &mut native.memory);

    classic_bus.write_word(
        crate::memory::globals::addr::RES_ERR,
        PPC_RES_NOT_FOUND_ERR as u16,
    );
    run_test_import(&mut native, PpcImportDispatcherTarget::ResError);
    assert_eq!(native.cpu.gpr[3], ppc_i16_result(PPC_RES_NOT_FOUND_ERR));

    native.cpu.gpr[3] = 0xdead_beef;
    run_test_import(&mut native, PpcImportDispatcherTarget::LoadResource);
    assert_eq!(
        classic_bus.read_word(crate::memory::globals::addr::RES_ERR) as i16,
        PPC_RES_NOT_FOUND_ERR
    );

    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_resource(true, 0x1af, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(classic_bus.read_word(TEST_SP) as i16, PPC_RES_NOT_FOUND_ERR);
}

#[test]
fn cloned_native_adapter_detaches_resource_policy_and_error_state() {
    let mut original = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    original.policy.set_res_load(false);
    original.policy.set_res_purge(true);
    original.set_test_resource_error(PPC_RES_NOT_FOUND_ERR);
    let mut detached = original.clone();

    detached.policy.set_res_load(true);
    detached.policy.set_res_purge(false);
    detached.set_test_resource_error(PPC_RES_F_NOT_FOUND_ERR);

    assert!(!original.policy.res_load());
    assert!(original.policy.res_purge());
    assert_eq!(original.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
    assert!(detached.policy.res_load());
    assert!(!detached.policy.res_purge());
    assert_eq!(detached.test_resource_error(), PPC_RES_F_NOT_FOUND_ERR);
}

#[test]
fn attached_control_manager_metadata_crosses_isa_immediately() {
    let mut native = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    let (mut classic, _classic_cpu, mut classic_bus) = setup_with_port();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);

    let window = classic_bus.alloc(180);
    let (classic_handle, classic_pointer) = classic.create_control_record(
        &mut classic_bus,
        window,
        (10, 20, 30, 140),
        b"Mode",
        true,
        1,
        300,
        96,
        1009,
        0,
    );
    let classic_record = native
        .controls
        .records()
        .into_iter()
        .find(|record| record.handle == classic_handle)
        .unwrap();
    assert_eq!(classic_record.pointer, classic_pointer);
    assert_eq!(classic_record.proc_id, 1009);
    assert_eq!(classic_record.popup_menu_id, 300);
    assert_eq!(classic_record.popup_title_width, Some(96));

    native.controls.register(0x0030_1000, 0x0030_2000, 16, 0);
    assert_eq!(classic.control_manager.proc_id(0x0030_2000), 16);

    classic.dispose_control_handle(&mut classic_bus, classic_handle);
    assert!(!native.controls.contains_handle(classic_handle));
    native.controls.remove_handle(0x0030_1000);
    assert!(!classic.control_manager.contains_pointer(0x0030_2000));
}

#[test]
fn cloned_native_adapter_detaches_control_manager_metadata() {
    let original = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    original.controls.register(0x0031_1000, 0x0031_2000, 1, 0);
    let detached = original.clone();

    detached.controls.set_proc_id(0x0031_2000, 2);
    detached.controls.register(0x0031_3000, 0x0031_4000, 16, 0);

    assert_eq!(original.controls.proc_id(0x0031_2000), 1);
    assert_eq!(detached.controls.proc_id(0x0031_2000), 2);
    assert!(!original.controls.contains_handle(0x0031_3000));
}

#[test]
fn system_compatibility_imports_pre_resolve_to_typed_operations() {
    for (symbol, operation) in [
        ("BuildDDPwds", PpcSystemCompatibilityOperation::BuildDdPwds),
        (
            "CTBGetCTBVersion",
            PpcSystemCompatibilityOperation::CtbGetCtbVersion,
        ),
        ("CharByte", PpcSystemCompatibilityOperation::CharByte),
        (
            "CharacterByteType",
            PpcSystemCompatibilityOperation::CharByte,
        ),
        ("CharType", PpcSystemCompatibilityOperation::CharType),
        ("CharacterType", PpcSystemCompatibilityOperation::CharType),
        ("DIBadMount", PpcSystemCompatibilityOperation::DiBadMount),
        ("DIFormat", PpcSystemCompatibilityOperation::DiFormat),
        ("DILoad", PpcSystemCompatibilityOperation::DiLoad),
        ("DIUnload", PpcSystemCompatibilityOperation::DiUnload),
        ("DIVerify", PpcSystemCompatibilityOperation::DiVerify),
        ("DIZero", PpcSystemCompatibilityOperation::DiZero),
        ("Debugger", PpcSystemCompatibilityOperation::Debugger),
        ("Dequeue", PpcSystemCompatibilityOperation::Dequeue),
        ("Enqueue", PpcSystemCompatibilityOperation::Enqueue),
        (
            "FindNextComponent",
            PpcSystemCompatibilityOperation::FindNextComponent,
        ),
        (
            "GetComponentRefcon",
            PpcSystemCompatibilityOperation::GetComponentRefcon,
        ),
        (
            "SetComponentRefcon",
            PpcSystemCompatibilityOperation::SetComponentRefcon,
        ),
        ("FindWord", PpcSystemCompatibilityOperation::FindWord),
        ("Font2Script", PpcSystemCompatibilityOperation::Font2Script),
        ("FontScript", PpcSystemCompatibilityOperation::FontScript),
        (
            "GetNextProcess",
            PpcSystemCompatibilityOperation::GetNextProcess,
        ),
        ("GetEvQHdr", PpcSystemCompatibilityOperation::GetEvQHdr),
        ("GetScript", PpcSystemCompatibilityOperation::GetScript),
        (
            "GetScriptManagerVariable",
            PpcSystemCompatibilityOperation::GetScriptManagerVariable,
        ),
        (
            "GetScriptVariable",
            PpcSystemCompatibilityOperation::GetScriptVariable,
        ),
        (
            "GetSysBeepVolume",
            PpcSystemCompatibilityOperation::GetSysBeepVolume,
        ),
        ("GetSysPPtr", PpcSystemCompatibilityOperation::GetSysPPtr),
        (
            "GetSysDirection",
            PpcSystemCompatibilityOperation::GetSysDirection,
        ),
        ("HiliteText", PpcSystemCompatibilityOperation::HiliteText),
        (
            "IUCompString",
            PpcSystemCompatibilityOperation::IuCompString,
        ),
        (
            "IUDateString",
            PpcSystemCompatibilityOperation::IuDateString,
        ),
        (
            "IUDatePString",
            PpcSystemCompatibilityOperation::IuDatePString,
        ),
        ("DateString", PpcSystemCompatibilityOperation::IuDatePString),
        (
            "IULDateString",
            PpcSystemCompatibilityOperation::IuLDateString,
        ),
        (
            "LongDateString",
            PpcSystemCompatibilityOperation::IuLDateString,
        ),
        (
            "IUTimeString",
            PpcSystemCompatibilityOperation::IuTimeString,
        ),
        (
            "IUTimePString",
            PpcSystemCompatibilityOperation::IuTimePString,
        ),
        ("TimeString", PpcSystemCompatibilityOperation::IuTimePString),
        (
            "IULTimeString",
            PpcSystemCompatibilityOperation::IuLTimeString,
        ),
        (
            "LongTimeString",
            PpcSystemCompatibilityOperation::IuLTimeString,
        ),
        (
            "SetIntlResource",
            PpcSystemCompatibilityOperation::SetIntlResource,
        ),
        (
            "IUSetIntl",
            PpcSystemCompatibilityOperation::SetIntlResource,
        ),
        ("SetIntl", PpcSystemCompatibilityOperation::SetIntlResource),
        (
            "IUEqualString",
            PpcSystemCompatibilityOperation::IuEqualString,
        ),
        ("InitCRM", PpcSystemCompatibilityOperation::InitCrm),
        (
            "InitCTBUtilities",
            PpcSystemCompatibilityOperation::InitCtbUtilities,
        ),
        ("IntlScript", PpcSystemCompatibilityOperation::IntlScript),
        (
            "KeyTranslate",
            PpcSystemCompatibilityOperation::KeyTranslate,
        ),
        ("KeyTrans", PpcSystemCompatibilityOperation::KeyTranslate),
        (
            "LaunchApplication",
            PpcSystemCompatibilityOperation::LaunchApplication,
        ),
        (
            "LMGetCurApName",
            PpcSystemCompatibilityOperation::LmGetCurApName,
        ),
        ("MIDIAddPort", PpcSystemCompatibilityOperation::MidiAddPort),
        (
            "MIDIRemovePort",
            PpcSystemCompatibilityOperation::MidiRemovePort,
        ),
        ("MIDISignOut", PpcSystemCompatibilityOperation::MidiSignOut),
        (
            "MIDIWritePacket",
            PpcSystemCompatibilityOperation::MidiWritePacket,
        ),
        ("Munger", PpcSystemCompatibilityOperation::Munger),
        ("NFindWord", PpcSystemCompatibilityOperation::NFindWord),
        ("NMInstall", PpcSystemCompatibilityOperation::NmInstall),
        ("NMRemove", PpcSystemCompatibilityOperation::NmRemove),
        (
            "ObscureCursor",
            PpcSystemCompatibilityOperation::ObscureCursor,
        ),
        (
            "OpenDefaultComponent",
            PpcSystemCompatibilityOperation::OpenDefaultComponent,
        ),
        ("ReplaceText", PpcSystemCompatibilityOperation::ReplaceText),
        (
            "ResetAlertStage",
            PpcSystemCompatibilityOperation::ResetAlertStage,
        ),
        (
            "SetFrontProcess",
            PpcSystemCompatibilityOperation::SetFrontProcess,
        ),
        (
            "SetSysDirection",
            PpcSystemCompatibilityOperation::SetSysDirection,
        ),
        (
            "StyledLineBreak",
            PpcSystemCompatibilityOperation::StyledLineBreak,
        ),
        ("SystemEdit", PpcSystemCompatibilityOperation::SystemEdit),
        ("TruncText", PpcSystemCompatibilityOperation::TruncText),
        ("UpperString", PpcSystemCompatibilityOperation::UpperString),
    ] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::SystemCompatibility(operation),
        );
    }
}

#[test]
fn iu_equal_string_uses_primary_mac_roman_ordering() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"IUEqualString")).unwrap();
    let left = PPC_DATA_BASE + 0x1000;
    let right = PPC_DATA_BASE + 0x1040;
    loaded.memory.add_region(left, vec![0; 64]);
    loaded.memory.add_region(right, vec![0; 64]);
    write_ppc_pstring(&mut loaded.memory, left, b"Rose");
    write_ppc_pstring(&mut loaded.memory, right, b"ros\x8e");
    loaded.cpu.gpr[3] = left;
    loaded.cpu.gpr[4] = right;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IuEqualString,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    write_ppc_pstring(&mut loaded.memory, right, b"Rope");
    loaded.cpu.gpr[3] = left;
    loaded.cpu.gpr[4] = right;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IuEqualString,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);
}

#[test]
fn iu_comp_string_uses_primary_mac_roman_ordering() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"IUCompString")).unwrap();
    let left = PPC_DATA_BASE + 0x1000;
    let right = PPC_DATA_BASE + 0x1040;
    loaded.memory.add_region(left, vec![0; 64]);
    loaded.memory.add_region(right, vec![0; 64]);
    write_ppc_pstring(&mut loaded.memory, left, b"Rose");
    write_ppc_pstring(&mut loaded.memory, right, b"ros\x8e");
    loaded.cpu.gpr[3] = left;
    loaded.cpu.gpr[4] = right;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IuCompString,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, 0);

    write_ppc_pstring(&mut loaded.memory, right, b"Rope");
    loaded.cpu.gpr[3] = left;
    loaded.cpu.gpr[4] = right;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IuCompString,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, 1);

    write_ppc_pstring(&mut loaded.memory, right, b"Row");
    loaded.cpu.gpr[3] = left;
    loaded.cpu.gpr[4] = right;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IuCompString,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, -1);
}

#[test]
fn upper_string_respects_diac_sensitivity_and_mac_roman_casing() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"UpperString")).unwrap();
    let str_addr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(str_addr, vec![0; 64]);

    // Test diacSens = false (gpr[4] = 0): strips marks -> "CAFE"
    write_ppc_pstring(&mut loaded.memory, str_addr, b"caf\x8e");
    loaded.cpu.gpr[3] = str_addr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::UpperString,
        ),
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, str_addr),
        Some(b"CAFE".to_vec())
    );

    // Test diacSens = true (gpr[4] = 1): preserves marks -> "CAF\x83" ('É')
    write_ppc_pstring(&mut loaded.memory, str_addr, b"caf\x8e");
    loaded.cpu.gpr[3] = str_addr;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::UpperString,
        ),
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, str_addr),
        Some(b"CAF\x83".to_vec())
    );
}

#[test]
fn ppc_nminstall_and_nmremove_validate_record() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NMInstall")).unwrap();
    let nm_rec = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(nm_rec, vec![0; 64]);

    // Invalid qType returns nmTypErr (-299)
    loaded.memory.write_u16_be(nm_rec + 4, 7).unwrap();
    loaded.cpu.gpr[3] = nm_rec;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::NmInstall),
    );
    assert_eq!(loaded.cpu.gpr[3] as i32 as i16, -299);

    // Valid qType (8) returns noErr (0) and clears qLink
    loaded.memory.write_u16_be(nm_rec + 4, 8).unwrap();
    loaded.memory.write_u32_be(nm_rec, 0x1234_5678).unwrap();
    loaded.cpu.gpr[3] = nm_rec;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::NmInstall),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u32_be(nm_rec).unwrap(), 0);

    // NMRemove with valid record returns noErr (0)
    loaded.cpu.gpr[3] = nm_rec;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::NmRemove),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // NMRemove with null pointer returns nmTypErr (-299)
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::NmRemove),
    );
    assert_eq!(loaded.cpu.gpr[3] as i32 as i16, -299);
}

#[test]
fn ppc_disk_init_operations_return_expected_results() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"DIBadMount")).unwrap();

    // DIBadMount returns 0
    loaded.cpu.gpr[3] = 0x0010_0020;
    loaded.cpu.gpr[4] = 0x1234_5678;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::DiBadMount),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // DIFormat returns noErr (0)
    loaded.cpu.gpr[3] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::DiFormat),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // DIVerify returns noErr (0)
    loaded.cpu.gpr[3] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::DiVerify),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // DIZero returns noErr (0)
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::DiZero),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // DILoad and DIUnload preserve registers
    loaded.cpu.gpr[3] = 0xDEAD_BEEF;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::DiLoad),
    );
    assert_eq!(loaded.cpu.gpr[3], 0xDEAD_BEEF);

    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::DiUnload),
    );
    assert_eq!(loaded.cpu.gpr[3], 0xDEAD_BEEF);
}

#[test]
fn ppc_date_string_imports_use_abi_handle_and_preserve_registers_and_output_bounds() {
    let pef = synthetic_pef_with_import(b"IUDatePString");
    let mut loaded = load_pef_application(&pef).unwrap();
    let region = PPC_DATA_BASE + 0x3200;
    let result = region + 4;
    let handle = region + 0x200;
    let resource_ptr = region + 0x220;
    loaded.memory.add_region(region, vec![0xA5; 0x300]);
    let mut resource = TrapDispatcher::system_intl_default_body(0).unwrap();
    resource[7] = 1;
    resource[8] = 0xE0;
    resource[9] = b'.';
    loaded.memory.write_u32_be(handle, resource_ptr).unwrap();
    for (offset, byte) in resource.iter().copied().enumerate() {
        loaded
            .memory
            .write_u8(resource_ptr + offset as u32, byte)
            .unwrap();
    }
    let timestamp =
        crate::time_manager::evaluate_date_to_seconds(&crate::time_manager::DateTimeRecord {
            year: 2024,
            month: 2,
            day: 9,
            ..Default::default()
        });
    for symbol in ["IUDatePString", "DateString", "IUDateString"] {
        loaded.cpu.gpr[3] = timestamp;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = result;
        loaded.cpu.gpr[6] = handle;
        let before = loaded.cpu.gpr;
        run_test_import(
            &mut loaded,
            dispatcher_target_for_import("InterfaceLib", symbol),
        );
        let expected = if symbol == "IUDateString" {
            b"2/9/24".as_slice()
        } else {
            b"09.02.2024".as_slice()
        };
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, result).unwrap(),
            expected
        );
        assert_eq!(loaded.cpu.gpr[3..7], before[3..7]);
        assert_eq!(loaded.memory.read_u8(result - 1), Some(0xA5));
        assert_eq!(loaded.memory.read_u8(result + 11), Some(0xA5));
    }
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = result;
    loaded.cpu.gpr[6] = 0;
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "IUDatePString"),
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, result).unwrap(),
        b"Friday, January 1, 1904"
    );

    // A short output buffer must not receive a partially written Pascal string.
    let small_result = PPC_DATA_BASE + 0x4000;
    loaded.memory.add_region(small_result, vec![0x5A; 2]);
    loaded.cpu.gpr[5] = small_result;
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "IUDatePString"),
    );
    assert_eq!(loaded.memory.read_u8(small_result), Some(0x5A));
    assert_eq!(loaded.memory.read_u8(small_result + 1), Some(0x5A));
}

#[test]
fn ppc_time_string_imports_use_abi_handle_and_preserve_registers_and_output_bounds() {
    let pef = synthetic_pef_with_import(b"IUTimePString");
    let mut loaded = load_pef_application(&pef).unwrap();
    let region = PPC_DATA_BASE + 0x3200;
    let result = region + 4;
    let handle = region + 0x200;
    let resource_ptr = region + 0x220;
    loaded.memory.add_region(region, vec![0xA5; 0x300]);
    let mut resource = TrapDispatcher::system_intl_default_body(0).unwrap();
    resource[10] = 0; // 24-hour cycle
    resource[11] = 0x60; // min and sec leading zeros
    resource[20] = b':';
    loaded.memory.write_u32_be(handle, resource_ptr).unwrap();
    for (offset, byte) in resource.iter().copied().enumerate() {
        loaded
            .memory
            .write_u8(resource_ptr + offset as u32, byte)
            .unwrap();
    }
    let timestamp =
        crate::time_manager::evaluate_date_to_seconds(&crate::time_manager::DateTimeRecord {
            year: 2024,
            month: 2,
            day: 9,
            hour: 13,
            minute: 5,
            second: 9,
            ..Default::default()
        });

    for symbol in ["IUTimePString", "TimeString", "IUTimeString"] {
        loaded.cpu.gpr[3] = timestamp;
        loaded.cpu.gpr[4] = 1; // wantSeconds = true
        loaded.cpu.gpr[5] = result;
        loaded.cpu.gpr[6] = handle;
        let before = loaded.cpu.gpr;
        run_test_import(
            &mut loaded,
            dispatcher_target_for_import("InterfaceLib", symbol),
        );
        let expected = if symbol == "IUTimeString" {
            b"1:05:09 PM".as_slice() // default U.S. 12-hour
        } else {
            b"13:05:09".as_slice() // custom 24-hour resource
        };
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, result).unwrap(),
            expected
        );
        assert_eq!(loaded.cpu.gpr[3..7], before[3..7]);
        assert_eq!(loaded.memory.read_u8(result - 1), Some(0xA5));
        assert_eq!(loaded.memory.read_u8(result + 12), Some(0xA5));
    }

    // Without seconds
    loaded.cpu.gpr[3] = timestamp;
    loaded.cpu.gpr[4] = 0; // wantSeconds = false
    loaded.cpu.gpr[5] = result;
    loaded.cpu.gpr[6] = 0;
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "IUTimeString"),
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, result).unwrap(),
        b"1:05 PM"
    );

    // Short buffer protection
    let small_result = PPC_DATA_BASE + 0x4000;
    loaded.memory.add_region(small_result, vec![0x5A; 2]);
    loaded.cpu.gpr[5] = small_result;
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "IUTimePString"),
    );
    assert_eq!(loaded.memory.read_u8(small_result), Some(0x5A));
    assert_eq!(loaded.memory.read_u8(small_result + 1), Some(0x5A));
}

#[test]
fn ppc_long_date_and_time_string_imports_format_and_preserve_registers() {
    let pef = synthetic_pef_with_import(b"LongDateString");
    let mut loaded = load_pef_application(&pef).unwrap();
    let region = PPC_DATA_BASE + 0x3200;
    let long_date_time = region;
    let result = region + 0x20;
    let handle = region + 0x200;
    let resource_ptr = region + 0x220;
    loaded.memory.add_region(region, vec![0xA5; 0x300]);

    let mut resource = TrapDispatcher::system_intl_default_body(0).unwrap();
    resource[7] = 1;
    resource[8] = 0xE0;
    resource[9] = b'.';
    resource[10] = 0; // 24-hour cycle
    resource[11] = 0x60; // min and sec leading zeros
    resource[20] = b':';
    loaded.memory.write_u32_be(handle, resource_ptr).unwrap();
    for (offset, byte) in resource.iter().copied().enumerate() {
        loaded
            .memory
            .write_u8(resource_ptr + offset as u32, byte)
            .unwrap();
    }

    let timestamp =
        crate::time_manager::evaluate_date_to_seconds(&crate::time_manager::DateTimeRecord {
            year: 2024,
            month: 2,
            day: 9,
            hour: 13,
            minute: 5,
            second: 9,
            ..Default::default()
        });
    loaded.memory.write_u32_be(long_date_time, 0).unwrap();
    loaded
        .memory
        .write_u32_be(long_date_time + 4, timestamp)
        .unwrap();

    for symbol in ["LongDateString", "IULDateString"] {
        loaded.cpu.gpr[3] = long_date_time;
        loaded.cpu.gpr[4] = 0; // short form
        loaded.cpu.gpr[5] = result;
        loaded.cpu.gpr[6] = handle;
        let before = loaded.cpu.gpr;
        run_test_import(
            &mut loaded,
            dispatcher_target_for_import("InterfaceLib", symbol),
        );
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, result).unwrap(),
            b"09.02.2024"
        );
        assert_eq!(loaded.cpu.gpr[3..7], before[3..7]);
    }

    for symbol in ["LongTimeString", "IULTimeString"] {
        loaded.cpu.gpr[3] = long_date_time;
        loaded.cpu.gpr[4] = 1; // wantSeconds = true
        loaded.cpu.gpr[5] = result;
        loaded.cpu.gpr[6] = handle;
        let before = loaded.cpu.gpr;
        run_test_import(
            &mut loaded,
            dispatcher_target_for_import("InterfaceLib", symbol),
        );
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, result).unwrap(),
            b"13:05:09"
        );
        assert_eq!(loaded.cpu.gpr[3..7], before[3..7]);
    }

    // SetIntlResource compatibility call preserves registers
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = handle;
    let before = loaded.cpu.gpr;
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "SetIntlResource"),
    );
    assert_eq!(loaded.cpu.gpr, before);
}

#[test]
fn ppc_trunc_text_truncates_and_updates_length() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TruncText")).unwrap();
    let text = PPC_DATA_BASE + 0x1000;
    let length_ptr = PPC_DATA_BASE + 0x1020;
    loaded.memory.add_region(text, vec![0; 64]);
    loaded.memory.add_region(length_ptr, vec![0; 4]);

    loaded.memory.write_bytes(text, b"Hello World").unwrap();
    loaded.memory.write_u16_be(length_ptr, 11).unwrap();

    loaded.cpu.gpr[3] = 36;
    loaded.cpu.gpr[4] = text;
    loaded.cpu.gpr[5] = length_ptr;
    loaded.cpu.gpr[6] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::TruncText),
    );
    assert_eq!(loaded.cpu.gpr[3] as i32 as i16, 1);
    assert_eq!(loaded.memory.read_u16_be(length_ptr), Some(6));
    let mut truncated = vec![0u8; 6];
    for i in 0..6 {
        truncated[i] = loaded.memory.read_u8(text + i as u32).unwrap();
    }
    assert_eq!(truncated, [b'H', b'e', b'l', b'l', b'o', 0xC9]);
}

fn run_ppc_styled_line_break(
    font: i16,
    size: i16,
    face: u8,
    input: &[u8],
    available: i32,
) -> (u32, u32, u32) {
    run_ppc_styled_line_break_with_space_extra(font, size, face, input, available, 0)
}

fn run_ppc_styled_line_break_with_space_extra(
    font: i16,
    size: i16,
    face: u8,
    input: &[u8],
    available: i32,
    space_extra: u32,
) -> (u32, u32, u32) {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"StyledLineBreak")).unwrap();
    loaded
        .memory
        .write_u32_be(
            PPC_MAIN_GWORLD + PPC_CGRAF_PORT_SP_EXTRA_OFFSET,
            space_extra,
        )
        .unwrap();
    let text = PPC_DATA_BASE + 0x1000;
    let width_ptr = PPC_DATA_BASE + 0x1040;
    let offset_ptr = PPC_DATA_BASE + 0x1050;
    loaded.memory.add_region(text, vec![0; 64]);
    loaded.memory.add_region(width_ptr, vec![0; 16]);
    loaded.memory.add_region(offset_ptr, vec![0; 16]);
    loaded
        .memory
        .write_u16_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_TX_FONT_OFFSET, font as u16)
        .unwrap();
    loaded
        .memory
        .write_u8(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_TX_FACE_OFFSET, face)
        .unwrap();
    loaded.quickdraw_text_size = size;

    loaded.memory.write_bytes(text, input).unwrap();
    loaded.memory.write_u32_be(width_ptr, (available as u32) << 16).unwrap();
    loaded.memory.write_u32_be(offset_ptr, 0xFFFF_FFFF).unwrap();

    loaded.cpu.gpr[3] = text;
    loaded.cpu.gpr[4] = input.len() as u32;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = input.len() as u32;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = width_ptr;
    loaded.cpu.gpr[9] = offset_ptr;

    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::StyledLineBreak,
        ),
    );

    (
        loaded.cpu.gpr[3],
        loaded.memory.read_u32_be(offset_ptr).unwrap(),
        loaded.memory.read_u32_be(width_ptr).unwrap() >> 16,
    )
}

#[test]
fn ppc_styled_line_break_breaks_at_word_boundary() {
    let font = crate::quickdraw::fonts::FONT_GENEVA;
    let input = b"HELLO WORLD";
    let available = i32::from(ppc_text_width_bytes(font, 12, 0, b"HELLO WOR"));
    let used = i32::from(ppc_text_width_bytes(font, 12, 0, b"HELLO "));

    let (code, offset, remaining) = run_ppc_styled_line_break(font, 12, 0, input, available);

    assert_eq!(code, 0); // smBreakWord
    assert_eq!(offset, 6);
    assert_eq!(remaining, (available - used) as u32);
}

#[test]
fn ppc_styled_line_break_overflow_when_entire_run_fits() {
    let font = crate::quickdraw::fonts::FONT_GENEVA;
    let input = b"HELLO";
    let available = i32::from(ppc_text_width_bytes(font, 12, 0, input)) + 10;

    let (code, offset, remaining) = run_ppc_styled_line_break(font, 12, 0, input, available);

    assert_eq!(code, 2); // smBreakOverflow
    assert_eq!(offset, 5);
    assert_eq!(remaining, 10);
}

#[test]
fn ppc_styled_line_break_accumulates_fractional_space_extra() {
    // Two spaces of 2.5 extra pixels add five to the run, as when drawn.
    let font = crate::quickdraw::fonts::FONT_GENEVA;
    let input = b"A B C";
    let drawn = i32::from(ppc_text_width_bytes(font, 12, 0, input)) + 5;
    let line_break = |available| {
        run_ppc_styled_line_break_with_space_extra(font, 12, 0, input, available, 0x0002_8000)
    };

    assert_eq!(line_break(drawn), (2, 5, 0)); // smBreakOverflow
    assert_eq!(line_break(drawn - 1).0, 0); // smBreakWord
}

// Damage Incorporated's PPC briefings wrap Courier 12 runs, some bold, with
// StyledLineBreak; a fixed 6-pixel advance let every line run past the page.
#[test]
fn ppc_styled_line_break_measures_with_port_font_size_and_face() {
    let font = crate::quickdraw::fonts::FONT_COURIER;
    let input = b"OPERATION:  White Night";
    let plain = i32::from(ppc_text_width_bytes(font, 12, 0, input));
    let bold_style = 0x01; // bold
    assert!(plain > 6 * input.len() as i32);
    assert!(i32::from(ppc_text_width_bytes(font, 12, bold_style, input)) > plain);

    let (code, offset, remaining) = run_ppc_styled_line_break(font, 12, 0, input, plain);
    assert_eq!((code, offset, remaining), (2, input.len() as u32, 0));

    let (code, offset, remaining) =
        run_ppc_styled_line_break(font, 12, bold_style, input, plain);
    let used = i32::from(ppc_text_width_bytes(font, 12, bold_style, b"OPERATION:  White "));
    assert_eq!(code, 0); // smBreakWord
    assert_eq!(offset, 18);
    assert_eq!(remaining, (plain - used) as u32);
}

// Damage Incorporated briefings end each field with a CR and expect each
// field on its own line; breaking only at spaces ran fields together.
#[test]
fn ppc_styled_line_break_breaks_after_carriage_return() {
    let font = crate::quickdraw::fonts::FONT_COURIER;
    let input = b"White Paladins\rFIRST ENCOUNTERED:  1991";
    let available = i32::from(ppc_text_width_bytes(font, 12, 0, input)) + 20;
    let used = i32::from(ppc_text_width_bytes(font, 12, 0, b"White Paladins"));

    let (code, offset, remaining) = run_ppc_styled_line_break(font, 12, 0, input, available);

    assert_eq!(code, 0); // smBreakWord
    assert_eq!(offset, 15);
    assert_eq!(remaining, (available - used) as u32);
}

#[test]
fn ppc_replace_text_compatibility_replaces_and_grows_handle() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"ReplaceText")).unwrap();
    let base_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        b"A^0B^0",
    );
    let sub_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        b"LONG",
    );
    let key_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(key_ptr, vec![0; 16]);
    assert!(ppc_write_pstring_bytes(&mut loaded.memory, key_ptr, b"^0"));

    loaded.cpu.gpr[3] = base_handle;
    loaded.cpu.gpr[4] = sub_handle;
    loaded.cpu.gpr[5] = key_ptr;

    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::ReplaceText,
        ),
    );

    assert_eq!(loaded.cpu.gpr[3], 2);
    let handles = loaded.handles();
    let bytes = ppc_handle_bytes(&mut loaded.memory, &handles, base_handle).unwrap();
    assert_eq!(bytes, b"ALONGBLONG");
}

#[test]
fn ppc_font2script_compatibility_maps_script_ranges() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"Font2Script")).unwrap();
    loaded.cpu.gpr[3] = 0x4000; // Japanese
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::Font2Script,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);

    loaded.cpu.gpr[3] = 0; // Roman
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::Font2Script,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn ppc_chartype_compatibility_identifies_ascii_and_european_bytes() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CharType")).unwrap();
    let text_ptr = PPC_DATA_BASE + 0x100;
    loaded.memory.add_region(text_ptr, vec![b'A', 0x8E]);

    // Offset 0: 'A' -> smCharAscii (0)
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::CharType),
    );
    assert_eq!(loaded.cpu.gpr[3] as i32 as i16, 0);

    // Offset 1: 0x8E -> smCharEuro << 8 (0x0700)
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::CharType),
    );
    assert_eq!(loaded.cpu.gpr[3] as i32 as i16, 0x0700);
}

#[test]
fn ppc_hilitetext_compatibility_writes_offset_table() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"HiliteText")).unwrap();
    let offsets_ptr = PPC_DATA_BASE + 0x200;
    loaded.memory.add_region(offsets_ptr, vec![0xFF; 12]);

    loaded.cpu.gpr[3] = 0; // textPtr (not dereferenced for length clamping)
    loaded.cpu.gpr[4] = 20; // textLength
    loaded.cpu.gpr[5] = 15; // firstOffset
    loaded.cpu.gpr[6] = 5; // secondOffset
    loaded.cpu.gpr[7] = offsets_ptr;

    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::HiliteText),
    );

    assert_eq!(loaded.memory.read_u16_be(offsets_ptr), Some(5));
    assert_eq!(loaded.memory.read_u16_be(offsets_ptr + 2), Some(15));
    assert_eq!(loaded.memory.read_u16_be(offsets_ptr + 4), Some(0));
    assert_eq!(loaded.memory.read_u16_be(offsets_ptr + 6), Some(0));
    assert_eq!(loaded.memory.read_u16_be(offsets_ptr + 8), Some(0));
    assert_eq!(loaded.memory.read_u16_be(offsets_ptr + 10), Some(0));
}

#[test]
fn ppc_findword_compatibility_finds_word_boundaries() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"FindWord")).unwrap();
    let text_ptr = PPC_DATA_BASE + 0x300;
    let offsets_ptr = PPC_DATA_BASE + 0x400;
    let text = b"Alpha  Beta!";
    loaded.memory.add_region(text_ptr, text.to_vec());
    loaded.memory.add_region(offsets_ptr, vec![0xFF; 12]);

    // Query offset in "Alpha"
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = text.len() as u32;
    loaded.cpu.gpr[5] = 2; // offset in "Alpha"
    loaded.cpu.gpr[6] = 0; // leadingEdge
    loaded.cpu.gpr[7] = 0; // breaksPtr
    loaded.cpu.gpr[8] = offsets_ptr;

    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::FindWord),
    );

    assert_eq!(loaded.memory.read_u16_be(offsets_ptr), Some(0));
    assert_eq!(loaded.memory.read_u16_be(offsets_ptr + 2), Some(5));

    // Query offset in whitespace "  "
    loaded.cpu.gpr[5] = 6;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::FindWord),
    );

    assert_eq!(loaded.memory.read_u16_be(offsets_ptr), Some(5));
    assert_eq!(loaded.memory.read_u16_be(offsets_ptr + 2), Some(7));
}

#[test]
fn ppc_get_and_set_sys_direction_compatibility() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetSysDirection")).unwrap();
    // Default system direction is 0 (left-to-right)
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::GetSysDirection,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i32 as i16, 0);

    // SetSysDirection to -1 (0xFFFF, right-to-left)
    loaded.cpu.gpr[3] = 0xFFFF;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::SetSysDirection,
        ),
    );

    // Verify low-memory global and GetSysDirection readback
    assert_eq!(
        loaded.memory.read_u16_be(crate::text_utils::SYS_DIRECTION),
        Some(0xFFFF)
    );
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::GetSysDirection,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i32 as i16, -1);
}

#[test]
fn ppc_script_manager_and_script_variable_compatibility() {
    let mut loaded =
        load_pef_application(&synthetic_pef_with_import(b"GetScriptManagerVariable")).unwrap();

    // Query smVersion (0)
    loaded.cpu.gpr[3] = crate::text_utils::SM_VERSION as u32;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::GetScriptManagerVariable,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0x0710);

    // Query smEnabled (2)
    loaded.cpu.gpr[3] = crate::text_utils::SM_ENABLED as u32;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::GetScriptManagerVariable,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);

    // Query smKCHRCache (38): triggers heap allocation of standard KCHR
    loaded.cpu.gpr[3] = crate::text_utils::SM_KCHR_CACHE as u32;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::GetScriptManagerVariable,
        ),
    );
    assert_ne!(loaded.cpu.gpr[3], 0);

    // Query GetScriptVariable: Roman script enabled flag
    loaded.cpu.gpr[3] = crate::text_utils::SM_ROMAN as u32;
    loaded.cpu.gpr[4] = crate::text_utils::SM_SCRIPT_ENABLED as u32;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::GetScriptVariable,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);

    // Query GetScript: Japanese script enabled flag -> 0
    loaded.cpu.gpr[3] = crate::text_utils::SM_JAPANESE as u32;
    loaded.cpu.gpr[4] = crate::text_utils::SM_SCRIPT_ENABLED as u32;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::GetScript),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn ppc_parse_table_and_portion_text_compatibility() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"ParseTable")).unwrap();
    let table_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(table_ptr, vec![0xFF; 256]);

    // ParseTable (Roman): fills table with 0, returns 1 (true)
    loaded.cpu.gpr[3] = table_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::ParseTable),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert!((0..256).all(|i| loaded.memory.read_u8(table_ptr + i).unwrap() == 0));

    // PortionText: "Hello world from PPC" (3 spaces) -> 3.0 Fixed ($00030000)
    let text_ptr = PPC_DATA_BASE + 0x2000;
    loaded
        .memory
        .add_region(text_ptr, b"Hello world from PPC".to_vec());
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = 20;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::PortionText,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0x0003_0000);
}

#[test]
fn ppc_find_script_run_and_find_word_breaks_compatibility() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"FindScriptRun")).unwrap();
    let status_ptr = PPC_DATA_BASE + 0x2F00;
    let text_ptr = PPC_DATA_BASE + 0x3000;
    let run_len_ptr = PPC_DATA_BASE + 0x3100;
    loaded.memory.add_region(status_ptr, vec![0xFF; 2]);
    loaded
        .memory
        .add_region(text_ptr, b"Sample Text Run".to_vec());
    loaded.memory.add_region(run_len_ptr, vec![0; 4]);

    // FindScriptRun: writes ScriptRunStatus { script: 0 (smRoman), runVariant: 0 } and run length
    loaded.cpu.gpr[3] = status_ptr;
    loaded.cpu.gpr[4] = text_ptr;
    loaded.cpu.gpr[5] = 15;
    loaded.cpu.gpr[6] = run_len_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::FindScriptRun,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], status_ptr);
    assert_eq!(loaded.memory.read_u16_be(status_ptr), Some(0));
    assert_eq!(loaded.memory.read_u32_be(run_len_ptr), Some(15));

    // FindWordBreaks: "Alpha   Beta" offset 6 in spaces -> [5, 8]
    let offsets_ptr = PPC_DATA_BASE + 0x3200;
    loaded.memory.add_region(offsets_ptr, vec![0xFF; 12]);
    let text2_ptr = PPC_DATA_BASE + 0x3300;
    loaded
        .memory
        .add_region(text2_ptr, b"Alpha   Beta".to_vec());

    loaded.cpu.gpr[3] = text2_ptr;
    loaded.cpu.gpr[4] = 12; // textLength
    loaded.cpu.gpr[5] = 6; // offset in "   "
    loaded.cpu.gpr[6] = 0; // leadingEdge
    loaded.cpu.gpr[7] = 0; // breaks
    loaded.cpu.gpr[8] = offsets_ptr;
    loaded.cpu.gpr[9] = 0; // script

    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::FindWordBreaks,
        ),
    );
    assert_eq!(loaded.memory.read_u16_be(offsets_ptr), Some(5));
    assert_eq!(loaded.memory.read_u16_be(offsets_ptr + 2), Some(8));
}

#[test]
fn ppc_find_script_run_writes_script_run_status_struct() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"FindScriptRun")).unwrap();
    let status_ptr = PPC_DATA_BASE + 0x3400;
    let text_ptr = PPC_DATA_BASE + 0x3500;
    let len_used_ptr = PPC_DATA_BASE + 0x3600;
    loaded
        .memory
        .add_region(status_ptr, vec![0xA5, 0x5A, 0xDE, 0xAD]);
    loaded
        .memory
        .add_region(text_ptr, b"Hello World".to_vec());
    loaded.memory.add_region(len_used_ptr, vec![0x5A; 4]);

    // CFM PowerPC structure-return ABI passes a hidden ScriptRunStatus* in r3,
    // shifting textPtr, textLen, and lenUsed into r4..=r6.
    loaded.cpu.gpr[3] = status_ptr;
    loaded.cpu.gpr[4] = text_ptr;
    loaded.cpu.gpr[5] = 11;
    loaded.cpu.gpr[6] = len_used_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::FindScriptRun,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], status_ptr);
    assert_eq!(loaded.memory.read_u8(status_ptr), Some(0));
    assert_eq!(loaded.memory.read_u8(status_ptr + 1), Some(0));
    assert_eq!(loaded.memory.read_u16_be(status_ptr + 2), Some(0xDEAD));
    assert_eq!(loaded.memory.read_u32_be(len_used_ptr), Some(11));

    // Negative textLen clamps to 0 while still writing ScriptRunStatus and lenUsed.
    loaded.memory.write_bytes(status_ptr, &[0xA5, 0x5A]).unwrap();
    loaded.memory.write_u32_be(len_used_ptr, 0x5A5A_5A5A).unwrap();
    loaded.cpu.gpr[3] = status_ptr;
    loaded.cpu.gpr[4] = text_ptr;
    loaded.cpu.gpr[5] = (-5i32) as u32;
    loaded.cpu.gpr[6] = len_used_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::FindScriptRun,
        ),
    );
    assert_eq!(loaded.memory.read_u16_be(status_ptr), Some(0));
    assert_eq!(loaded.memory.read_u32_be(len_used_ptr), Some(0));
}

#[test]
fn ppc_get_format_order_char2pixel_and_pixel2char_compatibility() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetFormatOrder")).unwrap();
    let ordering_ptr = PPC_DATA_BASE + 0x4000;
    loaded.memory.add_region(ordering_ptr, vec![0xFF; 8]);

    // GetFormatOrder: firstFormat = 0, lastFormat = 3, lineRight = false -> [0, 1, 2, 3]
    loaded.cpu.gpr[3] = ordering_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 3;
    loaded.cpu.gpr[6] = 0; // lineRight = false
    loaded.cpu.gpr[7] = 0; // rlDirProc
    loaded.cpu.gpr[8] = 0; // dirParam
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::GetFormatOrder,
        ),
    );
    assert_eq!(loaded.memory.read_u16_be(ordering_ptr), Some(0));
    assert_eq!(loaded.memory.read_u16_be(ordering_ptr + 2), Some(1));
    assert_eq!(loaded.memory.read_u16_be(ordering_ptr + 4), Some(2));
    assert_eq!(loaded.memory.read_u16_be(ordering_ptr + 6), Some(3));

    // Char2Pixel: "Sample Text", offset 6 -> 36 px
    let text_ptr = PPC_DATA_BASE + 0x4100;
    loaded.memory.add_region(text_ptr, b"Sample Text".to_vec());
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = 11;
    loaded.cpu.gpr[5] = 0; // slop
    loaded.cpu.gpr[6] = 6; // offset
    loaded.cpu.gpr[7] = 0; // direction
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::Char2Pixel),
    );
    assert_eq!(loaded.cpu.gpr[3], 36);

    // Pixel2Char: pixelWidth 38 -> offset 6, leadingEdge = 1 (true)
    let leading_edge_ptr = PPC_DATA_BASE + 0x4200;
    loaded.memory.add_region(leading_edge_ptr, vec![0; 4]);
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = 11;
    loaded.cpu.gpr[5] = 0; // slop
    loaded.cpu.gpr[6] = 38; // pixelWidth
    loaded.cpu.gpr[7] = leading_edge_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::Pixel2Char),
    );
    assert_eq!(loaded.cpu.gpr[3], 6);
    assert_eq!(loaded.memory.read_u8(leading_edge_ptr), Some(1));
}

#[test]
fn ppc_measure_just_and_transliterate_compatibility() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"MeasureJust")).unwrap();
    let text_ptr = PPC_DATA_BASE + 0x5000;
    let char_locs_ptr = PPC_DATA_BASE + 0x5100;
    loaded.memory.add_region(text_ptr, b"ABC".to_vec());
    loaded.memory.add_region(char_locs_ptr, vec![0; 8]); // 4 words

    // MeasureJust: "ABC" -> [0, 6, 12, 18]
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = 3;
    loaded.cpu.gpr[5] = 0; // slop
    loaded.cpu.gpr[6] = char_locs_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::MeasureJust,
        ),
    );
    assert_eq!(loaded.memory.read_u16_be(char_locs_ptr), Some(0));
    assert_eq!(loaded.memory.read_u16_be(char_locs_ptr + 2), Some(6));
    assert_eq!(loaded.memory.read_u16_be(char_locs_ptr + 4), Some(12));
    assert_eq!(loaded.memory.read_u16_be(char_locs_ptr + 6), Some(18));

    // Transliterate: case conversion
    let src_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        b"Hello World",
    );
    let dst_handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &[0; 16],
    );

    loaded.cpu.gpr[3] = src_handle;
    loaded.cpu.gpr[4] = dst_handle;
    loaded.cpu.gpr[5] = 0x40FE; // SM_TRANS_CASE | SM_TRANS_LOWER
    loaded.cpu.gpr[6] = 0xFFFF_FFFF; // SM_MASK_ALL
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::Transliterate,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0); // noErr

    let handles = loaded.handles();
    let updated_dst = ppc_handle_bytes(&mut loaded.memory, &handles, dst_handle).unwrap();
    assert_eq!(updated_dst, b"hello world");
}

#[test]
fn ppc_compare_string_and_identical_string_compatibility() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CompareString")).unwrap();
    let a_ptr = PPC_DATA_BASE + 0x1000;
    let b_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(a_ptr, vec![0; 32]);
    loaded.memory.add_region(b_ptr, vec![0; 32]);
    ppc_write_pstring_bytes(&mut loaded.memory, a_ptr, b"apple");
    ppc_write_pstring_bytes(&mut loaded.memory, b_ptr, b"banana");

    loaded.cpu.gpr[3] = a_ptr;
    loaded.cpu.gpr[4] = b_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::CompareString,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i32 as i16, -1);

    // IdenticalString: "apple" vs "APPLE" are equal under primary order -> returns 0
    ppc_write_pstring_bytes(&mut loaded.memory, b_ptr, b"APPLE");
    loaded.cpu.gpr[3] = a_ptr;
    loaded.cpu.gpr[4] = b_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IdenticalString,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn ppc_compare_text_and_identical_text_compatibility() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CompareText")).unwrap();
    let a_ptr = PPC_DATA_BASE + 0x1000;
    let b_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(a_ptr, b"Hello World".to_vec());
    loaded.memory.add_region(b_ptr, b"hello world".to_vec());

    // CompareText: 'H' < 'h' in ASCII -> -1
    loaded.cpu.gpr[3] = a_ptr;
    loaded.cpu.gpr[4] = b_ptr;
    loaded.cpu.gpr[5] = 11;
    loaded.cpu.gpr[6] = 11;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::CompareText,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i32 as i16, -1);

    // IdenticalText: case-insensitive equal -> 0
    loaded.cpu.gpr[3] = a_ptr;
    loaded.cpu.gpr[4] = b_ptr;
    loaded.cpu.gpr[5] = 11;
    loaded.cpu.gpr[6] = 11;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IdenticalText,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn ppc_script_order_lang_order_and_text_order_compatibility() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"ScriptOrder")).unwrap();

    // ScriptOrder
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IuScriptOrder,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3] as i32 as i16, -1);

    // LanguageOrder
    loaded.cpu.gpr[3] = 2;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IuLangOrder,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);

    // TextOrder
    let a_ptr = PPC_DATA_BASE + 0x1000;
    let b_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(a_ptr, b"Sample".to_vec());
    loaded.memory.add_region(b_ptr, b"Sample".to_vec());
    loaded.cpu.gpr[3] = a_ptr;
    loaded.cpu.gpr[4] = b_ptr;
    loaded.cpu.gpr[5] = 6;
    loaded.cpu.gpr[6] = 6;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IuTextOrder,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // IUMetric
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::IuMetric),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // IUClearCache
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IuClearCache,
        ),
    );
}

#[test]
fn ppc_string_order_pascal_lengths_six_argument_abi_and_signed_result() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"IUStringOrder")).unwrap();
    let a_ptr = PPC_DATA_BASE + 0x1000;
    let b_ptr = PPC_DATA_BASE + 0x1100;
    // Trailing bytes must not participate in a Pascal-string comparison.
    loaded.memory.add_region(a_ptr, vec![1, b'a', b'z', b'z']);
    loaded.memory.add_region(b_ptr, vec![2, b'a', b'a', b'z']);
    for (a_script, b_script, a_lang, b_lang, expected) in [
        (0, 0, 0, 0, -1i16),
        (1, 0, 0, 0, 1),
        (0, 1, 0, 0, -1),
        (0, 0, 2, 1, 1),
        (0, 0, 1, 2, -1),
        (-1, -1, -1, -1, -1),
    ] {
        loaded.cpu.gpr[3] = a_ptr;
        loaded.cpu.gpr[4] = b_ptr;
        loaded.cpu.gpr[5] = a_script as i16 as i32 as u32;
        loaded.cpu.gpr[6] = b_script as i16 as i32 as u32;
        loaded.cpu.gpr[7] = a_lang as i16 as i32 as u32;
        loaded.cpu.gpr[8] = b_lang as i16 as i32 as u32;
        // These are outside the six-argument interface and must be ignored.
        loaded.cpu.gpr[9] = 99;
        loaded.cpu.gpr[10] = 1;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::SystemCompatibility(
                PpcSystemCompatibilityOperation::IuStringOrder,
            ),
        );
        assert_eq!(loaded.cpu.gpr[3], expected as i32 as u32);
    }
    loaded.memory.write_bytes(b_ptr, &[1]).unwrap();
    loaded.cpu.gpr[3] = a_ptr;
    loaded.cpu.gpr[4] = b_ptr;
    loaded.cpu.gpr[5..=8].fill(0);
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::IuStringOrder,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn ppc_character_byte_type_character_type_and_keytrans_compatibility() {
    let mut loaded =
        load_pef_application(&synthetic_pef_with_import(b"CharacterByteType")).unwrap();
    let text_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(text_ptr, b"Hello World".to_vec());

    // CharacterByteType (smSingleByte = 0 for ASCII in Roman)
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::CharByte),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, 0);

    // CharacterType (smCharAscii = 0)
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = 1;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::CharType),
    );
    assert_eq!(loaded.cpu.gpr[3] as i16, 0);

    // FontToScript vs Font2Script
    loaded.cpu.gpr[3] = 0; // Chicago -> smRoman
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FontToScript);
    assert_eq!(loaded.cpu.gpr[3], 0);

    loaded.cpu.gpr[3] = 0; // Chicago -> smRoman
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::Font2Script,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);

    // KeyTrans via KeyTranslate compatibility
    let kchr_cache = PpcImportDispatcherTarget::SystemCompatibility(
        PpcSystemCompatibilityOperation::GetScriptManagerVariable,
    );
    loaded.cpu.gpr[3] = 38; // smKCHRCache
    run_test_import(&mut loaded, kchr_cache);
    let kchr = loaded.cpu.gpr[3];
    assert_ne!(kchr, 0);

    let state = PPC_DATA_BASE + 0x3200;
    loaded.memory.add_region(state, vec![0; 4]);
    loaded.cpu.gpr[3] = kchr;
    loaded.cpu.gpr[4] = 0x00AD; // keycode for 'n'
    loaded.cpu.gpr[5] = state;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::KeyTranslate,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], u32::from(b'n'));
}

#[test]
fn ppc_debugstr_glue_returns_like_debugstr() {
    for (symbol, c_string) in [("DebugStr", false), ("debugstr", true)] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::DebugStr { c_string },
            "{symbol}"
        );
    }
    let pef = synthetic_pef_with_import(b"debugstr");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 0x1234_5678;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DebugStr { c_string: true },
    );
    assert_eq!(loaded.cpu.gpr[3], 0x1234_5678);
}

#[test]
fn ppc_component_refcons_of_unregistered_components_read_zero() {
    let pef = synthetic_pef_with_import(b"GetComponentRefcon");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::GetComponentRefcon),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
    loaded.cpu.gpr[3] = 0x1234;
    loaded.cpu.gpr[4] = 200_000;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::SetComponentRefcon),
    );
    assert_eq!(loaded.cpu.gpr[3], 0x1234);
}

#[test]
fn ppc_launchapplication_queues_existing_targets_and_defers_until_yield() {
    for flags in [0u16, 0x4800, 0x4200] {
        let pef = synthetic_pef_with_import(b"LaunchApplication");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Register App".to_string(),
            creator: u32::from_be_bytes(*b"TEST"),
            file_type: u32::from_be_bytes(*b"APPL"),
            finder_flags: 0,
            resource_len: 4,
            raw_data: Some(b"fork".to_vec().into()),
            map_attrs: 0,
            dirty: false,
        });
        let mut size = vec![0, 0];
        size.extend_from_slice(&0x0010_0000u32.to_be_bytes());
        size.extend_from_slice(&0x0008_0000u32.to_be_bytes());
        loaded.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "Register App".to_string(),
            res_type: u32::from_be_bytes(*b"SIZE"),
            res_id: 0,
            name: Vec::new(),
            data: size.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        let pb = PPC_DATA_BASE + 0x3000;
        let spec = pb + 64;
        loaded.memory.add_region(pb, vec![0; 256]);
        loaded.memory.write_u16_be(pb + 6, 0x4c43).unwrap();
        loaded.memory.write_u32_be(pb + 8, 32).unwrap();
        loaded.memory.write_u16_be(pb + 14, flags).unwrap();
        loaded.memory.write_u32_be(pb + 16, spec).unwrap();
        loaded
            .memory
            .write_u32_be(spec + 2, PPC_ROOT_DIR_ID)
            .unwrap();
        loaded
            .memory
            .write_bytes(spec + 6, b"\x0cRegister App")
            .unwrap();
        loaded.cpu.gpr[3] = pb;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::SystemCompatibility(
                PpcSystemCompatibilityOperation::LaunchApplication,
            ),
        );
        assert_eq!(loaded.memory.read_u32_be(pb + 20), Some(0));
        assert_eq!(loaded.memory.read_u32_be(pb + 24), Some(2));
        assert_eq!(loaded.memory.read_u32_be(pb + 28), Some(0x0010_0000));
        assert_eq!(loaded.memory.read_u32_be(pb + 32), Some(0x0008_0000));
        let pending = loaded.toolbox_startup.pending_launch.as_ref().unwrap();
        assert_eq!(pending.path, "Register App");
        assert_eq!(pending.ready, flags == 0);
        if flags != 0 {
            assert_eq!(loaded.cpu.gpr[3], 0);
            run_test_import(
                &mut loaded,
                PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::WaitNextEvent),
            );
            assert_eq!(
                loaded
                    .toolbox_startup
                    .pending_launch
                    .as_ref()
                    .unwrap()
                    .ready,
                flags == 0x4800
            );
            if flags == 0x4200 {
                run_test_import(&mut loaded, PpcImportDispatcherTarget::ExitToShell);
                assert!(
                    loaded
                        .toolbox_startup
                        .pending_launch
                        .as_ref()
                        .unwrap()
                        .ready
                );
            }
        }
    }
}

#[test]
fn ppc_launchapplication_missing_target_clears_outputs_without_queuing() {
    let pef = synthetic_pef_with_import(b"LaunchApplication");
    let mut loaded = load_pef_application(&pef).unwrap();
    // A same-named application in another directory is not this FSSpec target.
    loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: "Other/Missing".to_string(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"APPL"),
        finder_flags: 0,
        resource_len: 4,
        raw_data: Some(b"fork".to_vec().into()),
        map_attrs: 0,
        dirty: false,
    });
    let pb = PPC_DATA_BASE + 0x3000;
    let spec = pb + 64;
    loaded.memory.add_region(pb, vec![0; 256]);
    loaded.memory.write_u16_be(pb + 6, 0x4c43).unwrap();
    loaded.memory.write_u32_be(pb + 8, 32).unwrap();
    loaded.memory.write_u16_be(pb + 14, 0x4800).unwrap();
    loaded.memory.write_u32_be(pb + 16, spec).unwrap();
    loaded
        .memory
        .write_u32_be(spec + 2, PPC_ROOT_DIR_ID)
        .unwrap();
    loaded.memory.write_bytes(spec + 6, b"\x07Missing").unwrap();
    for offset in [20, 24, 28, 32, 36] {
        loaded.memory.write_u32_be(pb + offset, 0xdeadbeef).unwrap();
    }
    loaded.cpu.gpr[3] = pb;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::LaunchApplication,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
    assert!(loaded.toolbox_startup.pending_launch.is_none());
    for offset in [20, 24, 28, 32, 36] {
        assert_eq!(loaded.memory.read_u32_be(pb + offset), Some(0));
    }
}

#[test]
fn ppc_launchapplication_rejects_invalid_parameter_blocks() {
    for (length, block_id, extended_length) in [
        (0, 0x4c43, 32),
        (16, 0x4c43, 32),
        (44, 0, 32),
        (44, 0x4c43, 0),
    ] {
        let pef = synthetic_pef_with_import(b"LaunchApplication");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = if length == 0 {
            0
        } else {
            PPC_DATA_BASE + 0x3000
        };
        if length != 0 {
            loaded.memory.add_region(pb, vec![0; length]);
            loaded.memory.write_u16_be(pb + 6, block_id).unwrap();
            loaded.memory.write_u32_be(pb + 8, extended_length).unwrap();
        }
        loaded.cpu.gpr[3] = pb;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::SystemCompatibility(
                PpcSystemCompatibilityOperation::LaunchApplication,
            ),
        );
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert!(loaded.toolbox_startup.pending_launch.is_none());
    }
}

#[test]
fn communications_toolbox_init_routines_return_no_err() {
    // Gridz checks the CTBUErr from InitCTBUtilities and reported a stale r3
    // ("Error Code: 15760. From: InitCTB:InitCTBUtilities.") on PowerPC.
    for operation in [
        PpcSystemCompatibilityOperation::InitCrm,
        PpcSystemCompatibilityOperation::InitCtbUtilities,
    ] {
        let pef = synthetic_pef_with_import(b"TestImport");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = 15760;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::SystemCompatibility(operation),
        );
        assert_eq!(loaded.cpu.gpr[3], 0, "{operation:?}");
    }
}

#[test]
fn interface_lib_iuldatestring_writes_a_terminated_pre_epoch_date() {
    let pef = synthetic_pef_with_import(b"iuldatestring");
    let mut app = load_pef_application(&pef).unwrap();
    let target = dispatcher_target_for_import("InterfaceLib", "iuldatestring");
    assert_ne!(target, PpcImportDispatcherTarget::Unsupported);
    let input = PPC_DATA_BASE + 0x4100;
    let output = input + 16;
    app.memory
        .add_region(input, (-1_i64).to_be_bytes().to_vec());
    app.memory.add_region(output, vec![0xaa; 11]);
    app.cpu.gpr[3] = input;
    app.cpu.gpr[4] = 0;
    app.cpu.gpr[5] = output + 1;
    app.cpu.gpr[6] = 0;
    run_test_import(&mut app, target);
    for (offset, byte) in b"\xaa12/31/03\0\xaa".iter().enumerate() {
        assert_eq!(app.memory.read_u8(output + offset as u32), Some(*byte));
    }
}

#[test]
fn international_c_strings_terminate_inside_destination() {
    for (name, expected) in [
        ("iudatestring", &b"1/2/04\0"[..]),
        ("iudatepstring", &b"1/2/04\0"[..]),
        ("iutimestring", &b"3:17:12 AM\0"[..]),
        ("iutimepstring", &b"3:17:12 AM\0"[..]),
    ] {
        let pef = synthetic_pef_with_import(name.as_bytes());
        let mut app = load_pef_application(&pef).unwrap();
        let target = dispatcher_target_for_import("InterfaceLib", name);
        assert_ne!(target, PpcImportDispatcherTarget::Unsupported, "{name}");
        let base = PPC_DATA_BASE + 0x3900;
        app.memory.add_region(base, vec![0xcc; 258]);
        app.cpu.gpr[3] = 86_400 + 3 * 3600 + 17 * 60 + 12;
        app.cpu.gpr[4] = u32::from(name.starts_with("iutime"));
        app.cpu.gpr[5] = base + 1;
        app.cpu.gpr[6] = 0;
        run_test_import(&mut app, target);
        for i in 0u32..258 {
            let byte = expected
                .get(i.wrapping_sub(1) as usize)
                .copied()
                .unwrap_or(0xcc);
            assert_eq!(app.memory.read_u8(base + i), Some(byte), "{name} byte {i}");
        }
    }
}

#[test]
fn iul_c_time_uses_signed_seconds_and_a_nul_terminator() {
    let name = "iultimestring";
    let pef = synthetic_pef_with_import(name.as_bytes());
    let mut app = load_pef_application(&pef).unwrap();
    let target = dispatcher_target_for_import("InterfaceLib", name);
    assert_ne!(target, PpcImportDispatcherTarget::Unsupported);
    let base = PPC_DATA_BASE + 0x3800;
    app.memory.add_region(base, (-3602i64).to_be_bytes().to_vec());
    app.memory.add_region(base + 16, vec![0xee; 14]);
    app.cpu.gpr[3] = base;
    app.cpu.gpr[4] = 1;
    app.cpu.gpr[5] = base + 17;
    app.cpu.gpr[6] = 0;
    run_test_import(&mut app, target);
    for (i, &byte) in b"\xee10:59:58 PM\0\xee".iter().enumerate() {
        assert_eq!(app.memory.read_u8(base + 16 + i as u32), Some(byte));
    }
}

#[test]
fn ppc_fill_parse_table_returns_true_for_roman_script() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"FillParseTable")).unwrap();
    let table_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(table_ptr, vec![0xA5; 256]);

    loaded.cpu.gpr[3] = table_ptr;
    loaded.cpu.gpr[4] = crate::text_utils::SM_ROMAN as u32;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(PpcSystemCompatibilityOperation::ParseTable),
    );
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert!((0..256).all(|i| loaded.memory.read_u8(table_ptr + i).unwrap() == 0));
}
