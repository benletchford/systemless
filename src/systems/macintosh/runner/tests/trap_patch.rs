use super::*;
use crate::cpu::Register;

#[test]
fn os_trap_address_gateway_executes_and_returns_through_the_68k_cpu() {
    use crate::memory::globals::addr;

    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.dispatcher.current_trap_word = 0xA346;
    runner.m68k.cpu.write_reg(Register::D0, 0x39);
    runner
        .dispatcher
        .dispatch_memory(false, 0x46, &mut runner.m68k.cpu, &mut runner.bus)
        .expect("GetOSTrapAddress should be handled")
        .expect("GetOSTrapAddress should succeed");
    let gateway = runner.m68k.cpu.read_reg(Register::A0);
    let output = 0x0020_0000u32;
    let return_pc = 0x0020_0100u32;
    let sp = 0x007F_FF00u32;
    runner.bus.write_long(addr::TIME, 0x1234_5678);
    runner.bus.write_word(return_pc, 0x4E71);
    runner.bus.write_long(sp, return_pc);
    runner.m68k.cpu.write_reg(Register::A0, output);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.m68k.cpu.write_reg(Register::PC, gateway);

    let (steps, running) = runner.run_steps(2, None);

    assert_eq!(steps, 2);
    assert!(running);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), return_pc);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp + 4);
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 0);
    assert_eq!(runner.bus.read_long(output), 0x1234_5678);
}

#[test]
fn auto_pop_native_trap_patch_returns_through_the_68k_cpu_and_retires_its_frame() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let caller = 0x0020_0000u32;
    let glue = 0x0020_0100u32;
    let handler = 0x0020_0200u32;
    let sp = 0x007F_FF00u32;
    runner.bus.write_word(caller, 0x4EB9); // JSR absolute long
    runner.bus.write_long(caller + 2, glue);
    runner.bus.write_word(caller + 6, 0x4E71); // NOP after return
    runner.bus.write_word(glue, 0xAD75); // auto-pop TickCount
    runner.bus.write_word(handler, 0x4E75); // RTS
    runner
        .dispatcher
        .install_trap_address(&mut runner.bus, 0xA975, handler)
        .unwrap();
    runner.m68k.cpu.write_reg(Register::PC, caller);
    runner.m68k.cpu.write_reg(Register::A7, sp);

    let (steps, running) = runner.run_steps(3, None);

    assert_eq!(steps, 3);
    assert!(running);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), caller + 6);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
    assert!(runner.dispatcher.pending_native_trap_calls.is_empty());
}

#[test]
fn native_trap_patch_bypasses_the_tickcount_default_operation() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap = 0x0020_0000u32;
    let handler = 0x0020_0100u32;
    let sp = 0x007F_FF00u32;
    let result_sentinel = 0xCAFE_BABEu32;
    runner.bus.write_word(trap, 0xA975);
    runner.bus.write_word(trap + 2, 0x4E71);
    runner.bus.write_word(handler, 0x4E75);
    runner.bus.write_long(sp, result_sentinel);
    runner
        .dispatcher
        .install_trap_address(&mut runner.bus, 0xA975, handler)
        .unwrap();
    runner.m68k.cpu.write_reg(Register::PC, trap);
    runner.m68k.cpu.write_reg(Register::A7, sp);

    let (steps, running) = runner.run_steps(2, None);

    assert_eq!(steps, 2);
    assert!(running);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), trap + 2);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
    assert_eq!(runner.bus.read_long(sp), result_sentinel);
    assert!(runner.dispatcher.pending_native_trap_calls.is_empty());
}

#[test]
fn native_os_patch_observes_full_word_and_returns_through_dispatcher_frame() {
    // The OS Trap Dispatcher supplies the actual A-line in D1's low word,
    // then restores D1/D2/A1/A2 while retaining D0 and an A0 result
    // selected by bit 8. Inside Macintosh: Operating System Utilities
    // (1994), pp. 8-11--8-13.
    const TRAP_WORD: u16 = 0xA739; // ReadDateTime slot with all OS bits set
    const TRAP_PC: u32 = 0x0020_0000;
    const HANDLER: u32 = 0x0020_0100;
    const OBSERVED_D1: u32 = 0x0020_0200;
    const SP: u32 = 0x007F_FF00;
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let original_d1 = 0xD1D1_BEEF;
    let original_d2 = 0xD2D2_BEEF;
    let original_a1 = 0xA1A1_BEEF;
    let original_a2 = 0xA2A2_BEEF;

    runner.bus.write_word(TRAP_PC, TRAP_WORD);
    runner.bus.write_word(TRAP_PC + 2, 0x4E71); // NOP after return
    runner.bus.write_word(HANDLER, 0x23C1); // MOVE.L D1,abs.l
    runner.bus.write_long(HANDLER + 2, OBSERVED_D1);
    runner.bus.write_word(HANDLER + 6, 0x203C); // MOVE.L #imm,D0
    runner.bus.write_long(HANDLER + 8, 0xCAFE_8000);
    runner.bus.write_word(HANDLER + 12, 0x223C); // MOVE.L #imm,D1
    runner.bus.write_long(HANDLER + 14, 0x1111_1111);
    runner.bus.write_word(HANDLER + 18, 0x243C); // MOVE.L #imm,D2
    runner.bus.write_long(HANDLER + 20, 0x2222_2222);
    runner.bus.write_word(HANDLER + 24, 0x207C); // MOVEA.L #imm,A0
    runner.bus.write_long(HANDLER + 26, 0xAAAA_AAAA);
    runner.bus.write_word(HANDLER + 30, 0x227C); // MOVEA.L #imm,A1
    runner.bus.write_long(HANDLER + 32, 0x1111_AAAA);
    runner.bus.write_word(HANDLER + 36, 0x247C); // MOVEA.L #imm,A2
    runner.bus.write_long(HANDLER + 38, 0x2222_AAAA);
    runner.bus.write_word(HANDLER + 42, 0x4E75); // RTS
    runner
        .dispatcher
        .install_trap_address(&mut runner.bus, 0xA039, HANDLER)
        .unwrap();
    runner.m68k.cpu.write_reg(Register::PC, TRAP_PC);
    runner.m68k.cpu.write_reg(Register::A7, SP);
    runner.m68k.cpu.write_reg(Register::D1, original_d1);
    runner.m68k.cpu.write_reg(Register::D2, original_d2);
    runner.m68k.cpu.write_reg(Register::A0, 0xA0A0_BEEF);
    runner.m68k.cpu.write_reg(Register::A1, original_a1);
    runner.m68k.cpu.write_reg(Register::A2, original_a2);
    runner.m68k.cpu.core.set_ccr(0x1F);

    let (steps, running) = runner.run_steps(9, None);

    assert_eq!(steps, 9);
    assert!(running);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), TRAP_PC + 2);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), SP);
    assert_eq!(runner.bus.read_long(OBSERVED_D1), 0xD1D1_A739);
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 0xCAFE_8000);
    assert_eq!(runner.m68k.cpu.read_reg(Register::D1), original_d1);
    assert_eq!(runner.m68k.cpu.read_reg(Register::D2), original_d2);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A0), 0xAAAA_AAAA);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A1), original_a1);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A2), original_a2);
    assert_eq!(runner.m68k.cpu.core.get_ccr(), 0x18);
    assert!(runner.dispatcher.pending_native_trap_calls.is_empty());
}

#[test]
fn multiple_application_head_patches_execute_their_saved_old_chain() {
    use crate::memory::globals::addr;

    const TRAP_WORD: u16 = 0xA039; // ReadDateTime
    const TRAP_PC: u32 = 0x0020_0000;
    const FIRST_PATCH: u32 = 0x0020_0100;
    const SECOND_PATCH: u32 = 0x0020_0200;
    const OUTPUT: u32 = 0x0020_0300;
    const PATCH_COUNTER: u32 = 0x0020_0310;
    const SP: u32 = 0x007F_FF00;
    const PRESERVED_D2: u32 = 0xD2D2_BEEF;

    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner
        .m68k
        .cpu
        .write_reg(Register::D0, u32::from(TRAP_WORD));
    runner
        .dispatcher
        .dispatch(0xA346, &mut runner.m68k.cpu, &mut runner.bus)
        .unwrap();
    let original = runner.m68k.cpu.read_reg(Register::A0);

    runner.bus.write_word(FIRST_PATCH, 0x52B9); // ADDQ.L #1,abs.l
    runner.bus.write_long(FIRST_PATCH + 2, PATCH_COUNTER);
    runner.bus.write_word(FIRST_PATCH + 6, 0x4EF9); // JMP absolute long
    runner.bus.write_long(FIRST_PATCH + 8, original);
    runner
        .m68k
        .cpu
        .write_reg(Register::D0, u32::from(TRAP_WORD));
    runner.m68k.cpu.write_reg(Register::A0, FIRST_PATCH);
    runner
        .dispatcher
        .dispatch(0xA247, &mut runner.m68k.cpu, &mut runner.bus)
        .unwrap();

    runner
        .m68k
        .cpu
        .write_reg(Register::D0, u32::from(TRAP_WORD));
    runner
        .dispatcher
        .dispatch(0xA346, &mut runner.m68k.cpu, &mut runner.bus)
        .unwrap();
    let saved_first = runner.m68k.cpu.read_reg(Register::A0);
    assert_eq!(saved_first, FIRST_PATCH);
    runner.bus.write_word(SECOND_PATCH, 0x54B9); // ADDQ.L #2,abs.l
    runner.bus.write_long(SECOND_PATCH + 2, PATCH_COUNTER);
    runner.bus.write_word(SECOND_PATCH + 6, 0x4EF9); // JMP absolute long
    runner.bus.write_long(SECOND_PATCH + 8, saved_first);
    runner
        .m68k
        .cpu
        .write_reg(Register::D0, u32::from(TRAP_WORD));
    runner.m68k.cpu.write_reg(Register::A0, SECOND_PATCH);
    runner
        .dispatcher
        .dispatch(0xA247, &mut runner.m68k.cpu, &mut runner.bus)
        .unwrap();

    runner.bus.write_word(TRAP_PC, TRAP_WORD);
    runner.bus.write_long(addr::TIME, 0x1234_5678);
    runner.m68k.cpu.write_reg(Register::PC, TRAP_PC);
    runner.m68k.cpu.write_reg(Register::A7, SP);
    runner.m68k.cpu.write_reg(Register::A0, OUTPUT);
    runner.m68k.cpu.write_reg(Register::D2, PRESERVED_D2);

    let (steps, running) = runner.run_steps(7, None);

    assert_eq!(steps, 7);
    assert!(running);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), TRAP_PC + 2);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), SP);
    assert_eq!(runner.bus.read_long(PATCH_COUNTER), 3);
    assert_eq!(runner.m68k.cpu.read_reg(Register::D2), PRESERVED_D2);
    assert_eq!(runner.bus.read_long(OUTPUT), 0x1234_5678);
    assert!(runner.dispatcher.pending_native_trap_calls.is_empty());

    runner
        .dispatcher
        .install_trap_address(&mut runner.bus, TRAP_WORD, saved_first)
        .expect("first protected patch must restore");
    assert_eq!(
        runner
            .dispatcher
            .native_trap_handler(&runner.bus, TRAP_WORD),
        Some(FIRST_PATCH)
    );
    runner
        .dispatcher
        .install_trap_address(&mut runner.bus, TRAP_WORD, original)
        .expect("original trap handler must restore");
    assert!(!runner
        .dispatcher
        .has_native_trap_patch(&runner.bus, TRAP_WORD));
}

#[test]
fn pascal_popping_toolbox_native_patch_retires_when_returning_with_unwound_sp() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    const TRAP_PC: u32 = 0x0020_0000;
    const HANDLER: u32 = 0x0020_0100;
    const SP: u32 = 0x007F_FF00;

    // _UnloadSeg(routineAddr: Ptr) pops its 4-byte Pascal argument before returning.
    runner.bus.write_word(TRAP_PC, 0xA9F1);
    runner.bus.write_word(TRAP_PC + 2, 0x4E71); // NOP after return
    runner.bus.write_word(HANDLER, 0x205F); // MOVEA.L (A7)+, A0
    runner.bus.write_word(HANDLER + 2, 0x588F); // ADDQ.L #4, A7
    runner.bus.write_word(HANDLER + 4, 0x4ED0); // JMP (A0)
    runner.bus.write_long(SP, 0x0020_1234);
    runner
        .dispatcher
        .install_trap_address(&mut runner.bus, 0xA9F1, HANDLER)
        .unwrap();
    runner.m68k.cpu.write_reg(Register::PC, TRAP_PC);
    runner.m68k.cpu.write_reg(Register::A7, SP);

    let (steps, running) = runner.run_steps(4, None);

    assert_eq!(steps, 4);
    assert!(running);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), TRAP_PC + 2);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), SP + 4);
    assert!(
        runner.dispatcher.pending_native_trap_calls.is_empty(),
        "Pascal callee-pop Toolbox patch must retire at return_pc with unwound SP"
    );
    let mut watch = Vec::new();
    runner
        .dispatcher
        .append_pending_native_trap_return_pcs(&mut watch);
    assert!(watch.is_empty());
}

fn step_runner_one(runner: &mut FixtureRunner, single_step: bool) {
    if single_step {
        match runner.step() {
            crate::cpu::StepResult::Ok => {}
            crate::cpu::StepResult::Aline(opcode) => {
                runner
                    .dispatcher
                    .dispatch(opcode, &mut runner.m68k.cpu, &mut runner.bus)
                    .expect("A-line trap dispatch should succeed");
            }
            crate::cpu::StepResult::Blocked => panic!("unexpected single-step result: Blocked"),
            crate::cpu::StepResult::Stopped => panic!("unexpected single-step result: Stopped"),
            crate::cpu::StepResult::Fline(op) => {
                panic!("unexpected single-step result: Fline(${op:04X})")
            }
        }
    } else {
        let (steps, running) = runner.run_steps(1, None);
        assert_eq!(steps, 1);
        assert!(running);
    }
}

#[test]
fn self_patching_loadseg_native_handler_retires_once_jump_table_is_rewritten() {
    const JT_ENTRY: u32 = 0x0020_0000;
    const HANDLER: u32 = 0x0020_0200;
    const TARGET: u32 = 0x0020_0300;
    const CALLER_RET: u32 = 0x0020_0400;
    const SP: u32 = 0x007F_FF00;

    let setup = || {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());

        // Standard 8-byte unloaded jump-table entry:
        //   [offset(2), 3F3C(2), seg#(2), A9F0(2)]  (entered at JT_ENTRY+2)
        runner.bus.write_word(JT_ENTRY, 0x0000);
        runner.bus.write_word(JT_ENTRY + 2, 0x3F3C);
        runner.bus.write_word(JT_ENTRY + 4, 0x0001);
        runner.bus.write_word(JT_ENTRY + 6, 0xA9F0);

        // Native _LoadSeg patch rewrites JT_ENTRY to loaded form
        //   [seg#(2), 4EF9(2), TARGET(4)]
        // pops return_pc (4) + seg# (2), and jumps directly to TARGET without ever
        // executing JT_ENTRY+8.
        runner.bus.write_word(HANDLER, 0x33FC); // MOVE.W #$4EF9, (JT_ENTRY+2).L
        runner.bus.write_word(HANDLER + 2, 0x4EF9);
        runner.bus.write_long(HANDLER + 4, JT_ENTRY + 2);
        runner.bus.write_word(HANDLER + 8, 0x23FC); // MOVE.L #TARGET, (JT_ENTRY+4).L
        runner.bus.write_long(HANDLER + 10, TARGET);
        runner.bus.write_long(HANDLER + 14, JT_ENTRY + 4);
        runner.bus.write_word(HANDLER + 18, 0x5C8F); // ADDQ.L #6, A7
        runner.bus.write_word(HANDLER + 20, 0x4EF9); // JMP TARGET
        runner.bus.write_long(HANDLER + 22, TARGET);

        runner.bus.write_word(TARGET, 0x4E71); // NOP
        runner.bus.write_word(TARGET + 2, 0x4E75); // RTS
        runner.bus.write_long(SP, CALLER_RET);

        runner
            .dispatcher
            .install_trap_address(&mut runner.bus, 0xA9F0, HANDLER)
            .unwrap();
        runner.m68k.cpu.write_reg(Register::PC, JT_ENTRY + 2);
        runner.m68k.cpu.write_reg(Register::A7, SP);
        runner
    };

    // Exercise both `runner.step()` (single-step) and `runner.run_steps(1, None)`
    // across every intermediate instruction boundary in the handler.
    for single_step in [true, false] {
        let mode = if single_step { "step()" } else { "run_steps(1)" };
        let mut runner = setup();

        // MOVE.W #1, -(SP) and _LoadSeg enter HANDLER.
        step_runner_one(&mut runner, single_step);
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), HANDLER, "{mode}");
        assert_eq!(runner.dispatcher.pending_native_trap_call_count(), 1, "{mode}");

        // After MOVE.W #$4EF9, (JT_ENTRY+2): target longword is still incomplete
        // and stack is not unwound — frame must stay retained.
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), HANDLER + 8, "{mode}");
        assert_eq!(
            runner.dispatcher.pending_native_trap_call_count(),
            1,
            "{mode}: must retain pending frame after MOVE.W #$4EF9"
        );

        // After MOVE.L #TARGET, (JT_ENTRY+4): stub is complete, but stack is still
        // not unwound and control has not transferred — frame must stay retained.
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), HANDLER + 18, "{mode}");
        assert_eq!(
            runner.dispatcher.pending_native_trap_call_count(),
            1,
            "{mode}: must retain pending frame after MOVE.L #TARGET"
        );

        // After ADDQ.L #6, A7: stack is unwound, but PC is still at JMP TARGET
        // inside HANDLER — frame must stay retained until the transfer executes.
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), HANDLER + 20, "{mode}");
        assert_eq!(runner.m68k.cpu.read_reg(Register::A7), SP, "{mode}");
        assert_eq!(
            runner.dispatcher.pending_native_trap_call_count(),
            1,
            "{mode}: must retain pending frame after ADDQ.L #6, A7 before JMP TARGET"
        );

        // After JMP TARGET: stub rewrite, stack unwind, and transfer have all
        // completed — frame retires immediately.
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), TARGET, "{mode}");
        assert_eq!(runner.m68k.cpu.read_reg(Register::A7), SP, "{mode}");
        assert_eq!(
            runner.dispatcher.pending_native_trap_call_count(),
            0,
            "{mode}: self-patching native _LoadSeg must retire after jumping to TARGET"
        );
    }

    // Multi-instruction batched run through the entire handler and TARGET's NOP.
    let mut runner = setup();
    let (steps, running) = runner.run_steps(2, None);
    assert_eq!(steps, 2);
    assert!(running);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), HANDLER);
    assert_eq!(runner.dispatcher.pending_native_trap_call_count(), 1);

    let (steps, running) = runner.run_steps(5, None);
    assert_eq!(steps, 5);
    assert!(running);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), TARGET + 2);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), SP);
    assert!(
        runner.dispatcher.pending_native_trap_calls.is_empty(),
        "batched self-patching native _LoadSeg must retire after transferring to TARGET"
    );
}

#[test]
fn loadseg_native_handler_chaining_after_patching_stub_preserves_saved_frame() {
    use std::collections::HashMap;

    const JT_ENTRY: u32 = 0x0020_0000;
    const HANDLER: u32 = 0x0020_0200;
    const SEG_ADDR: u32 = 0x0020_0300;
    const TARGET: u32 = SEG_ADDR + 4;
    const CALLER_RET: u32 = 0x0020_0400;
    const SP: u32 = 0x007F_FF00;
    const PRESERVED_D3: u32 = 0xD300_1234;

    let setup = || {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());

        // Loaded CODE segment 1: 4-byte segment header + NOP; RTS at TARGET.
        runner.bus.write_word(SEG_ADDR, 0x0000);
        runner.bus.write_word(SEG_ADDR + 2, 0x0000);
        runner.bus.write_word(TARGET, 0x4E71); // NOP
        runner.bus.write_word(TARGET + 2, 0x4E75); // RTS
        runner
            .dispatcher
            .register_segments(HashMap::from([(1i16, SEG_ADDR)]));

        // Save the original _LoadSeg gateway via GetToolTrapAddress ($A746).
        runner.m68k.cpu.write_reg(Register::D0, 0xA9F0);
        runner
            .dispatcher
            .dispatch(0xA746, &mut runner.m68k.cpu, &mut runner.bus)
            .expect("GetToolTrapAddress($A9F0) should succeed");
        let old_loadseg = runner.m68k.cpu.read_reg(Register::A0);

        // Standard 8-byte unloaded jump-table entry targeting offset 0 of seg 1.
        runner.bus.write_word(JT_ENTRY, 0x0000);
        runner.bus.write_word(JT_ENTRY + 2, 0x3F3C);
        runner.bus.write_word(JT_ENTRY + 4, 0x0001);
        runner.bus.write_word(JT_ENTRY + 6, 0xA9F0);

        // Native _LoadSeg patch writes the jump-table entry first, clobbers a
        // nonvolatile register (D3), and then chains through `old_loadseg`.
        // The saved NativeTrapCallState must stay live across the stores so HLE
        // _LoadSeg can restore D3, unwind seg#, and re-enter JT_ENTRY+2.
        runner.bus.write_word(HANDLER, 0x33FC); // MOVE.W #$4EF9, (JT_ENTRY+2).L
        runner.bus.write_word(HANDLER + 2, 0x4EF9);
        runner.bus.write_long(HANDLER + 4, JT_ENTRY + 2);
        runner.bus.write_word(HANDLER + 8, 0x23FC); // MOVE.L #TARGET, (JT_ENTRY+4).L
        runner.bus.write_long(HANDLER + 10, TARGET);
        runner.bus.write_long(HANDLER + 14, JT_ENTRY + 4);
        runner.bus.write_word(HANDLER + 18, 0x263C); // MOVE.L #$DEAD_BEEF, D3
        runner.bus.write_long(HANDLER + 20, 0xDEAD_BEEF);
        // A helper near TARGET is still part of the handler.
        runner.bus.write_word(HANDLER + 24, 0x4EB9); // JSR helper
        runner.bus.write_long(HANDLER + 26, SEG_ADDR + 0x80);
        runner.bus.write_word(SEG_ADDR + 0x80, 0x4E75); // RTS
        runner.bus.write_word(HANDLER + 30, 0x4EF9); // JMP (old_loadseg).L
        runner.bus.write_long(HANDLER + 32, old_loadseg);

        runner.bus.write_long(SP, CALLER_RET);
        runner
            .dispatcher
            .install_trap_address(&mut runner.bus, 0xA9F0, HANDLER)
            .unwrap();
        runner.m68k.cpu.write_reg(Register::PC, JT_ENTRY + 2);
        runner.m68k.cpu.write_reg(Register::A7, SP);
        runner.m68k.cpu.write_reg(Register::D3, PRESERVED_D3);
        (runner, old_loadseg)
    };

    // Single-step and 1-step batched paths: assert saved frame survives every
    // store and JMP old_loadseg, then restores D3 and unwinds via HLE _LoadSeg.
    for single_step in [true, false] {
        let mode = if single_step { "step()" } else { "run_steps(1)" };
        let (mut runner, old_loadseg) = setup();

        // Enter HANDLER.
        step_runner_one(&mut runner, single_step);
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), HANDLER, "{mode}");
        assert_eq!(runner.dispatcher.pending_native_trap_call_count(), 1, "{mode}");

        // MOVE.W #$4EF9, (JT_ENTRY+2)
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), HANDLER + 8, "{mode}");
        assert_eq!(
            runner.dispatcher.pending_native_trap_call_count(),
            1,
            "{mode}: must retain frame after MOVE.W before chaining"
        );

        // MOVE.L #TARGET, (JT_ENTRY+4)
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), HANDLER + 18, "{mode}");
        assert_eq!(
            runner.dispatcher.pending_native_trap_call_count(),
            1,
            "{mode}: must retain frame after MOVE.L before chaining"
        );

        // MOVE.L #$DEAD_BEEF, D3
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), HANDLER + 24, "{mode}");
        assert_eq!(runner.m68k.cpu.read_reg(Register::D3), 0xDEAD_BEEF, "{mode}");
        assert_eq!(runner.dispatcher.pending_native_trap_call_count(), 1, "{mode}");

        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), SEG_ADDR + 0x80);
        assert_eq!(runner.dispatcher.pending_native_trap_call_count(), 1, "{mode}: inside helper");
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), HANDLER + 30);
        assert_eq!(runner.dispatcher.pending_native_trap_call_count(), 1, "{mode}: after helper");

        // JMP old_loadseg
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), old_loadseg, "{mode}");
        assert_eq!(
            runner.dispatcher.pending_native_trap_call_count(),
            1,
            "{mode}: must retain frame at old_loadseg gateway before $ADF0 runs"
        );

        // Execute $ADF0 at old_loadseg: consumes preserved frame, restores D3,
        // pops seg#, and redirects PC to JT_ENTRY+2 (JMP TARGET).
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), JT_ENTRY + 2, "{mode}");
        assert_eq!(runner.m68k.cpu.read_reg(Register::A7), SP, "{mode}");
        assert_eq!(
            runner.m68k.cpu.read_reg(Register::D3),
            PRESERVED_D3,
            "{mode}: chained HLE _LoadSeg must restore D3 from preserved frame"
        );
        assert_eq!(runner.dispatcher.pending_native_trap_call_count(), 0, "{mode}");

        // Execute JMP TARGET at JT_ENTRY+2.
        step_runner_one(&mut runner, single_step);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), TARGET, "{mode}");
        assert_eq!(runner.m68k.cpu.read_reg(Register::A7), SP, "{mode}");
        assert_eq!(runner.m68k.cpu.read_reg(Register::D3), PRESERVED_D3, "{mode}");
        assert_eq!(runner.dispatcher.pending_native_trap_call_count(), 0, "{mode}");
    }

    // Multi-instruction batched run through patching, chaining, and TARGET's NOP.
    let (mut runner, _) = setup();
    let (steps, running) = runner.run_steps(11, None);
    assert_eq!(steps, 11);
    assert!(running);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), TARGET + 2);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), SP);
    assert_eq!(
        runner.m68k.cpu.read_reg(Register::D3),
        PRESERVED_D3,
        "batched chained HLE _LoadSeg must restore D3 from preserved frame"
    );
    assert!(runner.dispatcher.pending_native_trap_calls.is_empty());
}
