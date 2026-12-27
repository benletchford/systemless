use super::dispatch_event::{
    PpcCarbonEventDispatchOrigin, PpcCarbonEventDispatchRecord, PpcCarbonEventHandlerRecord,
    PPC_APPLICATION_EVENT_TARGET_REF, PPC_EVENT_DISPATCHER_TARGET_REF, PPC_MAIN_EVENT_LOOP_REF,
    PPC_MAIN_EVENT_QUEUE_REF,
};
use super::*;

#[test]
fn carbon_event_refs_are_process_owned_and_release_invalidates_them() {
    for symbol in [
        "CreateEvent",
        "ReleaseEvent",
        "GetEventClass",
        "GetEventKind",
        "GetEventTime",
    ] {
        assert_ne!(
            dispatcher_target_for_import("CarbonLib", symbol),
            PpcImportDispatcherTarget::Unsupported
        );
    }
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"CreateEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let out_ref = PPC_DATA_BASE + 0x2400;
    loaded.memory.add_region(out_ref, vec![0; 4]);
    loaded.set_tick_count(120);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = u32::from_be_bytes(*b"test");
    loaded.cpu.gpr[5] = 7;
    loaded.cpu.fpr[1] = 0.0f64.to_bits();
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = out_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CreateEvent);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    let event_ref = loaded.memory.read_u32_be(out_ref).unwrap();
    loaded.cpu.gpr[3] = event_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetEventClass);
    assert_eq!(loaded.cpu.gpr[3], u32::from_be_bytes(*b"test"));
    loaded.cpu.gpr[3] = event_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetEventKind);
    assert_eq!(loaded.cpu.gpr[3], 7);
    loaded.cpu.gpr[3] = event_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetEventTime);
    let event_time = f64::from_bits(loaded.cpu.fpr[1]);
    assert!((2.0..3.0).contains(&event_time));
    loaded.cpu.gpr[3] = event_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ReleaseEvent);
    assert!(loaded.toolbox_startup.carbon_events.is_empty());
    loaded.cpu.gpr[3] = event_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetEventClass);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn carbon_event_parameters_copy_replace_and_report_metadata() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"SetEventParameter");
    let mut loaded = load_pef_application(&pef).unwrap();
    let base = PPC_DATA_BASE + 0x2500;
    loaded.memory.add_region(base, vec![0; 64]);
    loaded.cpu.gpr[4] = u32::from_be_bytes(*b"test");
    loaded.cpu.gpr[5] = 7;
    loaded.cpu.fpr[1] = 1.0f64.to_bits();
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = base;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CreateEvent);
    let event_ref = loaded.memory.read_u32_be(base).unwrap();
    loaded.memory.write_bytes(base + 4, &[1, 2, 3, 4]).unwrap();
    loaded.cpu.gpr[3] = event_ref;
    loaded.cpu.gpr[4] = u32::from_be_bytes(*b"data");
    loaded.cpu.gpr[5] = u32::from_be_bytes(*b"long");
    loaded.cpu.gpr[6] = 4;
    loaded.cpu.gpr[7] = base + 4;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetEventParameter);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    loaded.memory.write_bytes(base + 4, &[9, 9, 9, 9]).unwrap();
    loaded.cpu.gpr[3] = event_ref;
    loaded.cpu.gpr[4] = u32::from_be_bytes(*b"data");
    loaded.cpu.gpr[5] = u32::from_be_bytes(*b"****");
    loaded.cpu.gpr[6] = base + 8;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = base + 12;
    loaded.cpu.gpr[9] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetEventParameter);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(base + 8),
        Some(u32::from_be_bytes(*b"long"))
    );
    assert_eq!(loaded.memory.read_u32_be(base + 12), Some(4));
    loaded.cpu.gpr[3] = event_ref;
    loaded.cpu.gpr[7] = 4;
    loaded.cpu.gpr[9] = base + 16;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetEventParameter);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, base + 16, 4),
        Some(vec![1, 2, 3, 4])
    );
    loaded.memory.write_bytes(base + 4, &[5, 6]).unwrap();
    loaded.cpu.gpr[3] = event_ref;
    loaded.cpu.gpr[4] = u32::from_be_bytes(*b"data");
    loaded.cpu.gpr[5] = u32::from_be_bytes(*b"shor");
    loaded.cpu.gpr[6] = 2;
    loaded.cpu.gpr[7] = base + 4;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetEventParameter);
    assert_eq!(loaded.toolbox_startup.carbon_events[0].parameters.len(), 1);
    assert_eq!(
        loaded.toolbox_startup.carbon_events[0].parameters[0].data,
        vec![5, 6]
    );
    loaded.cpu.gpr[3] = event_ref;
    loaded.cpu.gpr[4] = u32::from_be_bytes(*b"none");
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetEventParameter);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-9870));
}

#[test]
fn carbon_queue_retains_orders_and_flushes_events() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"PostEventToQueue");
    let mut loaded = load_pef_application(&pef).unwrap();
    let out_ref = PPC_DATA_BASE + 0x2600;
    loaded.memory.add_region(out_ref, vec![0; 4]);
    let mut refs = Vec::new();
    for kind in [1, 2] {
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"test");
        loaded.cpu.gpr[5] = kind;
        loaded.cpu.fpr[1] = 1.0f64.to_bits();
        loaded.cpu.gpr[8] = 0;
        loaded.cpu.gpr[9] = out_ref;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::CreateEvent);
        refs.push(loaded.memory.read_u32_be(out_ref).unwrap());
    }
    for (event_ref, priority) in [(refs[0], 0), (refs[1], 2)] {
        loaded.cpu.gpr[3] = PPC_MAIN_EVENT_QUEUE_REF;
        loaded.cpu.gpr[4] = event_ref;
        loaded.cpu.gpr[5] = priority;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PostEventToQueue);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        loaded.cpu.gpr[3] = event_ref;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::ReleaseEvent);
    }
    assert_eq!(loaded.toolbox_startup.carbon_event_queue[0].0, refs[1]);
    assert_eq!(loaded.toolbox_startup.carbon_event_queue[1].0, refs[0]);
    assert!(loaded
        .toolbox_startup
        .carbon_events
        .iter()
        .all(|event| event.reference_count == 1));
    loaded.cpu.gpr[3] = PPC_MAIN_EVENT_QUEUE_REF;
    loaded.cpu.gpr[4] = refs[0];
    loaded.cpu.gpr[5] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PostEventToQueue);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-9860));
    loaded.cpu.gpr[3] = PPC_MAIN_EVENT_QUEUE_REF;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FlushEventQueue);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(loaded.toolbox_startup.carbon_event_queue.is_empty());
    assert!(loaded.toolbox_startup.carbon_events.is_empty());
}

#[test]
fn receive_next_carbon_event_filters_peeks_and_transfers_queue_ownership() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"ReceiveNextEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::ReceiveNextEvent
    );
    let base = PPC_DATA_BASE + 0x2700;
    loaded.memory.add_region(base, vec![0; 24]);
    let mut refs = Vec::new();
    for kind in [1, 2] {
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"test");
        loaded.cpu.gpr[5] = kind;
        loaded.cpu.fpr[1] = 1.0f64.to_bits();
        loaded.cpu.gpr[8] = 0;
        loaded.cpu.gpr[9] = base;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::CreateEvent);
        refs.push(loaded.memory.read_u32_be(base).unwrap());
        loaded.cpu.gpr[3] = PPC_MAIN_EVENT_QUEUE_REF;
        loaded.cpu.gpr[4] = refs.last().copied().unwrap();
        loaded.cpu.gpr[5] = 1;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PostEventToQueue);
        loaded.cpu.gpr[3] = refs.last().copied().unwrap();
        run_test_import(&mut loaded, PpcImportDispatcherTarget::ReleaseEvent);
    }
    loaded
        .memory
        .write_u32_be(base + 4, u32::from_be_bytes(*b"test"))
        .unwrap();
    loaded.memory.write_u32_be(base + 8, 2).unwrap();
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = base + 4;
    loaded.cpu.fpr[1] = 0.0f64.to_bits();
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = base + 12;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ReceiveNextEvent);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(base + 12), Some(refs[1]));
    assert_eq!(loaded.toolbox_startup.carbon_event_queue.len(), 2);
    assert_eq!(loaded.toolbox_startup.carbon_events[1].reference_count, 1);
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[7] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ReceiveNextEvent);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.toolbox_startup.carbon_event_queue.len(), 1);
    loaded.cpu.gpr[3] = refs[1];
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ReleaseEvent);
    assert_eq!(loaded.toolbox_startup.carbon_events.len(), 1);
    loaded.cpu.gpr[3] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ReceiveNextEvent);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-9875));
    loaded.cpu.gpr[3] = PPC_MAIN_EVENT_QUEUE_REF;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FlushEventQueue);
    assert!(loaded.toolbox_startup.carbon_events.is_empty());
}

#[test]
fn receive_next_carbon_event_waits_until_its_finite_timeout() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"ReceiveNextEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let out_ref = PPC_DATA_BASE + 0x2800;
    loaded.memory.add_region(out_ref, vec![0; 4]);
    loaded.set_tick_count(100);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.fpr[1] = (2.0 / 60.0f64).to_bits();
    loaded.cpu.gpr[7] = 1;
    loaded.cpu.gpr[8] = out_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ReceiveNextEvent);
    assert!(loaded.toolbox_startup.receive_next_event_deadline.is_some());
    loaded.set_tick_count(101);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ReceiveNextEvent);
    assert!(loaded.toolbox_startup.receive_next_event_deadline.is_some());
    loaded.set_tick_count(102);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ReceiveNextEvent);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-9875));
    assert!(loaded.toolbox_startup.receive_next_event_deadline.is_none());
}

#[test]
fn send_carbon_event_calls_handlers_in_stack_order() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"SendEventToEventTarget");
    let mut loaded = load_pef_application(&pef).unwrap();
    let base = PPC_DATA_BASE + 0x2900;
    let first_callback = base + 0x100;
    let second_callback = base + 0x200;
    let type_list = base + 0x300;
    let out_ref = base + 0x310;
    let marker = base + 0x320;
    loaded.memory.add_region(base, vec![0; 0x400]);
    loaded
        .memory
        .write_u32_be(type_list, u32::from_be_bytes(*b"test"))
        .unwrap();
    loaded.memory.write_u32_be(type_list + 4, 7).unwrap();
    for (callback, value, status) in [
        (first_callback, 0x1111u16, 0i16),
        (second_callback, 0x2222u16, -9874i16),
    ] {
        loaded
            .memory
            .write_u32_be(callback, 0x38c0_0000 | u32::from(value))
            .unwrap(); // li r6,value
        loaded
            .memory
            .write_u32_be(callback + 4, 0x90c5_0000)
            .unwrap(); // stw r6,0(r5)
        loaded
            .memory
            .write_u32_be(callback + 8, 0x3860_0000 | u32::from(status as u16))
            .unwrap(); // li r3,status
        loaded.memory.write_u32_be(callback + 12, BLR).unwrap();
        loaded.cpu.gpr[3] = PPC_APPLICATION_EVENT_TARGET_REF;
        loaded.cpu.gpr[4] = callback;
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = type_list;
        loaded.cpu.gpr[7] = marker;
        loaded.cpu.gpr[8] = out_ref;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::InstallEventHandler);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    }
    loaded.cpu.gpr[4] = u32::from_be_bytes(*b"test");
    loaded.cpu.gpr[5] = 7;
    loaded.cpu.fpr[1] = 1.0f64.to_bits();
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = out_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CreateEvent);
    let event_ref = loaded.memory.read_u32_be(out_ref).unwrap();
    loaded.cpu.gpr[3] = event_ref;
    loaded.cpu.gpr[4] = PPC_APPLICATION_EVENT_TARGET_REF;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SendEventToEventTarget;
    let probe = loaded.run_with_hle_imports(128);
    assert_eq!(probe.handled_import_count, 3);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(marker), Some(0x1111));
    assert!(loaded
        .toolbox_startup
        .carbon_event_dispatch_stack
        .is_empty());
}

#[test]
fn call_next_carbon_event_handler_returns_to_its_guest_caller() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"CallNextEventHandler");
    let mut loaded = load_pef_application(&pef).unwrap();
    let callback = PPC_DATA_BASE + 0x2d00;
    loaded
        .memory
        .add_region(callback, vec![0x38, 0x60, 0, 0, 0x4e, 0x80, 0, 0x20]); // li r3,0; blr
    let event_ref = 0x5000_0100;
    let call_ref = 0x6000_0100;
    loaded
        .toolbox_startup
        .carbon_event_dispatch_stack
        .push(PpcCarbonEventDispatchRecord {
            origin: PpcCarbonEventDispatchOrigin::Send,
            import_pc: 0x1234_0000,
            return_pc: PPC_HALT_PC,
            restore_rtoc: loaded.cpu.gpr[2],
            event_ref,
            handlers: vec![PpcCarbonEventHandlerRecord {
                handler_ref: 0x4000_0100,
                target: PPC_APPLICATION_EVENT_TARGET_REF,
                callback: PpcCallbackTarget {
                    entry: callback,
                    rtoc: loaded.cpu.gpr[2],
                    proc_info: 0,
                    routine_flags: 0,
                },
                user_data: 0,
                event_types: vec![(u32::from_be_bytes(*b"test"), 1)],
            }],
            next_index: 0,
            active_call_ref: call_ref,
            delegated: false,
        });
    loaded.cpu.gpr[3] = call_ref;
    loaded.cpu.gpr[4] = event_ref;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::CallNextEventHandler;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 2);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.toolbox_startup.carbon_event_dispatch_stack.len(), 1);
    assert!(loaded.toolbox_startup.carbon_event_dispatch_stack[0].delegated);
}

#[test]
fn carbon_application_loop_dispatches_queued_event_then_quits() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"RunApplicationEventLoop");
    let mut loaded = load_pef_application(&pef).unwrap();
    let base = PPC_DATA_BASE + 0x2e00;
    let callback = base + 0x100;
    let type_list = base + 0x200;
    let out_ref = base + 0x210;
    let marker = base + 0x220;
    loaded.memory.add_region(base, vec![0; 0x300]);
    loaded.memory.write_u32_be(callback, 0x38c0_1234).unwrap(); // li r6,$1234
    loaded
        .memory
        .write_u32_be(callback + 4, 0x90c5_0000)
        .unwrap(); // stw r6,0(r5)
    loaded
        .memory
        .write_u32_be(callback + 8, 0x3860_0000)
        .unwrap(); // li r3,0
    loaded.memory.write_u32_be(callback + 12, BLR).unwrap();
    loaded
        .memory
        .write_u32_be(type_list, u32::from_be_bytes(*b"test"))
        .unwrap();
    loaded.memory.write_u32_be(type_list + 4, 1).unwrap();
    loaded.cpu.gpr[3] = PPC_APPLICATION_EVENT_TARGET_REF;
    loaded.cpu.gpr[4] = callback;
    loaded.cpu.gpr[5] = 1;
    loaded.cpu.gpr[6] = type_list;
    loaded.cpu.gpr[7] = marker;
    loaded.cpu.gpr[8] = out_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InstallEventHandler);
    loaded.cpu.gpr[4] = u32::from_be_bytes(*b"test");
    loaded.cpu.gpr[5] = 1;
    loaded.cpu.fpr[1] = 1.0f64.to_bits();
    loaded.cpu.gpr[8] = 0;
    loaded.cpu.gpr[9] = out_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CreateEvent);
    let event_ref = loaded.memory.read_u32_be(out_ref).unwrap();
    loaded.cpu.gpr[3] = PPC_MAIN_EVENT_QUEUE_REF;
    loaded.cpu.gpr[4] = event_ref;
    loaded.cpu.gpr[5] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PostEventToQueue);
    loaded.cpu.gpr[3] = event_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ReleaseEvent);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::RunApplicationEventLoop;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 2);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(marker), Some(0x1234));
    assert!(loaded.toolbox_startup.carbon_events.is_empty());
    assert!(loaded.toolbox_startup.carbon_event_queue.is_empty());
    assert!(loaded
        .toolbox_startup
        .application_event_loop_context
        .is_some());
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::QuitApplicationEventLoop,
    );
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::RunApplicationEventLoop,
    );
    assert!(loaded
        .toolbox_startup
        .application_event_loop_context
        .is_none());
    assert!(!loaded.toolbox_startup.application_event_loop_quit_requested);
}

#[test]
fn classic_carbon_standard_handler_is_inert_on_application_target() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"InstallStandardEventHandler");
    let mut loaded = load_pef_application(&pef).unwrap();
    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::InstallStandardEventHandler
    );
    loaded.cpu.gpr[3] = PPC_APPLICATION_EVENT_TARGET_REF;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::InstallStandardEventHandler,
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(loaded.toolbox_startup.carbon_event_handlers.is_empty());
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::InstallStandardEventHandler,
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn current_carbon_event_time_uses_emulated_startup_clock() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"GetCurrentEventTime");
    let mut loaded = load_pef_application(&pef).unwrap();
    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::GetCurrentEventTime
    );
    loaded.set_tick_count(600);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetCurrentEventTime);
    let event_time = f64::from_bits(loaded.cpu.fpr[1]);
    assert!((10.0..11.0).contains(&event_time));
}

#[test]
fn carbon_application_event_handlers_keep_process_owned_targets_and_type_specs() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"InstallEventHandler");
    let mut loaded = load_pef_application(&pef).unwrap();
    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::InstallEventHandler
    );
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::GetApplicationEventTarget,
    );
    let application_target = loaded.cpu.gpr[3];
    assert_eq!(application_target, PPC_APPLICATION_EVENT_TARGET_REF);
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::GetEventDispatcherTarget,
    );
    assert_eq!(loaded.cpu.gpr[3], PPC_EVENT_DISPATCHER_TARGET_REF);
    assert_ne!(application_target, loaded.cpu.gpr[3]);

    let type_list = PPC_DATA_BASE + 0x2000;
    let callback = PPC_DATA_BASE + 0x2100;
    let out_ref = PPC_DATA_BASE + 0x2200;
    loaded.memory.add_region(type_list, vec![0; 16]);
    loaded
        .memory
        .write_u32_be(type_list, u32::from_be_bytes(*b"keyb"))
        .unwrap();
    loaded.memory.write_u32_be(type_list + 4, 1).unwrap();
    loaded
        .memory
        .write_u32_be(type_list + 8, u32::from_be_bytes(*b"mous"))
        .unwrap();
    loaded.memory.write_u32_be(type_list + 12, 2).unwrap();
    loaded
        .memory
        .add_region(callback, vec![0x4e, 0x80, 0x00, 0x20]); // blr
    loaded.memory.add_region(out_ref, vec![0; 4]);
    loaded.cpu.gpr[3] = application_target;
    loaded.cpu.gpr[4] = callback;
    loaded.cpu.gpr[5] = 2;
    loaded.cpu.gpr[6] = type_list;
    loaded.cpu.gpr[7] = 0x1234_5678;
    loaded.cpu.gpr[8] = out_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InstallEventHandler);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    let handler_ref = loaded.memory.read_u32_be(out_ref).unwrap();
    let handler = &loaded.toolbox_startup.carbon_event_handlers[0];
    assert_eq!(handler.handler_ref, handler_ref);
    assert_eq!(handler.target, application_target);
    assert_eq!(handler.callback.entry, callback);
    assert_eq!(handler.user_data, 0x1234_5678);
    assert_eq!(
        handler.event_types,
        vec![
            (u32::from_be_bytes(*b"keyb"), 1),
            (u32::from_be_bytes(*b"mous"), 2)
        ]
    );
    loaded.memory.write_u32_be(type_list, 0).unwrap();
    assert_eq!(
        loaded.toolbox_startup.carbon_event_handlers[0].event_types[0].0,
        u32::from_be_bytes(*b"keyb")
    );

    loaded.cpu.gpr[3] = handler_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RemoveEventHandler);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(loaded.toolbox_startup.carbon_event_handlers.is_empty());
    loaded.cpu.gpr[3] = handler_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RemoveEventHandler);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = callback;
    loaded.cpu.gpr[5] = 2;
    loaded.cpu.gpr[6] = type_list;
    loaded.cpu.gpr[8] = out_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InstallEventHandler);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    loaded.cpu.gpr[3] = application_target;
    loaded.cpu.gpr[4] = u32::MAX;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InstallEventHandler);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    loaded.cpu.gpr[4] = callback;
    loaded.cpu.gpr[6] = u32::MAX - 3;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InstallEventHandler);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert!(loaded.toolbox_startup.carbon_event_handlers.is_empty());
    assert_eq!(loaded.memory.read_u32_be(out_ref), Some(handler_ref));
}

#[test]
fn carbon_event_loop_timer_fires_during_event_poll_and_can_be_removed() {
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "WaitNextEvent"),
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::WaitNextEvent)
    );
    for symbol in [
        "GetMainEventLoop",
        "InstallEventLoopTimer",
        "RemoveEventLoopTimer",
    ] {
        let binding = PpcImportBindingPlan::prepare(
            vec![PefResolvedImport {
                library_index: 0,
                symbol_index: 0,
                library_name: "CarbonLib".to_string(),
                symbol_name: symbol.to_string(),
                class: 2,
                weak: true,
            }],
            1,
            0,
            ppc_import_layout(),
            &SystemlessPpcImportBindingPolicy,
        )
        .unwrap()
        .into_initial_bindings();
        assert_eq!(binding[0].address, PPC_IMPORT_TVECTOR_BASE);
    }

    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"InstallEventLoopTimer");
    let mut loaded = load_pef_application(&pef).unwrap();
    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::InstallEventLoopTimer
    );
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetMainEventLoop);
    assert_eq!(loaded.cpu.gpr[3], PPC_MAIN_EVENT_LOOP_REF);
    let out_ref = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        4,
        true,
    );
    let user_data = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        4,
        true,
    );
    let callback = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        12,
        true,
    );
    // li r5,$1234; stw r5,0(r4); blr. r4 is the documented userData.
    loaded.memory.write_u32_be(callback, 0x38a0_1234).unwrap();
    loaded
        .memory
        .write_u32_be(callback + 4, 0x90a4_0000)
        .unwrap();
    loaded.memory.write_u32_be(callback + 8, BLR).unwrap();

    loaded.set_tick_count(10);
    loaded.set_clock_cycle_timing(1_000, 0);
    loaded.cpu.gpr[3] = PPC_MAIN_EVENT_LOOP_REF;
    loaded.cpu.fpr[1] = 0.0f64.to_bits();
    loaded.cpu.fpr[2] = 0.0f64.to_bits();
    loaded.cpu.gpr[8] = callback;
    loaded.cpu.gpr[9] = user_data;
    loaded.cpu.gpr[10] = out_ref;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::InstallEventLoopTimer,
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    let timer_ref = loaded.memory.read_u32_be(out_ref).unwrap();
    assert_ne!(timer_ref, 0);
    assert_eq!(loaded.toolbox_startup.event_loop_timers.len(), 1);

    loaded.cpu.gpr[3] = PPC_MAIN_EVENT_LOOP_REF;
    loaded.cpu.gpr[10] = u32::MAX;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::InstallEventLoopTimer,
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.toolbox_startup.event_loop_timers.len(), 1);

    // An elapsed tick alone cannot fire a Carbon event-loop timer.
    assert!(loaded
        .fire_event_loop_timers_for_ticks(10, 1, 8, 64, false, false)
        .is_empty());
    assert_eq!(loaded.memory.read_u32_be(user_data), Some(0));

    loaded.set_tick_count(11);
    loaded.cpu.gpr[3] = u32::from(u16::MAX);
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::WaitNextEvent),
    );
    let polling_tick = loaded.toolbox_startup.event_loop_poll_until_tick.unwrap();
    assert!(super::dispatch_event::ppc_tick_is_due(
        polling_tick,
        loaded.toolbox_startup.event_loop_timers[0]
            .next_fire_tick
            .unwrap(),
    ));
    let probes = loaded.fire_event_loop_timers_for_ticks(
        polling_tick.wrapping_sub(1),
        1,
        8,
        64,
        false,
        false,
    );
    assert_eq!(probes.len(), 1);
    assert_eq!(probes[0].invocation.task_ptr, timer_ref);
    assert_eq!(loaded.memory.read_u32_be(user_data), Some(0x1234));
    assert_eq!(
        loaded.toolbox_startup.event_loop_timers[0].next_fire_tick,
        None
    );

    loaded.cpu.gpr[3] = timer_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RemoveEventLoopTimer);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(loaded.toolbox_startup.event_loop_timers.is_empty());
    loaded.cpu.gpr[3] = timer_ref;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RemoveEventLoopTimer);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn carbon_main_event_queue_ref_is_stable_and_flushes_pending_events() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"GetMainEventQueue");
    let mut loaded = load_pef_application(&pef).unwrap();
    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::GetMainEventQueue
    );
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetMainEventQueue);
    assert_eq!(loaded.cpu.gpr[3], PPC_MAIN_EVENT_QUEUE_REF);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetMainEventQueue);
    assert_eq!(loaded.cpu.gpr[3], PPC_MAIN_EVENT_QUEUE_REF);

    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"FlushEventQueue");
    let mut loaded = load_pef_application(&pef).unwrap();
    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::FlushEventQueue
    );
    loaded.set_event_queue([
        PpcQueuedEvent {
            what: 3,
            message: 0x4120,
            when: 1,
            where_v: 20,
            where_h: 30,
            modifiers: 0,
        },
        PpcQueuedEvent {
            what: 23,
            message: PPC_CORE_EVENT_CLASS,
            when: 1,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        },
    ]);

    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FlushEventQueue);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.event_queue().len(), 2);

    loaded.cpu.gpr[3] = PPC_MAIN_EVENT_QUEUE_REF;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FlushEventQueue);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(loaded.event_queue().is_empty());
}

#[test]
fn event_avail_peeks_without_consuming_matching_event() {
    let queue = VecDeque::from([PpcQueuedEvent {
        what: 3,
        message: 0x0000_4120,
        when: 0,
        where_v: 120,
        where_h: 240,
        modifiers: 0x0080,
    }]);

    let event = ppc_peek_event(&queue, 1 << 3, PpcInputSnapshot::default(), false, 7);

    assert_eq!(event, (3, 0x0000_4120, 0, 120, 240, 0x0080, true));
    assert_eq!(queue.len(), 1);
}

#[test]
fn os_event_accessors_skip_toolbox_and_high_level_events() {
    let mut queue = VecDeque::from([
        PpcQueuedEvent {
            what: 6,
            message: 0x1000,
            when: 0,
            where_v: 10,
            where_h: 20,
            modifiers: 0,
        },
        PpcQueuedEvent {
            what: 23,
            message: PPC_CORE_EVENT_CLASS,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        },
        PpcQueuedEvent {
            what: 3,
            message: 0x0000_4120,
            when: 0,
            where_v: 120,
            where_h: 240,
            modifiers: 0x0080,
        },
    ]);

    // Macintosh Toolbox Essentials (1992), pp. 2-97--2-99:
    // GetOSEvent and OSEventAvail return only low-level events from the
    // Operating System event queue, never update or high-level events.
    let event = ppc_dequeue_event(&mut queue, u16::MAX, PpcInputSnapshot::default(), true, 7);

    assert_eq!(event, (3, 0x0000_4120, 0, 120, 240, 0x0080, true));
    assert_eq!(queue.len(), 2);
    assert_eq!(queue[0].what, 6);
    assert_eq!(queue[1].what, 23);
    assert_eq!(
        ppc_peek_event(&queue, u16::MAX, PpcInputSnapshot::default(), true, 7),
        (0, 0, 7, 0, 0, 0x0080, false)
    );
}

#[test]
fn toolbox_event_accessors_apply_documented_event_priority() {
    let mut queue = VecDeque::from([
        PpcQueuedEvent {
            what: 6,
            message: 0x1000,
            when: 0,
            where_v: 10,
            where_h: 20,
            modifiers: 0,
        },
        PpcQueuedEvent {
            what: 23,
            message: PPC_CORE_EVENT_CLASS,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        },
        PpcQueuedEvent {
            what: 1,
            message: 0,
            when: 0,
            where_v: 120,
            where_h: 240,
            modifiers: 0,
        },
        PpcQueuedEvent {
            what: 8,
            message: 0x2000,
            when: 0,
            where_v: 10,
            where_h: 20,
            modifiers: 1,
        },
    ]);

    let event = ppc_dequeue_event(&mut queue, u16::MAX, PpcInputSnapshot::default(), false, 7);
    assert_eq!(event.0, 8, "activate events have highest priority");
    let event = ppc_dequeue_event(&mut queue, u16::MAX, PpcInputSnapshot::default(), false, 7);
    assert_eq!(event.0, 1, "user input precedes update events");
    let event = ppc_dequeue_event(&mut queue, u16::MAX, PpcInputSnapshot::default(), false, 7);
    assert_eq!(event.0, 6, "update events precede high-level events");
    assert_eq!(queue.front().map(|event| event.what), Some(23));
}

#[test]
fn input_snapshot_updates_powerpc_low_memory_device_state() {
    use crate::memory::globals::addr;

    let mut loaded = load_pef_application(&synthetic_pef()).unwrap();
    let mut key_map = [0; PPC_KEY_MAP_SIZE as usize];
    key_map[3] = 0x40;
    loaded.set_input_snapshot(PpcInputSnapshot {
        key_map,
        mouse_button: true,
        mouse_v: 123,
        mouse_h: 456,
    });

    assert_eq!(loaded.memory.read_u8(addr::MB_STATE), Some(0));
    assert_eq!(loaded.memory.read_u8(addr::KEY_MAP_LM + 3), Some(0x40));
    for point_addr in [addr::M_TEMP, addr::MOUSE_LOC, addr::MOUSE_LOC2] {
        assert_eq!(loaded.memory.read_u16_be(point_addr), Some(123));
        assert_eq!(loaded.memory.read_u16_be(point_addr + 2), Some(456));
    }

    loaded.set_input_snapshot(PpcInputSnapshot::default());
    assert_eq!(loaded.memory.read_u8(addr::MB_STATE), Some(0x80));
}

#[test]
fn hle_import_runner_posts_events_with_the_current_mouse_position() {
    let pef = synthetic_pef_with_import(b"PostEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_tick_count(42);
    loaded.set_clock_cycle_timing(1_000, 0);
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_v: 123,
        mouse_h: 456,
        ..PpcInputSnapshot::default()
    });
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = 0x3120;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.event_queue(),
        &VecDeque::from([PpcQueuedEvent {
            what: 3,
            message: 0x3120,
            when: 42,
            where_v: 123,
            where_h: 456,
            modifiers: 0x0080,
        }])
    );
}

#[test]
fn hle_post_event_uses_current_button_and_modifier_state() {
    let pef = synthetic_pef_with_import(b"PostEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut key_map = [0; PPC_KEY_MAP_SIZE as usize];
    for key_code in [0x37_u8, 0x38, 0x3A, 0x3B] {
        key_map[usize::from(key_code >> 3)] |= 1 << (key_code & 0x07);
    }
    let posted_at = 0x1020_3040;
    loaded.set_tick_count(posted_at);
    loaded.set_input_snapshot(PpcInputSnapshot {
        key_map,
        mouse_button: true,
        mouse_v: 123,
        mouse_h: 456,
    });
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = 0xA1B2_C3D4;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::PostEvent);
    let expected_when = posted_at.wrapping_add(4);

    assert_eq!(
        loaded.event_queue().front(),
        Some(PpcQueuedEvent {
            what: 3,
            message: 0xA1B2_C3D4,
            when: expected_when,
            where_v: 123,
            where_h: 456,
            modifiers: 0x1B00,
        })
    );
    assert_eq!(
        loaded.toolbox_startup.event_queue_probe.post_result,
        Some(PPC_NO_ERR)
    );

    loaded.set_event_queue([]);
    loaded.set_input_snapshot(PpcInputSnapshot {
        key_map,
        mouse_button: false,
        mouse_v: 123,
        mouse_h: 456,
    });
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = 0x0102_0304;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::PostEvent);

    let event = loaded
        .event_queue()
        .front()
        .expect("PostEvent must enqueue");
    assert_eq!(event.message, 0x0102_0304);
    assert_eq!(event.modifiers, 0x1B80);
    assert_eq!(event.when, expected_when);
}

#[test]
fn hle_import_runner_posts_events_through_sys_evt_mask_low_memory() {
    let pef = synthetic_pef_with_import(b"PostEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mask_addr = crate::memory::globals::addr::SYS_EVT_MASK;
    assert_eq!(
        loaded.memory.read_u16_be(mask_addr),
        Some(crate::memory::globals::DEFAULT_SYS_EVT_MASK)
    );

    loaded.cpu.gpr[3] = 4;
    loaded.cpu.gpr[4] = 0x1234;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_EVT_NOT_ENB));
    assert!(loaded.event_queue().is_empty());

    loaded.memory.write_u16_be(mask_addr, 0xffff).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 4;
    loaded.cpu.gpr[4] = 0x5678;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.event_queue().front().map(|event| event.what),
        Some(4)
    );
    assert_eq!(
        loaded.event_queue().front().map(|event| event.message),
        Some(0x5678)
    );
}

#[test]
fn null_event_polls_track_current_button_and_modifier_state() {
    // Apple's Carbon Porting Guide (2002), Appendix B, p. 102:
    // OSEventAvail returns current modifiers even when it returns a null event.
    for symbol in [
        "GetOSEvent",
        "OSEventAvail",
        "GetNextEvent",
        "EventAvail",
        "WaitNextEvent",
    ] {
        let pef = synthetic_pef_with_import(symbol.as_bytes());
        let mut loaded = load_pef_application(&pef).unwrap();
        let event_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(event_ptr, vec![0xaa; 16]);
        let queued = PpcQueuedEvent {
            what: 1,
            message: 0,
            when: 11,
            where_v: 12,
            where_h: 13,
            modifiers: 0x0200,
        };
        loaded.set_event_queue([queued.clone()]);
        let target = dispatcher_target_for_import("InterfaceLib", symbol);
        // Include mouse-down/up and keyboard transitions without posting a
        // matching event. The pending mouse event must survive keyboard polls.
        for (pressed, keys, expected) in [
            (false, &[][..], 0x0080),
            (true, &[][..], 0),
            (true, &[0x37_u8, 0x38, 0x39, 0x3a, 0x3b][..], 0x1f00),
            (false, &[0x3c, 0x3d, 0x3e][..], 0x1a80),
            (false, &[][..], 0x0080),
        ] {
            let mut input = PpcInputSnapshot {
                mouse_button: pressed,
                mouse_v: 123,
                mouse_h: 456,
                ..PpcInputSnapshot::default()
            };
            for &key in keys {
                input.key_map[usize::from(key >> 3)] |= 1 << (key & 7);
            }
            loaded.set_input_snapshot(input);
            for mask in [0, 0x0038] {
                loaded.cpu.gpr[3] = mask;
                loaded.cpu.gpr[4] = event_ptr;
                loaded.cpu.gpr[5] = 0;
                loaded.cpu.gpr[6] = 0;
                run_test_import(&mut loaded, target.clone());
                assert_eq!(loaded.cpu.gpr[3], 0, "{symbol}");
                assert_eq!(loaded.memory.read_u16_be(event_ptr), Some(0));
                assert_eq!(loaded.memory.read_u32_be(event_ptr + 2), Some(0));
                assert_eq!(loaded.memory.read_u16_be(event_ptr + 10), Some(123));
                assert_eq!(loaded.memory.read_u16_be(event_ptr + 12), Some(456));
                assert_eq!(
                    loaded.memory.read_u16_be(event_ptr + 14),
                    Some(expected),
                    "{symbol}"
                );
                assert_eq!(loaded.event_queue().front(), Some(queued.clone()));
                assert_eq!(loaded.event_queue().len(), 1);
            }
        }
    }
}

#[test]
fn hle_import_runner_handles_event_button_and_exit_utilities() {
    let pef = synthetic_pef_with_import(b"GetNextEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let event_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(event_ptr, vec![0xaa; 16]);
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_button: false,
        mouse_v: 123,
        mouse_h: 456,
        ..PpcInputSnapshot::default()
    });
    loaded.set_clock_cycle_timing(1_000, 0);
    loaded.cpu.gpr[3] = 0xffff;
    loaded.cpu.gpr[4] = event_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(event_ptr), Some(0));
    assert_eq!(loaded.memory.read_u32_be(event_ptr + 2), Some(0));
    assert_eq!(loaded.memory.read_u32_be(event_ptr + 6), Some(0));
    assert_eq!(loaded.memory.read_u16_be(event_ptr + 10), Some(123));
    assert_eq!(loaded.memory.read_u16_be(event_ptr + 12), Some(456));
    assert_eq!(loaded.memory.read_u16_be(event_ptr + 14), Some(0x0080));

    let pef = synthetic_pef_with_import(b"GetNextEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let event_ptr = PPC_DATA_BASE + 0x1080;
    loaded.memory.add_region(event_ptr, vec![0xaa; 16]);
    loaded.set_tick_count(42);
    loaded.set_clock_cycle_timing(1_000, 0);
    loaded.set_event_queue([PpcQueuedEvent {
        what: 3,
        message: (0x31 << 8) | 0x20,
        when: 42,
        where_v: 240,
        where_h: 320,
        modifiers: 0x0080,
    }]);
    loaded.cpu.gpr[3] = 0x0008;
    loaded.cpu.gpr[4] = event_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u16_be(event_ptr), Some(3));
    assert_eq!(loaded.memory.read_u32_be(event_ptr + 2), Some(0x3120));
    assert_eq!(loaded.memory.read_u32_be(event_ptr + 6), Some(42));
    assert_eq!(loaded.memory.read_u16_be(event_ptr + 10), Some(240));
    assert_eq!(loaded.memory.read_u16_be(event_ptr + 12), Some(320));
    assert_eq!(loaded.memory.read_u16_be(event_ptr + 14), Some(0x0080));
    assert!(loaded.event_queue().is_empty());

    let pef = synthetic_pef_with_import(b"GetNextEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let event_ptr = PPC_DATA_BASE + 0x1090;
    loaded.memory.add_region(event_ptr, vec![0xaa; 16]);
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_v: 17,
        mouse_h: 19,
        ..PpcInputSnapshot::default()
    });
    loaded.set_event_queue([PpcQueuedEvent {
        what: 3,
        message: (0x31 << 8) | 0x20,
        when: 0,
        where_v: 240,
        where_h: 320,
        modifiers: 0x0080,
    }]);
    loaded.cpu.gpr[3] = 0x0002;
    loaded.cpu.gpr[4] = event_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(event_ptr), Some(0));
    assert_eq!(loaded.memory.read_u16_be(event_ptr + 10), Some(17));
    assert_eq!(loaded.memory.read_u16_be(event_ptr + 12), Some(19));
    assert_eq!(loaded.event_queue().len(), 1);

    let pef = synthetic_pef_with_import(b"WaitNextEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let event_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(event_ptr, vec![0xaa; 16]);
    loaded.imports[0].symbol_name = "GetNextEvent".to_string();
    loaded.cpu.gpr[3] = 0xffff;
    loaded.cpu.gpr[4] = event_ptr;
    loaded.cpu.gpr[5] = 10;
    loaded.cpu.gpr[6] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(event_ptr), Some(0));
    assert!(ppc_run_result_cycles(probe.result) >= PPC_Q3_IDLE_STATE_ONLY_FRAME_EXTRA_CYCLES);

    let pef = synthetic_pef_with_import(b"Button");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_button: true,
        ..PpcInputSnapshot::default()
    });

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);

    let pef = synthetic_pef_with_import(b"StillDown");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_button: true,
        ..PpcInputSnapshot::default()
    });

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);

    let pef = synthetic_pef_with_import(b"StillDown");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_button: true,
        ..PpcInputSnapshot::default()
    });
    loaded.set_event_queue([PpcQueuedEvent {
        what: 1,
        message: 0,
        when: 0,
        where_v: 170,
        where_h: 352,
        modifiers: 0x0080,
    }]);

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.event_queue().len(), 1);

    let pef = synthetic_pef_with_import(b"GetMouse");
    let mut loaded = load_pef_application(&pef).unwrap();
    let point_ptr = PPC_DATA_BASE + 0x1120;
    loaded.memory.add_region(point_ptr, vec![0xaa; 4]);
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_v: 250,
        mouse_h: 320,
        ..PpcInputSnapshot::default()
    });
    loaded.cpu.gpr[3] = point_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u16_be(point_ptr), Some(250));
    assert_eq!(loaded.memory.read_u16_be(point_ptr + 2), Some(320));

    let pef = synthetic_pef_with_import(b"ExitToShell");
    let mut loaded = load_pef_application(&pef).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
}

#[test]
fn get_mouse_returns_current_port_local_coordinates() {
    let pef = synthetic_pef_with_import(b"GetMouse");
    let mut loaded = load_pef_application(&pef).unwrap();
    let point_ptr = PPC_DATA_BASE + 0x1120;
    loaded.memory.add_region(point_ptr, vec![0xaa; 4]);
    ppc_write_rect(&mut loaded.memory, PPC_MAIN_PIXMAP + 6, -60, -80, 540, 720).unwrap();
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_v: 360,
        mouse_h: 580,
        ..PpcInputSnapshot::default()
    });
    loaded.cpu.gpr[3] = point_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u16_be(point_ptr), Some(300));
    assert_eq!(loaded.memory.read_u16_be(point_ptr + 2), Some(500));
}

#[test]
fn get_mouse_publishes_crsr_new_raw_mouse_warp_across_slices() {
    use crate::memory::globals::addr;

    // Virtual Pool recentres its mouse-look cursor with the classic idiom:
    // RawMouse = MTemp = centre, then CrsrNew = CrsrCouple. Apple Technical
    // Note DV520, "How the Macintosh mouse/cursor mechanism works".
    let mut code = Vec::new();
    for word in [
        d_form_u(15, 7, 0, 300),
        d_form_u(24, 7, 7, 400),
        d_form_u(36, 7, 0, addr::MOUSE_LOC as u16),
        d_form_u(36, 7, 0, addr::M_TEMP as u16),
        d_form_u(34, 8, 0, addr::CRSR_COUPLE as u16),
        d_form_u(38, 8, 0, addr::CRSR_NEW as u16),
    ] {
        code.extend_from_slice(&word.to_be_bytes());
    }
    code.extend_from_slice(&synthetic_code());
    let pef = synthetic_pef_with_loader_code_and_data(
        synthetic_loader(b"InterfaceLib", b"GetMouse"),
        &code,
        &[0; 8],
    );
    let mut loaded = load_pef_application(&pef).unwrap();
    assert_ne!(loaded.memory.read_u8(addr::CRSR_COUPLE), Some(0));
    let point = PPC_DATA_BASE + 0x1120;
    loaded.memory.add_region(point, vec![0; 4]);
    ppc_write_rect(&mut loaded.memory, PPC_MAIN_PIXMAP + 6, 0, 0, 600, 800).unwrap();
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_v: 290,
        mouse_h: 397,
        ..PpcInputSnapshot::default()
    });
    loaded.cpu.gpr[3] = point;

    let first = loaded.run_with_hle_imports(64);

    assert_eq!(first.handled_import_count, 1);
    assert_eq!(loaded.memory.read_u16_be(point), Some(300));
    assert_eq!(loaded.memory.read_u16_be(point + 2), Some(400));
    assert_eq!(loaded.memory.read_u8(addr::CRSR_NEW), Some(0));
    assert_eq!(loaded.process_input.mouse_state_snapshot().0, (300, 400));

    // The next slice mirrors the warped position, not the stale host point,
    // so a resting mouse reads no further motion from RawMouse.
    let _ = loaded.run_with_hle_imports(0);
    assert_eq!(loaded.memory.read_u32_be(addr::MOUSE_LOC), Some((300 << 16) | 400));
}

#[test]
fn get_mouse_honors_guest_low_memory_warp_across_slices() {
    let mut code = Vec::new();
    for word in [
        d_form_u(15, 7, 0, 300),
        d_form_u(24, 7, 7, 400),
        d_form_u(36, 7, 0, 0x0830),
    ] {
        code.extend_from_slice(&word.to_be_bytes());
    }
    code.extend_from_slice(&synthetic_code());
    let pef = synthetic_pef_with_loader_code_and_data(
        synthetic_loader(b"InterfaceLib", b"GetMouse"),
        &code,
        &[0; 8],
    );
    let mut loaded = load_pef_application(&pef).unwrap();
    let point = PPC_DATA_BASE + 0x1120;
    loaded.memory.add_region(point, vec![0; 4]);
    ppc_write_rect(&mut loaded.memory, PPC_MAIN_PIXMAP + 6, -80, -120, 520, 680).unwrap();
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_v: 404,
        mouse_h: 526,
        ..PpcInputSnapshot::default()
    });
    loaded.input_sprocket.device_mouse_v = Some(400);
    loaded.input_sprocket.device_mouse_h = Some(520);
    loaded.input_sprocket.initialized = true;
    for (element, binding) in [
        (0x0300_0000, PpcInputSprocketActionBinding::DeltaYaw),
        (0x0300_0100, PpcInputSprocketActionBinding::DeltaPitch),
    ] {
        loaded.input_sprocket_virtual_elements.push(PpcInputSprocketVirtualElementRecord {
            element,
            need_index: 0,
            need_source: 0,
            kind: u32::from_be_bytes(*b"dlta"),
            default_state: 0,
            action_binding: binding,
            keyboard_binding: None,
            need_name: "Mouse".into(),
            need_record: Vec::new(),
            mouse_position: std::cell::Cell::new((520, 400)),
        });
    }
    loaded.cpu.gpr[3] = point;
    let first = loaded.run_with_hle_imports(64);
    assert_eq!(first.handled_import_count, 1);
    assert_eq!(loaded.memory.read_u16_be(point), Some(220));
    assert_eq!(loaded.memory.read_u16_be(point + 2), Some(280));
    assert_eq!(loaded.process_input.mouse_state_snapshot().0, (300, 400));
    assert_eq!(loaded.input_sprocket.device_mouse_v, Some(300));
    assert_eq!(loaded.input_sprocket.device_mouse_h, Some(400));
    assert_eq!(loaded.input_sprocket.device_mouse_v_carry, -4);
    assert_eq!(loaded.input_sprocket.device_mouse_h_carry, 6);

    // Real unread motion survives the warp, but the warp itself is not input.
    let warped_input = PpcInputSnapshot {
        mouse_v: 300,
        mouse_h: 400,
        ..PpcInputSnapshot::default()
    };
    for (record, expected) in loaded.input_sprocket_virtual_elements.iter().zip([6 << 16, (-4i32 << 16) as u32]) {
        assert_eq!(ppc_isp_virtual_mouse_delta(record, warped_input, loaded.input_sprocket), expected);
        assert_eq!(ppc_isp_virtual_mouse_delta(record, warped_input, loaded.input_sprocket), 0);
    }

    // A new slice without another host input must retain the guest warp.
    loaded.cpu.pc = loaded.entry_pc + 12;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = point;
    let second = loaded.run_with_hle_imports(64);
    assert_eq!(second.handled_import_count, 1);
    assert_eq!(loaded.memory.read_u16_be(point), Some(220));
    assert_eq!(loaded.memory.read_u16_be(point + 2), Some(280));

    // The guest can also write Mouse at the end of a slice before calling
    // GetMouse. The next slice must not overwrite that write with host state.
    let mut boundary = load_pef_application(&pef).unwrap();
    boundary.memory.add_region(point, vec![0; 4]);
    ppc_write_rect(&mut boundary.memory, PPC_MAIN_PIXMAP + 6, -80, -120, 520, 680).unwrap();
    boundary.set_input_snapshot(PpcInputSnapshot {
        mouse_v: 404,
        mouse_h: 526,
        ..PpcInputSnapshot::default()
    });
    boundary.cpu.gpr[3] = point;
    let partial = boundary.run_with_hle_imports(3);
    assert_eq!(partial.handled_import_count, 0);
    assert_eq!(boundary.process_input.mouse_state_snapshot().0, (300, 400));
    let resumed = boundary.run_with_hle_imports(64);
    assert_eq!(resumed.handled_import_count, 1);
    assert_eq!(boundary.memory.read_u16_be(point), Some(220));
    assert_eq!(boundary.memory.read_u16_be(point + 2), Some(280));
}

#[test]
fn getkeys_poll_fast_forward_requires_repeated_idle_caller() {
    let key_map_ptr = PPC_DATA_BASE + 0x1000;
    let mut memory = PpcSectionMem::new();
    memory.add_region(key_map_ptr, vec![0xaa; PPC_KEY_MAP_SIZE as usize]);
    let mut cpu = PpcCpu::new();
    cpu.gpr[3] = key_map_ptr;
    cpu.lr = 0x0100_46B8;
    let mut idle_poll_counts = HashMap::new();

    for _ in 0..PPC_GETKEYS_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        let action = dispatch_getkeys_import(
            &mut cpu,
            &mut memory,
            PpcInputSnapshot::default(),
            Some(&mut idle_poll_counts),
        );
        assert_eq!(action, PpcImportAction::ReturnPreserve);
    }
    let action = dispatch_getkeys_import(
        &mut cpu,
        &mut memory,
        PpcInputSnapshot::default(),
        Some(&mut idle_poll_counts),
    );
    assert_eq!(
        action,
        PpcImportAction::ReturnPreserveWithExtraCycles(PPC_GETKEYS_IDLE_POLL_EXTRA_CYCLES)
    );
    for offset in 0..PPC_KEY_MAP_SIZE {
        assert_eq!(memory.read_u8(key_map_ptr + offset), Some(0));
    }

    cpu.lr = 0x0100_4734;
    let action = dispatch_getkeys_import(
        &mut cpu,
        &mut memory,
        PpcInputSnapshot::default(),
        Some(&mut idle_poll_counts),
    );
    assert_eq!(action, PpcImportAction::ReturnPreserve);

    for _ in 0..=PPC_GETKEYS_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        let action =
            dispatch_getkeys_import(&mut cpu, &mut memory, PpcInputSnapshot::default(), None);
        assert_eq!(
            action,
            PpcImportAction::ReturnPreserve,
            "exact paths must not fast-forward GetKeys"
        );
    }

    let mut input = PpcInputSnapshot::default();
    input.key_map[(PPC_KEY_LEFT / 8) as usize] |= 1u8 << (PPC_KEY_LEFT % 8);
    let action = dispatch_getkeys_import(&mut cpu, &mut memory, input, Some(&mut idle_poll_counts));
    assert_eq!(action, PpcImportAction::ReturnPreserve);
    assert!(idle_poll_counts.is_empty());
}

#[test]
fn button_poll_fast_forward_requires_repeated_idle_caller() {
    let mut cpu = PpcCpu::new();
    cpu.lr = 0x0102_5D14;
    let mut idle_poll_counts = HashMap::new();

    for _ in 0..PPC_BUTTON_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        let action = dispatch_button_import(
            &cpu,
            PpcInputSnapshot::default(),
            Some(&mut idle_poll_counts),
        );
        assert_eq!(action, PpcImportAction::Return(0));
    }
    let action = dispatch_button_import(
        &cpu,
        PpcInputSnapshot::default(),
        Some(&mut idle_poll_counts),
    );
    assert_eq!(
        action,
        PpcImportAction::ReturnWithExtraCycles(0, PPC_BUTTON_IDLE_POLL_EXTRA_CYCLES)
    );

    cpu.lr = 0x0102_5E00;
    let action = dispatch_button_import(
        &cpu,
        PpcInputSnapshot::default(),
        Some(&mut idle_poll_counts),
    );
    assert_eq!(action, PpcImportAction::Return(0));

    let action = dispatch_button_import(
        &cpu,
        PpcInputSnapshot {
            mouse_button: true,
            ..PpcInputSnapshot::default()
        },
        Some(&mut idle_poll_counts),
    );
    assert_eq!(action, PpcImportAction::Return(1));
    assert!(idle_poll_counts.is_empty());
}

#[test]
fn still_down_requires_pressed_button_without_pending_mouse_events() {
    let mut cpu = PpcCpu::new();
    cpu.lr = 0x0102_5D14;
    let mut idle_poll_counts = HashMap::new();
    let pressed = PpcInputSnapshot {
        mouse_button: true,
        ..PpcInputSnapshot::default()
    };

    let action = dispatch_still_down_import(&cpu, pressed, &VecDeque::new(), None);
    assert_eq!(action, PpcImportAction::Return(1));

    let event_queue = VecDeque::from([PpcQueuedEvent {
        what: 1,
        message: 0,
        when: 0,
        where_v: 172,
        where_h: 352,
        modifiers: 0x0080,
    }]);
    let action =
        dispatch_still_down_import(&cpu, pressed, &event_queue, Some(&mut idle_poll_counts));
    assert_eq!(action, PpcImportAction::Return(0));
    idle_poll_counts.clear();

    for _ in 0..PPC_BUTTON_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        let action = dispatch_still_down_import(
            &cpu,
            PpcInputSnapshot::default(),
            &VecDeque::new(),
            Some(&mut idle_poll_counts),
        );
        assert_eq!(action, PpcImportAction::Return(0));
    }
    let action = dispatch_still_down_import(
        &cpu,
        PpcInputSnapshot::default(),
        &VecDeque::new(),
        Some(&mut idle_poll_counts),
    );
    assert_eq!(
        action,
        PpcImportAction::ReturnWithExtraCycles(0, PPC_BUTTON_IDLE_POLL_EXTRA_CYCLES)
    );

    cpu.lr = 0;
    let action = dispatch_still_down_import(
        &cpu,
        PpcInputSnapshot::default(),
        &VecDeque::new(),
        Some(&mut idle_poll_counts),
    );
    assert_eq!(action, PpcImportAction::Return(0));
    assert!(idle_poll_counts.is_empty());
}

#[test]
fn hle_import_runner_event_time_outputs_are_all_or_nothing() {
    let pef = synthetic_pef_with_import(b"GetKeys");
    let mut loaded = load_pef_application(&pef).unwrap();
    let key_map_ptr = PPC_DATA_BASE + 0x1000;
    let mut input = PpcInputSnapshot::default();
    input.key_map[(PPC_KEY_LEFT / 8) as usize] |= 1u8 << (PPC_KEY_LEFT % 8);
    loaded.set_input_snapshot(input);
    loaded.memory.add_region(key_map_ptr, vec![0xcc; 4]);
    loaded.cpu.gpr[3] = key_map_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    for offset in 0..4 {
        assert_eq!(loaded.memory.read_u8(key_map_ptr + offset), Some(0xcc));
    }

    let pef = synthetic_pef_with_import(b"Microseconds");
    let mut loaded = load_pef_application(&pef).unwrap();
    let microseconds_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(microseconds_ptr, vec![0xdd; 4]);
    loaded.cpu.gpr[3] = microseconds_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u32_be(microseconds_ptr),
        Some(0xdddd_dddd)
    );

    let pef = synthetic_pef_with_import(b"GetDateTime");
    let mut loaded = load_pef_application(&pef).unwrap();
    let secs_ptr = PPC_DATA_BASE + 0x1180;
    loaded.memory.add_region(secs_ptr, vec![0xbb; 2]);
    loaded.cpu.gpr[3] = secs_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u16_be(secs_ptr), Some(0xbbbb));

    let pef = synthetic_pef_with_import(b"GetNextEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let event_ptr = PPC_DATA_BASE + 0x1200;
    loaded.memory.add_region(event_ptr, vec![0xee; 4]);
    loaded.cpu.gpr[3] = 0xffff;
    loaded.cpu.gpr[4] = event_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u32_be(event_ptr), Some(0xeeee_eeee));
}

#[test]
fn import_bindings_classify_event_manager_imports() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetNextEvent"),
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::GetNextEvent)
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "WaitNextEvent"),
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::WaitNextEvent)
    );
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "WaitNextEvent"),
        PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::WaitNextEvent)
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetOSEvent"),
        PpcImportDispatcherTarget::GetOSEvent
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "OSEventAvail"),
        PpcImportDispatcherTarget::OSEventAvail
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PostEvent"),
        PpcImportDispatcherTarget::PostEvent
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "Button"),
        PpcImportDispatcherTarget::Button
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetKeys"),
        PpcImportDispatcherTarget::GetKeys
    );
}

#[test]
fn hle_import_runner_handles_get_keys() {
    let pef = synthetic_pef_with_import(b"GetKeys");
    let mut loaded = load_pef_application(&pef).unwrap();
    let key_map_ptr = PPC_DATA_BASE + 0x1000;
    loaded
        .memory
        .add_region(key_map_ptr, vec![0xaa; PPC_KEY_MAP_SIZE as usize]);
    loaded.cpu.gpr[3] = key_map_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    for offset in 0..PPC_KEY_MAP_SIZE {
        assert_eq!(loaded.memory.read_u8(key_map_ptr + offset), Some(0));
    }

    let pef = synthetic_pef_with_import(b"GetKeys");
    let mut loaded = load_pef_application(&pef).unwrap();
    let key_map_ptr = PPC_DATA_BASE + 0x1000;
    let mut input = PpcInputSnapshot::default();
    input.key_map[(PPC_KEY_LEFT / 8) as usize] |= 1u8 << (PPC_KEY_LEFT % 8);
    loaded.set_input_snapshot(input);
    loaded
        .memory
        .add_region(key_map_ptr, vec![0; PPC_KEY_MAP_SIZE as usize]);
    loaded.cpu.gpr[3] = key_map_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_ne!(
        loaded
            .memory
            .read_u8(key_map_ptr + u32::from(PPC_KEY_LEFT / 8))
            .unwrap()
            & (1u8 << (PPC_KEY_LEFT % 8)),
        0
    );
}

#[test]
fn extended_keyboard_keys_hold_and_release_in_getkeys_and_low_memory() {
    use crate::memory::globals::addr;

    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetKeys")).unwrap();
    let keys_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(keys_ptr, vec![0xaa; 16]);
    let mut input = PpcInputSnapshot::default();

    for pressed in [true, false] {
        for key in [123u8, 124, 58, 55] {
            let byte = usize::from(key / 8);
            let mask = 1 << (key % 8);
            if pressed {
                input.key_map[byte] |= mask;
            } else {
                input.key_map[byte] &= !mask;
            }
            loaded.set_input_snapshot(input);
            loaded.cpu.gpr[3] = keys_ptr;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::GetKeys);
            for (offset, expected) in input.key_map.iter().copied().enumerate() {
                assert_eq!(
                    loaded.memory.read_u8(keys_ptr + offset as u32),
                    Some(expected)
                );
                assert_eq!(
                    loaded.memory.read_u8(addr::KEY_MAP_LM + offset as u32),
                    Some(expected)
                );
            }
            assert_eq!(loaded.memory.read_u8(addr::KBD_TYPE), Some(2));
        }
    }
}

#[test]
fn hle_run_mirrors_shared_process_input_into_powerpc_low_memory() {
    use crate::memory::globals::addr;

    let mut loaded = load_pef_application(&synthetic_pef()).unwrap();
    let mut key_map = [0; PPC_KEY_MAP_SIZE as usize];
    key_map[2] = 0x20;
    loaded.process_input.set_key_map_snapshot(key_map);
    loaded.process_input.set_mouse_state((115, 210), true);

    let _ = loaded.run_with_hle_imports(0);

    assert_eq!(loaded.memory.read_u8(addr::MB_STATE), Some(0));
    assert_eq!(loaded.memory.read_u8(addr::KEY_MAP_LM + 2), Some(0x20));
    assert_eq!(loaded.memory.read_u16_be(addr::MOUSE_LOC2), Some(115));
    assert_eq!(loaded.memory.read_u16_be(addr::MOUSE_LOC2 + 2), Some(210));
}

#[test]
fn wait_next_event_charges_toolbox_time_without_losing_queued_input() {
    let pef = synthetic_pef_with_import(b"WaitNextEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let event_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(event_ptr, vec![0; 16]);
    loaded.cpu.gpr[3] = u32::from(u16::MAX);
    loaded.cpu.gpr[4] = event_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    let empty = loaded.run_with_hle_imports(64);
    assert_eq!(empty.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert!(
        ppc_run_result_cycles(empty.result) > 64,
        "the Toolbox call must consume guest time"
    );

    loaded.set_event_queue([PpcQueuedEvent {
        what: 1,
        message: 0,
        when: 0,
        where_v: 120,
        where_h: 180,
        modifiers: 0,
    }]);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = u32::from(u16::MAX);
    loaded.cpu.gpr[4] = event_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    let input = loaded.run_with_hle_imports(64);
    assert_eq!(input.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u16_be(event_ptr), Some(1));
    assert!(loaded.event_queue().is_empty());
    assert!(ppc_run_result_cycles(input.result) > 64);
}

#[test]
fn input_polls_observe_changes_without_snapshotting_unrelated_handles() {
    for import in [b"GetKeys".as_slice(), b"Button".as_slice(), b"TickCount".as_slice()] {
        let pef = synthetic_pef_with_import(import);
        let mut loaded = load_pef_application(&pef).unwrap();
        for _ in 0..64 {
            assert_ne!(loaded.process_memory_manager.0.borrow_mut()
                .new_native_handle(&mut loaded.memory, 32, true), 0);
        }
        let key_map = PPC_HEAP_BASE + 0x18000;
        loaded.memory.add_region(key_map, vec![0xaa; 16]);
        loaded.set_clock_cycle_timing(1_000_000, 0);
        for down in [true, false] {
            let mut input = PpcInputSnapshot::default();
            input.mouse_button = down;
            input.key_map[7] = if down { 0x80 } else { 0 };
            loaded.set_input_snapshot(input);
            loaded.set_tick_count(42);
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.gpr[3] = key_map;
            let snapshots = super::super::dispatch_imports::handle_snapshot_count;
            let before = snapshots();
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(snapshots(), before);
            match import {
                b"GetKeys" => assert_eq!(loaded.memory.read_u8(key_map + 7), Some(if down { 0x80 } else { 0 })),
                b"Button" => assert_eq!(loaded.cpu.gpr[3], u32::from(down)),
                b"TickCount" => assert_eq!(loaded.cpu.gpr[3], 42),
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn hot_toolbox_fast_paths_skip_handle_snapshot() {
    let snapshots = super::super::dispatch_imports::handle_snapshot_count;
    for import in [
        &b"SystemTask"[..],
        b"GetMainDevice",
        b"SetEventMask",
        b"InitCursor",
        b"GetMouse",
        b"SetPort",
        b"SetGWorld",
        b"SetEmptyRgn",
        b"TEIdle",
        b"IsDialogEvent",
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(import)).expect("load");
        let scratch = loaded.stack_pointer.saturating_sub(64);
        loaded.cpu.gpr[3] = match import {
            b"SetEventMask" => 0x00FF,
            b"GetMouse" => scratch,
            b"SetPort" | b"SetGWorld" => PPC_MAIN_GWORLD,
            _ => 0,
        };
        loaded.cpu.gpr[4] = 0;
        let before = snapshots();
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1, "import {:?}", std::str::from_utf8(import));
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(snapshots(), before, "import {:?} should skip handle snapshot", std::str::from_utf8(import));
        match import {
            b"GetMainDevice" => assert_eq!(loaded.cpu.gpr[3], PPC_MAIN_GDEVICE),
            b"SetEventMask" => {
                assert_eq!(
                    loaded.memory.read_u16_be(crate::memory::globals::addr::SYS_EVT_MASK),
                    Some(0x00FF)
                );
            }
            b"IsDialogEvent" => assert_eq!(loaded.cpu.gpr[3], 0),
            _ => {}
        }
    }
}

#[test]
fn mouse_and_region_outputs_reconcile_window_links_before_guest_execution_resumes() {
    let front = PPC_DATA_BASE + 0x2000;
    let back = PPC_DATA_BASE + 0x2400;
    let link = front + PPC_CWINDOW_NEXT_WINDOW_OFFSET;
    for name in [b"GetMouse".as_slice(), b"SetEmptyRgn".as_slice()] {
        let mut app = load_pef_application(&synthetic_pef_with_import(name)).unwrap();
        app.memory.add_region(0, vec![0; 0x2000]);
        app.memory.add_region(front, vec![0; 0x200]);
        app.memory.add_region(back, vec![0; 0x200]);
        app.memory.write_u32_be(0x09d6, front).unwrap();
        app.memory.write_u32_be(link, back).unwrap();
        app.window_list.with_mut(|windows| windows.extend([front, back]));

        let pc = PPC_CODE_BASE + 0x400;
        let call = 0x4800_0001 | (app.imports[0].trap_pc.wrapping_sub(pc + 4) & 0x03ff_fffc);
        let words = [
            0x7e88_02a6, // mflr r20
            call,
            0x8155_0000, // lwz r10,0(r21), immediately after the import
            0x7e88_03a6, // mtlr r20
            0x4e80_0020, // blr
        ];
        app.memory.add_region(pc, words.into_iter().flat_map(u32::to_be_bytes).collect());
        app.cpu.pc = pc;
        app.cpu.lr = PPC_HALT_PC;
        app.cpu.gpr[3] = 0;
        app.cpu.gpr[4] = 0;
        if name == b"SetEmptyRgn" {
            let handle = PPC_DATA_BASE + 0x2800;
            app.memory.add_region(handle, link.to_be_bytes().to_vec());
            app.cpu.gpr[3] = handle;
        } else {
            app.cpu.gpr[3] = link;
        }
        app.cpu.gpr[21] = link;
        assert_eq!(app.run_with_hle_imports(64).handled_import_count, 1);
        assert_eq!(app.cpu.gpr[10], back, "{name:?} output");
    }
}

#[test]
fn os_queue_polls_and_flush_respect_application_events() {
    use PpcImportDispatcherTarget::{
        FlushEvents, GetOSEvent, OSEventAvail, PostEvent, SetEventMask,
    };
    let pef = synthetic_pef_with_import(b"PostEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(ptr, vec![0; 16]);
    loaded.cpu.gpr[3] = u16::MAX.into();
    run_test_import(&mut loaded, SetEventMask);
    for (kind, message) in [(13, 71), (12, 82), (13, 93)] {
        loaded.cpu.gpr[3] = kind;
        loaded.cpu.gpr[4] = message;
        run_test_import(&mut loaded, PostEvent);
        assert_eq!(loaded.cpu.gpr[3], 0);
    }

    // A peek leaves the first posted event available for the next read.
    for target in [OSEventAvail, GetOSEvent] {
        loaded.cpu.gpr[3] = 1 << 13;
        loaded.cpu.gpr[4] = ptr;
        run_test_import(&mut loaded, target);
        assert_eq!(loaded.cpu.gpr[3], 1);
        assert_eq!(loaded.memory.read_u16_be(ptr).unwrap(), 13);
        assert_eq!(loaded.memory.read_u32_be(ptr + 2).unwrap(), 71);
    }

    loaded.cpu.gpr[3] = 1 << 12;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, FlushEvents);
    loaded.cpu.gpr[3] = (1 << 12) | (1 << 13);
    loaded.cpu.gpr[4] = ptr;
    run_test_import(&mut loaded, GetOSEvent);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u32_be(ptr + 2).unwrap(), 93);
}
