use super::*;

    fn invoke_worker_interrupt_for_test(loaded: &mut PpcLoadedApp, kind: u8) -> PpcRunResult {
        const OUTPUT: u32 = PPC_DATA_BASE + 0x3000;
        const VECTOR: u32 = PPC_DATA_BASE + 0x4000;
        match kind {
            0 => {
                loaded
                    .run_timer_callback(OUTPUT, VECTOR, 64, false, false, None, None)
                    .invocation
                    .result
            }
            1 => {
                loaded
                    .run_vbl_callback(OUTPUT, VECTOR, 64, false, false, None, None)
                    .invocation
                    .result
            }
            2 => {
                loaded
                    .run_sound_completion_callback(
                        PpcSoundCompletionRecord {
                            file_playback_index: 0,
                            channel: OUTPUT,
                            completion: VECTOR,
                            command: Some(PpcSndCommandRecord {
                                channel: OUTPUT,
                                command: 13,
                                param1: 7,
                                param2: 42,
                            }),
                            tick: 0,
                            instruction_count: 0,
                            scheduled_tick: 0,
                            scheduled_instruction_count: 0,
                        },
                        64,
                        false,
                        false,
                    )
                    .invocation
                    .result
            }
            3 => {
                loaded
                    .run_sound_doubleback_callback(
                        PpcSoundDoubleBackRecord {
                            architecture: CallbackTaskArchitecture::PowerPc,
                            channel: OUTPUT,
                            header: 0,
                            exhausted_buffer: 0,
                            exhausted_buffer_index: 0,
                            callback: VECTOR,
                            tick: 0,
                            instruction_count: 0,
                        },
                        64,
                        false,
                        false,
                    )
                    .invocation
                    .result
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn interrupt_callbacks_preserve_time_base_on_return_fault_and_cycle_limit() {
        const OUTPUT: u32 = PPC_DATA_BASE + 0x3000;
        const VECTOR: u32 = PPC_DATA_BASE + 0x4000;
        const ENTRY: u32 = PPC_CODE_BASE + 0x2000;
        const START: u64 = 0xffff_fffc;
        for kind in 0..4 {
            for outcome in 0..3 {
                let mut loaded = load_pef_application(&synthetic_pef()).unwrap();
                loaded.memory.add_region(OUTPUT, vec![0; 8]);
                loaded.memory.add_region(VECTOR, vec![0; 8]);
                loaded.memory.write_u32_be(VECTOR, ENTRY).unwrap();
                loaded
                    .memory
                    .write_u32_be(VECTOR + 4, PPC_DATA_BASE)
                    .unwrap();
                // Cross the lower-word carry boundary, then let the callback
                // publish both time-base halves before returning or stopping.
                let mut code = vec![0x6000_0000; 4];
                code.extend([
                    xfx_form(31, 5, 268, 371), // mftb r5
                    d_form_u(36, 5, 3, 0),
                    xfx_form(31, 6, 269, 371), // mftbu r6
                    d_form_u(36, 6, 3, 4),
                    match outcome {
                        0 => BLR,
                        1 => d_form_u(32, 8, 20, 0), // unmapped load
                        _ => 0x4800_0000,            // b .
                    },
                ]);
                loaded
                    .memory
                    .add_region(ENTRY, code.into_iter().flat_map(u32::to_be_bytes).collect());
                loaded.cpu.gpr[20] = 0xdead_0000;
                loaded.cpu.fpr[20] = 0x4009_21fb_5444_2d18;
                loaded.cpu.cr = 0x1357_2468;
                loaded.cpu.fpscr = 0x1020_3040;
                loaded.cpu.msr = 0x5060_7080;
                loaded.cpu.alignment_policy = PpcAlignmentPolicy::EmulateData;
                loaded.cpu.set_time_base(START);
                establish_loaded_reservation(&mut loaded, OUTPUT);
                let saved = loaded.cpu.clone();
                let result = invoke_worker_interrupt_for_test(&mut loaded, kind);
                match outcome {
                    0 => assert!(matches!(result, PpcRunResult::Halted { .. })),
                    1 => assert!(matches!(
                        result,
                        PpcRunResult::MemoryFault {
                            addr: 0xdead_0000,
                            ..
                        }
                    )),
                    _ => assert!(matches!(result, PpcRunResult::CycleLimit { .. })),
                }
                let observed = (u64::from(loaded.memory.read_u32_be(OUTPUT + 4).unwrap()) << 32)
                    | u64::from(loaded.memory.read_u32_be(OUTPUT).unwrap());
                assert!(observed > START);
                let elapsed = loaded.cpu.time_base();
                assert!(
                    elapsed >= observed,
                    "callback family {kind}, outcome {outcome} rewound time"
                );
                assert!(elapsed >= START + ppc_run_result_cycles(result));
                assert_eq!(loaded.cpu.pc, saved.pc);
                assert_eq!(loaded.cpu.gpr, saved.gpr);
                assert_eq!(loaded.cpu.fpr, saved.fpr);
                assert_eq!(loaded.cpu.cr, saved.cr);
                assert_eq!(loaded.cpu.lr, saved.lr);
                assert_eq!(loaded.cpu.ctr, saved.ctr);
                assert_eq!(loaded.cpu.xer, saved.xer);
                assert_eq!(loaded.cpu.fpscr, saved.fpscr);
                assert_eq!(loaded.cpu.msr, saved.msr);
                assert_eq!(loaded.cpu.alignment_policy, saved.alignment_policy);
                assert_eq!(loaded.cpu.reservation_address(), None);
                // The resumed caller observes that same elapsed time through
                // guest instructions, rather than only a host-side accessor.
                loaded.cpu.step_instruction(xfx_form(31, 11, 268, 371));
                assert_eq!(loaded.cpu.gpr[11], elapsed as u32);
                loaded.cpu.step_instruction(xfx_form(31, 12, 269, 371));
                assert_eq!(loaded.cpu.gpr[12], ((elapsed + 1) >> 32) as u32);
            }
        }
    }

    #[test]
    fn interrupt_callbacks_retain_wrapped_live_engine_time() {
        const VECTOR: u32 = PPC_DATA_BASE + 0x4000;
        const ENTRY: u32 = PPC_CODE_BASE + 0x2000;
        for kind in 0..4 {
            let mut loaded = load_pef_application(&synthetic_pef()).unwrap();
            loaded.memory.add_region(VECTOR, vec![0; 8]);
            loaded.memory.write_u32_be(VECTOR, ENTRY).unwrap();
            loaded
                .memory
                .write_u32_be(VECTOR + 4, PPC_DATA_BASE)
                .unwrap();
            loaded.memory.add_region(ENTRY, BLR.to_be_bytes().to_vec());
            loaded.cpu.set_time_base(u64::MAX);

            let result = invoke_worker_interrupt_for_test(&mut loaded, kind);
            assert!(matches!(result, PpcRunResult::Halted { cycles: 1, .. }), "{kind}");
            assert_eq!(loaded.cpu.time_base(), 0, "callback family {kind}");
            assert_eq!(
                loaded
                    .cpu
                    .step(&mut loaded.memory, xfx_form(31, 11, 268, 371)),
                ppc::PpcStepResult::Stepped
            );
            assert_eq!(loaded.cpu.gpr[11], 0, "callback family {kind}");
            assert_eq!(loaded.cpu.time_base(), 1, "callback family {kind}");
        }
    }

    #[test]
    fn interrupt_callbacks_restore_the_interrupted_private_import_continuation() {
        const VECTOR: u32 = PPC_DATA_BASE + 0x4000;
        const ENTRY: u32 = PPC_CODE_BASE + 0x2000;
        const TRAP: u32 = PPC_CODE_BASE + 0x3000;
        const RETURN: u32 = PPC_CODE_BASE + 0x3100;
        const FINAL: u32 = PPC_CODE_BASE + 0x3200;
        for kind in 0..4 {
            let mut loaded = load_pef_application(&synthetic_pef()).unwrap();
            loaded.memory.add_region(VECTOR, vec![0; 8]);
            loaded.memory.write_u32_be(VECTOR, ENTRY).unwrap();
            loaded
                .memory
                .write_u32_be(VECTOR + 4, PPC_DATA_BASE)
                .unwrap();
            loaded.memory.add_region(ENTRY, BLR.to_be_bytes().to_vec());
            crate::guest_call::seed_pending_native_import_context(
                &mut loaded.cpu,
                &mut loaded.memory,
                TRAP,
                RETURN,
                0xaaaa_0002,
                RETURN,
                FINAL,
                0xbbbb_0002,
                PpcNativeReturnGpr3::Set(0xcccc_0003),
            );
            let result = invoke_worker_interrupt_for_test(&mut loaded, kind);
            assert!(matches!(result, PpcRunResult::Halted { cycles: 1, .. }));
            assert_eq!(loaded.cpu.pc, RETURN);
            assert_eq!(
                loaded.cpu.run_with_imports(
                    &mut loaded.memory,
                    2,
                    FINAL,
                    0,
                    0,
                    |_, _, _| unreachable!()
                ),
                PpcRunResult::Halted {
                    pc: FINAL,
                    cycles: 1
                }
            );
            assert_eq!(
                (loaded.cpu.gpr[2], loaded.cpu.gpr[3]),
                (0xbbbb_0002, 0xcccc_0003)
            );
            assert_eq!(
                loaded.cpu.run_with_imports(
                    &mut loaded.memory,
                    2,
                    FINAL,
                    0,
                    0,
                    |_, _, _| unreachable!()
                ),
                PpcRunResult::Halted {
                    pc: FINAL,
                    cycles: 0
                }
            );
        }
    }

    /// Rebel Assault II runs its movie decoder on a stack it keeps in its own
    /// data section. Time Manager, VBL and sound interrupts that arrive there
    /// must still run below that stack's Red Zone; refusing them stopped the
    /// game's timers for good at its first fade.
    #[test]
    fn interrupt_callbacks_run_on_an_application_allocated_stack() {
        const OUTPUT: u32 = PPC_DATA_BASE + 0x3000;
        const VECTOR: u32 = PPC_DATA_BASE + 0x4000;
        const PRIVATE_STACK: u32 = PPC_DATA_BASE + 0x8000;
        const PRIVATE_STACK_SIZE: u32 = 0x1000;
        const ENTRY: u32 = PPC_CODE_BASE + 0x2000;
        for kind in 0..4 {
            let mut loaded = load_pef_application(&synthetic_pef()).unwrap();
            loaded.memory.add_region(OUTPUT, vec![0; 4]);
            loaded.memory.add_region(VECTOR, vec![0; 8]);
            loaded.memory.write_u32_be(VECTOR, ENTRY).unwrap();
            loaded
                .memory
                .write_u32_be(VECTOR + 4, PPC_DATA_BASE)
                .unwrap();
            loaded.memory.add_region(
                ENTRY,
                [d_form_u(36, 1, 3, 0), BLR]
                    .into_iter()
                    .flat_map(u32::to_be_bytes)
                    .collect(),
            );
            loaded
                .memory
                .add_region(PRIVATE_STACK, vec![0; PRIVATE_STACK_SIZE as usize]);
            let private_sp = PRIVATE_STACK + PRIVATE_STACK_SIZE - 0x100;
            assert!(private_sp < loaded.stack_base);
            loaded.cpu.gpr[1] = private_sp;
            let protected_base = private_sp - PPC_INTERRUPT_RED_ZONE_SIZE;
            let protected = vec![0xa5; (PPC_INTERRUPT_RED_ZONE_SIZE + 64) as usize];
            loaded
                .memory
                .write_bytes(protected_base, &protected)
                .unwrap();
            let saved = loaded.cpu.clone();

            let result = invoke_worker_interrupt_for_test(&mut loaded, kind);

            assert!(
                matches!(result, PpcRunResult::Halted { .. }),
                "callback family {kind}: {result:?}"
            );
            let frame = ppc_interrupt_callback_stack_pointer(private_sp);
            assert_eq!(loaded.memory.read_u32_be(OUTPUT), Some(frame), "{kind}");
            assert_eq!(loaded.memory.read_u32_be(frame), Some(private_sp), "{kind}");
            assert_eq!(
                ppc_memory_read_bytes(&mut loaded.memory, protected_base, protected.len() as u32),
                Some(protected),
                "{kind}"
            );
            assert_eq!(loaded.cpu.gpr, saved.gpr, "{kind}");
            assert_eq!(loaded.cpu.pc, saved.pc, "{kind}");

            // A private stack whose Red Zone is not wholly writable is still
            // refused without touching memory or registers.
            let partial_sp = PRIVATE_STACK + 0x40;
            loaded.cpu.gpr[1] = partial_sp;
            let saved = loaded.cpu.clone();
            let result = invoke_worker_interrupt_for_test(&mut loaded, kind);
            assert!(
                matches!(result, PpcRunResult::MemoryFault { cycles: 0, .. }),
                "callback family {kind}: {result:?}"
            );
            assert_eq!(loaded.cpu.gpr, saved.gpr, "{kind}");
            assert_eq!(loaded.cpu.pc, saved.pc, "{kind}");
        }
    }

    #[test]
    fn interrupt_callbacks_protect_worker_frames_and_refuse_exhausted_stacks() {
        use crate::guest_call::ExecutionTaskId;
        const MADE: u32 = PPC_DATA_BASE + 0x2000;
        const OUTPUT: u32 = PPC_DATA_BASE + 0x3000;
        const VECTOR: u32 = PPC_DATA_BASE + 0x4000;
        const ENTRY: u32 = PPC_CODE_BASE + 0x2000;
        for kind in 0..4 {
            let mut loaded =
                load_pef_application(&synthetic_pef_with_import(b"NewThread")).unwrap();
            loaded.memory.add_region(MADE, vec![0; 4]);
            loaded.cpu.gpr[3] = 1;
            loaded.cpu.gpr[4] = PPC_CODE_BASE;
            loaded.cpu.gpr[5] = 17;
            loaded.cpu.gpr[6] = 4096;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = 0;
            loaded.cpu.gpr[9] = MADE;
            loaded.run_with_hle_imports(64);
            assert_eq!(loaded.cpu.gpr[3], 0);
            let worker = ExecutionTaskId::from_thread_id(loaded.memory.read_u32_be(MADE).unwrap());
            assert!(loaded.toolbox_startup.execution.calls()
                .yield_native_thread(&mut loaded.cpu, worker.thread_id())
                .unwrap());
            let storage = loaded.guest_calls().thread_storage(worker).unwrap();
            let worker_sp = loaded.cpu.gpr[1];
            assert!(worker_sp < loaded.stack_base);
            loaded.memory.add_region(OUTPUT, vec![0; 4]);
            loaded.memory.add_region(VECTOR, vec![0; 8]);
            loaded.memory.write_u32_be(VECTOR, ENTRY).unwrap();
            loaded
                .memory
                .write_u32_be(VECTOR + 4, PPC_DATA_BASE)
                .unwrap();
            // Store the callback SP for observation, then overwrite a parameter
            // slot. This must never touch the interrupted frame or Red Zone.
            loaded.memory.add_region(
                ENTRY,
                [
                    d_form_u(36, 1, 3, 0),
                    d_form_u(36, 3, 1, PPC_PARAMETER_AREA_OFFSET as u16),
                    BLR,
                ]
                .into_iter()
                .flat_map(u32::to_be_bytes)
                .collect(),
            );
            loaded
                .memory
                .add_region(storage.stack_base - 512, vec![0x5a; 512]);
            loaded
                .memory
                .add_region(storage.stack_limit, vec![0x5a; 128]);
            for invalid_sp in [storage.stack_base + 128, storage.stack_limit + 16, 16] {
                loaded.cpu.gpr[1] = invalid_sp;
                establish_loaded_reservation(&mut loaded, OUTPUT);
                let saved = loaded.cpu.clone();
                let frame = ppc_interrupt_callback_stack_pointer(invalid_sp);
                let before = ppc_memory_read_bytes(&mut loaded.memory, frame, 64);
                let result = invoke_worker_interrupt_for_test(&mut loaded, kind);
                assert_eq!(
                    result,
                    PpcRunResult::MemoryFault {
                        pc: saved.pc,
                        addr: frame,
                        was_write: true,
                        cycles: 0,
                    },
                    "callback family {kind}"
                );
                assert_eq!(ppc_memory_read_bytes(&mut loaded.memory, frame, 64), before);
                assert_eq!(loaded.memory.read_u32_be(OUTPUT), Some(0));
                assert_eq!(loaded.cpu.gpr, saved.gpr);
                assert_eq!(loaded.cpu.fpr, saved.fpr);
                assert_eq!(loaded.cpu.pc, saved.pc);
                assert_eq!(loaded.cpu.lr, saved.lr);
                assert_eq!(loaded.cpu.cr, saved.cr);
                assert_eq!(loaded.cpu.time_base(), saved.time_base());
                assert_eq!(loaded.cpu.reservation_address(), saved.reservation_address());
                assert_eq!(loaded.guest_calls().current_task(), worker);
            }
            loaded.cpu.gpr[1] = worker_sp;
            // A valid SP is insufficient when only part of the frame is
            // writable. Refusal must not clear even the accessible prefix.
            let frame = ppc_interrupt_callback_stack_pointer(worker_sp);
            establish_loaded_reservation(&mut loaded, OUTPUT);
            let memory = std::mem::replace(&mut loaded.memory, PpcSectionMem::new());
            loaded.memory.add_region(frame, vec![0x5a; 32]);
            let saved = loaded.cpu.clone();
            let result = invoke_worker_interrupt_for_test(&mut loaded, kind);
            assert!(matches!(
                result,
                PpcRunResult::MemoryFault { cycles: 0, .. }
            ));
            assert_eq!(
                ppc_memory_read_bytes(&mut loaded.memory, frame, 32),
                Some(vec![0x5a; 32])
            );
            assert_eq!(loaded.cpu.gpr, saved.gpr);
            assert_eq!(loaded.cpu.pc, saved.pc);
            assert_eq!(loaded.cpu.reservation_address(), saved.reservation_address());
            loaded.memory = memory;
            let protected_base = worker_sp - PPC_INTERRUPT_RED_ZONE_SIZE;
            let protected = vec![0xa5; (PPC_INTERRUPT_RED_ZONE_SIZE + 64) as usize];
            loaded
                .memory
                .write_bytes(protected_base, &protected)
                .unwrap();
            establish_loaded_reservation(&mut loaded, OUTPUT);
            let saved = loaded.cpu.clone();
            let result = invoke_worker_interrupt_for_test(&mut loaded, kind);
            assert!(
                matches!(result, PpcRunResult::Halted { .. }),
                "callback family {kind}: {result:?}"
            );
            let frame = ppc_interrupt_callback_stack_pointer(worker_sp);
            assert_eq!(loaded.memory.read_u32_be(OUTPUT), Some(frame));
            assert_eq!(loaded.memory.read_u32_be(frame), Some(worker_sp));
            assert_eq!(
                ppc_memory_read_bytes(&mut loaded.memory, protected_base, protected.len() as u32),
                Some(protected)
            );
            assert_eq!(loaded.cpu.gpr, saved.gpr);
            assert_eq!(loaded.cpu.pc, saved.pc);
            assert_eq!(loaded.cpu.reservation_address(), None);
            assert_eq!(loaded.guest_calls().current_task(), worker);
        }
    }

#[test]
fn hle_import_runner_handles_vinstall_success() {
    let pef = synthetic_pef_with_import(b"VInstall");
    let mut loaded = load_pef_application(&pef).unwrap();
    let task_ptr = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        16,
        true,
    );
    loaded.cpu.gpr[3] = task_ptr;
    loaded.memory.write_u16_be(task_ptr + 4, 1).unwrap();
    loaded.memory.write_u16_be(task_ptr + 10, 2).unwrap();
    loaded.memory.write_u16_be(task_ptr + 12, 3).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(task_ptr + 10), Some(5));
    assert_eq!(loaded.memory.read_u32_be(task_ptr), Some(0));

    let second_task_ptr = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        16,
        true,
    );
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = second_task_ptr;
    loaded.memory.write_u16_be(second_task_ptr + 4, 1).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(task_ptr), Some(second_task_ptr));
    assert_eq!(loaded.memory.read_u32_be(second_task_ptr), Some(0));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::VRemove;
    loaded.cpu.gpr[3] = task_ptr;
    loaded.memory.write_u16_be(task_ptr + 4, 1).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(second_task_ptr), Some(0));
}

#[test]
fn ppc_publish_tick_rejects_stale_candidate_after_guest_ticks_store() {
    use crate::memory::globals::addr;

    let mut loaded = load_pef_application(&synthetic_pef()).unwrap();
    loaded.set_tick_count(41);
    loaded
        .memory
        .write_u32_be(addr::TICKS, 7)
        .expect("direct guest Ticks store");

    // A native slice that started at 41 must not restore its old
    // candidate after guest code rewound the writable low-memory cell.
    assert_eq!(loaded.publish_tick(42), 7);
    assert_eq!(loaded.memory.read_u32_be(addr::TICKS), Some(7));
}

#[test]
fn ppc_timer_manager_schedules_and_invokes_native_callbacks() {
    let pef = synthetic_pef_with_import(b"InsTime");
    let mut loaded = load_pef_application(&pef).unwrap();
    let task_ptr = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        20,
        true,
    );
    let callback_entry = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        16,
        true,
    );
    // li r4, $1234; stw r4, 16(r3); blr
    loaded
        .memory
        .write_u32_be(callback_entry, 0x3880_1234)
        .unwrap();
    loaded
        .memory
        .write_u32_be(callback_entry + 4, 0x9083_0010)
        .unwrap();
    loaded.memory.write_u32_be(callback_entry + 8, BLR).unwrap();
    loaded
        .memory
        .write_u32_be(task_ptr + 6, callback_entry)
        .unwrap();

    loaded.cpu.gpr[3] = task_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.timer_tasks.len(), 1);
    assert!(!loaded.timer_tasks[0].active);
    assert_eq!(loaded.memory.read_u16_be(task_ptr + 4), Some(0));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::PrimeTime;
    loaded.cpu.gpr[3] = task_ptr;
    loaded.cpu.gpr[4] = 33;
    loaded.set_tick_count(10);
    loaded.set_clock_cycle_timing(1_000, 0);
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert!(loaded.timer_tasks[0].active);
    assert_eq!(loaded.timer_tasks[0].fire_at_tick, 12);
    assert_eq!(loaded.memory.read_u16_be(task_ptr + 4), Some(0x8000));
    assert!(loaded
        .fire_timer_tasks_for_ticks(10, 1, 8, 64, false, false)
        .is_empty());

    // Timer callbacks use the normal PPC halt return address (0) as
    // their synthetic LR.  That Halted result belongs to the callback;
    // the interrupted foreground CPU must be restored by the dispatcher.
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    let foreground_pc = loaded.cpu.pc;
    let probes = loaded.fire_timer_tasks_for_ticks(11, 1, 8, 64, false, false);

    assert_eq!(probes.len(), 1);
    assert_eq!(probes[0].invocation.task_ptr, task_ptr);
    assert_eq!(probes[0].invocation.end_r3, task_ptr);
    assert!(matches!(
        probes[0].invocation.result,
        PpcRunResult::Halted {
            pc: PPC_HALT_PC,
            ..
        }
    ));
    assert_eq!(probes[0].invocation.end_pc, PPC_HALT_PC);
    assert_eq!(loaded.cpu.pc, foreground_pc);
    assert_eq!(loaded.memory.read_u32_be(task_ptr + 16), Some(0x1234));
    assert_eq!(loaded.memory.read_u16_be(task_ptr + 4), Some(0));
    assert!(!loaded.timer_tasks[0].active);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::RmvTime;
    loaded.cpu.gpr[3] = task_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert!(loaded.timer_tasks.is_empty());
    assert_eq!(loaded.memory.read_u32_be(task_ptr), Some(0));
}

#[test]
fn ppc_timer_task_with_sub_tick_period_fires_several_times_per_tick() {
    // The Dig's PowerPC SMUSH player paces frames with a Time Manager task
    // that re-primes itself every 3333 microseconds (300 Hz). Delivering it
    // only once per 60 Hz tick ran its intro five times too slowly.
    let pef = synthetic_pef_with_import(b"InsTime");
    let mut loaded = load_pef_application(&pef).unwrap();
    let task_ptr = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        20,
        true,
    );
    let callback_entry = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        24,
        true,
    );
    let entry = loaded.entry_pc;
    // li r4, -3333; lis r12, entry@h; ori r12, r12, entry@l; mtctr r12; bctr
    // The entry stub calls the PrimeTime import with r3 = the task record.
    for (index, word) in [
        0x3880_0000 | u32::from((-3_333i16) as u16),
        0x3d80_0000 | (entry >> 16),
        0x618c_0000 | (entry & 0xffff),
        0x7d89_03a6,
        0x4e80_0420,
    ]
    .into_iter()
    .enumerate()
    {
        loaded
            .memory
            .write_u32_be(callback_entry + 4 * index as u32, word)
            .unwrap();
    }
    loaded
        .memory
        .write_u32_be(task_ptr + 6, callback_entry)
        .unwrap();
    loaded.cpu.gpr[3] = task_ptr;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.timer_tasks.len(), 1);

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::PrimeTime;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = task_ptr;
    loaded.cpu.gpr[4] = (-3_333i32) as u32;
    loaded.set_tick_count(10);
    loaded.set_clock_cycle_timing(1_000, 0);
    loaded.run_with_hle_imports(64);
    // 3333 us is 199,980 millionths of a tick.
    assert_eq!(loaded.timer_tasks[0].fire_at_subtick, 10_199_980);

    let probes = loaded.fire_timer_tasks_for_ticks(10, 1, 64, 256, false, false);
    assert_eq!(
        probes.len(),
        5,
        "deadlines 10.2, 10.4, 10.6, 10.8 and 11.0 ticks all fall in tick 11"
    );
    assert!(loaded.timer_tasks[0].active);
    assert_eq!(loaded.timer_tasks[0].fire_at_subtick, 11_199_880);
    assert_eq!(loaded.timer_tasks[0].fire_at_tick, 12);

    let probes = loaded.fire_timer_tasks_for_ticks(11, 1, 64, 256, false, false);
    assert_eq!(probes.len(), 5);
    assert_eq!(loaded.timer_tasks[0].fire_at_subtick, 12_199_780);
}

#[test]
fn ppc_timer_task_with_tiny_period_is_capped_per_tick() {
    let pef = synthetic_pef_with_import(b"InsTime");
    let mut loaded = load_pef_application(&pef).unwrap();
    let task_ptr = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        20,
        true,
    );
    let callback_entry = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        24,
        true,
    );
    let entry = loaded.entry_pc;
    // Re-prime with a one-microsecond delay from inside the callback.
    for (index, word) in [
        0x3880_ffff,
        0x3d80_0000 | (entry >> 16),
        0x618c_0000 | (entry & 0xffff),
        0x7d89_03a6,
        0x4e80_0420,
    ]
    .into_iter()
    .enumerate()
    {
        loaded
            .memory
            .write_u32_be(callback_entry + 4 * index as u32, word)
            .unwrap();
    }
    loaded
        .memory
        .write_u32_be(task_ptr + 6, callback_entry)
        .unwrap();
    loaded.cpu.gpr[3] = task_ptr;
    loaded.run_with_hle_imports(64);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::PrimeTime;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = task_ptr;
    loaded.cpu.gpr[4] = u32::MAX;
    loaded.set_tick_count(10);
    loaded.set_clock_cycle_timing(1_000, 0);
    loaded.run_with_hle_imports(64);

    let probes = loaded.fire_timer_tasks_for_ticks(10, 1, 100_000, 256, false, false);
    assert_eq!(probes.len(), 64);
    assert!(loaded.timer_tasks[0].active);
    // Left behind by the cap, the task resumes next tick from that tick's
    // start rather than replaying the whole backlog.
    let probes = loaded.fire_timer_tasks_for_ticks(11, 1, 100_000, 256, false, false);
    assert_eq!(probes.len(), 64);
    assert!(loaded.timer_tasks[0].fire_at_subtick >= 11_000_000);
}

#[test]
fn native_extended_timer_uses_process_owned_scheduling_metadata() {
    let pef = synthetic_pef_with_import(b"InsXTime");
    let mut native = load_pef_application(&pef).unwrap();
    let mut classic = TrapDispatcher::new();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    classic.attach_unconverted_process_services(&mut context);
    assert!(native
        .callback_scheduling
        .ptr_eq(&classic.callback_scheduling));

    let task = ppc_heap_alloc(
        &mut native.memory,
        test_heap_cursor!(native),
        test_heap_limit!(native),
        22,
        true,
    );
    native.memory.write_u32_be(task + 6, 0x1234_5678).unwrap();
    native.cpu.gpr[3] = task;
    native.run_with_hle_imports(64);
    assert!(native.timer_tasks[0].extended);
    assert!(classic.timer_tasks[0].extended);

    native.set_tick_count(100);
    native.set_clock_cycle_timing(1_000, 0);
    native.imports[0].dispatcher_target = PpcImportDispatcherTarget::PrimeTime;
    native.cpu.pc = native.entry_pc;
    native.cpu.lr = PPC_HALT_PC;
    native.cpu.gpr[3] = task;
    native.cpu.gpr[4] = (-5_000i32) as u32;
    native.run_with_hle_imports(64);
    assert_eq!(native.timer_tasks[0].fire_at_subtick, 100_300_000);
    assert_eq!(
        classic.callback_scheduling.extended_wakeup(task),
        Some(100_300_000)
    );
    assert_ne!(native.memory.read_u32_be(task + 14), Some(0));

    let detached = classic.callback_scheduling.clone();
    classic.callback_scheduling.set_primary_vbl_slot(7);
    classic.callback_scheduling.set_current_subtick(100_150_000);
    assert_eq!(native.callback_scheduling.primary_vbl_slot(), 7);

    native.imports[0].dispatcher_target = PpcImportDispatcherTarget::RmvTime;
    native.cpu.pc = native.entry_pc;
    native.cpu.lr = PPC_HALT_PC;
    native.cpu.gpr[3] = task;
    native.run_with_hle_imports(64);
    assert_eq!(native.memory.read_u32_be(task + 10), Some((-2_500i32) as u32));
    assert_eq!(detached.primary_vbl_slot(), 0);
    assert_eq!(detached.current_subtick(), 100_000_000);
}

#[test]
fn vbl_callback_receives_task_record_and_can_reschedule_itself() {
    let pef = synthetic_pef();
    let mut loaded = load_pef_application(&pef).unwrap();
    let task_ptr = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        16,
        true,
    );
    let callback_entry = ppc_heap_alloc(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        16,
        true,
    );
    // li r4, 2; sth r4, 10(r3); blr
    loaded
        .memory
        .write_u32_be(callback_entry, 0x3880_0002)
        .unwrap();
    loaded
        .memory
        .write_u32_be(callback_entry + 4, 0xb083_000a)
        .unwrap();
    loaded.memory.write_u32_be(callback_entry + 8, BLR).unwrap();
    loaded
        .memory
        .write_u32_be(task_ptr + 6, callback_entry)
        .unwrap();
    loaded.memory.write_u16_be(task_ptr + 10, 1).unwrap();
    loaded.vbl_tasks.push(PpcVblTaskRecord {
        task_ptr,
        architecture: CallbackTaskArchitecture::PowerPc,
        slot: None,
        pending: false,
    });

    let probes = loaded.fire_vbl_tasks_for_ticks(0, 3, 8, 64, false, false);

    assert_eq!(probes.len(), 2);
    assert!(probes.iter().all(|probe| {
        probe.invocation.task_ptr == task_ptr
            && probe.invocation.end_r3 == task_ptr
            && matches!(
                probe.invocation.result,
                PpcRunResult::Halted {
                    pc: PPC_HALT_PC,
                    ..
                }
            )
    }));
    assert_eq!(loaded.memory.read_u16_be(task_ptr + 10), Some(2));
    assert_eq!(
        *loaded.vbl_tasks,
        vec![PpcVblTaskRecord {
            task_ptr,
            architecture: CallbackTaskArchitecture::PowerPc,
            slot: None,
            pending: false,
        }]
    );
}

#[test]
fn native_callback_task_imports_mutate_the_attached_process_registry() {
    let mut native = load_pef_application(&synthetic_pef()).unwrap();
    let mut classic = TrapDispatcher::new();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    classic.attach_unconverted_process_services(&mut context);

    assert!(native.timer_tasks.ptr_eq(&classic.timer_tasks));
    assert!(native.vbl_tasks.ptr_eq(&classic.vbl_tasks));

    let timer = PPC_HEAP_BASE + 0x800;
    let vbl = timer + 0x20;
    native.memory.add_region(timer, vec![0; 0x40]);
    native.memory.write_u32_be(timer + 6, 0x1234_5678).unwrap();
    native.memory.write_u16_be(vbl + 4, 1).unwrap();
    native.memory.write_u16_be(vbl + 10, 2).unwrap();

    let timer_tasks = native.timer_tasks.shared_handle();
    let vbl_tasks = native.vbl_tasks.shared_handle();
    timer_tasks.with_mut(|timer_tasks| {
        ppc_install_time_task(
            &mut native.memory,
            timer_tasks,
            &native.callback_scheduling,
            timer,
            false,
        );
    });
    vbl_tasks.with_mut(|vbl_tasks| {
        ppc_install_vbl_task(&mut native.memory, vbl_tasks, vbl, None);
    });
    assert_eq!(classic.timer_tasks.len(), 1);
    assert_eq!(classic.vbl_tasks.len(), 1);
    assert_eq!(classic.timer_tasks[0].architecture, CallbackTaskArchitecture::PowerPc);
    assert_eq!(classic.vbl_tasks[0].architecture, CallbackTaskArchitecture::PowerPc);

    let detached_timers = classic.timer_tasks.clone();
    let detached_vbls = classic.vbl_tasks.clone();
    timer_tasks.with_mut(|timer_tasks| {
        ppc_remove_time_task(
            &mut native.memory,
            timer_tasks,
            &native.callback_scheduling,
            timer,
        );
    });
    assert_eq!(
        vbl_tasks.with_mut(|vbl_tasks| {
            ppc_remove_vbl_task(&mut native.memory, vbl_tasks, vbl)
        }),
        PPC_NO_ERR
    );

    assert!(classic.timer_tasks.is_empty());
    assert!(classic.vbl_tasks.is_empty());
    assert_eq!(detached_timers.len(), 1);
    assert_eq!(detached_vbls.len(), 1);
}
#[test]
fn virtual_tick_count_includes_cycle_phase_and_elapsed_cycles() {
    assert_eq!(ppc_virtual_tick_count(42, 1_000, 250, 749), 42);
    assert_eq!(ppc_virtual_tick_count(42, 1_000, 250, 750), 43);
    assert_eq!(ppc_virtual_tick_count(u32::MAX, 1_000, 0, 1_000), 0);
}

#[test]
fn tick_count_poll_fast_forward_requires_stable_caller_and_tick() {
    let mut cpu = PpcCpu::new();
    cpu.lr = 0x0103_4560;
    let mut idle_poll = PpcTickCountIdlePollState::default();

    for _ in 0..PPC_TICK_COUNT_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        assert_eq!(
            dispatch_tick_count_import(&cpu, 42, 500, Some(&mut idle_poll)),
            PpcImportAction::Return(42)
        );
    }
    assert_eq!(
        dispatch_tick_count_import(&cpu, 42, 500, Some(&mut idle_poll)),
        PpcImportAction::ReturnWithExtraCycles(42, 499)
    );

    cpu.lr = 0x0103_4600;
    assert_eq!(
        dispatch_tick_count_import(&cpu, 42, 400, Some(&mut idle_poll)),
        PpcImportAction::Return(42),
        "a different polling caller must restart detection"
    );
    assert_eq!(idle_poll.repeat_count, 1);

    assert_eq!(
        dispatch_tick_count_import(&cpu, 43, 1_000, Some(&mut idle_poll)),
        PpcImportAction::Return(43),
        "a new TickCount value must restart detection"
    );
    assert_eq!(
        idle_poll.context.as_ref().map(|(lr, tick, _)| (*lr, *tick)),
        Some((cpu.lr, 43))
    );
    assert_eq!(idle_poll.repeat_count, 1);

    idle_poll.reset();
    assert_eq!(
        dispatch_tick_count_import(&cpu, 43, 500, Some(&mut idle_poll)),
        PpcImportAction::Return(43),
        "an intervening non-TickCount import must restart detection"
    );

    for _ in 0..=PPC_TICK_COUNT_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        assert_eq!(
            dispatch_tick_count_import(&cpu, 43, 500, None),
            PpcImportAction::Return(43),
            "exact dispatcher paths must not fast-forward TickCount"
        );
    }
}

#[test]
fn tick_count_poll_run_survives_input_polls_and_idle_movie_service_only() {
    let mut cpu = PpcCpu::new();
    cpu.lr = 0x0103_4560;
    let polled = |idle_poll: &mut PpcTickCountIdlePollState| {
        idle_poll.note_import(Some(&PpcImportDispatcherTarget::TickCount), 7, 3);
        dispatch_tick_count_import(&cpu, 42, 500, Some(idle_poll));
        idle_poll.repeat_count
    };

    for target in [
        PpcImportDispatcherTarget::GetKeys,
        PpcImportDispatcherTarget::GetMouse,
        PpcImportDispatcherTarget::Button,
        PpcImportDispatcherTarget::StillDown,
        PpcImportDispatcherTarget::MpYield,
        PpcImportDispatcherTarget::QtMoviesTask,
        PpcImportDispatcherTarget::EventAvail,
        PpcImportDispatcherTarget::OSEventAvail,
    ] {
        let mut idle_poll = PpcTickCountIdlePollState::default();
        idle_poll.note_import(None, 7, 3);
        assert_eq!(polled(&mut idle_poll), 1);
        idle_poll.note_import(Some(&target), 7, 3);
        assert_eq!(polled(&mut idle_poll), 2, "{target:?} keeps the run");
    }

    let mut idle_poll = PpcTickCountIdlePollState::default();
    idle_poll.note_import(None, 7, 3);
    assert_eq!(polled(&mut idle_poll), 1);
    idle_poll.note_import(Some(&PpcImportDispatcherTarget::Random), 7, 3);
    assert_eq!(polled(&mut idle_poll), 1, "any other import restarts detection");

    // A MoviesTask that drew or entered a callback has moved the epoch by
    // the time the next import is noted.
    assert_eq!(polled(&mut idle_poll), 2);
    idle_poll.note_import(Some(&PpcImportDispatcherTarget::QtMoviesTask), 7, 3);
    idle_poll.note_import(Some(&PpcImportDispatcherTarget::TickCount), 8, 3);
    assert_eq!(idle_poll.repeat_count, 0, "movie work restarts detection");
    dispatch_tick_count_import(&cpu, 42, 500, Some(&mut idle_poll));
    idle_poll.note_import(Some(&PpcImportDispatcherTarget::TickCount), 8, 3);
    dispatch_tick_count_import(&cpu, 42, 500, Some(&mut idle_poll));
    assert_eq!(idle_poll.repeat_count, 2, "and the new epoch is the baseline");

    // An EventAvail / OSEventAvail that returned an event or serviced work has
    // moved the event-avail work epoch by the time the next import is noted.
    idle_poll.note_import(Some(&PpcImportDispatcherTarget::EventAvail), 8, 3);
    idle_poll.note_import(Some(&PpcImportDispatcherTarget::TickCount), 8, 4);
    assert_eq!(idle_poll.repeat_count, 0, "event-avail work restarts detection");
    dispatch_tick_count_import(&cpu, 42, 500, Some(&mut idle_poll));
    idle_poll.note_import(Some(&PpcImportDispatcherTarget::TickCount), 8, 4);
    dispatch_tick_count_import(&cpu, 42, 500, Some(&mut idle_poll));
    assert_eq!(idle_poll.repeat_count, 2, "and the new event-avail epoch is the baseline");
}

#[test]
fn hle_import_runner_fast_forwards_tick_count_poll_to_boundary() {
    let pef = synthetic_pef_with_import(b"LMGetTicks");
    let mut loaded = load_pef_application(&pef).unwrap();
    let loop_pc = PPC_DATA_BASE + 0x1100;
    let trap_hi = (PPC_IMPORT_TRAP_BASE >> 16) as u16;
    let trap_lo = (PPC_IMPORT_TRAP_BASE & 0xffff) as u16;
    let mut loop_code = Vec::new();
    for word in [
        d_form_u(15, 12, 0, trap_hi),  // lis r12, trap@ha
        d_form_u(24, 12, 12, trap_lo), // ori r12, r12, trap@l
        xfx_form(31, 12, 9, 467),      // mtctr r12
        xl_form(19, 20, 0, 528, true), // bctrl
        0x4bff_fffc,                   // b -4
    ] {
        loop_code.extend_from_slice(&word.to_be_bytes());
    }
    loaded.memory.add_region(loop_pc, loop_code);
    loaded.cpu.pc = loop_pc;
    loaded.set_tick_count(42);
    loaded.set_clock_cycle_timing(1_000, 250);

    let probe = loaded.run_with_hle_imports(750);

    assert_eq!(ppc_run_result_cycles(probe.result), 750);
    assert_eq!(loaded.cpu.gpr[3], 42);
    assert!(
        probe.handled_import_count
            <= PPC_TICK_COUNT_IDLE_POLL_FAST_FORWARD_THRESHOLD.saturating_add(1),
        "poll loop executed {} imports instead of returning at the tick boundary",
        probe.handled_import_count
    );
}

#[test]
fn hle_import_runner_tick_count_poll_respects_smaller_slice_budget() {
    let pef = synthetic_pef_with_import(b"LMGetTicks");
    let mut loaded = load_pef_application(&pef).unwrap();
    let loop_pc = PPC_DATA_BASE + 0x1100;
    let trap_hi = (PPC_IMPORT_TRAP_BASE >> 16) as u16;
    let trap_lo = (PPC_IMPORT_TRAP_BASE & 0xffff) as u16;
    let mut loop_code = Vec::new();
    for word in [
        d_form_u(15, 12, 0, trap_hi),
        d_form_u(24, 12, 12, trap_lo),
        xfx_form(31, 12, 9, 467),
        xl_form(19, 20, 0, 528, true),
        0x4bff_fffc,
    ] {
        loop_code.extend_from_slice(&word.to_be_bytes());
    }
    loaded.memory.add_region(loop_pc, loop_code);
    loaded.cpu.pc = loop_pc;
    loaded.set_tick_count(42);
    loaded.set_clock_cycle_timing(1_000, 250);

    let probe = loaded.run_with_hle_imports(100);

    assert_eq!(ppc_run_result_cycles(probe.result), 100);
    assert_eq!(loaded.cpu.gpr[3], 42);
}

#[test]
fn hle_import_trace_keeps_tick_count_poll_exact() {
    let pef = synthetic_pef_with_import(b"LMGetTicks");
    let mut loaded = load_pef_application(&pef).unwrap();
    let loop_pc = PPC_DATA_BASE + 0x1100;
    let trap_hi = (PPC_IMPORT_TRAP_BASE >> 16) as u16;
    let trap_lo = (PPC_IMPORT_TRAP_BASE & 0xffff) as u16;
    let mut loop_code = Vec::new();
    for word in [
        d_form_u(15, 12, 0, trap_hi),
        d_form_u(24, 12, 12, trap_lo),
        xfx_form(31, 12, 9, 467),
        xl_form(19, 20, 0, 528, true),
        0x4bff_fffc,
    ] {
        loop_code.extend_from_slice(&word.to_be_bytes());
    }
    loaded.memory.add_region(loop_pc, loop_code);
    loaded.cpu.pc = loop_pc;
    loaded.set_tick_count(42);
    loaded.set_clock_cycle_timing(10_000, 0);

    let probe = loaded.run_with_hle_import_trace(1_000);

    assert_eq!(ppc_run_result_cycles(probe.result), 1_000);
    assert!(probe.handled_import_count > 100);
    assert_eq!(
        probe
            .import_trace
            .iter()
            .map(|entry| entry.repeat_count)
            .sum::<u64>(),
        u64::from(probe.handled_import_count)
    );
}

#[test]
fn hle_import_runner_does_not_accelerate_stateful_tick_count_loop() {
    let pef = synthetic_pef_with_import(b"LMGetTicks");
    let mut loaded = load_pef_application(&pef).unwrap();
    let loop_pc = PPC_DATA_BASE + 0x1100;
    let trap_hi = (PPC_IMPORT_TRAP_BASE >> 16) as u16;
    let trap_lo = (PPC_IMPORT_TRAP_BASE & 0xffff) as u16;
    let mut loop_code = Vec::new();
    for word in [
        d_form_u(15, 12, 0, trap_hi),  // lis r12, trap@ha
        d_form_u(24, 12, 12, trap_lo), // ori r12, r12, trap@l
        xfx_form(31, 12, 9, 467),      // mtctr r12
        xl_form(19, 20, 0, 528, true), // bctrl
        d_form_u(14, 4, 4, 1),         // addi r4,r4,1
        0x4bff_fff8,                   // b -8
    ] {
        loop_code.extend_from_slice(&word.to_be_bytes());
    }
    loaded.memory.add_region(loop_pc, loop_code);
    loaded.cpu.pc = loop_pc;
    loaded.set_tick_count(42);
    loaded.set_clock_cycle_timing(10_000, 0);

    let probe = loaded.run_with_hle_imports(1_000);

    assert_eq!(ppc_run_result_cycles(probe.result), 1_000);
    assert!(
        probe.handled_import_count > 100,
        "state-changing loop was incorrectly accelerated after {} imports",
        probe.handled_import_count
    );
    assert!(loaded.cpu.gpr[4] > 100);
}

#[test]
fn microseconds_poll_fast_forward_preserves_the_reported_clock() {
    let mut cpu = PpcCpu::new();
    cpu.lr = 0x0103_4560;
    cpu.gpr[3] = PPC_DATA_BASE + 0x1000;
    let mut memory = PpcSectionMem::new();
    memory.add_region(cpu.gpr[3], vec![0; 8]);
    let mut idle_poll_counts = HashMap::new();
    let microseconds = 0x1122_3344_5566_7788u64;

    for _ in 0..PPC_MICROSECONDS_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        assert_eq!(
            dispatch_microseconds_import(
                &cpu,
                &mut memory,
                microseconds,
                Some(&mut idle_poll_counts)
            ),
            PpcImportAction::ReturnPreserve
        );
    }
    assert_eq!(
        dispatch_microseconds_import(
            &cpu,
            &mut memory,
            microseconds,
            Some(&mut idle_poll_counts)
        ),
        PpcImportAction::ReturnPreserveWithExtraCycles(PPC_MICROSECONDS_IDLE_POLL_EXTRA_CYCLES)
    );
    assert_eq!(
        memory.read_u32_be(cpu.gpr[3]),
        Some((microseconds >> 32) as u32)
    );
    assert_eq!(
        memory.read_u32_be(cpu.gpr[3] + 4),
        Some(microseconds as u32)
    );

    cpu.lr = 0;
    assert_eq!(
        dispatch_microseconds_import(
            &cpu,
            &mut memory,
            microseconds,
            Some(&mut idle_poll_counts)
        ),
        PpcImportAction::ReturnPreserve
    );
    assert!(idle_poll_counts.is_empty());
}

#[test]
fn hle_import_runner_fast_forwards_microseconds_poll_loops() {
    let pef = synthetic_pef_with_import(b"Microseconds");
    let mut loaded = load_pef_application(&pef).unwrap();
    let microseconds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(microseconds_ptr, vec![0; 8]);
    loaded.cpu.gpr[3] = microseconds_ptr;
    let loop_pc = PPC_DATA_BASE + 0x1100;
    let trap_hi = (PPC_IMPORT_TRAP_BASE >> 16) as u16;
    let trap_lo = (PPC_IMPORT_TRAP_BASE & 0xffff) as u16;
    let mut loop_code = Vec::new();
    for word in [
        d_form_u(15, 12, 0, trap_hi),  // lis r12, trap@ha
        d_form_u(24, 12, 12, trap_lo), // ori r12, r12, trap@l
        xfx_form(31, 12, 9, 467),      // mtctr r12
        xl_form(19, 20, 0, 528, true), // bctrl
        0x4bff_fffc,                   // b -4
    ] {
        loop_code.extend_from_slice(&word.to_be_bytes());
    }
    loaded.memory.add_region(loop_pc, loop_code);
    loaded.cpu.pc = loop_pc;

    let probe = loaded.run_with_hle_imports(100_000);

    assert!(ppc_run_result_cycles(probe.result) >= 100_000);
    assert!(
        probe.handled_import_count
            <= PPC_MICROSECONDS_IDLE_POLL_FAST_FORWARD_THRESHOLD.saturating_add(20),
        "poll loop executed {} imports instead of charging guest cycles",
        probe.handled_import_count
    );
    assert_ne!(loaded.memory.read_u32_be(microseconds_ptr + 4), Some(0));
}

/// Run a guest loop that calls `import` forever for one slice of `cycles`.
fn run_event_poll_loop_slice(loaded: &mut PpcLoadedApp, loop_pc: u32, cycles: u64) -> u32 {
    loaded.cpu.pc = loop_pc;
    loaded.cpu.gpr[3] = 0; // event mask: nothing can be delivered
    loaded.cpu.gpr[4] = 0;
    loaded.run_with_hle_imports(cycles).handled_import_count
}

fn loaded_event_poll_loop(import: &[u8]) -> (PpcLoadedApp, u32) {
    let pef = synthetic_pef_with_import(import);
    let mut loaded = load_pef_application(&pef).unwrap();
    let loop_pc = PPC_DATA_BASE + 0x1100;
    let trap_hi = (PPC_IMPORT_TRAP_BASE >> 16) as u16;
    let trap_lo = (PPC_IMPORT_TRAP_BASE & 0xffff) as u16;
    let mut loop_code = Vec::new();
    for word in [
        d_form_u(15, 12, 0, trap_hi),  // lis r12, trap@ha
        d_form_u(24, 12, 12, trap_lo), // ori r12, r12, trap@l
        xfx_form(31, 12, 9, 467),      // mtctr r12
        xl_form(19, 20, 0, 528, true), // bctrl
        0x4bff_fffc,                   // b -4
    ] {
        loop_code.extend_from_slice(&word.to_be_bytes());
    }
    loaded.memory.add_region(loop_pc, loop_code);
    loaded.set_tick_count(100);
    loaded.set_clock_cycle_timing(1_000_000, 0);
    (loaded, loop_pc)
}

#[test]
fn hle_import_runner_ends_empty_event_poll_loops_once_per_slice_within_a_tick() {
    for import in [&b"GetNextEvent"[..], b"GetOSEvent"] {
        let name = String::from_utf8_lossy(import);
        let (mut loaded, loop_pc) = loaded_event_poll_loop(import);

        assert_eq!(
            run_event_poll_loop_slice(&mut loaded, loop_pc, 10_000),
            PPC_OS_EVENT_IDLE_POLL_FAST_FORWARD_THRESHOLD + 1,
            "{name}: the first slice of a tick polls up to the threshold"
        );
        assert_eq!(
            run_event_poll_loop_slice(&mut loaded, loop_pc, 10_000),
            1,
            "{name}: a later slice of the same tick ends at its first empty poll"
        );
        loaded.set_tick_count(101);
        assert_eq!(
            run_event_poll_loop_slice(&mut loaded, loop_pc, 10_000),
            PPC_OS_EVENT_IDLE_POLL_FAST_FORWARD_THRESHOLD + 1,
            "{name}: a new tick restarts detection"
        );
    }
}

#[test]
fn hle_import_runner_leaves_event_avail_poll_loops_running() {
    let (mut loaded, loop_pc) = loaded_event_poll_loop(b"EventAvail");
    assert!(
        run_event_poll_loop_slice(&mut loaded, loop_pc, 10_000) > 100,
        "only the dequeuing polls end the slice"
    );
}

#[test]
fn driver_services_uptime_uses_deterministic_virtual_clock() {
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "UpTime"),
        PpcImportDispatcherTarget::Microseconds
    );
    let pef = synthetic_pef_with_library_import(b"DriverServicesLib", b"UpTime");
    let mut loaded = load_pef_application(&pef).unwrap();
    let time_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(time_ptr, vec![0xaa; 8]);
    loaded.cpu.gpr[3] = time_ptr;
    loaded.set_tick_count(100);
    loaded.set_clock_cycle_timing(64, 0);

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u64_be(time_ptr),
        Some(ppc_virtual_microseconds(100, 64, 0, 4))
    );
}

#[test]
fn driver_services_absolute_time_converts_to_nanoseconds() {
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "AbsoluteToNanoseconds"),
        PpcImportDispatcherTarget::AbsoluteToNanoseconds
    );
    let pef = synthetic_pef_with_library_import(b"DriverServicesLib", b"AbsoluteToNanoseconds");
    let mut loaded = load_pef_application(&pef).unwrap();
    let output = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(output, vec![0xaa; 8]);
    loaded.cpu.gpr[3] = output;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = 2;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u64_be(output),
        Some(((1u64 << 32) | 2) * 1_000)
    );
}

#[test]
fn hle_import_runner_handles_delay_microseconds_and_tick_count() {
    assert_eq!(
        ppc_virtual_microseconds(100, 100, 25, 50),
        100 * PPC_MICROSECONDS_PER_TICK + 3 * PPC_MICROSECONDS_PER_TICK / 4
    );

    let pef = synthetic_pef_with_import(b"Delay");
    let mut loaded = load_pef_application(&pef).unwrap();
    let final_ticks_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(final_ticks_ptr, vec![0xaa; 4]);
    loaded.set_clock_cycle_timing(1_000_000, 0);
    loaded.set_tick_count(42);
    loaded.cpu.gpr[3] = 2;
    loaded.cpu.gpr[4] = final_ticks_ptr;

    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.result, PpcRunResult::CycleLimit { cycles: 64 });
    assert_eq!(loaded.cpu.pc, loaded.import_trap_base);
    assert_eq!(
        loaded.memory.read_u32_be(final_ticks_ptr),
        Some(0xaaaa_aaaa)
    );

    loaded.set_tick_count(43);
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.result, PpcRunResult::CycleLimit { cycles: 64 });

    loaded.set_tick_count(44);
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(final_ticks_ptr), Some(44));
    assert_eq!(loaded.toolbox_startup.delay_deadline, None);

    let pef = synthetic_pef_with_import(b"Microseconds");
    let mut loaded = load_pef_application(&pef).unwrap();
    let microseconds_ptr = PPC_DATA_BASE + 0x1000;
    let tick_count = 100u32;
    let cycles_per_tick = 64;
    let expected_usecs = ppc_virtual_microseconds(tick_count, cycles_per_tick, 0, 4);
    loaded.memory.add_region(microseconds_ptr, vec![0xaa; 8]);
    loaded.cpu.gpr[3] = microseconds_ptr;
    loaded.set_tick_count(tick_count);
    loaded.set_clock_cycle_timing(cycles_per_tick, 0);

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u32_be(microseconds_ptr),
        Some((expected_usecs >> 32) as u32)
    );
    assert_eq!(
        loaded.memory.read_u32_be(microseconds_ptr + 4),
        Some(expected_usecs as u32)
    );

    let pef = synthetic_pef_with_import(b"TickCount");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_tick_count(0x1234_5678);
    loaded.set_clock_cycle_timing(64, 0);

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0x1234_5678);
}

#[test]
fn driver_services_absolute_time_arithmetic_preserves_struct_abi() {
    for (symbol, first, second, expected) in [
        ("NanosecondsToAbsolute", 2_345_678u64, 0u64, 2_345u64),
        (
            "AddAbsoluteToAbsolute",
            (1u64 << 32) | 7,
            10u64,
            (1u64 << 32) | 17,
        ),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
            b"CarbonLib",
            symbol.as_bytes(),
        ))
        .unwrap();
        let output = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(output, vec![0xA5; 12]);
        loaded.cpu.gpr[3] = output;
        loaded.cpu.gpr[4] = (first >> 32) as u32;
        loaded.cpu.gpr[5] = first as u32;
        loaded.cpu.gpr[6] = (second >> 32) as u32;
        loaded.cpu.gpr[7] = second as u32;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], output);
        assert_eq!(loaded.memory.read_u64_be(output), Some(expected));
        assert_eq!(loaded.memory.read_u32_be(output + 8), Some(0xA5A5A5A5));
    }
}

#[test]
fn carbon_mp_delay_until_waits_for_virtual_deadline() {
    let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
        b"CarbonLib",
        b"MPDelayUntil",
    ))
    .unwrap();
    let expiration = PPC_DATA_BASE + 0x1000;
    loaded
        .memory
        .add_region(expiration, 50_000u64.to_be_bytes().to_vec());
    loaded.cpu.gpr[3] = expiration;
    let caller = loaded.cpu.lr;
    for now in [0, 49_999] {
        let action = dispatch_simple_hot_import_fast(
            &PpcImportDispatcherTarget::MPDelayUntil,
            &mut loaded.cpu,
            &mut loaded.memory,
            now,
        );
        assert!(matches!(action, Some(PpcImportAction::Yield(_))));
        assert_eq!(loaded.cpu.gpr[3], expiration);
        assert_eq!(loaded.cpu.lr, caller);
        assert_eq!(loaded.memory.read_u64_be(expiration), Some(50_000));
    }
    for now in [50_000, 80_000] {
        assert!(matches!(
            dispatch_simple_hot_import_fast(
                &PpcImportDispatcherTarget::MPDelayUntil,
                &mut loaded.cpu,
                &mut loaded.memory,
                now
            ),
            Some(PpcImportAction::Return(0))
        ));
    }
    loaded.cpu.gpr[3] = u32::MAX - 2;
    assert!(
        matches!(dispatch_simple_hot_import_fast(&PpcImportDispatcherTarget::MPDelayUntil, &mut loaded.cpu, &mut loaded.memory, 0), Some(PpcImportAction::Return(value)) if value == ppc_i16_result(PPC_PARAM_ERR))
    );
}

#[test]
fn carbon_mp_delay_until_retains_and_resumes_native_call() {
    let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
        b"CarbonLib",
        b"MPDelayUntil",
    ))
    .unwrap();
    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::MPDelayUntil
    );
    let expiration = PPC_DATA_BASE + 0x1000;
    loaded
        .memory
        .add_region(expiration, 50_000u64.to_be_bytes().to_vec());
    loaded.cpu.gpr[3] = expiration;
    loaded.set_clock_cycle_timing(1_000_000, 0);
    for tick in [0, 2, 3] {
        loaded.set_tick_count(tick);
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.result, PpcRunResult::CycleLimit { cycles: 64 });
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.pc, loaded.import_trap_base);
        assert_eq!(loaded.cpu.gpr[3], expiration);
        assert_eq!(loaded.memory.read_u64_be(expiration), Some(50_000));
    }
    loaded.set_tick_count(4);
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.cpu.pc, PPC_HALT_PC);
}

#[test]
fn sound_callback_slice_retains_command_and_resumes_before_restoring_caller() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TickCount")).unwrap();
    loaded.toolbox_startup.execution.calls().start_native_engine();
    assert!(loaded.toolbox_startup.execution.calls().bind_task_entry_isa(
        crate::guest_call::ExecutionTaskId::APPLICATION,
        crate::guest_procedure::GuestIsa::PowerPc,
    ));
    let code = PPC_CODE_BASE + 0x1000;
    let output = PPC_DATA_BASE + 0x3000;
    let vector = PPC_DATA_BASE + 0x4000;
    let words = [
        0x38c00014u32,
        0x38c6ffff,
        0x2c060000,
        0x4082fff8,
        0x3ca00000 | (output >> 16),
        0x60a50000 | (output & 0xffff),
        0x90650000,
        0x90850004,
        0x4e800020,
    ];
    loaded.memory.add_region(
        code,
        words.iter().flat_map(|word| word.to_be_bytes()).collect(),
    );
    loaded.memory.add_region(output, vec![0; 0x200]);
    loaded.memory.add_region(vector, vec![0; 8]);
    loaded.memory.write_u32_be(vector, code).unwrap();
    loaded.cpu.pc = PPC_HALT_PC;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0x12345678;
    let original = loaded.cpu.capture_execution_context();
    let channel = output + 0x100;
    let probe = loaded.run_sound_completion_callback(
        PpcSoundCompletionRecord {
            file_playback_index: 0,
            channel,
            completion: vector,
            command: Some(PpcSndCommandRecord {
                channel,
                command: 13,
                param1: 7,
                param2: 42,
            }),
            tick: 0,
            instruction_count: 0,
            scheduled_tick: 0,
            scheduled_instruction_count: 0,
        },
        4,
        false,
        false,
    );
    assert!(matches!(
        probe.invocation.result,
        PpcRunResult::CycleLimit { .. }
    ));
    assert!(loaded.parked_interrupt_callback.is_some());
    assert!(loaded.interrupt_continuation_ready());
    assert!(loaded.interrupts_masked());
    assert!(loaded.event_loop_timers_masked());
    assert_eq!(loaded.memory.read_u32_be(output), Some(0));
    let mut completed = false;
    for _ in 0..20 {
        let next = loaded.run_with_hle_imports(8);
        assert_eq!(next.unsupported_import_index, None);
        if loaded.parked_interrupt_callback.is_none() {
            completed = true;
            break;
        }
        assert!(matches!(next.result, PpcRunResult::CycleLimit { .. }));
    }
    assert!(completed, "finite callback must resume and retire");
    assert!(!loaded.interrupts_masked());
    assert_eq!(
        loaded.cpu.capture_execution_context().architectural(),
        original.architectural()
    );
    assert_eq!(loaded.memory.read_u32_be(output), Some(channel));
    let command = loaded.memory.read_u32_be(output + 4).unwrap();
    assert_eq!(loaded.memory.read_u16_be(command), Some(13));
    assert_eq!(loaded.memory.read_u16_be(command + 2), Some(7));
    assert_eq!(loaded.memory.read_u32_be(command + 4), Some(42));
}

#[test]
fn dtinstall_runs_the_deferred_task_with_its_parameter() {
    let pef = synthetic_pef_with_import(b"DTInstall");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let task_ptr = scratch;
    let tvector = scratch + 0x20;
    let code = scratch + 0x40;
    let result = scratch + 0x100;
    loaded.memory.add_region(scratch, vec![0; 0x200]);
    // lis r4, 0x0200; stw r3, 0x1100(r4); blr
    for (index, word) in [0x3c80_0200u32, 0x9064_1100, 0x4e80_0020]
        .into_iter()
        .enumerate()
    {
        loaded
            .memory
            .write_u32_be(code + 4 * index as u32, word)
            .unwrap();
    }
    loaded.memory.write_u32_be(tvector, code).unwrap();
    loaded
        .memory
        .write_u32_be(tvector + 4, loaded.rtoc)
        .unwrap();

    loaded.cpu.gpr[3] = task_ptr;
    loaded.memory.write_u16_be(task_ptr + 4, 1).unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DTInstall);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-2));

    loaded.memory.write_u16_be(task_ptr + 4, 7).unwrap();
    loaded.memory.write_u32_be(task_ptr + 8, tvector).unwrap();
    loaded
        .memory
        .write_u32_be(task_ptr + 12, 0x1234_5678)
        .unwrap();
    loaded.cpu.gpr[3] = task_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DTInstall);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(result), Some(0x1234_5678));
}

#[test]
fn empty_os_event_polls_end_at_the_next_tick_after_the_threshold() {
    let lr = 0x0103_4560;
    let mut idle_poll = PpcEventIdlePollState::default();
    let empty = PpcImportAction::Return(0);

    for _ in 0..PPC_OS_EVENT_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        assert_eq!(
            ppc_event_idle_poll_action(empty.clone(), lr, 42, 500, &mut idle_poll),
            empty
        );
    }
    assert_eq!(
        ppc_event_idle_poll_action(empty.clone(), lr, 42, 500, &mut idle_poll),
        PpcImportAction::ReturnWithExtraCycles(0, 499)
    );
    assert_eq!(
        ppc_event_idle_poll_action(empty.clone(), lr, 43, 500, &mut idle_poll),
        empty,
        "the first poll of the next tick runs normally"
    );

    assert_eq!(
        ppc_event_idle_poll_action(empty.clone(), lr + 0x40, 42, 500, &mut idle_poll),
        empty,
        "a different polling caller must restart detection"
    );
    assert_eq!(
        ppc_event_idle_poll_action(empty.clone(), lr + 0x40, 43, 500, &mut idle_poll),
        empty,
        "a new tick must restart detection"
    );

    for _ in 0..PPC_OS_EVENT_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        ppc_event_idle_poll_action(empty.clone(), lr, 44, 500, &mut idle_poll);
    }
    assert_eq!(
        ppc_event_idle_poll_action(PpcImportAction::Return(1), lr, 44, 500, &mut idle_poll),
        PpcImportAction::Return(1),
        "a delivered event is returned unchanged"
    );
    assert_eq!(
        ppc_event_idle_poll_action(empty.clone(), lr, 44, 500, &mut idle_poll),
        empty,
        "a delivered event must restart detection"
    );
}

#[test]
fn recurring_unvalidated_update_polls_end_at_the_next_tick_after_the_threshold() {
    let lr = 0x0103_4560;
    let w1 = 0x0306_b880;
    let w2 = 0x030b_6c30;
    let bbox = (0, 0, 600, 800);
    let queued_update = |window: u32| PpcQueuedEvent {
        what: 6,
        message: window,
        when: 0,
        where_v: 0,
        where_h: 0,
        modifiers: 0,
    };
    let w1_queue = VecDeque::from([queued_update(w1)]);
    let both_queue = VecDeque::from([queued_update(w2), queued_update(w1)]);

    let wait_next_event_extra = ppc_import_extra_cycles_for_target(
        &PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::WaitNextEvent),
    );
    for delivered in [
        PpcImportAction::Return(1),
        PpcImportAction::ReturnWithExtraCycles(1, wait_next_event_extra),
    ] {
        let mut poll = PpcRecurringUpdatePollState::default();
        for _ in 0..PPC_OS_EVENT_IDLE_POLL_FAST_FORWARD_THRESHOLD {
            assert_eq!(
                ppc_recurring_update_poll_action(
                    delivered.clone(),
                    lr,
                    10,
                    Some((w1, bbox)),
                    &w1_queue,
                    1_000,
                    &mut poll,
                ),
                delivered
            );
        }
        assert_eq!(
            ppc_recurring_update_poll_action(
                delivered.clone(),
                lr,
                10,
                Some((w1, bbox)),
                &w1_queue,
                1_000,
                &mut poll,
            ),
            PpcImportAction::ReturnWithExtraCycles(1, 999)
        );
        assert_eq!(
            ppc_recurring_update_poll_action(
                delivered.clone(),
                lr,
                11,
                Some((w1, bbox)),
                &w1_queue,
                1_000,
                &mut poll,
            ),
            delivered,
            "the first recurring update poll of the next tick runs normally"
        );
    }

    // Partial validation changing updateRgn bounds restarts the same-tick count.
    let delivered = PpcImportAction::Return(1);
    let mut poll = PpcRecurringUpdatePollState::default();
    for _ in 0..PPC_OS_EVENT_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        ppc_recurring_update_poll_action(
            delivered.clone(),
            lr,
            11,
            Some((w1, bbox)),
            &w1_queue,
            1_000,
            &mut poll,
        );
    }
    assert_eq!(
        ppc_recurring_update_poll_action(
            delivered.clone(),
            lr,
            11,
            Some((w1, (20, 0, 600, 800))),
            &w1_queue,
            1_000,
            &mut poll,
        ),
        delivered
    );

    // A second window dirtied mid-tick after w1 is already past the threshold
    // prevents premature fast-forwarding so w2 receives its same-tick deliveries.
    let mut mid_tick_poll = PpcRecurringUpdatePollState::default();
    for _ in 0..=PPC_OS_EVENT_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        ppc_recurring_update_poll_action(
            delivered.clone(),
            lr,
            12,
            Some((w1, bbox)),
            &w1_queue,
            1_000,
            &mut mid_tick_poll,
        );
    }
    assert_eq!(
        ppc_recurring_update_poll_action(
            delivered.clone(),
            lr,
            12,
            Some((w1, bbox)),
            &both_queue,
            1_000,
            &mut mid_tick_poll,
        ),
        delivered,
        "must not fast-forward while a newly dirtied window is still queued unseen"
    );

    // Alternating between two unvalidated windows gives each window full deliveries
    // before ending the tick slice.
    let mut two_win_poll = PpcRecurringUpdatePollState::default();
    for _ in 0..PPC_OS_EVENT_IDLE_POLL_FAST_FORWARD_THRESHOLD {
        for win in [w1, w2] {
            assert_eq!(
                ppc_recurring_update_poll_action(
                    delivered.clone(),
                    lr,
                    13,
                    Some((win, bbox)),
                    &both_queue,
                    1_000,
                    &mut two_win_poll,
                ),
                delivered
            );
        }
    }
    assert_eq!(
        ppc_recurring_update_poll_action(
            delivered.clone(),
            lr,
            13,
            Some((w1, bbox)),
            &both_queue,
            1_000,
            &mut two_win_poll,
        ),
        delivered,
        "w2 has not yet exceeded the threshold"
    );
    assert_eq!(
        ppc_recurring_update_poll_action(
            delivered.clone(),
            lr,
            13,
            Some((w2, bbox)),
            &both_queue,
            1_000,
            &mut two_win_poll,
        ),
        PpcImportAction::ReturnWithExtraCycles(1, 999)
    );

    // Any non-recurring event clears the tracker.
    assert_eq!(
        ppc_recurring_update_poll_action(
            delivered.clone(),
            lr,
            13,
            None,
            &w1_queue,
            1_000,
            &mut two_win_poll,
        ),
        delivered
    );
    assert_eq!(
        ppc_recurring_update_poll_action(
            delivered.clone(),
            lr,
            13,
            Some((w1, bbox)),
            &w1_queue,
            1_000,
            &mut two_win_poll,
        ),
        delivered
    );
}

#[test]
fn hle_import_runner_fast_forwards_recurring_update_polls_for_get_and_wait_next_event() {
    for (import_name, target) in [
        (
            &b"GetNextEvent"[..],
            PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::GetNextEvent),
        ),
        (
            &b"WaitNextEvent"[..],
            PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::WaitNextEvent),
        ),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(import_name)).unwrap();
        let scratch = PPC_DATA_BASE + 0x1400;
        loaded.memory.add_region(scratch, vec![0; 0x100]);
        let window = super::window_manager::create_test_cwindow(
            &mut loaded,
            scratch,
            (0, 0, 600, 800),
            0,
            true,
            u32::MAX,
        );
        loaded.imports[0].dispatcher_target = target;
        let update_rgn = loaded
            .memory
            .read_u32_be(window + PPC_CWINDOW_UPDATE_RGN_OFFSET)
            .unwrap();
        ppc_write_rgn_bbox(&mut loaded.memory, update_rgn, 0, 0, 600, 800);
        loaded.set_event_queue([PpcQueuedEvent {
            what: 6,
            message: window,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let event_ptr = scratch + 0x80;
        let event_hi = (event_ptr >> 16) as u16;
        let event_lo = (event_ptr & 0xffff) as u16;
        let loop_pc = PPC_DATA_BASE + 0x1600;
        let trap_hi = (PPC_IMPORT_TRAP_BASE >> 16) as u16;
        let trap_lo = (PPC_IMPORT_TRAP_BASE & 0xffff) as u16;
        let mut loop_code = Vec::new();
        for word in [
            d_form_u(15, 12, 0, trap_hi),  // lis r12, trap@ha
            d_form_u(24, 12, 12, trap_lo), // ori r12, r12, trap@l
            xfx_form(31, 12, 9, 467),      // mtctr r12
            d_form_u(14, 3, 0, 0xffff),    // li r3, -1 (everyEvent)
            d_form_u(15, 4, 0, event_hi),  // lis r4, event@ha
            d_form_u(24, 4, 4, event_lo),  // ori r4, r4, event@l
            d_form_u(14, 5, 0, 201),       // li r5, 201
            d_form_u(14, 6, 0, 0),         // li r6, 0
            xl_form(19, 20, 0, 528, true), // bctrl
            0x4bff_ffe8,                   // b -24
        ] {
            loop_code.extend_from_slice(&word.to_be_bytes());
        }
        loaded.memory.add_region(loop_pc, loop_code);
        loaded.cpu.pc = loop_pc;
        loaded.set_tick_count(42);
        loaded.set_clock_cycle_timing(100_000, 0);

        let probe = loaded.run_with_hle_imports(100_000);

        assert_eq!(ppc_run_result_cycles(probe.result), 100_000);
        assert!(
            probe.handled_import_count
                <= PPC_OS_EVENT_IDLE_POLL_FAST_FORWARD_THRESHOLD.saturating_add(1),
            "{} executed {} imports instead of ending at the tick boundary",
            String::from_utf8_lossy(import_name),
            probe.handled_import_count
        );
        assert_eq!(loaded.memory.read_u16_be(event_ptr), Some(6));
        assert_eq!(loaded.memory.read_u32_be(event_ptr + 2), Some(window));
        assert!(
            loaded
                .event_queue()
                .iter()
                .any(|queued| queued.what == 6 && queued.message == window),
            "recurring updateEvt must stay queued across ticks until updateRgn is emptied"
        );
    }
}

#[test]
fn serviced_update_reinvalidated_at_the_same_bounds_keeps_its_poll_cost() {
    let mut app = load_pef_application(&synthetic_pef_with_import(b"GetNextEvent")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1400;
    app.memory.add_region(scratch, vec![0; 0x100]);
    let window = super::window_manager::create_test_cwindow(
        &mut app, scratch, (0, 0, 100, 100), 0, true, u32::MAX,
    );
    app.current_gworld.with_mut(|port| *port = window);
    let rect = scratch + 0x80;
    let event = scratch + 0xa0;
    ppc_write_rect(&mut app.memory, rect, 4, 4, 20, 20).unwrap();
    app.set_tick_count(42);
    app.set_clock_cycle_timing(100_000, 0);
    let mut normal_cost = None;
    for _ in 0..PPC_OS_EVENT_IDLE_POLL_FAST_FORWARD_THRESHOLD + 2 {
        app.cpu.gpr[3] = window;
        run_test_import(&mut app, PpcImportDispatcherTarget::EndUpdate);
        app.cpu.gpr[3] = rect;
        run_test_import(&mut app, PpcImportDispatcherTarget::InvalRect);
        app.cpu.pc = app.entry_pc;
        app.cpu.lr = PPC_HALT_PC;
        app.cpu.gpr[3] = 1 << 6;
        app.cpu.gpr[4] = event;
        app.imports[0].dispatcher_target =
            PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::GetNextEvent);
        let probe = app.run_with_hle_imports(1_000);
        assert_eq!(app.memory.read_u16_be(event), Some(6));
        assert_eq!(app.memory.read_u32_be(event + 2), Some(window));
        let cost = ppc_run_result_cycles(probe.result);
        assert_eq!(cost, *normal_cost.get_or_insert(cost));
    }
}
