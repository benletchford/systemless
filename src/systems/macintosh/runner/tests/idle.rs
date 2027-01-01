use super::*;
use crate::cpu::Register;
use crate::callback_manager::CallbackTaskArchitecture;
use crate::sound::PendingDoubleBackCallback;

#[test]
fn idle_snapshot_preserves_extended_cpu_state() {
    let mut cpu = m68k::CpuCore::new();
    cpu.fpr[0] = m68k::fpu::FloatX80::from_extended(0x3FFF, 0x8000_0000_0000_0000);
    let baseline = CpuArchitecturalSnapshot::capture(&cpu);

    cpu.change_of_flow = !cpu.change_of_flow;
    assert_eq!(
        baseline,
        CpuArchitecturalSnapshot::capture(&cpu),
        "internal flow bookkeeping must not participate in an idle-cycle proof"
    );

    cpu.fpr[0].mantissa ^= 1;
    assert_ne!(
        baseline,
        CpuArchitecturalSnapshot::capture(&cpu),
        "80-bit FPU precision must participate in an idle-cycle proof"
    );

    cpu.fpr[0].mantissa ^= 1;
    cpu.mmu_crp_aptr = 0x1234_5000;
    assert_ne!(
        baseline,
        CpuArchitecturalSnapshot::capture(&cpu),
        "canonical MMU state must participate in an idle-cycle proof"
    );

    cpu.mmu_crp_aptr = 0;
    cpu.prefetch_queue[1] = 0x4E71;
    assert_ne!(
        baseline,
        CpuArchitecturalSnapshot::capture(&cpu),
        "precise prefetch state must participate in an idle-cycle proof"
    );
}

#[test]
fn a_proof_that_advances_onto_the_tick_cap_ends_the_slice() {
    // The wait is proven at tick 100 and wakes at tick 101. When 101 is also
    // the caller's cap the slice ends there. When the cap is later, the
    // guest keeps running in tick 101.
    for (cap, ends_slice) in [(101, true), (102, false)] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let trap_pc = 0x0002_0000u32;
        runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
        runner.m68k.cpu.core.ppc = trap_pc;
        runner.m68k.cpu.core.ir = 0xA975;
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 101, Some(cap)));
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 101, Some(cap)));
        assert!(runner.idle_cycle_probe.is_some());

        assert_eq!(
            runner.try_exact_idle_cycle_fastfwd(trap_pc, 101, Some(cap)),
            ends_slice,
            "cap {cap}"
        );
        assert_eq!(runner.guest_tick(), 101, "cap {cap}");
        assert!(runner.idle_cycle_sleep.is_none(), "cap {cap}: awake, not parked");
    }
}

#[test]
fn exact_idle_cycle_requires_cpu_and_memory_repeat() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    let sp = 0x0010_0000u32;
    let scratch = 0x0020_0000u32;
    runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
    runner.m68k.cpu.core.ppc = trap_pc;
    runner.m68k.cpu.core.ir = 0xA975;
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.bus.write_long(sp, 100);
    runner.bus.write_long(scratch, 0x1122_3344);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(runner.idle_cycle_probe.is_some());
    assert!(runner.bus.fast_mem_window().is_none());

    // A complete guest iteration may use its stack and locals as long as
    // it restores every touched byte before returning to the boundary.
    runner.bus.write_long(scratch, 0xAABB_CCDD);
    runner.bus.write_long(scratch, 0x1122_3344);
    runner.note_idle_cycle_trap_result(0xA971, runner.m68k.cpu.read_reg(Register::D0), false); // null EventAvail result at SP

    assert!(runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert_eq!(runner.guest_tick(), 105);
    assert_eq!(runner.bus.read_long(0x016A), 105);
    assert_eq!(runner.bus.read_long(sp), 100);
    assert!(runner.idle_cycle_probe.is_none());
    assert!(runner.idle_cycle_sleep.is_some());
    assert!(
        runner.bus.fast_mem_window().is_none(),
        "the parked sleep keeps a write guard armed across the frontend boundary"
    );

    runner.dispatcher.set_sent_open_app_event_for_test(true);
    assert!(runner.try_resume_proven_idle_cycle(Some(110)));
    assert_eq!(runner.guest_tick(), 110);
    assert_eq!(runner.bus.read_long(sp), 100);
    assert!(runner.idle_cycle_sleep.is_some());

    runner.push_mouse_down(20, 30);
    assert!(
        !runner.try_resume_proven_idle_cycle(Some(115)),
        "new host input must revoke a proof before the guest event loop is skipped"
    );
    assert_eq!(runner.guest_tick(), 110);
    assert!(runner.idle_cycle_sleep.is_none());
    assert!(runner.bus.fast_mem_window().is_some());
}

#[test]
fn busy_poller_overflows_one_journal_then_backs_off_for_the_tick() {
    // EV Override's boot and speed calibration poll TickCount between
    // bursts of real work. Such a site must cost at most one capped
    // journal per tick, never a journal that grows with the work.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    let work = 0x0030_0000u32;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.set_guest_tick_for_test(100);

    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(runner.idle_cycle_probe.is_some());
    assert!(runner.bus.fast_mem_window().is_none());

    // The "cycle" writes far more than a wait ever does: the journal
    // counts 32-bit words, so this touches twice the cap in words.
    for offset in 0..(8 * crate::memory::bus::WRITE_PROBE_MAX_ENTRIES as u32) {
        runner.bus.write_byte(work + offset, 0xAA);
    }
    assert!(
        runner.bus.fast_mem_window().is_some(),
        "the bus voids an overflowing journal immediately, without waiting for the runner"
    );

    // Back at the site: the observation is dropped and the site is
    // marked busy for this tick, so later same-tick arrivals do not
    // re-arm a journal that would only overflow again.
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(runner.idle_cycle_probe.is_none());
    assert!(runner.idle_cycle_site_is_busy(trap_pc, 100));
    for _ in 0..4 {
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
        assert!(runner.idle_cycle_probe.is_none());
        assert!(runner.bus.fast_mem_window().is_some());
    }
    assert_eq!(
        runner.guest_tick(),
        100,
        "a busy site is never fast-forwarded"
    );

    // A new tick lifts the back-off: the site is observed afresh.
    runner.set_guest_tick_for_test(101);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(runner.idle_cycle_probe.is_some());
    assert!(runner.bus.fast_mem_window().is_none());
}

#[test]
fn a_site_that_keeps_failing_gets_two_probes_per_tick_then_none() {
    // The boot storm: EV Override started 928,781 probes in 17 s of
    // boot, 926,295 failing on changed memory, because a failed probe
    // was re-armed on the very next same-tick arrival. Now a site gets
    // a first probe and one retry per tick, then nothing until the
    // tick changes -- and every arrival in between costs no journal.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    let scratch = 0x0020_0000u32;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.set_guest_tick_for_test(100);

    // Arrival 1: baseline. Arrival 2: probe #1 armed.
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(runner.idle_cycle_probe.is_some());
    // Work that does not restore memory; arrival 3 fails on memory and
    // re-arms once (probe #2).
    runner.bus.write_long(scratch, 0x1111_1111);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(runner.idle_cycle_probe.is_some(), "one retry is allowed");
    assert!(runner.bus.fast_mem_window().is_none());
    // More work; arrival 4 fails again: budget spent, no journal, and
    // every later same-tick arrival is a plain return.
    runner.bus.write_long(scratch, 0x2222_2222);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(runner.idle_cycle_probe.is_none());
    assert!(runner.bus.fast_mem_window().is_some());
    for _ in 0..8 {
        runner.bus.write_long(scratch, 0x3333_3333);
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
        assert!(runner.idle_cycle_probe.is_none());
        assert!(runner.bus.fast_mem_window().is_some());
    }
    assert_eq!(runner.guest_tick(), 100);

    // Next tick: the site is observed afresh, and a cycle that now
    // restores its writes proves and parks exactly as before.
    runner.set_guest_tick_for_test(101);
    runner.bus.write_long(0x016A, 101);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(runner.idle_cycle_probe.is_some());
    runner.bus.write_long(scratch, 0xAAAA_AAAA);
    runner.bus.write_long(scratch, 0x3333_3333);
    runner.note_idle_cycle_trap_result(0xA971, runner.m68k.cpu.read_reg(Register::D0), false);
    assert!(runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert_eq!(runner.guest_tick(), 105);
    assert!(runner.idle_cycle_sleep.is_some());
}

#[test]
fn journal_complete_traps_do_not_cancel_an_idle_probe() {
    // EV Override's crawl idles in a GetKeys/Button cycle interleaved
    // with SANE math; SimCity 2000's dialog loops poll LocalToGlobal,
    // the Window Manager queries and TEIdle. The proof must survive every
    // one of those traps, in the plain and the auto-pop encodings, and
    // still cancel on anything with unjournaled consequences.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.set_guest_tick_for_test(100);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(runner.idle_cycle_probe.is_some());

    for opcode in [
        0xA972u16, 0xA973, 0xA974, 0xA975, 0xA976, 0xA9EB, 0xA9EC, 0xA870, 0xA871, 0xA917, 0xA924,
        0xA92C, 0xA9DA, 0xA8AD, 0xAC70, 0xAC71, 0xAD17, 0xAD24, 0xAD2C, 0xADDA, 0xACAD,
        0xA851, 0xAC51, 0xA858, 0xA85D, 0xA86B, 0xA873, 0xA875, 0xA9F1, 0xAC58, 0xAC5D, 0xAC6B,
        0xAC73, 0xAC75, 0xADF1, 0xA97F, 0xAD7F, 0xAA2A, 0xAE2A, 0xA193, 0xA8E8, 0xACE8,
    ] {
        runner.note_idle_cycle_trap_result(opcode, runner.m68k.cpu.read_reg(Register::D0), false);
        assert!(
            runner.idle_cycle_probe.is_some(),
            "journal-complete trap {opcode:04X} must not cancel the probe"
        );
    }
    // QDExtensions multiplexes on the D0 selector: the
    // GetGWorld/SetGWorld save/restore pair a poll loop brackets
    // its hit-testing with survives in both encodings.
    for selector in [0x0008_0005u32, 0x0008_0006] {
        runner.m68k.cpu.write_reg(Register::D0, selector);
        for opcode in [0xAB1Du16, 0xAF1D] {
            runner.note_idle_cycle_trap_result(
                opcode,
                runner.m68k.cpu.read_reg(Register::D0),
                false,
            );
            assert!(
                runner.idle_cycle_probe.is_some(),
                "admitted QDExtensions selector {selector:08X} must not cancel the probe"
            );
        }
    }
    // MoveTo mirrors pnLoc into dispatcher state the journal cannot
    // see; anything with host-cached consequences must cancel.
    runner.note_idle_cycle_trap_result(0xA893, runner.m68k.cpu.read_reg(Register::D0), false);
    assert!(runner.idle_cycle_probe.is_none());
}

#[test]
fn handle_locks_and_rejected_sound_commands_do_not_cancel_an_idle_probe() {
    // Bad Mojo's demo loop polls GetNextEvent, FindWindow, HLock and a
    // no-wait SndDoCommand that the full channel queue rejects until
    // frame-boundary audio servicing drains it. Lock calls and rejected
    // commands leave the proof intact; an accepted command, which
    // changes channel state, and MoveHHi, which may write resource
    // backing, cancel.
    let probe = |runner: &mut FixtureRunner| {
        let trap_pc = 0x0002_0000u32;
        runner.idle_cycle_probe = None;
        runner.idle_cycle_sites = [IdleCycleSiteRecord::default(); IDLE_CYCLE_SITE_SLOTS];
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.set_guest_tick_for_test(100);
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
        assert!(runner.idle_cycle_probe.is_some());
    };
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    probe(&mut runner);
    for opcode in [0xA029u16, 0xA02A, 0xA229, 0xA42A] {
        runner.note_idle_cycle_trap_result(opcode, runner.m68k.cpu.read_reg(Register::D0), false);
        assert!(
            runner.idle_cycle_probe.is_some(),
            "handle lock trap {opcode:04X} must not cancel the probe"
        );
    }
    // SndDoCommand pops to its OSErr result.
    runner.bus.write_word(0x0010_0000, (-203i16) as u16); // queueFull
    for opcode in [0xA803u16, 0xAC03] {
        runner.note_idle_cycle_trap_result(opcode, runner.m68k.cpu.read_reg(Register::D0), false);
        assert!(
            runner.idle_cycle_probe.is_some(),
            "rejected SndDoCommand {opcode:04X} must not cancel the probe"
        );
    }
    runner.bus.write_word(0x0010_0000, 0); // noErr: the command was taken
    runner.note_idle_cycle_trap_result(0xA803, runner.m68k.cpu.read_reg(Register::D0), false);
    assert!(
        runner.idle_cycle_probe.is_none(),
        "an accepted command must cancel"
    );

    probe(&mut runner);
    runner.note_idle_cycle_trap_result(0xA064, runner.m68k.cpu.read_reg(Register::D0), false); // MoveHHi
    assert!(runner.idle_cycle_probe.is_none(), "MoveHHi must cancel");
}

#[test]
fn counted_idle_passes_stop_before_the_update_would_set_different_flags() {
    // ADDQ.W #1 from 0x001C: results up to 0x7FFF keep N, Z, V and C clear.
    assert_eq!(passes_with_unchanged_flags(0x001C, 1, 2), 0x7FFF - 0x001C);
    // Upper half: stop before the carry out at 0xFFFF -> 0x0000.
    assert_eq!(passes_with_unchanged_flags(0x8005, 1, 2), 0xFFFF - 0x8005);
    // The observed pass itself crossed the sign bit or produced zero.
    assert_eq!(passes_with_unchanged_flags(0x8000, 1, 2), 0);
    assert_eq!(passes_with_unchanged_flags(0x0000, 1, 2), 0);
    // Byte and long counters, and a step of four.
    assert_eq!(passes_with_unchanged_flags(0x10, 4, 1), (0x7F - 0x10) / 4);
    assert_eq!(
        passes_with_unchanged_flags(0x0001_0000, 1, 4),
        0x7FFF_FFFF - 0x0001_0000
    );
    // SUBQ.W #1 (step 0xFFFF): stop before zero, or before crossing back
    // below the sign bit.
    assert_eq!(passes_with_unchanged_flags(0x0010, 0xFFFF, 2), 0x0F);
    assert_eq!(passes_with_unchanged_flags(0x8010, 0xFFFF, 2), 0x10);
    assert_eq!(passes_with_unchanged_flags(0x7FFF, 0xFFFF, 2), 0);
}

#[test]
fn only_add_or_subtract_immediate_to_memory_may_update_an_idle_counter() {
    assert_eq!(add_immediate_to_memory_width(0x526D), Some(2)); // ADDQ.W #1,d16(A5)
    assert_eq!(add_immediate_to_memory_width(0x52B9), Some(4)); // ADDQ.L #1,abs.L
    assert_eq!(add_immediate_to_memory_width(0x5310), Some(1)); // SUBQ.B #1,(A0)
    assert_eq!(add_immediate_to_memory_width(0x066D), Some(2)); // ADDI.W #imm,d16(A5)
    assert_eq!(add_immediate_to_memory_width(0x04B8), Some(4)); // SUBI.L #imm,abs.W
    assert_eq!(add_immediate_to_memory_width(0x5241), None); // ADDQ.W #1,D1
    assert_eq!(add_immediate_to_memory_width(0x5249), None); // ADDQ.W #1,A1
    assert_eq!(add_immediate_to_memory_width(0x51C8), None); // DBF D0 (size 3)
    assert_eq!(add_immediate_to_memory_width(0x527A), None); // PC-relative destination
    assert_eq!(add_immediate_to_memory_width(0x302D), None); // MOVE.W d16(A5),D0
}

#[test]
fn an_idle_counter_is_verified_only_when_its_update_is_its_sole_reader() {
    use crate::memory::{AccessHit, AccessSource};
    let pc = 0x0061_7CAC;
    let hit = |write, address, len, source| AccessHit {
        write,
        address,
        len,
        source,
    };
    let rmw = AccessSource::Instruction(pc);
    let changes = [(0x0060_7724u32, 0x001C_0000u32, 0x001D_0000u32)];
    let opcode = |at: u32| if at == pc { 0x526D } else { 0x302D };
    let bytes = |address: u32| match address {
        0x0060_7724 => (0x00, 0x00),
        0x0060_7725 => (0x1C, 0x1D),
        _ => (0, 0),
    };
    let counter = IdleCounter {
        address: 0x0060_7724,
        width: 2,
        step: 1,
    };
    let pair = [
        hit(false, 0x0060_7724, 2, rmw),
        hit(true, 0x0060_7724, 2, rmw),
    ];
    assert_eq!(
        verified_idle_counter(&pair, &changes, opcode, bytes),
        Some(counter)
    );

    // Another instruction also reads it: its value can steer the loop.
    let other = AccessSource::Instruction(pc + 8);
    let read_elsewhere = [pair[0], pair[1], hit(false, 0x0060_7724, 2, other)];
    assert_eq!(
        verified_idle_counter(&read_elsewhere, &changes, opcode, bytes),
        None
    );
    // Host code (a trap) touched it.
    let host = [hit(false, 0x0060_7724, 2, AccessSource::Host), pair[1]];
    assert_eq!(verified_idle_counter(&host, &changes, opcode, bytes), None);
    // A load and a store by different instructions, or by a MOVE.
    let split = [pair[0], hit(true, 0x0060_7724, 2, other)];
    assert_eq!(verified_idle_counter(&split, &changes, opcode, bytes), None);
    let moved = [
        hit(false, 0x0060_7724, 2, other),
        hit(true, 0x0060_7724, 2, other),
    ];
    assert_eq!(verified_idle_counter(&moved, &changes, opcode, bytes), None);
    // Bad Mojo's ADDQ.L #1 on a long at $00607722: the bus stores only
    // the two low bytes that changed.
    let long_changes = [
        (0x0060_7720u32, 0x0000_0000u32, 0x0000_0000u32),
        (0x0060_7724, 0x0863_0000, 0x0864_0000),
    ];
    let long_changes = &long_changes[1..];
    let long_opcode = |at: u32| if at == pc { 0x52AD } else { 0x302D }; // ADDQ.L #1,d16(A5)
    let long_bytes = |address: u32| match address {
        0x0060_7724 => (0x08, 0x08),
        0x0060_7725 => (0x63, 0x64),
        _ => (0, 0),
    };
    let long_hits = [
        hit(false, 0x0060_7722, 4, rmw),
        hit(true, 0x0060_7724, 1, rmw),
        hit(true, 0x0060_7725, 1, rmw),
    ];
    assert_eq!(
        verified_idle_counter(&long_hits, long_changes, long_opcode, long_bytes),
        Some(IdleCounter {
            address: 0x0060_7722,
            width: 4,
            step: 1
        })
    );
    // A write outside the operand the instruction read.
    let stray = [long_hits[0], hit(true, 0x0060_7726, 1, rmw)];
    assert_eq!(
        verified_idle_counter(&stray, long_changes, long_opcode, long_bytes),
        None
    );
    // A changed byte the counter does not cover.
    let wider = [(0x0060_7724u32, 0x001C_0000u32, 0x001D_0001u32)];
    assert_eq!(verified_idle_counter(&pair, &wider, opcode, bytes), None);
}

#[test]
fn failed_counter_verifications_back_a_site_off_exponentially() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let site = 0x0002_0000u32;
    let resume = |runner: &FixtureRunner| {
        runner
            .idle_cycle_sites
            .iter()
            .find(|rec| rec.site == site)
            .unwrap()
            .counter_resume_tick
    };
    for (failure, wait) in [4u32, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 2048]
        .iter()
        .enumerate()
    {
        runner.note_idle_counter_verification(site, 1000, false);
        assert_eq!(resume(&runner), 1000 + wait, "failure {}", failure + 1);
    }
    runner.note_idle_counter_verification(site, 5000, true);
    assert_eq!(resume(&runner), 5000);
    runner.note_idle_counter_verification(site, 5000, false);
    assert_eq!(resume(&runner), 5004, "success resets the streak");
}

#[test]
fn idle_cycle_backoff_expires_across_tick_wrap() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.idle_cycle_sites[0] = IdleCycleSiteRecord {
        site: 0x20000,
        tick: u32::MAX - 1,
        probes: 0,
        cancel_streak: 2,
        resume_tick: (u32::MAX - 1).wrapping_add(4),
        ..IdleCycleSiteRecord::default()
    };
    assert!(runner.idle_cycle_site_is_busy(0x20000, u32::MAX));
    assert!(runner.idle_cycle_site_is_busy(0x20000, 0));
    assert!(runner.idle_cycle_site_is_busy(0x20000, 1));
    assert!(!runner.idle_cycle_site_is_busy(0x20000, 2));
}

#[test]
fn repeated_trap_cancels_back_a_site_off_and_a_closed_proof_resets_it() {
    // A poll loop can die to a foreign trap on every pass at
    // several sites. One cancel is routine; a streak engages an
    // exponential backoff so a doomed site stops paying the
    // armed-journal tax on every poll, and a probe that later
    // closes on its origin site clears the backoff again.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
    runner.m68k.cpu.core.ppc = trap_pc;
    runner.m68k.cpu.core.ir = 0xA975;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);

    for _ in 0..2 {
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
        assert!(runner.idle_cycle_probe.is_some());
        runner.note_idle_cycle_trap_result(0xA893, runner.m68k.cpu.read_reg(Register::D0), false); // MoveTo cancels
        assert!(runner.idle_cycle_probe.is_none());
    }

    // Two consecutive trap cancels back the site off: no probe can
    // begin here while the backoff runs.
    for _ in 0..4 {
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    }
    assert!(runner.idle_cycle_probe.is_none());

    // Backoff expired (streak 2 = 4 ticks): probing resumes, and a
    // proof that closes on its origin resets the streak entirely.
    runner.bus.write_long(0x016A, 104);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(runner.idle_cycle_probe.is_some());
    assert!(runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    let rec = runner
        .idle_cycle_sites
        .iter()
        .find(|rec| rec.site == trap_pc)
        .expect("site record");
    assert_eq!(rec.cancel_streak, 0);
    assert_eq!(rec.resume_tick, 0);
}

#[test]
fn chrome_repaint_stays_out_of_an_armed_idle_journal() {
    // The runner repaints host-owned chrome every frame. Painted under an
    // armed idle-proof journal it would be recorded against the proof
    // (and at 8 bpp overflow it -- see
    // memory::bus::tests::suspended_write_probe_ignores_writes_and_rearms_intact);
    // the runner's wrapper must leave the journal armed and untouched.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let screen_base = 0x0040_0000u32;
    runner.dispatcher.screen_mode = (screen_base, 1024, 1024, 768, 8);
    runner.bus.write_long(0x0824, screen_base);
    runner.bus.write_word(0x0BAA, 20);

    runner.bus.begin_write_probe();
    runner.redraw_chrome_outside_idle_journal();
    assert!(!runner.bus.take_write_probe_overflow());
    assert!(
        runner.bus.suspend_write_probe().is_some(),
        "the journal must still be armed after the repaint"
    );
    runner.bus.cancel_write_probe();

    runner.bus.begin_write_probe();
    runner.redraw_chrome_outside_idle_journal();
    assert!(runner.bus.finish_write_probe_unchanged());
}

#[test]
fn first_parked_repaint_revokes_the_park_when_guest_overwrote_a_chrome_pixel() {
    // Issue #1052: the park reuses its proof without re-execution, so a
    // suspended repaint that is not byte-identical (guest code scribbled
    // over chrome before entering the idle loop) would silently change
    // guest RAM relative to the proven state. It must revoke the park.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let screen_base = 0x0040_0000u32;
    runner.dispatcher.screen_mode = (screen_base, 1024, 1024, 768, 8);
    runner.bus.write_long(0x0824, screen_base);
    runner.bus.write_word(0x0BAA, 20);

    runner.dispatcher.menus.push(crate::trap::menu::Menu {
        id: 1,
        title: String::from("Apple"),
        items: Vec::new(),
        enabled: true,
        handle: 0,
        in_menu_bar: true,
        hierarchical: false,
        visible_in_menu_bar: true,
    });
    runner.dispatcher.front_window = 0;
    runner.dispatcher.fullscreen_locked = false;
    runner.dispatcher.menu_bar_hidden = false;

    // Establish the current chrome pixels, then scribble one menu-bar
    // pixel the way pre-idle guest drawing would.
    runner.redraw_chrome_outside_idle_journal();
    let pixel = screen_base + 5 * 1024 + 100;
    assert_ne!(
        runner.bus.read_byte(pixel),
        0xAA,
        "fixture: a painted menu-bar pixel must differ from the sentinel"
    );
    runner.bus.write_byte(pixel, 0xAA);

    runner.park_proven_idle_cycle(0x0002_0000, 205);
    assert!(runner.idle_cycle_sleep.is_some());

    runner.redraw_chrome_outside_idle_journal();
    assert_ne!(
        runner.bus.read_byte(pixel),
        0xAA,
        "the repaint repainted the scribbled chrome pixel"
    );
    assert!(
        runner.idle_cycle_sleep.is_none(),
        "a repaint that changed guest RAM must revoke the park"
    );
    assert!(
        runner.bus.suspend_write_probe().is_none(),
        "the revoked park's journal must be closed"
    );
}

#[test]
fn byte_identical_parked_repaints_keep_the_park() {
    // The control for the revocation gate: chrome that is already
    // current repaints byte-identically, the park survives, and its
    // journal stays armed and unchanged.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let screen_base = 0x0040_0000u32;
    runner.dispatcher.screen_mode = (screen_base, 1024, 1024, 768, 8);
    runner.bus.write_long(0x0824, screen_base);
    runner.bus.write_word(0x0BAA, 20);

    runner.dispatcher.menus.push(crate::trap::menu::Menu {
        id: 1,
        title: String::from("Apple"),
        items: Vec::new(),
        enabled: true,
        handle: 0,
        in_menu_bar: true,
        hierarchical: false,
        visible_in_menu_bar: true,
    });
    runner.dispatcher.front_window = 0;
    runner.dispatcher.fullscreen_locked = false;
    runner.dispatcher.menu_bar_hidden = false;

    runner.redraw_chrome_outside_idle_journal();
    runner.park_proven_idle_cycle(0x0002_0000, 205);
    assert!(runner.idle_cycle_sleep.is_some());

    runner.redraw_chrome_outside_idle_journal();
    runner.redraw_chrome_outside_idle_journal();
    assert!(
        runner.idle_cycle_sleep.is_some(),
        "byte-identical repaints must keep the park"
    );
    let journal = runner
        .bus
        .suspend_write_probe()
        .expect("the park's journal must still be armed");
    runner.bus.resume_write_probe(journal);
    assert!(runner.bus.finish_write_probe_unchanged());
}

#[test]
fn host_snapshot_tracks_window_list_and_pending_native_menu_selection() {
    let mut runner = FixtureRunner::new(1024 * 1024, FixtureRunnerConfig::default());
    let before = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    runner.dispatcher.window_list.push(0x0012_3456);
    assert_ne!(before, IdleCycleHostSnapshot::capture(&runner.dispatcher));
    runner.dispatcher.window_list.pop();
    assert_eq!(before, IdleCycleHostSnapshot::capture(&runner.dispatcher));
    runner
        .dispatcher
        .pending_native_menu_selection
        .stage((3, 1));
    assert_ne!(before, IdleCycleHostSnapshot::capture(&runner.dispatcher));
}

#[test]
fn volume_query_idle_proof_tracks_working_directory_changes() {
    let runner = FixtureRunner::new(1024 * 1024, FixtureRunnerConfig::default());
    let before = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    runner.dispatcher.app_wd_refnum.with_mut(|refnum| *refnum = -42);
    assert_ne!(before, IdleCycleHostSnapshot::capture(&runner.dispatcher));
    let volume = crate::process_context::ProcessVfsVolumeRecord {
        ref_num: -1, name: "Disk".into(), root_dir_id: 2, attributes: 0,
        file_count: 1, allocation_block_count: 100, allocation_block_size: 4096,
        clump_size: 4096, free_blocks: 50, bitmap_start: 3, allocation_pointer: 4,
        allocation_start: 5, next_catalog_id: 17, created_date: 1, modified_date: 2,
    };
    runner.dispatcher.vfs_volumes.with_mut(|volumes| volumes.push(volume));
    let mounted = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    runner.dispatcher.vfs_volumes.with_mut(|volumes| volumes[0].free_blocks -= 1);
    assert_ne!(mounted, IdleCycleHostSnapshot::capture(&runner.dispatcher));
    assert!(idle_cycle_trap_is_journal_complete(0xA007, true, true, true, 0, false, false));
    assert!(!idle_cycle_trap_is_journal_complete(0xA407, true, true, true, 0, false, false));
}

#[test]
fn port_idle_proof_tracks_quickdraw_host_state() {
    let mut runner = FixtureRunner::new(1024 * 1024, FixtureRunnerConfig::default());
    let before = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    runner.dispatcher.qddone_seen_ports.insert(0x1234);
    assert_ne!(before, IdleCycleHostSnapshot::capture(&runner.dispatcher));
    runner.dispatcher.qddone_seen_ports.clear();
    runner.dispatcher.tx_size = 14;
    assert_ne!(before, IdleCycleHostSnapshot::capture(&runner.dispatcher));
}

#[test]
fn window_and_textedit_mutators_still_cancel_an_idle_probe() {
    // The admission is a list of specific traps, not a range: the
    // neighbours that mutate host-mirrored window or TextEdit state
    // must go on cancelling.
    for opcode in [0xA918u16, 0xA91F, 0xA928, 0xA929, 0xA9D8, 0xA9D9, 0xA9DC] {
        let mut runner = FixtureRunner::new(1024 * 1024, FixtureRunnerConfig::default());
        let trap_pc = 0x0002_0000u32;
        runner.m68k.cpu.write_reg(Register::A7, 0x0008_0000);
        runner.set_guest_tick_for_test(100);
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
        assert!(runner.idle_cycle_probe.is_some());
        runner.note_idle_cycle_trap_result(opcode, runner.m68k.cpu.read_reg(Register::D0), false);
        assert!(
            runner.idle_cycle_probe.is_none(),
            "{opcode:04X} must cancel the probe"
        );
    }
}

#[test]
fn teidle_inside_a_proof_parks_when_idle_and_fails_on_memory_when_it_blinks() {
    // TEIdle is admitted because it either writes nothing or stamps
    // caretState/caretTime into guest RAM before it paints. Both halves
    // of that claim, through the real handler under a real probe.
    for (blink_due, expect_park) in [(false, true), (true, false)] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let trap_pc = 0x0002_0000u32;
        let sp = 0x0010_0000u32;
        let te_handle = 0x0020_0000u32;
        let te_rec = 0x0020_0100u32;
        runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
        runner.m68k.cpu.core.ppc = trap_pc;
        runner.m68k.cpu.core.ir = 0xA975; // the loop's TickCount anchor
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.bus.write_long(te_handle, te_rec);
        runner.bus.write_word(te_rec + 0x20, 5); // selStart
        runner.bus.write_word(te_rec + 0x22, 5); // selEnd: an insertion point
        runner.bus.write_word(te_rec + 0x24, 1); // active
        runner
            .bus
            .write_long(te_rec + 0x34, if blink_due { 60 } else { 100 }); // caretTime
        runner.bus.write_word(te_rec + 0x38, 0); // caretState
                                                 // The argument slot holds hTE before the journal opens, so the
                                                 // loop's push below rewrites the same bytes.
        runner.bus.write_long(sp - 4, te_handle);
        runner.m68k.cpu.write_reg(Register::A7, sp);
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
        assert!(runner.idle_cycle_probe.is_some());

        let before = CpuArchitecturalSnapshot::capture(&runner.m68k.cpu.core);
        // One loop iteration: push hTE, call TEIdle (which pops it).
        runner.m68k.cpu.write_reg(Register::A7, sp - 4);
        runner.bus.write_long(sp - 4, te_handle);
        let result =
            runner
                .dispatcher
                .dispatch_dialog(true, 0x1DA, &mut runner.m68k.cpu, &mut runner.bus);
        assert!(result.unwrap().is_ok());
        assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
        runner.note_idle_cycle_trap_result(0xA9DA, runner.m68k.cpu.read_reg(Register::D0), false);
        assert!(runner.idle_cycle_probe.is_some(), "TEIdle is admitted");
        assert_eq!(
            before,
            CpuArchitecturalSnapshot::capture(&runner.m68k.cpu.core),
            "TEIdle must leave the architectural state as it found it"
        );
        assert_eq!(runner.bus.read_word(te_rec + 0x38), u16::from(blink_due));

        let parked = runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105));
        assert_eq!(parked, expect_park, "blink_due={blink_due}");
        assert_eq!(runner.idle_cycle_sleep.is_some(), expect_park);
    }
}

#[test]
fn poll_anchor_covers_the_input_family_and_microseconds_only() {
    for opcode in [0xA972u16, 0xA973, 0xA974, 0xA975, 0xA976, 0xAD76, 0xA193] {
        assert!(is_poll_anchor_trap(opcode), "{opcode:04X}");
    }
    // $A893 is the Toolbox trap sharing Microseconds' low byte; $A192 and
    // $A194 are its OS-trap neighbours.
    for opcode in [0xA970u16, 0xA971, 0xA991, 0xA9EB, 0xA893, 0xA192, 0xA194, 0x4E71] {
        assert!(!is_poll_anchor_trap(opcode), "{opcode:04X}");
    }
}

#[test]
fn input_poll_cycle_proves_and_parks_like_a_null_event_cycle() {
    // The crawl shape: a cycle anchored at a GetKeys site with no event
    // trap anywhere in it. The exact-state proof must park it to the
    // next tick exactly as it parks a null-event loop.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    let sp = 0x0010_0000u32;
    let keymap = 0x0020_0000u32;
    runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
    runner.m68k.cpu.core.ppc = trap_pc;
    runner.m68k.cpu.core.ir = 0xA976;
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    // The prior (pre-proof) iteration already left the KeyMap and the
    // SANE-computed scroll position in place; the journal compares
    // against exactly this state.
    runner.bus.write_long(keymap, 0);
    runner.bus.write_long(keymap + 16, 0x0001_0000);

    assert!(!runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(105)));
    assert!(!runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(105)));
    assert!(runner.idle_cycle_probe.is_some());

    // One full iteration: GetKeys rewrites the same all-zero KeyMap,
    // Button and TickCount report unchanged host state, SANE recomputes
    // the same scroll position into a scratch long.
    runner.bus.write_long(keymap, 0);
    runner.note_idle_cycle_trap_result(0xA976, runner.m68k.cpu.read_reg(Register::D0), false);
    runner.note_idle_cycle_trap_result(0xA974, runner.m68k.cpu.read_reg(Register::D0), false);
    runner.note_idle_cycle_trap_result(0xA975, runner.m68k.cpu.read_reg(Register::D0), false);
    runner.bus.write_long(keymap + 16, 0x0001_0000);
    runner.bus.write_long(keymap + 16, 0x0001_0000);
    runner.note_idle_cycle_trap_result(0xA9EB, runner.m68k.cpu.read_reg(Register::D0), false);
    assert!(
        runner.idle_cycle_probe.is_some(),
        "cycle traps kept the probe"
    );

    // At the frame's tick cap, a proven cycle parks (the GUI case:
    // sleep to the next frame instead of spinning out the cap).
    assert!(runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(100)));
    assert_eq!(runner.guest_tick(), 100);
    assert!(runner.idle_cycle_sleep.is_some());
}

/// A delay that polls Microseconds against a deadline held in memory, with
/// every variable a global:
///
///   loop: _Microseconds
///         MOVE.L  D0,(now).L
///         MOVE.L  (end).L,D0
///         SUB.L   (now).L,D0
///         MOVE.L  D0,(remaining).L
///         BGT.S   loop
///
/// `end` is the Microseconds low word of tick `end_tick`.
fn microseconds_deadline_wait(tick: u32, end_tick: u32) -> (FixtureRunner, u32) {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let now = 0x0020_0000u32;
    let end = now + 4;
    let remaining = now + 8;
    let long = |address: u32| [(address >> 16) as u16, address as u16];
    let mut words = vec![0xA193, 0x23C0];
    words.extend(long(now));
    words.push(0x2039);
    words.extend(long(end));
    words.push(0x90B9);
    words.extend(long(now));
    words.push(0x23C0);
    words.extend(long(remaining));
    words.push(0x6EE4);
    words.push(0x4E71);
    for (index, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + index as u32 * 2, word);
    }
    let (end_low, _) = crate::time_manager::evaluate_microseconds_registers(end_tick);
    runner.bus.write_long(end, end_low);
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, tick);
    runner.set_guest_tick_for_test(tick);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    (runner, code)
}

#[test]
fn microseconds_deadline_wait_proves_and_parks_until_the_next_tick() {
    let (mut runner, code) = microseconds_deadline_wait(100, 102);
    let (steps, running) = runner.run_steps_internal(
        1_000,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(running);
    assert!(steps < 1_000, "the wait parks instead of spinning out the slice");
    let sleep = runner
        .idle_cycle_sleep
        .as_ref()
        .expect("a Microseconds poll that changes nothing should prove an identity cycle");
    assert_eq!(sleep.trap_pc, code);
    assert_eq!(sleep.wake_tick, 101);

    assert!(!runner.try_resume_proven_idle_cycle(Some(102)));
    assert_eq!(runner.guest_tick(), 101);
    assert!(runner.idle_cycle_sleep.is_none());
    assert_eq!(runner.m68k.cpu.core.pc, code + 2);
}

#[test]
fn microseconds_deadline_wait_that_has_expired_leaves_the_loop() {
    let (mut runner, code) = microseconds_deadline_wait(100, 100);
    let (_, running) = runner.run_steps_internal(
        6,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(running);
    assert!(runner.idle_cycle_sleep.is_none());
    assert_eq!(runner.m68k.cpu.core.pc, code + 28, "fell through the BGT");
    assert_eq!(runner.bus.read_long(0x0020_0008), 0, "remaining reached zero");
}

/// A hit-testing wait: each pass asks whether a point held in a global lies
/// in a region, then polls TickCount against a deadline.
///
///   loop: SUBQ.W  #2,SP
///         MOVE.L  (pt).L,-(SP)
///         MOVE.L  (rgn).L,-(SP)
///         _PtInRgn
///         MOVE.W  (SP)+,D1
///         SUBQ.L  #4,SP
///         _TickCount
///         MOVE.L  (SP)+,D0
///         CMP.L   (end).L,D0
///         BLT.S   loop
///
/// The region is the rectangle (0,0)-(100,100); `point` is (v, h).
fn region_hit_test_wait(tick: u32, end_tick: u32, point: (i16, i16)) -> (FixtureRunner, u32) {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let pt = 0x0020_0000u32;
    let rgn = pt + 4;
    let end = pt + 8;
    let handle = pt + 0x20;
    let region = pt + 0x40;
    let long = |address: u32| [(address >> 16) as u16, address as u16];
    let mut words = vec![0x554F, 0x2F39];
    words.extend(long(pt));
    words.push(0x2F39);
    words.extend(long(rgn));
    words.extend([0xA8E8, 0x321F, 0x598F, 0xA975, 0x201F, 0xB0B9]);
    words.extend(long(end));
    words.extend([0x6DE0, 0x4E71]);
    for (index, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + index as u32 * 2, word);
    }
    runner.bus.write_word(pt, point.0 as u16);
    runner.bus.write_word(pt + 2, point.1 as u16);
    runner.bus.write_long(rgn, handle);
    runner.bus.write_long(end, end_tick);
    runner.bus.write_long(handle, region);
    for (index, word) in [10u16, 0, 0, 100, 100].into_iter().enumerate() {
        runner.bus.write_word(region + index as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, tick);
    runner.set_guest_tick_for_test(tick);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    (runner, code)
}

#[test]
fn region_hit_test_wait_proves_and_parks_until_the_next_tick() {
    for (point, inside) in [((10, 20), 0x0100), ((10, 200), 0)] {
        let (mut runner, code) = region_hit_test_wait(100, 102, point);
        runner.m68k.cpu.write_reg(Register::D1, 0xFFFF_FFFF);
        let (steps, running) = runner.run_steps_internal(
            1_000,
            Some(100),
            0,
            true,
            false,
            FrameFinalization::Deferred,
        );
        assert!(running);
        assert!(steps < 1_000, "the wait parks instead of spinning out the slice");
        let sleep = runner
            .idle_cycle_sleep
            .as_ref()
            .expect("a PtInRgn hit test that changes nothing should not cancel the proof");
        assert_eq!(sleep.trap_pc, code + 20, "anchored on the TickCount poll");
        assert_eq!(sleep.wake_tick, 101);
        assert_eq!(
            runner.m68k.cpu.read_reg(Register::D1) & 0xFFFF,
            inside,
            "the hit test still ran and returned its result"
        );
    }
}

#[test]
fn region_hit_test_wait_that_has_expired_leaves_the_loop() {
    let (mut runner, code) = region_hit_test_wait(100, 100, (10, 20));
    let (_, running) = runner.run_steps_internal(
        10,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(running);
    assert!(runner.idle_cycle_sleep.is_none());
    assert_eq!(runner.m68k.cpu.core.pc, code + 32, "fell through the BLT");
}

#[test]
fn period_two_poll_cycle_proves_and_advances() {
    // The measured EV Override crawl shape: the wait loop alternates
    // two polled keycodes through D5, so consecutive same-site
    // arrivals never match -- only every second one does. The proof
    // must hold its journal across the period and close on the
    // origin state.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);

    let set_d5 = |runner: &mut FixtureRunner, v: u32| runner.m68k.cpu.core.set_d(5, v);

    set_d5(&mut runner, 0x39);
    assert!(!runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(100)));
    assert!(!runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(100)));
    assert!(
        runner.idle_cycle_probe.is_some(),
        "probe armed at 0x39 state"
    );

    set_d5(&mut runner, 0x2C);
    assert!(
        !runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(100)),
        "mid-period arrival must not prove"
    );
    assert!(
        runner.idle_cycle_probe.is_some(),
        "mid-period arrival must keep the probe alive"
    );

    set_d5(&mut runner, 0x39);
    assert!(
        runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(100)),
        "origin state closes the period-2 proof and parks at the cap"
    );
    assert!(runner.idle_cycle_sleep.is_some());
}

#[test]
fn aperiodic_state_walk_never_proves() {
    // A register marching through fresh values every pass is real
    // progress: the period tolerance must give up at the cap, not
    // fabricate a proof.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);

    for step in 0..24u32 {
        runner.m68k.cpu.core.set_d(5, 0x1000 + step);
        assert!(
            !runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(100)),
            "step {step} must not prove"
        );
    }
    assert!(runner.idle_cycle_sleep.is_none());
}

#[test]
fn cycle_longer_than_period_cap_never_proves() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);

    runner.m68k.cpu.core.set_d(5, 0);
    assert!(!runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(100)));
    assert!(!runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(100)));
    for state in 1..=IDLE_CYCLE_MAX_PERIOD {
        runner.m68k.cpu.core.set_d(5, u32::from(state));
        assert!(!runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(100)));
    }
    runner.m68k.cpu.core.set_d(5, 0);
    assert!(!runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(100)));
    assert!(runner.idle_cycle_sleep.is_none());
}

#[test]
fn exact_null_event_cycle_supports_alternating_sites_headlessly() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let site_a = 0x0002_0000u32;
    let site_b = 0x0002_1000u32;
    runner.m68k.cpu.write_reg(Register::PC, site_a + 2);
    runner.m68k.cpu.core.ppc = site_a;
    runner.m68k.cpu.core.ir = 0xA970;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);

    assert!(!runner.try_exact_null_event_cycle_fastfwd(site_a, None));
    assert!(!runner.try_exact_null_event_cycle_fastfwd(site_b, None));
    assert_eq!(runner.idle_cycle_last_seen, Some((site_a, 100)));

    assert!(!runner.try_exact_null_event_cycle_fastfwd(site_a, None));
    assert!(runner.idle_cycle_probe.is_some());
    assert!(!runner.try_exact_null_event_cycle_fastfwd(site_b, None));
    assert!(runner.idle_cycle_probe.is_some());

    assert!(!runner.try_exact_null_event_cycle_fastfwd(site_a, None));
    assert_eq!(runner.guest_tick(), 101);
    assert!(runner.idle_cycle_probe.is_none());
    assert!(runner.idle_cycle_sleep.is_none());
}

#[test]
fn exact_null_event_cycle_releases_stale_anchor_for_inner_wait_loop() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let site_a = 0x0002_0000u32;
    let site_b = 0x0002_1000u32;
    let site_c = 0x0002_2000u32;
    runner.m68k.cpu.write_reg(Register::PC, site_b + 2);
    runner.m68k.cpu.core.ppc = site_b;
    runner.m68k.cpu.core.ir = 0xA975;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);

    // One-shot pre-loop poll at site_a anchors tick 100.
    assert!(!runner.try_exact_null_event_cycle_fastfwd(site_a, None));
    assert_eq!(runner.idle_cycle_last_seen, Some((site_a, 100)));

    // Up to 8 other-site arrivals keep site_a preserved so small alternating
    // outer loops still close on site_a.
    for i in 0..8 {
        let site = if i % 2 == 0 { site_b } else { site_c };
        assert!(!runner.try_exact_null_event_cycle_fastfwd(site, None));
        assert_eq!(runner.idle_cycle_last_seen, Some((site_a, 100)));
        assert!(runner.idle_cycle_probe.is_none());
    }

    // Once execution stays in an inner wait loop (site_b <-> site_c) past the
    // cap without site_a returning, site_b takes over as the same-tick anchor.
    assert!(!runner.try_exact_null_event_cycle_fastfwd(site_b, None));
    assert_eq!(runner.idle_cycle_last_seen, Some((site_b, 100)));
    assert_eq!(runner.idle_cycle_other_site_arrivals, 0);

    // The inner loop preserves site_b across site_c, starts a probe on the
    // next visit to site_b, keeps the active probe open even across many
    // site_c arrivals, and fast-forwards to tick 101 on the closing visit.
    assert!(!runner.try_exact_null_event_cycle_fastfwd(site_c, None));
    assert_eq!(runner.idle_cycle_last_seen, Some((site_b, 100)));
    assert!(!runner.try_exact_null_event_cycle_fastfwd(site_b, None));
    assert!(runner.idle_cycle_probe.is_some());
    for _ in 0..10 {
        assert!(!runner.try_exact_null_event_cycle_fastfwd(site_c, None));
        assert!(runner.idle_cycle_probe.is_some());
    }
    assert!(!runner.try_exact_null_event_cycle_fastfwd(site_b, None));
    assert_eq!(runner.guest_tick(), 101);
    assert!(runner.idle_cycle_probe.is_none());
}

#[test]
fn exact_idle_cycle_rejects_an_architectural_cpu_change() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
    runner.m68k.cpu.core.ppc = trap_pc;
    runner.m68k.cpu.core.ir = 0xA970;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);

    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 101, Some(100)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 101, Some(100)));
    assert!(runner.idle_cycle_probe.is_some());

    runner.m68k.cpu.write_reg(Register::D3, 1);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 101, Some(100)));
    assert_eq!(runner.guest_tick(), 100);
    assert!(runner.idle_cycle_sleep.is_none());
    assert!(
        runner.idle_cycle_probe.is_some(),
        "a changed state may start a new observation but must not reuse the old proof"
    );
}

/// A null-event state machine parked at tick 100, due to wake at tick 101.
/// Returns the runner and the address of its code.
fn parked_null_event_state_machine() -> (FixtureRunner, u32) {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let event = 0x0020_0000u32;
    let delay_base = 0x0021_0000u32;
    let tick_base = 0x0022_0000u32;
    let flag_base = 0x0023_0000u32;
    let stack = 0x0010_0000u32;

    // loop:
    //   SUBQ.W  #2,A7                 ; Boolean result slot
    //   MOVE.W  #-1,-(A7)             ; every event type
    //   PEA      event
    //   _GetNextEvent
    //   TST.W   (A7)+
    //   PEA      event.where
    //   _GlobalToLocal
    //   _SystemTask
    //   SUBQ.W  #4,A7                 ; TickCount result slot
    //   _TickCount
    //   MOVE.W  16(A0),D0             ; event/timeout predicate
    //   EXT.L   D0
    //   ADD.L   32(A1),D0
    //   CMP.L   (A7)+,D0
    //   SLT     D0
    //   TST.W   48(A2)
    //   SNE     D1
    //   OR.B    D1,D0
    //   BEQ.W   loop
    //
    // The event record is overwritten with host coordinates and then
    // converted to local coordinates on every pass. The write journal
    // must compare final values, not reject the temporary overwrite. The
    // post-TickCount words deliberately resemble a compiler-generated
    // event/timeout predicate. The proof is based on the complete cycle's
    // observed state, not on recognizing that instruction sequence.
    for (offset, word) in [
        (0, 0x554F),
        (2, 0x3F3C),
        (4, 0xFFFF),
        (6, 0x4879),
        (8, (event >> 16) as u16),
        (10, event as u16),
        (12, 0xA970),
        (14, 0x4A5F),
        (16, 0x4879),
        (18, ((event + 10) >> 16) as u16),
        (20, (event + 10) as u16),
        (22, 0xA871),
        (24, 0xA9B4),
        (26, 0x594F),
        (28, 0xA975),
        (30, 0x3028),
        (32, 16),
        (34, 0x48C0),
        (36, 0xD0A9),
        (38, 32),
        (40, 0xB09F),
        (42, 0x5DC0),
        (44, 0x4A6A),
        (46, 48),
        (48, 0x56C1),
        (50, 0x8001),
        (52, 0x6700),
        (54, 0xFFCA),
    ] {
        runner.bus.write_word(code + offset, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, stack);
    runner.m68k.cpu.write_reg(Register::A0, delay_base);
    runner.m68k.cpu.write_reg(Register::A1, tick_base);
    runner.m68k.cpu.write_reg(Register::A2, flag_base);
    runner.m68k.cpu.write_reg(Register::D0, 0);
    runner.m68k.cpu.write_reg(Register::D1, 0);
    runner.bus.write_word(delay_base + 16, 5);
    runner.bus.write_long(tick_base + 32, 100);
    runner.bus.write_word(flag_base + 48, 0);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);

    let (_, running) = runner.run_steps_internal(
        1_000,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(running);
    let sleep = runner
        .idle_cycle_sleep
        .as_ref()
        .expect("the complete null-event state machine should prove an identity cycle");
    assert_eq!(sleep.trap_pc, code + 12);
    assert_eq!(sleep.wake_tick, 101);
    (runner, code)
}

#[test]
fn exact_null_event_cycle_covers_the_complete_guest_state_machine() {
    let (mut runner, code) = parked_null_event_state_machine();
    assert!(
        runner.try_resume_proven_idle_cycle(Some(101)),
        "waking on the tick cap ends the slice"
    );
    assert_eq!(runner.guest_tick(), 101);
    assert!(runner.idle_cycle_sleep.is_none());
    assert_eq!(runner.m68k.cpu.core.pc, code + 14);
}

#[test]
fn a_parked_wait_that_wakes_before_the_tick_cap_keeps_running() {
    let (mut runner, code) = parked_null_event_state_machine();
    assert!(!runner.try_resume_proven_idle_cycle(Some(102)));
    assert_eq!(runner.guest_tick(), 101);
    assert!(runner.idle_cycle_sleep.is_none());
    assert_eq!(runner.m68k.cpu.core.pc, code + 14);
}

#[test]
fn a_slice_whose_parked_wait_wakes_on_the_tick_cap_runs_no_guest_code_in_that_tick() {
    // A slice that reaches its cap by executing stops at the tick turn. One
    // that reaches it by waking a parked wait must stop there too, leaving
    // the new tick's first instruction for the next slice.
    let (mut runner, code) = parked_null_event_state_machine();
    let registers = runner.m68k.cpu.core.dar;
    let (steps, running) = runner.run_steps_internal(
        1_000,
        Some(101),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(running);
    assert_eq!(steps, 0);
    assert_eq!(runner.guest_tick(), 101);
    assert_eq!(runner.m68k.cpu.core.pc, code + 14, "still at the trap's return");
    assert_eq!(runner.m68k.cpu.core.dar, registers);
}

#[test]
fn proven_idle_cycle_stops_sleeping_at_its_known_dependency() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    let sp = 0x0010_0000u32;
    runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
    runner.m68k.cpu.core.ppc = trap_pc;
    runner.m68k.cpu.core.ir = 0xA975;
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);

    runner.park_proven_idle_cycle(trap_pc, 103);
    assert!(!runner.try_resume_proven_idle_cycle(Some(110)));
    assert_eq!(runner.guest_tick(), 103);
    assert!(runner.idle_cycle_sleep.is_none());
    assert!(runner.bus.fast_mem_window().is_some());
}

#[test]
fn exact_idle_cycle_rejects_changed_memory_and_non_quiescent_traps() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    let scratch = 0x0020_0000u32;
    runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
    runner.m68k.cpu.core.ppc = trap_pc;
    runner.m68k.cpu.core.ir = 0xA975;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    runner.bus.write_byte(scratch, 1);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert_eq!(runner.guest_tick(), 100);

    runner.m68k.cpu.write_reg(Register::D0, 0x0004_0001); // LockPixels
    runner.note_idle_cycle_trap_result(0xAB1D, runner.m68k.cpu.read_reg(Register::D0), false); // non-admitted QDExtensions selector
    assert!(runner.idle_cycle_probe.is_none());
    assert!(runner.idle_cycle_last_seen.is_none());
    assert!(runner.bus.fast_mem_window().is_some());
}

#[test]
fn ordinary_tick_advance_cancels_an_exact_idle_cycle_probe() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000u32;
    runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 200, Some(105)));
    assert!(runner.idle_cycle_probe.is_some());

    runner.advance_guest_tick();

    assert!(runner.idle_cycle_probe.is_none());
    assert!(runner.idle_cycle_last_seen.is_none());
    assert!(runner.bus.fast_mem_window().is_some());
}

#[test]
fn spin_fastfwd_template_f_saved_register_beq_variant() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;

    // SUBQ.L #4,A7; _TickCount; MOVE.L (A7)+,D0
    // CMP.L D0,D7; BEQ.S back-to-SUBQ
    runner.bus.write_word(base, 0x598F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0xBE80);
    runner.bus.write_word(base + 8, 0x67F6);
    runner.bus.write_word(base + 10, 0x4E71);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::D7, 100);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);
    runner.bus.write_long(sp - 4, 100);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 101);
    assert_eq!(runner.bus.read_long(sp - 4), 101);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp - 4);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 4);
    assert_eq!(count, 0, "post-trap body remains for exact CPU execution");

    for _ in 0..3 {
        assert!(matches!(
            runner.m68k.cpu.step(&mut runner.bus),
            crate::cpu::StepResult::Ok
        ));
    }
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 101);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 10);
}

fn saved_register_deadline_wait(tick: u32, deadline: u32) -> FixtureRunner {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    for (offset, word) in [0x594F, 0xA975, 0x201F, 0xBA80, 0x62F6, 0x4E71]
        .into_iter()
        .enumerate()
    {
        runner.bus.write_word(base + offset as u32 * 2, word);
    }
    runner.bus.write_long(0x016A, tick);
    runner.set_guest_tick_for_test(tick);
    runner.m68k.cpu.write_reg(Register::D0, 0xDEAD_BEEF);
    runner.m68k.cpu.write_reg(Register::D5, deadline);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);
    runner.bus.write_long(0x0010_0000, tick);
    runner
}

#[test]
fn spin_fastfwd_saved_register_deadline_preserves_cpu_exit_state() {
    // SC2K's newspaper uses CMP.L D0,D5; BHI. Exercise both forms of
    // stack reservation and a deadline crossing the signed boundary.
    for preamble in [0x594F, 0x598F] {
        for (tick, deadline) in [(100, 101), (100, 107), (0x7FFF_FFFE, 0x8000_0001)] {
            let mut runner = saved_register_deadline_wait(tick, deadline);
            runner.bus.write_word(0x0001_0000, preamble);
            let mut count = 0;
            assert!(!runner.try_tickcount_spin_fastfwd(0x0001_0004, None, &mut count));
            assert_eq!(runner.guest_tick(), deadline);
            assert_eq!(runner.bus.read_long(0x0010_0000), deadline);
            assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 0xDEAD_BEEF);
            assert_eq!(runner.m68k.cpu.read_reg(Register::D5), deadline);
            assert_eq!(runner.m68k.cpu.read_reg(Register::A7), 0x0010_0000);
            assert_eq!(runner.m68k.cpu.read_reg(Register::PC), 0x0001_0004);
            assert_eq!(count, 0);
            // The real CPU executes MOVE/CMP/BHI, including stack and
            // condition flags, instead of synthesizing those side effects.
            for _ in 0..3 {
                assert!(matches!(
                    runner.m68k.cpu.step(&mut runner.bus),
                    crate::cpu::StepResult::Ok
                ));
            }
            assert_eq!(runner.m68k.cpu.read_reg(Register::D0), deadline);
            assert_eq!(runner.m68k.cpu.read_reg(Register::A7), 0x0010_0004);
            assert_eq!(runner.m68k.cpu.read_reg(Register::PC), 0x0001_000A);
            assert_eq!(runner.m68k.cpu.core.get_sr() & 0x0F, 4);
        }
    }
}

#[test]
fn spin_fastfwd_saved_register_deadline_rejects_expired_or_unsafe_loops() {
    for (tick, deadline) in [(100, 100), (101, 100), (u32::MAX, 0), (100, 1_000_101)] {
        let mut runner = saved_register_deadline_wait(tick, deadline);
        let mut count = 0;
        assert!(!runner.try_tickcount_spin_fastfwd(0x0001_0004, None, &mut count));
        assert_eq!(runner.guest_tick(), tick);
        assert_eq!(runner.bus.read_long(0x0010_0000), tick);
        assert_eq!(count, 0);
    }
    for (address, replacement) in [
        (0x0001_0000, 0x4E71), // Missing stack reservation.
        (0x0001_0002, 0xA976), // Different trap.
        (0x0001_0006, 0xB080), // MOVE clobbers the comparison register.
        (0x0001_0008, 0x62F4), // Branch includes extra, unchecked work.
        (0x0001_0008, 0x6200), // Extended branch encoding with zero displacement.
    ] {
        let mut runner = saved_register_deadline_wait(100, 105);
        runner.bus.write_word(address, replacement);
        runner.m68k.cpu.write_reg(Register::D0, 105);
        let mut count = 0;
        assert!(!runner.try_tickcount_spin_fastfwd(0x0001_0004, None, &mut count));
        assert_eq!(runner.guest_tick(), 100);
        assert_eq!(runner.bus.read_long(0x0010_0000), 100);
        assert_eq!(count, 0);
    }
    let mut runner = saved_register_deadline_wait(100, 105);
    runner.bus.write_word(0x0001_0006, 0xB080);
    runner.bus.write_word(0x0001_0008, 0x67F6);
    runner.m68k.cpu.write_reg(Register::D0, 100);
    let mut count = 0;
    assert!(!runner.try_tickcount_spin_fastfwd(0x0001_0004, None, &mut count));
    assert_eq!(
        runner.guest_tick(),
        100,
        "CMP D0,D0; BEQ cannot become unequal"
    );
}

#[test]
fn spin_fastfwd_saved_register_deadline_honors_gui_cap_and_vbl_callbacks() {
    let mut runner = saved_register_deadline_wait(100, 105);
    runner.set_instructions_per_tick(1_000);
    runner.tick_budget = 777;
    let mut count = 0;
    assert!(runner.try_tickcount_spin_fastfwd(0x0001_0004, Some(102), &mut count));
    assert_eq!(runner.guest_tick(), 102);
    assert_eq!(runner.bus.read_long(0x0010_0000), 102);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), 0x0001_0004);
    assert_eq!(runner.tick_budget, 1_000);
    assert_eq!(count, 0);

    // Advancing the clock must yield to a due VBL callback before the
    // deadline; its stack and resume PC belong to ordinary callback code.
    let mut runner = saved_register_deadline_wait(100, 105);
    runner.m68k.cpu.core.set_sr_noint_nosp(0x2000);
    let task = 0x0020_2000;
    runner.bus.write_word(task + 4, 1);
    runner.bus.write_long(task + 6, 0x0004_1234);
    runner.bus.write_word(task + 10, 1);
    runner.bus.write_word(task + 12, 0);
    runner.dispatcher.vbl_tasks.push(VblTask {
        task_ptr: task,
        architecture: CallbackTaskArchitecture::M68k,
        slot: None,
        pending: false,
    });
    assert!(!runner.try_tickcount_spin_fastfwd(0x0001_0004, None, &mut count));
    assert_eq!(runner.guest_tick(), 101);
    assert_eq!(runner.bus.read_long(0x0010_0000), 100);
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 0xDEAD_BEEF);
    assert_eq!(
        runner.m68k.cpu.read_reg(Register::PC),
        runner.vbl_trampoline
    );
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), 0x000F_FFFC);
    assert_eq!(runner.bus.read_long(0x000F_FFFC), 0x0001_0004);
    let active = runner
        .active_interrupt_callback
        .expect("VBL callback pending");
    assert!(matches!(active.source, ActiveInterruptCallbackSource::Vbl));
    assert_eq!(active.resume_pc, 0x0001_0004);
    assert_eq!(active.resume_sp, 0x0010_0000);
}

#[test]
fn spin_fastfwd_template_f_rejects_stateful_branch_target() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;

    // The branch includes an ADDQ before the canonical TickCount preamble,
    // so skipping the loop would incorrectly discard stateful work.
    runner.bus.write_word(base, 0x52B8);
    runner.bus.write_word(base + 2, 0x0002);
    runner.bus.write_word(base + 4, 0x594F);
    runner.bus.write_word(base + 6, 0xA975);
    runner.bus.write_word(base + 8, 0x201F);
    runner.bus.write_word(base + 10, 0xBE80);
    runner.bus.write_word(base + 12, 0x67F2);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::D7, 100);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.bus.write_long(sp - 4, 100);

    let mut count = 0usize;
    runner.try_tickcount_spin_fastfwd(base + 8, None, &mut count);

    assert_eq!(runner.guest_tick(), 100);
    assert_eq!(runner.bus.read_long(sp - 4), 100);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp - 4);
    assert_eq!(count, 0);
}

#[test]
fn spin_fastfwd_template_g_elapsed_frame_local_variant() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let a5 = 0x0001_8000u32;
    let a6 = 0x0010_1000u32;
    let sp = 0x0010_0000u32;

    // SUBQ.L #4,A7; _TickCount; MOVE.L (A7)+,D0
    // MOVE.L D0,-4(A6); MOVE.L -4(A6),D0
    // SUB.L -36(A5),D0; MOVEA.W 8(A6),A0
    // CMPA.L D0,A0; BGT.S back-to-SUBQ
    runner.bus.write_word(base, 0x598F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0x2D40);
    runner.bus.write_word(base + 8, 0xFFFC);
    runner.bus.write_word(base + 10, 0x202E);
    runner.bus.write_word(base + 12, 0xFFFC);
    runner.bus.write_word(base + 14, 0x90AD);
    runner.bus.write_word(base + 16, 0xFFDC);
    runner.bus.write_word(base + 18, 0x306E);
    runner.bus.write_word(base + 20, 0x0008);
    runner.bus.write_word(base + 22, 0xB1C0);
    runner.bus.write_word(base + 24, 0x6EE6);
    runner.bus.write_word(base + 26, 0x4E71);

    runner.bus.write_long(a5 - 36, 400);
    runner.bus.write_word(a6 + 8, 5);
    runner.bus.write_long(0x016A, 401);
    runner.set_guest_tick_for_test(401);
    runner.m68k.cpu.write_reg(Register::A5, a5);
    runner.m68k.cpu.write_reg(Register::A6, a6);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);
    runner.bus.write_long(sp - 4, 401);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 405);
    assert_eq!(runner.bus.read_long(sp - 4), 405);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp - 4);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 4);
    assert_eq!(count, 0, "post-trap body remains for exact CPU execution");

    for _ in 0..7 {
        assert!(matches!(
            runner.m68k.cpu.step(&mut runner.bus),
            crate::cpu::StepResult::Ok
        ));
    }
    assert_eq!(runner.bus.read_long(a6 - 4), 405);
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 5);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A0), 5);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 26);
}

/// Regression gate for the TickCount spin fast-forward template A
/// (classic MOVE+SUBQ+CMP+BHI with register target). Builds a
/// synthetic spin body in RAM, calls the fast-forward directly,
/// asserts the exit state matches what the guest loop's final
/// fall-through iteration would produce.
#[test]
fn spin_fastfwd_template_a_advances_ticks_and_skips_loop() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    // Synthesised spin body:
    //   $base+0: SUBQ.W #4, A7   (0x594F)
    //   $base+2: _TickCount      (0xA975) ← trap fires before call site
    //   $base+4: MOVE.L (A7)+, D0 (0x201F)
    //   $base+6: SUBQ.L #1, D0   (0x5380)
    //   $base+8: CMP.L D0, D3    (0xB680)
    //   $base+10: BHI.S *-12     (0x62F4)
    //   $base+12: sentinel       (0x4E71 NOP)
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0x5380);
    runner.bus.write_word(base + 8, 0xB680);
    runner.bus.write_word(base + 10, 0x62F4);
    runner.bus.write_word(base + 12, 0x4E71);

    // Initial tick 100, target D3=500 so target_tick = 501.
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::D3, 500);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);

    let pc_after_trap = base + 4;
    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(pc_after_trap, None, &mut count);

    assert!(!hit_cap, "no tick_cap was set, cap should not trip");
    assert_eq!(runner.guest_tick(), 501, "advanced to D3+imm");
    assert_eq!(runner.bus.read_long(0x016A), 501, "bus $016A in sync");
    assert_eq!(runner.bus.read_long(0x0010_0000), 501);
    assert_eq!(count, 0, "post-trap body remains for exact CPU execution");
    for _ in 0..4 {
        assert!(matches!(
            runner.m68k.cpu.step(&mut runner.bus),
            crate::cpu::StepResult::Ok
        ));
    }
    // After fall-through: Dn = final_tick - imm = 501 - 1 = 500 (= D3).
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 500);
    // A7 += 4 (the popped tick slot).
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), 0x0010_0004);
    // PC past BHI (base + 12).
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 12);
}

#[test]
fn spin_fastfwd_refills_instruction_budget_at_each_elapsed_guest_tick() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    // Same template A shape as the witness above: the fast-forward
    // starts immediately after the TickCount trap.
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0x5380);
    runner.bus.write_word(base + 8, 0xB680);
    runner.bus.write_word(base + 10, 0x62F4);
    runner.bus.write_word(base + 12, 0x4E71);

    runner.set_instructions_per_tick(1_000);
    runner.tick_budget = 777;
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::D3, 500);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 501);
    assert_eq!(runner.tick_budget, 1_000);
}

/// Rejection case — `MOVE.L (A7)+, D1` followed by `SUBQ.L #imm,
/// D0` (different registers) must NOT match. Ensures the
/// register-consistency check in `try_spin_template_a` guards
/// against false positives where an unrelated MOVE happens to
/// precede a SUBQ+CMP+BHI.
#[test]
fn spin_fastfwd_rejects_register_mismatch() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    // Same as template A but MOVE.L (A7)+ targets D1, while
    // SUBQ/CMP operate on D0. Template detector must reject.
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x221F); // MOVE.L (A7)+, D1 (NOT D0)
    runner.bus.write_word(base + 6, 0x5380); // SUBQ.L #1, D0
    runner.bus.write_word(base + 8, 0xB680); // CMP.L D0, D3
    runner.bus.write_word(base + 10, 0x62F4); // BHI.S

    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::D3, 500);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    let pc_after_trap = base + 4;
    let mut count = 0usize;
    runner.try_tickcount_spin_fastfwd(pc_after_trap, None, &mut count);

    // No change: template rejected, guest Ticks stays at 100.
    assert_eq!(runner.guest_tick(), 100);
    // PC stays where it was (we passed pc_after_trap but the
    // fast-forward must have returned without mutating PC).
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), 0);
    assert_eq!(count, 0);
}

/// Regression gate for spin fast-forward template B (memory target,
/// BLS variant). Sets up the post-trap state with A6 pointing at
/// a stack frame and a target tick stored at `-4(A6)`; asserts the
/// matcher advances to the memory target and synthesises the
/// correct exit.
#[test]
fn spin_fastfwd_template_b_memory_target_variant() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    // $base+0: SUBQ.W #4, A7   (0x594F) — pre-trap SP adjust
    // $base+2: _TickCount      (0xA975) — trap
    // $base+4: MOVE.L (A7)+, D0 (0x201F)
    // $base+6: CMP.L (-4, A6), D0 — opcode 0xB0AE, d16=0xFFFC
    //          (1011 000 010 101 110 = 0xB0AE; next word 0xFFFC = -4)
    // $base+10: BLS.S $base   (0x63F4) — back to the canonical preamble
    // $base+12: sentinel NOP  (0x4E71)
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0xB0AE);
    runner.bus.write_word(base + 8, 0xFFFC);
    runner.bus.write_word(base + 10, 0x63F4);
    runner.bus.write_word(base + 12, 0x4E71);

    // Memory target at -4(A6). A6 points at mid-stack; -4(A6)
    // holds the target tick.
    let a6 = 0x0010_1000u32;
    runner.bus.write_long(a6.wrapping_sub(4), 400);

    // Initial state
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A6, a6);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);

    let pc_after_trap = base + 4;
    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(pc_after_trap, None, &mut count);

    assert!(!hit_cap);
    // target_tick = mem_target + 1 = 400 + 1 = 401.
    assert_eq!(runner.guest_tick(), 401);
    assert_eq!(runner.bus.read_long(0x016A), 401);
    assert_eq!(count, 0);
    for _ in 0..3 {
        assert!(matches!(
            runner.m68k.cpu.step(&mut runner.bus),
            crate::cpu::StepResult::Ok
        ));
    }
    // Template B exit: D0 = final_tick (no SUBQ).
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 401);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), 0x0010_0004);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 12);
}

/// A memory-target loop with stateful work before `_TickCount` must not be
/// fast-forwarded because synthesising the exit would skip that work.
#[test]
fn spin_fastfwd_template_b_rejects_stateful_pretrap_body() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let counter = 0x0001_8000u32;
    let a6 = 0x0001_9000u32;
    let sp = 0x0010_0000u32;

    // ADDQ.L #1,(A0,D3.L*4); SUBQ.W #4,A7; _TickCount;
    // MOVE.L (A7)+,D0; CMP.L (-4,A6),D0; BLS.S back-to-ADDQ.
    runner.bus.write_word(base, 0x52B0);
    runner.bus.write_word(base + 2, 0x3C00);
    runner.bus.write_word(base + 4, 0x594F);
    runner.bus.write_word(base + 6, 0xA975);
    runner.bus.write_word(base + 8, 0x201F);
    runner.bus.write_word(base + 10, 0xB0AE);
    runner.bus.write_word(base + 12, 0xFFFC);
    runner.bus.write_word(base + 14, 0x63F0);
    runner.bus.write_word(base + 16, 0x4E71);

    runner.bus.write_long(counter, 7);
    runner.bus.write_long(a6 - 4, 400);
    runner.bus.write_long(0x016A, 100);
    runner.bus.write_long(sp, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A0, counter);
    runner.m68k.cpu.write_reg(Register::D3, 0);
    runner.m68k.cpu.write_reg(Register::A6, a6);
    runner.m68k.cpu.write_reg(Register::A7, sp);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 8, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 100);
    assert_eq!(runner.bus.read_long(counter), 7);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), 0);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
    assert_eq!(count, 0);
}

#[test]
fn spin_fastfwd_template_b_signed_ble_variant() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let a5 = 0x0001_8000u32;
    let sp = 0x0010_0000u32;

    // Signed memory-target loop shape emitted by some classic compilers:
    //   SUBQ.W #4,A7; _TickCount; MOVE.L (A7)+,D0
    //   CMP.L (-16,A5),D0; BLE.S back-to-SUBQ
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0xB0AD);
    runner.bus.write_word(base + 8, 0xFFF0);
    runner.bus.write_word(base + 10, 0x6FF4);
    runner.bus.write_word(base + 12, 0x4E71);

    runner.bus.write_long(a5 - 16, 400);
    runner.bus.write_long(0x016A, 100);
    runner.bus.write_long(sp, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A5, a5);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 401);
    assert_eq!(count, 0);
    for _ in 0..3 {
        assert!(matches!(
            runner.m68k.cpu.step(&mut runner.bus),
            crate::cpu::StepResult::Ok
        ));
    }
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 401);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp + 4);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 12);
}

#[test]
fn spin_fastfwd_template_b_signed_blt_variant() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let a5 = 0x0001_8000u32;
    let sp = 0x0010_0000u32;

    // Exclusive signed memory-target loop:
    //   SUBQ.W #4,A7; _TickCount; MOVE.L (A7)+,D0
    //   CMP.L (-16,A5),D0; BLT.S back-to-SUBQ
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0xB0AD);
    runner.bus.write_word(base + 8, 0xFFF0);
    runner.bus.write_word(base + 10, 0x6DF4);
    runner.bus.write_word(base + 12, 0x4E71);

    runner.bus.write_long(a5 - 16, 400);
    runner.bus.write_long(0x016A, 100);
    runner.bus.write_long(sp, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A5, a5);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 400);
    assert_eq!(count, 0);
    for _ in 0..3 {
        assert!(matches!(
            runner.m68k.cpu.step(&mut runner.bus),
            crate::cpu::StepResult::Ok
        ));
    }
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 400);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp + 4);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 12);
}

#[test]
fn spin_fastfwd_template_b_signed_ble_rejects_overflow_target() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let a5 = 0x0001_8000u32;
    let sp = 0x0010_0000u32;
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0xB0AD);
    runner.bus.write_word(base + 8, 0xFFF0);
    runner.bus.write_word(base + 10, 0x6FF4);
    runner.bus.write_long(a5 - 16, i32::MAX as u32);
    runner.bus.write_long(0x016A, 100);
    runner.bus.write_long(sp, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A5, a5);
    runner.m68k.cpu.write_reg(Register::A7, sp);

    let mut count = 0usize;
    runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert_eq!(runner.guest_tick(), 100);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), 0);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
    assert_eq!(count, 0);
}

/// Regression gate for the TickCount spin fast-forward absolute
/// LongInt target variant:
///
///   SUBQ.W #4,A7
///   _TickCount
///   MOVE.L (A7)+,Dn
///   CMP.L  (xxx).L,Dn
///   BCS.S  back-to-SUBQ
///
/// This is the same wait-until-Ticks-reaches-memory-target shape as
/// template B, but older MPW/Think-era code may address the target
/// through an absolute long global instead of an A-register frame.
#[test]
fn spin_fastfwd_template_c_absolute_long_target_variant() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let target_addr = 0x0002_FE44u32;

    // $base+0:  SUBQ.W #4, A7      (0x594F)
    // $base+2:  _TickCount         (0xA975)
    // $base+4:  MOVE.L (A7)+, D0   (0x201F)
    // $base+6:  CMP.L (xxx).L, D0  (0xB0B9 + absolute long)
    // $base+12: BCS.S $base        (0x65F2; base+14-14)
    // $base+14: sentinel NOP
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0xB0B9);
    runner.bus.write_long(base + 8, target_addr);
    runner.bus.write_word(base + 12, 0x65F2);
    runner.bus.write_word(base + 14, 0x4E71);

    runner.bus.write_long(target_addr, 400);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);

    let pc_after_trap = base + 4;
    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(pc_after_trap, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 400);
    assert_eq!(runner.bus.read_long(0x016A), 400);
    assert_eq!(count, 0);
    for _ in 0..3 {
        assert!(matches!(
            runner.m68k.cpu.step(&mut runner.bus),
            crate::cpu::StepResult::Ok
        ));
    }
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 400);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), 0x0010_0004);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 14);
}

#[test]
fn spin_fastfwd_speculative_covers_elapsed_local_and_novel_shapes() {
    // Elapsed-local loop shape (PR #7162 Template I) with zero template code:
    //   SUBQ.W #4,A7; _TickCount; MOVE.L (A7)+,D0
    //   SUB.L (-4,A6),D0; CMP.L D0,D7; BGT.S back
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let a6 = 0x0010_1000u32;
    let sp = 0x0010_0000u32;
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0x90AE);
    runner.bus.write_word(base + 8, 0xFFFC);
    runner.bus.write_word(base + 10, 0xBE80);
    runner.bus.write_word(base + 12, 0x6EF2);
    runner.bus.write_word(base + 14, 0x4E71);
    runner.bus.write_long(a6 - 4, 100);
    runner.bus.write_long(0x016A, 100);
    runner.bus.write_long(sp, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A6, a6);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.m68k.cpu.write_reg(Register::D7, 15);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);

    let mut count = 0usize;
    assert!(!runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count));
    assert_eq!(runner.guest_tick(), 115);
    assert_eq!(runner.bus.read_long(sp), 115);
    assert_eq!(count, 0);
}

#[test]
fn spin_fastfwd_template_e_computed_signed_deadline_variant() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let a5 = 0x0001_8000u32;
    let a6 = 0x0010_1000u32;
    let sp = 0x0010_0000u32;

    // Signed computed-deadline loop:
    //   SUBQ.W #4,A7; _TickCount
    //   MOVE.W (-2,A6),D0; EXT.L D0; ADD.L (-16,A5),D0
    //   CMP.L (A7)+,D0; BGT.S back-to-SUBQ
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x302E);
    runner.bus.write_word(base + 6, 0xFFFE);
    runner.bus.write_word(base + 8, 0x48C0);
    runner.bus.write_word(base + 10, 0xD0AD);
    runner.bus.write_word(base + 12, 0xFFF0);
    runner.bus.write_word(base + 14, 0xB09F);
    runner.bus.write_word(base + 16, 0x6EEE);
    runner.bus.write_word(base + 18, 0x4E71);

    runner.bus.write_word(a6 - 2, 5);
    runner.bus.write_long(a5 - 16, 400);
    runner.bus.write_long(0x016A, 100);
    runner.bus.write_long(sp - 4, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A5, a5);
    runner.m68k.cpu.write_reg(Register::A6, a6);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 405);
    assert_eq!(runner.bus.read_long(sp - 4), 405);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 4);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp - 4);
    assert_eq!(count, 0, "post-trap body remains for exact CPU execution");

    for _ in 0..5 {
        assert!(matches!(
            runner.m68k.cpu.step(&mut runner.bus),
            crate::cpu::StepResult::Ok
        ));
    }
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 405);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 18);
}

#[test]
fn spin_fastfwd_template_e_computed_signed_deadline_inclusive_variant() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let a5 = 0x0001_8000u32;
    let a6 = 0x0010_1000u32;
    let sp = 0x0010_0000u32;

    // Inclusive signed computed-deadline loop:
    //   SUBQ.W #4,A7; _TickCount
    //   MOVE.W (-2,A6),D0; EXT.L D0; ADD.L (-16,A5),D0
    //   CMP.L (A7)+,D0; BGE.S back-to-SUBQ
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x302E);
    runner.bus.write_word(base + 6, 0xFFFE);
    runner.bus.write_word(base + 8, 0x48C0);
    runner.bus.write_word(base + 10, 0xD0AD);
    runner.bus.write_word(base + 12, 0xFFF0);
    runner.bus.write_word(base + 14, 0xB09F);
    runner.bus.write_word(base + 16, 0x6CEE);
    runner.bus.write_word(base + 18, 0x4E71);

    runner.bus.write_word(a6 - 2, 5);
    runner.bus.write_long(a5 - 16, 400);
    runner.bus.write_long(0x016A, 100);
    runner.bus.write_long(sp - 4, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A5, a5);
    runner.m68k.cpu.write_reg(Register::A6, a6);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 406);
    assert_eq!(runner.bus.read_long(sp - 4), 406);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 4);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp - 4);
    assert_eq!(count, 0, "post-trap body remains for exact CPU execution");

    for _ in 0..5 {
        assert!(matches!(
            runner.m68k.cpu.step(&mut runner.bus),
            crate::cpu::StepResult::Ok
        ));
    }
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 405);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 18);
}

#[test]
fn spin_fastfwd_template_e_rejects_inclusive_signed_overflow() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let a5 = 0x0001_8000u32;
    let a6 = 0x0010_1000u32;
    let sp = 0x0010_0000u32;

    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x302E);
    runner.bus.write_word(base + 6, 0xFFFE);
    runner.bus.write_word(base + 8, 0x48C0);
    runner.bus.write_word(base + 10, 0xD0AD);
    runner.bus.write_word(base + 12, 0xFFF0);
    runner.bus.write_word(base + 14, 0xB09F);
    runner.bus.write_word(base + 16, 0x6CEE);

    runner.bus.write_word(a6 - 2, 0);
    runner.bus.write_long(a5 - 16, i32::MAX as u32);
    runner.bus.write_long(0x016A, 100);
    runner.bus.write_long(sp - 4, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A5, a5);
    runner.m68k.cpu.write_reg(Register::A6, a6);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 100);
    assert_eq!(runner.bus.read_long(sp - 4), 100);
    assert_eq!(count, 0);
}

#[test]
fn spin_fastfwd_template_e_rejects_mismatched_extension_register() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x302E); // MOVE.W (-2,A6),D0
    runner.bus.write_word(base + 6, 0xFFFE);
    runner.bus.write_word(base + 8, 0x48C1); // EXT.L D1, not D0
    runner.bus.write_word(base + 10, 0xD0AD);
    runner.bus.write_word(base + 12, 0xFFF0);
    runner.bus.write_word(base + 14, 0xB09F);
    runner.bus.write_word(base + 16, 0x6EEE);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);

    let mut count = 0usize;
    runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert_eq!(runner.guest_tick(), 100);
    assert_eq!(count, 0);
}

#[test]
fn spin_fastfwd_template_d_bcc_stack_compare_variant() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;

    // Stack-result BCC variant:
    //   CLR.L -(A7); _TickCount; CMP.L (A7)+,D7; BCC.S *-8
    runner.bus.write_word(base, 0x42A7);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0xBE9F);
    runner.bus.write_word(base + 6, 0x64F8);
    runner.bus.write_word(base + 8, 0x4E71);

    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::D7, 500);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);
    runner.bus.write_long(sp - 4, 100);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 501);
    assert_eq!(runner.bus.read_long(sp - 4), 501);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 4);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp - 4);
    assert_eq!(count, 0, "CMP/BCC remain for exact CPU execution");

    assert!(matches!(
        runner.m68k.cpu.step(&mut runner.bus),
        crate::cpu::StepResult::Ok
    ));
    assert!(matches!(
        runner.m68k.cpu.step(&mut runner.bus),
        crate::cpu::StepResult::Ok
    ));
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 8);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
}

#[test]
fn spin_fastfwd_template_d_lemmings_beq_variant() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;

    // Exact loop emitted by Lemmings 1.5.2:
    //   CLR.L -(A7); _TickCount; CMP.L (A7)+,D7; BEQ.S *-8
    runner.bus.write_word(base, 0x42A7);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0xBE9F);
    runner.bus.write_word(base + 6, 0x67F8);
    runner.bus.write_word(base + 8, 0x4E71);

    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::D7, 100);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);
    runner.bus.write_long(sp - 4, 100);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 101);
    assert_eq!(runner.bus.read_long(sp - 4), 101);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 4);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp - 4);
    assert_eq!(count, 0, "CMP/BEQ remain for exact CPU execution");

    assert!(matches!(
        runner.m68k.cpu.step(&mut runner.bus),
        crate::cpu::StepResult::Ok
    ));
    assert!(matches!(
        runner.m68k.cpu.step(&mut runner.bus),
        crate::cpu::StepResult::Ok
    ));
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 8);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
}

#[test]
fn spin_fastfwd_template_d_beq_does_not_advance_after_tick_changed() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    runner.bus.write_word(base, 0x42A7);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0xBE9F);
    runner.bus.write_word(base + 6, 0x67F8);

    runner.bus.write_long(0x016A, 101);
    runner.set_guest_tick_for_test(101);
    runner.m68k.cpu.write_reg(Register::D7, 100);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);
    runner.bus.write_long(sp - 4, 101);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 101);
    assert_eq!(runner.bus.read_long(sp - 4), 101);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 4);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp - 4);
    assert_eq!(count, 0);
}

#[test]
fn spin_fastfwd_template_d_honors_gui_tick_cap() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    runner.bus.write_word(base, 0x42A7);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0xBE9F);
    runner.bus.write_word(base + 6, 0x64F8);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(1_000);
    runner.tick_budget = 777;
    runner.m68k.cpu.write_reg(Register::D7, 500);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);
    runner.bus.write_long(sp - 4, 100);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, Some(102), &mut count);

    assert!(hit_cap);
    assert_eq!(runner.guest_tick(), 102);
    assert_eq!(runner.bus.read_long(sp - 4), 102);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 4);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp - 4);
    assert_eq!(
        runner.tick_budget,
        runner.instructions_per_tick() as i32,
        "a capped synthetic boundary must leave a fresh tick budget"
    );
}

#[test]
fn spin_fastfwd_leaves_interrupt_callback_state_unsynthesized() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let target_addr = 0x0002_FE44u32;
    let task_ptr = 0x0020_2000u32;
    let sp = 0x0010_0000u32;

    // Same absolute-long TickCount spin as template C. The VBL task
    // becomes due during the accelerated tick advance, before the
    // loop reaches its target tick.
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0xB0B9);
    runner.bus.write_long(base + 8, target_addr);
    runner.bus.write_word(base + 12, 0x65F2);
    runner.bus.write_word(base + 14, 0x4E71);

    runner.bus.write_long(target_addr, 400);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(1_000);
    runner.tick_budget = 777;
    runner.m68k.cpu.write_reg(Register::PC, base + 4);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.m68k.cpu.write_reg(Register::D0, 0xDEAD_BEEF);
    runner.m68k.cpu.core.set_sr_noint_nosp(0x2000);
    runner.bus.write_long(sp, 100);

    runner.bus.write_word(task_ptr + 4, 1);
    runner.bus.write_long(task_ptr + 6, 0x0004_1234);
    runner.bus.write_word(task_ptr + 10, 1);
    runner.bus.write_word(task_ptr + 12, 0);
    runner.dispatcher.vbl_tasks.push(VblTask {
        task_ptr,
        architecture: CallbackTaskArchitecture::M68k,
        slot: None,
        pending: false,
    });

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 101);
    assert_eq!(runner.bus.read_long(0x016A), 101);
    assert_eq!(count, 0);
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 0xDEAD_BEEF);
    assert_eq!(
        runner.m68k.cpu.read_reg(Register::PC),
        runner.vbl_trampoline
    );
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp - 4);
    assert_eq!(runner.bus.read_long(sp - 4), base + 4);

    assert_eq!(
        runner.tick_budget,
        runner.instructions_per_tick() as i32,
        "an interrupted synthetic boundary must leave a fresh tick budget"
    );

    let active = runner
        .active_interrupt_callback
        .expect("VBL callback should remain active for normal resume handling");
    assert!(matches!(active.source, ActiveInterruptCallbackSource::Vbl));
    assert_eq!(active.resume_pc, base + 4);
    assert_eq!(active.resume_sp, sp);
}

/// Regression gates for the spin-fastfwd override. Tests the
/// pure decision function so `OnceLock`-cached env vars don't
/// interfere across tests.
#[test]
fn spin_fastfwd_gate_defaults_on_with_gui_cadence_guarded_by_tick_cap() {
    // Neither force_on nor force_off → default behaviour:
    //   headless (yield_for_ui = false) → enabled
    //   capped GUI → enabled; tick_cap preserves visible cadence
    //   uncapped GUI → disabled; it could otherwise batch visible ticks
    assert!(spin_wait_fastfwd_gate(false, false, false, false));
    assert!(spin_wait_fastfwd_gate(false, false, false, true));
    assert!(spin_wait_fastfwd_gate(false, false, true, true));
    assert!(!spin_wait_fastfwd_gate(false, false, true, false));
}

#[test]
fn spin_fastfwd_gate_force_off_wins() {
    // force_off must dominate force_on and override the default in
    // either mode.
    assert!(!spin_wait_fastfwd_gate(false, true, false, false));
    assert!(!spin_wait_fastfwd_gate(false, true, true, true));
    assert!(!spin_wait_fastfwd_gate(true, true, false, true));
    assert!(!spin_wait_fastfwd_gate(true, true, true, false));
}

#[test]
fn spin_fastfwd_gate_force_on_remains_enabled() {
    // The legacy force-on override remains accepted, including for an
    // uncapped GUI caller that defaults to disabled.
    assert!(spin_wait_fastfwd_gate(true, false, false, false));
    assert!(spin_wait_fastfwd_gate(true, false, true, false));
}

#[test]
fn menu_flash_uses_frontend_time_while_application_ticks_are_frozen() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let mut tracking = crate::menu_manager::test_process_menu_tracking(128);
    tracking.set_flash_tick(100);
    tracking.begin_flash(3, 0x0080_0002);
    runner.process_context.set_menu_tracking(Some(tracking));
    runner.frozen_ticks = Some(100);
    runner.advance_menu_presentation_clock(std::time::Duration::from_millis(300));
    runner.run_steps_internal(0, Some(102), 0, true, false, FrameFinalization::Deferred);
    assert_eq!(runner.frozen_ticks, Some(100));
    assert_eq!(
        runner
            .process_context
            .with_menu_tracking_mut(|tracking| tracking.advance_flash())
            .unwrap(),
        crate::menu_manager::MenuFlashStep::Complete(0x0080_0002)
    );
}

#[test]
fn tracking_refire_freeze_policy_keeps_dialog_ticks_live() {
    // Menu/control tracking may freeze app-visible ticks while the GUI
    // renders intermediate tracking frames.
    assert!(tracking_refire_should_freeze_ticks(0xA93D));
    assert!(tracking_refire_should_freeze_ticks(0xAD3D));
    assert!(tracking_refire_should_freeze_ticks(0xA80B));
    assert!(tracking_refire_should_freeze_ticks(0xAC0B));
    assert!(tracking_refire_should_freeze_ticks(0xA968));
    assert!(tracking_refire_should_freeze_ticks(0xAD68));
    assert!(tracking_refire_should_freeze_ticks(0xA91E));
    assert!(tracking_refire_should_freeze_ticks(0xAD1E));
    assert!(tracking_refire_should_freeze_ticks(0xA925));
    assert!(tracking_refire_should_freeze_ticks(0xAD25));
    assert!(tracking_refire_should_freeze_ticks(0xA905));
    assert!(tracking_refire_should_freeze_ticks(0xAD05));
    assert!(tracking_refire_should_freeze_ticks(0xA926));
    assert!(tracking_refire_should_freeze_ticks(0xAD26));

    // ModalDialog must keep ticks/VBL/sound callbacks live. EV's pilot
    // dialog flow plays music through this path.
    assert!(!tracking_refire_should_freeze_ticks(0xA991));
    assert!(!tracking_refire_should_freeze_ticks(0xAD91));

    assert!(tracking_refire_uses_dialog_callbacks(0xA991));
    assert!(!tracking_refire_uses_dialog_callbacks(0xA9EA));
    assert!(tracking_refire_advances_gui_idle_tick(0xA991));
    for alert in [0xA985, 0xA986, 0xA987, 0xA988] {
        assert!(!tracking_refire_should_freeze_ticks(alert));
        assert!(tracking_refire_uses_dialog_callbacks(alert));
        assert!(tracking_refire_advances_gui_idle_tick(alert));
        assert!(tracking_refire_advances_gui_idle_tick(alert | 0x0400));
    }
    assert!(tracking_refire_advances_gui_idle_tick(0xA9EA));
}

#[test]
fn trackcontrol_refire_allows_guest_scrollbar_callback_to_execute() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    let marker = runner.bus.alloc(2);
    let action_proc = runner.bus.alloc(12);
    let ctrl_ptr = runner.bus.alloc(40);
    let ctrl_handle = runner.bus.alloc(4);

    runner.bus.write_word(trap_pc, 0xA968); // _TrackControl
    runner.bus.write_word(action_proc, 0x33FC); // MOVE.W #$7A5A,marker
    runner.bus.write_word(action_proc + 2, 0x7A5A);
    runner.bus.write_long(action_proc + 4, marker);
    runner.bus.write_word(action_proc + 8, 0x4E74); // RTD #6
    runner.bus.write_word(action_proc + 10, 6);
    runner.bus.write_long(ctrl_handle, ctrl_ptr);
    runner.bus.write_word(ctrl_ptr + 8, 60);
    runner.bus.write_word(ctrl_ptr + 10, 240);
    runner.bus.write_word(ctrl_ptr + 12, 220);
    runner.bus.write_word(ctrl_ptr + 14, 256);
    runner.bus.write_byte(ctrl_ptr + 16, 0xFF);
    runner.bus.write_word(ctrl_ptr + 18, 40);
    runner.bus.write_word(ctrl_ptr + 20, 0);
    runner.bus.write_word(ctrl_ptr + 22, 100);
    runner.dispatcher.control_manager.set_proc_id(ctrl_ptr, 16);
    runner
        .dispatcher
        .input_state
        .set_mouse_button_for_test(true);
    runner
        .dispatcher
        .input_state
        .set_mouse_position_for_test((210, 248));

    runner.bus.write_long(sp, action_proc);
    runner.bus.write_word(sp + 4, 210);
    runner.bus.write_word(sp + 6, 248);
    runner.bus.write_long(sp + 8, ctrl_handle);
    runner.bus.write_word(sp + 12, 0xBEEF);
    runner.m68k.cpu.write_reg(Register::PC, trap_pc);
    runner.m68k.cpu.write_reg(Register::A7, sp);

    let (_steps, running) = runner.run_steps(20, None);

    assert!(running);
    assert_eq!(runner.bus.read_word(marker), 0x7A5A);
    assert!(runner.dispatcher.is_control_tracking());
    assert!(!runner.dispatcher.is_control_action_callback_pending());
}

#[test]
fn standard_file_refires_yield_before_unrelated_modeless_callbacks() {
    for (selector, pop_total) in [(0x0002u16, 28u32), (0x0006, 16)] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let base = 0x0001_0000u32;
        let sp = 0x0010_0000u32;
        let reply_ptr = runner.bus.alloc(80);
        let proc_addr = 0x0001_1000u32;

        runner.bus.write_word(base, 0xA9EA); // _Pack3
        runner.m68k.cpu.write_reg(Register::PC, base);
        runner.m68k.cpu.write_reg(Register::A7, sp);
        runner.bus.write_word(sp, selector);
        runner.bus.write_long(sp + 2, reply_ptr);
        if selector == 0x0002 {
            runner.bus.write_long(sp + 10, 0); // typeList
            runner.bus.write_word(sp + 14, 0); // numTypes
        } else {
            runner.bus.write_long(sp + 6, 0); // typeList
            runner.bus.write_word(sp + 10, 0); // numTypes
        }
        runner.bus.write_word(proc_addr, 0x4E56); // plausible modeless draw proc
        runner
            .dispatcher
            .modeless_dialog_draw_proc_queue
            .push_back((0, proc_addr, 1));

        let (steps, running) = runner.run_gui_slice_with_audio(1, 0, 0);

        assert!(running);
        assert_eq!(steps, 1);
        assert!(runner.dispatcher.is_standard_file_get_tracking());
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base);
        assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
        assert!(runner.active_interrupt_callback.is_none());
        assert_eq!(
            runner.dispatcher.modeless_dialog_draw_proc_queue.len(),
            1,
            "selector ${selector:04X} must not consume another manager's callback"
        );

        let (idle_steps, idle_running) = runner.run_gui_slice_with_audio(16, 3, 0);
        assert!(idle_running);
        assert_eq!(idle_steps, 3);
        assert_eq!(runner.guest_tick(), 3);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base);

        runner.dispatcher.modeless_dialog_draw_proc_queue.clear();
        runner
            .process_context
            .shared_event_queue()
            .push_back(QueuedEvent {
                what: 3,
                message: 0x0000_351B, // Escape
                when: 0,
                where_v: 0,
                where_h: 0,
                modifiers: 0,
            });
        let (cancel_steps, cancel_running) = runner.run_gui_slice_with_audio(1, 3, 0);

        assert!(cancel_running);
        assert_eq!(cancel_steps, 1);
        assert!(!runner.dispatcher.is_standard_file_get_tracking());
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 2);
        assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp + pop_total);
        assert_eq!(runner.bus.read_byte(reply_ptr), 0);
    }
}

#[test]
fn modal_dialog_refire_still_schedules_its_draw_callback() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    let proc_addr = 0x0001_1000u32;
    runner.bus.write_word(base, 0xA991); // _ModalDialog
    runner.bus.write_word(proc_addr, 0x4E56); // plausible userItem draw proc
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    let mut tracking = dialog_tracking_for_test(0, 0);
    tracking.draw_proc_queue.push_back((proc_addr, 1));
    tracking.draw_procs_done = false;
    tracking.rendered_pixels_final = false;
    runner.dispatcher.dialog_tracking = Some(tracking);

    let (steps, running) = runner.run_gui_slice_with_audio(1, 0, 0);

    assert!(running);
    assert_eq!(steps, 1);
    assert!(matches!(
        runner.active_interrupt_callback,
        Some(ActiveInterruptCallback {
            source: ActiveInterruptCallbackSource::DialogDrawProc,
            ..
        })
    ));
    assert_ne!(runner.m68k.cpu.read_reg(Register::PC), base);
}

#[test]
fn modal_dialog_refire_preserves_application_cdef_callback_redirection() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    let side_effect = 0x0001_2000u32;
    let dialog_ptr = runner.bus.alloc(200);
    let control_handle = runner.bus.alloc(4);
    let control_ptr = runner.bus.alloc(36);
    let cdef_handle = runner.bus.alloc(4);
    let cdef_proc = runner.bus.alloc(20);

    runner.bus.write_word(base, 0xA991); // _ModalDialog
    runner.bus.write_word(cdef_proc, 0x4E56); // LINK A6,#0
    runner.bus.write_word(cdef_proc + 2, 0);
    runner.bus.write_word(cdef_proc + 4, 0x33FC); // MOVE.W #$CAFE,(abs).L
    runner.bus.write_word(cdef_proc + 6, 0xCAFE);
    runner.bus.write_long(cdef_proc + 8, side_effect);
    runner.bus.write_word(cdef_proc + 12, 0x4E5E); // UNLK A6
    runner.bus.write_word(cdef_proc + 14, 0x4E74); // RTD #12
    runner.bus.write_word(cdef_proc + 16, 12);
    runner.bus.write_long(cdef_handle, cdef_proc);

    runner.dispatcher.init_cgraf_window(
        &mut runner.bus,
        &mut runner.m68k.cpu,
        dialog_ptr,
        0,
        100,
        120,
        220,
        360,
        "",
        2,
        true,
        false,
        false,
        0,
    );
    runner.dispatcher.front_window = dialog_ptr;
    runner.dispatcher.window_bounds = (100, 120, 220, 360);
    runner
        .dispatcher
        .dialog_items
        .insert(dialog_ptr, Vec::new());

    runner.bus.write_long(control_handle, control_ptr);
    runner.bus.write_long(control_ptr, 0);
    runner.bus.write_long(control_ptr + 4, dialog_ptr);
    runner.bus.write_word(control_ptr + 8, 10);
    runner.bus.write_word(control_ptr + 10, 10);
    runner.bus.write_word(control_ptr + 12, 50);
    runner.bus.write_word(control_ptr + 14, 80);
    runner.bus.write_byte(control_ptr + 16, 255);
    runner.bus.write_byte(control_ptr + 17, 0);
    runner.bus.write_long(control_ptr + 24, cdef_handle);
    runner.bus.write_long(dialog_ptr + 140, control_handle);
    runner
        .dispatcher
        .control_manager
        .register(control_handle, control_ptr, 160 << 4, 0);

    let item_hit = runner.bus.alloc(2);
    runner.bus.write_long(sp, item_hit);
    runner.bus.write_long(sp + 4, 0);
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, sp);

    let (steps, running) = runner.run_gui_slice_with_audio(1, 0, 0);

    assert!(running);
    assert_eq!(steps, 1);
    assert_eq!(
        runner.m68k.cpu.read_reg(Register::PC),
        runner.dispatcher.control_def_trampoline,
        "ModalDialog must not replace the CDEF callback entry with its refire PC"
    );

    let (_steps, running) = runner.run_steps(64, None);
    assert!(running);
    assert_eq!(
        runner.bus.read_word(side_effect),
        0xCAFE,
        "the application CDEF must execute before ModalDialog refires"
    );
}

#[test]
fn tracking_refire_survives_async_callback_injection() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;

    runner.bus.write_word(base, 0xA991); // _ModalDialog
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    let mut tracking = dialog_tracking_for_test(0, 0);
    tracking.flash_remaining = 6;
    tracking.flash_delay = 3;
    runner.dispatcher.dialog_tracking = Some(tracking);

    // Model a timer/VBL callback that was injected after the tracking
    // trap's A-line instruction advanced PC to base + 2. The callback
    // must return to that post-trap PC before the runner re-fires A991.
    runner.active_interrupt_callback = Some(ActiveInterruptCallback {
        source: ActiveInterruptCallbackSource::Timer,
        resume_pc: base + 2,
        resume_sp: sp,
        d_regs: [0; 8],
        a_regs: [0, 0, 0, 0, 0, 0, 0, sp],
        sr: 0x2000,
        ccr: 0,
        restore_port: None,
    });

    let (steps, running) = runner.run_steps(2, None);

    assert!(running);
    assert_eq!(steps, 2);
    assert!(
        runner.active_interrupt_callback.is_none(),
        "active={:?} deferred={:?} pc=${:08X} sp=${:08X}",
        runner.active_interrupt_callback.map(|active| (
            active.source,
            active.resume_pc,
            active.resume_sp
        )),
        runner.deferred_tracking_refire_pc,
        runner.m68k.cpu.read_reg(Register::PC),
        runner.m68k.cpu.read_reg(Register::A7),
    );
    assert!(runner.deferred_tracking_refire_pc.is_none());
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base);
}

#[test]
fn gui_modaldialog_idle_refire_advances_one_tick() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    runner.bus.write_word(base, 0xA991); // _ModalDialog
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 0);
    runner.set_guest_tick_for_test(0);
    runner.set_instructions_per_tick(1_000_000);
    runner.dispatcher.dialog_tracking = Some(dialog_tracking_for_test(0, 0));

    let (steps, running) = runner.run_gui_slice_with_audio(1, 1, 0);

    assert!(running);
    assert_eq!(steps, 1);
    assert_eq!(runner.guest_tick(), 1);
    assert_eq!(runner.tick_budget, runner.instructions_per_tick() as i32);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base);
}

#[test]
fn time_driven_modal_wait_avoids_instruction_budget_refire_storm() {
    fn modal_runner() -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.bus.write_word(0x10000, 0xA991);
        runner.m68k.cpu.write_reg(Register::PC, 0x10000);
        runner.m68k.cpu.write_reg(Register::A7, 0x100000);
        runner.set_guest_tick_for_test(0);
        runner.bus.write_long(0x016A, 0);
        runner.set_instructions_per_tick(10_000);
        runner.dispatcher.dialog_tracking = Some(dialog_tracking_for_test(0, 0));
        runner
    }
    let mut diagnostic = modal_runner();
    let mut timed = modal_runner();
    let (diagnostic_steps, diagnostic_running) = diagnostic.run_steps(20_000, Some(2));
    let (timed_steps, timed_running) = timed.run_gui_cpu_slice(20_000, 2);
    assert!(diagnostic_running && timed_running);
    assert_eq!(diagnostic.guest_tick(), 2);
    assert_eq!(timed.guest_tick(), 2);
    assert!(
        diagnostic_steps > 1_000,
        "legacy mode consumes synthetic refires"
    );
    assert_eq!(timed_steps, 2, "one idle refire per simulated tick");
    for register in [Register::PC, Register::A7] {
        assert_eq!(
            diagnostic.m68k.cpu.read_reg(register),
            timed.m68k.cpu.read_reg(register)
        );
    }
}

#[test]
fn gui_modaldialog_idle_refire_runs_until_tick_cap() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    runner.bus.write_word(base, 0xA991); // _ModalDialog
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 0);
    runner.set_guest_tick_for_test(0);
    runner.set_instructions_per_tick(1_000_000);
    runner.dispatcher.dialog_tracking = Some(dialog_tracking_for_test(0, 0));

    let (steps, running) = runner.run_gui_slice_with_audio(16, 2, 0);

    assert!(running);
    assert_eq!(steps, 2);
    assert_eq!(runner.guest_tick(), 2);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base);
}

#[test]
fn gui_modaldialog_refire_unfreezes_prior_control_tracking() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    runner.bus.write_word(base, 0xA991); // _ModalDialog
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 182);
    runner.set_guest_tick_for_test(182);
    runner.frozen_ticks = Some(182);
    runner.set_instructions_per_tick(1_000_000);
    runner.dispatcher.dialog_tracking = Some(dialog_tracking_for_test(0, 0));

    let (steps, running) = runner.run_gui_slice_with_audio(16, 184, 0);

    assert!(running);
    assert_eq!(steps, 1);
    assert_eq!(runner.frozen_ticks, None);
    assert_eq!(runner.guest_tick(), 184);
    assert_eq!(runner.guest_tick(), 184);
}

#[test]
fn gui_modaldialog_null_filter_fires_at_tick_cap() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let filter_proc = 0x0001_1000u32;
    runner.bus.write_word(base, 0xA991); // _ModalDialog
    runner.bus.write_word(filter_proc, 0x4E56); // LINK A6, valid filter entry
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 0);
    runner.set_guest_tick_for_test(0);
    runner.dispatcher.dialog_tracking = Some(dialog_tracking_for_test(filter_proc, 0x0010_0100));

    let (steps, running) = runner.run_gui_slice_with_audio(1, 0, 0);

    assert!(running);
    assert_eq!(steps, 1);
    assert_eq!(runner.guest_tick(), 0);
    assert_ne!(runner.m68k.cpu.read_reg(Register::PC), base);
    assert!(!runner.has_pending_sound_work());
    assert!(
        !runner
            .dispatcher
            .dialog_tracking
            .as_ref()
            .unwrap()
            .rendered_pixels_final
    );
}

#[test]
fn gui_modaldialog_update_filter_fires_at_tick_cap() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let filter_proc = 0x0001_1000u32;
    runner.bus.write_word(base, 0xA991); // _ModalDialog
    runner.bus.write_word(filter_proc, 0x4E56); // LINK A6, valid filter entry
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 0);
    runner.set_guest_tick_for_test(0);
    runner
        .process_context
        .shared_event_queue()
        .push_back(QueuedEvent {
            what: 6,
            message: 0,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        });
    runner.dispatcher.dialog_tracking = Some(dialog_tracking_for_test(filter_proc, 0x0010_0100));

    let (steps, running) = runner.run_gui_slice_with_audio(1, 0, 0);

    assert!(running);
    assert_eq!(steps, 1);
    assert_eq!(runner.guest_tick(), 0);
    assert_ne!(runner.m68k.cpu.read_reg(Register::PC), base);
    assert!(
        !runner
            .dispatcher
            .dialog_tracking
            .as_ref()
            .unwrap()
            .rendered_pixels_final
    );
}

#[test]
fn gui_modaldialog_mouse_down_goes_to_filter_before_default_handling() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let filter_proc = 0x0001_1000u32;
    runner.bus.write_word(base, 0xA991); // _ModalDialog
    runner.bus.write_word(filter_proc, 0x4E56); // LINK A6, valid filter entry
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 0);
    runner.set_guest_tick_for_test(0);
    runner
        .process_context
        .shared_event_queue()
        .push_back(QueuedEvent {
            what: 1,
            message: 0,
            when: 0,
            where_v: 12,
            where_h: 24,
            modifiers: 0,
        });
    let mut tracking = dialog_tracking_for_test(filter_proc, 0x0010_0100);
    tracking.items.push(DialogItem {
        item_type: 4,
        rect: (8, 16, 20, 30),
        text: String::from("OK"),
        resource_id: 0,
        proc_ptr: 0,
        sel_start: 0,
        sel_end: 0,
    });
    runner.dispatcher.dialog_tracking = Some(tracking);

    let (steps, running) = runner.run_gui_slice_with_audio(1, 0, 0);

    assert!(running);
    assert_eq!(steps, 1);
    assert_ne!(runner.m68k.cpu.read_reg(Register::PC), base);
    let event_ptr = runner.dialog_filter_event;
    assert_eq!(runner.bus.read_word(event_ptr), 1);
    assert_eq!(runner.bus.read_word(event_ptr + 10), 12);
    assert_eq!(runner.bus.read_word(event_ptr + 12), 24);
    assert!(
        runner.process_context.event_queue().is_empty(),
        "the filter callback should consume a queued button mouseDown event"
    );
}

#[test]
fn modaldialog_filter_null_event_is_paced_per_guest_tick() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let filter_proc = 0x0001_1000u32;
    let dialog_ptr = 0x0020_0000u32;
    runner.dispatcher.dialog_tracking = Some(dialog_tracking_for_test(filter_proc, 0x0010_0100));
    runner.set_guest_tick_for_test(42);
    runner.bus.write_long(0x016A, 42);

    assert!(runner.should_fire_dialog_filter_proc());

    runner.dialog_filter_last_null_event_tick = Some((dialog_ptr, 42));
    assert!(
        !runner.should_fire_dialog_filter_proc(),
        "a synthetic null event should not refire twice in the same guest tick"
    );

    runner.set_guest_tick_for_test(43);
    runner.bus.write_long(0x016A, 43);
    assert!(
        runner.should_fire_dialog_filter_proc(),
        "the next guest tick should allow another ModalDialog null-event filter call"
    );
}

#[test]
fn modaldialog_filter_real_events_bypass_null_event_pacing() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let filter_proc = 0x0001_1000u32;
    let dialog_ptr = 0x0020_0000u32;
    runner.dispatcher.dialog_tracking = Some(dialog_tracking_for_test(filter_proc, 0x0010_0100));
    runner.set_guest_tick_for_test(42);
    runner.bus.write_long(0x016A, 42);
    runner.dialog_filter_last_null_event_tick = Some((dialog_ptr, 42));
    runner
        .process_context
        .shared_event_queue()
        .push_back(QueuedEvent {
            what: 1,
            message: 0,
            when: 0,
            where_v: 12,
            where_h: 34,
            modifiers: 0,
        });

    assert!(
        runner.should_fire_dialog_filter_proc(),
        "mouse/key/update events must still enter the filter immediately"
    );

    runner.process_context.shared_event_queue().clear();
    let window_ptr = runner.bus.alloc(170);
    runner.dispatcher.init_cgraf_window(
        &mut runner.bus,
        &mut runner.m68k.cpu,
        window_ptr,
        0,
        100,
        120,
        220,
        360,
        "",
        2,
        true,
        false,
        false,
        0,
    );
    runner
        .dispatcher
        .dialog_tracking
        .as_mut()
        .unwrap()
        .dialog_ptr = window_ptr;
    runner.dialog_filter_last_null_event_tick = Some((window_ptr, 42));

    assert!(
        runner.should_fire_dialog_filter_proc(),
        "a pending updateEvt for the active dialog must bypass null-event pacing"
    );
}

#[test]
fn spin_fastfwd_rejects_wrong_branch_target() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    runner.bus.write_word(base, 0x594F);
    runner.bus.write_word(base + 2, 0xA975);
    runner.bus.write_word(base + 4, 0x201F);
    runner.bus.write_word(base + 6, 0x5380);
    runner.bus.write_word(base + 8, 0xB680);
    // BHI.S with disp8 = 0xF6 (= -10, not -12). Target would
    // land at base+8, not at the SUBQ.W #4, A7 at base+0.
    runner.bus.write_word(base + 10, 0x62F6);

    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::D3, 500);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    let pc_after_trap = base + 4;
    let mut count = 0usize;
    runner.try_tickcount_spin_fastfwd(pc_after_trap, None, &mut count);

    assert_eq!(runner.guest_tick(), 100);
    assert_eq!(count, 0);
}

/// One arm of the virtual-cursor equivalence test: a held-button poll loop
/// (StillDown, SetRect into a record, a load of a word the host may change)
/// that the parking prover leaves alone, because SetRect is not on its
/// list, plus a Time Manager task and a Sound Manager doubleback callback,
/// both written in 68k code.
struct VirtualIdleArm {
    runner: FixtureRunner,
    rect: u32,
    watched: u32,
    timer_marker: u32,
    sound_marker: u32,
    callback: u32,
}

fn virtual_idle_arm(virtual_idle: bool) -> VirtualIdleArm {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.virtual_idle_enabled = virtual_idle;
    let base = 0x0001_0000u32;
    let rect = 0x0003_0000u32;
    let watched = 0x0003_0010u32;
    let timer_marker = 0x0003_0020u32;
    let sound_marker = 0x0003_0030u32;
    let timer_callback = 0x0002_0000u32;
    let sound_callback = 0x0002_0100u32;

    // `watched` is read just after the anchor, so a host write to it
    // between slices reaches the CPU only after the next arrival: only the
    // write journal can tell a kept recording that its pass changed.
    let mut program = vec![
        0x554F, // SUBQ.W #2,A7
        0xA973, // _StillDown
        0x121F, // MOVE.B (A7)+,D1
        0x3439, // MOVE.W watched,D2
        (watched >> 16) as u16,
        watched as u16,
        0x4879, // PEA rect
        (rect >> 16) as u16,
        rect as u16,
    ];
    for coordinate in [10u16, 20, 30, 40] {
        program.extend([0x3F3C, coordinate]); // MOVE.W #coordinate,-(A7)
    }
    program.extend([
        0xA8A7, // _SetRect
        0x60DA, // BRA.S base
    ]);
    for (index, word) in program.into_iter().enumerate() {
        runner.bus.write_word(base + 2 * index as u32, word);
    }
    // Time Manager task: ADDQ.W #1,timer_marker; RTS.
    for (index, word) in [
        0x5279,
        (timer_marker >> 16) as u16,
        timer_marker as u16,
        0x4E75,
    ]
    .into_iter()
    .enumerate()
    {
        runner.bus.write_word(timer_callback + 2 * index as u32, word);
    }
    // Doubleback procedure: ADDQ.W #1,sound_marker; RTD #8 (two Pascal
    // arguments).
    for (index, word) in [
        0x5279,
        (sound_marker >> 16) as u16,
        sound_marker as u16,
        0x4E74,
        0x0008,
    ]
    .into_iter()
    .enumerate()
    {
        runner.bus.write_word(sound_callback + 2 * index as u32, word);
    }

    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(20_000);
    runner.dispatcher.input_state.set_mouse_button_for_test(true);
    runner.dispatcher.timer_tasks.push(TimerTask {
        task_ptr: 0x0039_38C8,
        architecture: CallbackTaskArchitecture::M68k,
        extended: false,
        callback: timer_callback,
        active: true,
        fire_at_tick: 101,
        // Well inside tick 101, so a cursor must stop short of it.
        fire_at_subtick: 101_437_000,
        last_fired_tick: None,
    });
    VirtualIdleArm {
        runner,
        rect,
        watched,
        timer_marker,
        sound_marker,
        callback: sound_callback,
    }
}

impl VirtualIdleArm {
    /// Everything a slice boundary exposes: what the slice reported, the
    /// clock and budget, the CPU, and all of guest RAM.
    fn observe(&self, steps: usize, running: bool) -> (usize, bool, u32, i32, u64, CpuArchitecturalSnapshot, u64) {
        use std::hash::{Hash, Hasher};
        let mut ram = std::collections::hash_map::DefaultHasher::new();
        self.runner.bus.ram_slice(0, self.runner.bus.ram_size()).hash(&mut ram);
        (
            steps,
            running,
            self.runner.guest_tick(),
            self.runner.tick_budget,
            self.runner.total_instructions,
            CpuArchitecturalSnapshot::capture(&self.runner.m68k.cpu.core),
            ram.finish(),
        )
    }
}

#[test]
fn virtual_idle_cursor_is_invisible_across_fixed_slices() {
    // The same guest runs with the virtual cursor off and on, through the
    // same fixed slices (sizes chosen to end mid-pass), with a doubleback
    // callback queued between two slices, a host write to the polled
    // record and to a word the loop reads, and a Time Manager task due
    // mid-tick. Every slice must report the same steps and leave the same
    // tick, budget, instruction count, CPU and memory.
    let mut plain = virtual_idle_arm(false);
    let mut cursor = virtual_idle_arm(true);
    let slices = [2_993usize, 4_001, 997, 6_007, 3_331, 5_003, 7_919, 1_009];
    for round in 0..12 {
        for (index, &slice) in slices.iter().enumerate() {
            for arm in [&mut plain, &mut cursor] {
                match (round, index) {
                    (2, 3) => {
                        arm.runner.bus.write_word(arm.rect + 2, 0x7777);
                        arm.runner.bus.write_word(arm.watched, 0x1234);
                    }
                    (4, 1) | (7, 6) => {
                        let header = 0x0020_0000;
                        let buffer = 0x0020_1000;
                        arm.runner.bus.write_long(header + 12, buffer);
                        arm.runner.bus.write_long(buffer + 4, 1);
                        arm.runner.dispatcher.sound_manager.queue_doubleback_callback(
                            PendingDoubleBackCallback {
                                callback_addr: arm.callback,
                                chan_ptr: 0x0039_3000,
                                header_ptr: header,
                                exhausted_buffer_index: 0,
                            },
                        );
                    }
                    _ => {}
                }
            }
            let (steps, running) = plain.runner.run_steps(slice, None);
            let expected = plain.observe(steps, running);
            let (steps, running) = cursor.runner.run_steps(slice, None);
            assert!(
                expected == cursor.observe(steps, running),
                "round {round} slice {index}: the cursor changed what the slice exposed"
            );
        }
    }
    assert_eq!(plain.runner.bus.read_word(plain.timer_marker), 1, "the timer ran");
    assert_eq!(plain.runner.bus.read_word(plain.sound_marker), 2, "both callbacks ran");
    assert_eq!(plain.runner.virtual_idle_entries, 0);
    assert!(
        cursor.runner.virtual_idle_entries > 0,
        "the cursor must actually have skipped passes"
    );
}

#[test]
fn track_control_custom_cdef_preserves_guest_parts_and_release_cancellation() {
    for (initial_part, release_part, queued) in [
        (42u16, 42u16, false),
        (42, 17, false),
        (42, 0, false),
        (0, 0, false),
        (42, 42, true),
        (42, 0, true),
    ] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let base = 0x0001_0000u32;
        let sp = 0x0010_0000u32;
        let port = runner.bus.alloc(200);
        let handle = runner.bus.alloc(4);
        let pointer = runner.bus.alloc(36);
        let cdef_handle = runner.bus.alloc(4);
        let cdef = runner.bus.alloc(48);
        let tested_point = runner.bus.alloc(4);
        let supplied_part = runner.bus.alloc(4);
        let calls = runner.bus.alloc(2);
        runner.bus.write_long(supplied_part, u32::from(initial_part));
        runner.bus.write_word(base, 0xA968);
        runner.bus.write_word(base + 2, 0x60FE); // caller waits here after TrackControl
        runner.bus.write_word(cdef, 0x4E56); // LINK A6,#0
        runner.bus.write_word(cdef + 2, 0);
        runner.bus.write_word(cdef + 4, 0x0C6E); // CMPI.W #1,12(A6): testCntl only
        runner.bus.write_word(cdef + 6, 1);
        runner.bus.write_word(cdef + 8, 12);
        runner.bus.write_word(cdef + 10, 0x6608); // BNE.S skip point capture
        runner.bus.write_word(cdef + 12, 0x23EE); // MOVE.L 8(A6),tested_point
        runner.bus.write_word(cdef + 14, 8);
        runner.bus.write_long(cdef + 16, tested_point);
        runner.bus.write_word(cdef + 20, 0x2039); // MOVE.L supplied_part,D0
        runner.bus.write_long(cdef + 22, supplied_part);
        runner.bus.write_word(cdef + 26, 0x2D40); // MOVE.L D0,20(A6): Pascal result
        runner.bus.write_word(cdef + 28, 20);
        runner.bus.write_word(cdef + 30, 0x5279); // ADDQ.W #1,calls
        runner.bus.write_long(cdef + 32, calls);
        runner.bus.write_word(cdef + 36, 0x4E5E); // UNLK A6
        runner.bus.write_word(cdef + 38, 0x4E74); // RTD #12
        runner.bus.write_word(cdef + 40, 12);
        runner.bus.write_long(cdef_handle, cdef);
        runner.bus.write_long(handle, pointer);
        runner.bus.write_long(pointer + 4, port);
        runner.bus.write_word(port + 8, (-100i16) as u16);
        runner.bus.write_word(port + 10, (-120i16) as u16);
        for (offset, value) in [(8, 10), (10, 10), (12, 50), (14, 80)] {
            runner.bus.write_word(pointer + offset, value);
        }
        runner.bus.write_byte(pointer + 16, 255);
        runner.bus.write_long(pointer + 24, cdef_handle);
        runner
            .dispatcher
            .control_manager
            .register(handle, pointer, 160 << 4, 0);
        runner
            .dispatcher
            .input_state
            .set_mouse_button_for_test(true);
        runner
            .dispatcher
            .input_state
            .set_mouse_position_for_test((120, 140));
        runner.bus.write_long(sp, 0);
        runner.bus.write_word(sp + 4, 120); // live global point: local (20,20)
        runner.bus.write_word(sp + 6, 140);
        runner.bus.write_long(sp + 8, handle);
        runner.m68k.cpu.write_reg(Register::PC, base);
        runner.m68k.cpu.write_reg(Register::A7, sp);
        let (_, running) = runner.run_steps(512, None);
        assert!(running);
        if initial_part == 0 {
            assert!(!runner.dispatcher.is_control_tracking());
            assert_eq!(runner.bus.read_word(sp + 12), 0);
            assert_eq!(runner.bus.read_word(calls), 1);
            assert_eq!(runner.bus.read_byte(pointer + 17), 0);
            assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp + 12);
            continue;
        }
        assert!(runner.dispatcher.is_control_tracking());
        assert_eq!(runner.bus.read_byte(pointer + 17), 42);
        assert_eq!(runner.bus.read_long(tested_point), (20 << 16) | 20);
        assert_eq!(
            runner.bus.read_word(calls),
            2,
            "guest test and pressed drawing must execute once"
        );
        assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
        runner
            .bus
            .write_long(supplied_part, u32::from(release_part));
        if queued {
            runner.push_mouse_up(105, 125);
            if release_part == 0 {
                runner.push_mouse_down(120, 140);
            } else {
                runner.set_mouse_position(180, 220);
            }
        } else {
            runner
                .dispatcher
                .input_state
                .set_mouse_position_for_test((105, 125));
            runner
                .dispatcher
                .input_state
                .set_mouse_button_for_test(false);
            runner
                .bus
                .write_byte(crate::memory::globals::addr::MB_STATE, 0x80);
        }
        let (_, running) = runner.run_steps(512, None);
        assert!(running);
        assert!(!runner.dispatcher.is_control_tracking());
        assert_eq!(
            runner.bus.read_word(sp + 12),
            if release_part == 42 { 42 } else { 0 }
        );
        assert_eq!(runner.bus.read_byte(pointer + 17), 0);
        assert_eq!(runner.bus.read_long(tested_point), (5 << 16) | 5);
        assert_eq!(
            runner.bus.read_word(calls),
            4,
            "release hit test and restoration must execute"
        );
        assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp + 12);
    }
}

#[test]
fn zero_sleep_wait_next_event_proves_a_cycle_and_wakes_for_input() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000;
    let sp = 0x0010_0000;
    let event = 0x0010_0100;
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    runner.set_guest_tick_for_test(100);
    runner.bus.write_long(0x016A, 100);
    for iteration in 0..3 {
        runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
        runner.m68k.cpu.core.ppc = trap_pc;
        runner.m68k.cpu.core.ir = 0xA860;
        runner.m68k.cpu.write_reg(Register::A7, sp);
        runner.bus.write_long(sp, 0); // no mouse region
        runner.bus.write_long(sp + 4, 0); // no sleep
        runner.bus.write_long(sp + 8, event);
        runner.bus.write_word(sp + 12, 0xFFFF);
        runner
            .dispatcher
            .dispatch(0xA860, &mut runner.m68k.cpu, &mut runner.bus)
            .unwrap();
        assert_eq!(runner.bus.read_word(event), 0);
        assert!(runner.note_idle_cycle_trap_result(
            0xA860,
            runner.m68k.cpu.read_reg(Register::D0),
            false
        ));
        assert_eq!(
            runner.try_exact_null_event_cycle_fastfwd(trap_pc, Some(100)),
            iteration == 2
        );
    }
    assert_eq!(runner.guest_tick(), 100);
    assert!(runner.idle_cycle_sleep.is_some());
    runner.push_mouse_down(20, 30);
    assert!(!runner.try_resume_proven_idle_cycle(Some(110)));
    assert_eq!(runner.guest_tick(), 100);
    assert!(runner.idle_cycle_sleep.is_none());
}

#[test]
fn wait_next_event_sleep_events_and_redraw_reject_an_idle_probe() {
    for (sleep, deliver_event, redraw) in [(60, false, false), (0, true, false), (0, false, true)] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let trap_pc = 0x0002_0000;
        let sp = 0x0010_0000;
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        runner.set_guest_tick_for_test(100);
        runner.m68k.cpu.write_reg(Register::A7, sp);
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 101, Some(105)));
        assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 101, Some(105)));
        assert!(runner.idle_cycle_probe.is_some());
        if deliver_event {
            runner.push_mouse_down(20, 30);
        }
        if redraw {
            runner.dispatcher.event_queue.invalidate_menu_bar();
        }
        runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
        runner.bus.write_long(sp, 0);
        runner.bus.write_long(sp + 4, sleep);
        runner.bus.write_long(sp + 8, 0x0010_0100);
        runner.bus.write_word(sp + 12, 0xFFFF);
        runner
            .dispatcher
            .dispatch(0xA860, &mut runner.m68k.cpu, &mut runner.bus)
            .unwrap();
        assert!(!runner.note_idle_cycle_trap_result(
            0xA860,
            runner.m68k.cpu.read_reg(Register::D0),
            false
        ));
        assert!(runner.idle_cycle_probe.is_none());
        if sleep != 0 {
            assert_eq!(runner.dispatcher.pending_wait_sleep_ticks, sleep);
            assert!(runner.dispatcher.pending_wait_next_event_return.is_some());
        }
        assert_eq!(runner.guest_tick(), 100);
    }
}

#[test]
fn parked_event_loop_wakes_for_menu_bar_invalidation() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let trap_pc = 0x0002_0000;
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    runner.set_guest_tick_for_test(100);
    runner.bus.write_long(0x016A, 100);
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 101, Some(100)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(trap_pc, 101, Some(100)));
    assert!(runner.try_exact_idle_cycle_fastfwd(trap_pc, 101, Some(100)));
    runner.dispatcher.event_queue.invalidate_menu_bar();
    assert!(!runner.try_resume_proven_idle_cycle(Some(105)));
    assert_eq!(runner.guest_tick(), 100);
    assert!(runner.idle_cycle_sleep.is_none());
    assert!(runner.dispatcher.event_queue.menu_bar_is_invalid());
}

fn zero_sleep_event_loop_for_deferred_slices() -> FixtureRunner {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0002_0000;
    let event = 0x0010_0100;
    let mut words = vec![
        0x4267, // CLR.W -(SP): result
        0x3F3C,
        0xFFFF, // MOVE.W #allEvents,-(SP)
        0x4879,
        (event >> 16) as u16,
        event as u16, // PEA event
        0x42A7,
        0x42A7, // CLR.L -(SP): sleep, mouseRgn
        0xA860,
        0x548F, // WaitNextEvent; ADDQ.L #2,SP
        0x42A7,
        0xA924,
        0x588F, // FrontWindow result; ADDQ.L #4,SP
    ];
    // Make one identity iteration longer than the browser's 64-instruction
    // slice so a same-slice-only proof cannot possibly qualify it.
    words.extend(std::iter::repeat_n(0x4E71, 70));
    words.push(0x6000);
    let displacement = -((words.len() * 2) as i16);
    words.push(displacement as u16);
    for (index, word) in words.into_iter().enumerate() {
        runner.bus.write_word(base + index as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.set_guest_tick_for_test(100);
    runner.bus.write_long(0x016A, 100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    runner
}

#[test]
fn deferred_cpu_slices_prove_long_zero_sleep_event_loops() {
    let mut runner = zero_sleep_event_loop_for_deferred_slices();
    for _ in 0..12 {
        let (steps, running) = runner.run_gui_cpu_slice(64, 100);
        assert!(running);
        assert!(steps <= 64);
        if runner.idle_cycle_sleep.is_some() {
            break;
        }
    }
    assert!(runner.idle_cycle_sleep.is_some());
    assert_eq!(runner.guest_tick(), 100);
    runner.push_mouse_down(20, 30);
    for _ in 0..4 {
        let (_, running) = runner.run_gui_cpu_slice(64, 100);
        assert!(running);
        if runner.bus.read_word(0x0010_0100) == 1 {
            break;
        }
    }
    assert_eq!(runner.bus.read_word(0x0010_0100), 1);
    assert!(runner.idle_cycle_sleep.is_none());
}

#[test]
fn frame_composition_and_changed_input_revoke_unfinished_deferred_proofs() {
    for compose in [false, true] {
        let mut runner = zero_sleep_event_loop_for_deferred_slices();
        for _ in 0..12 {
            let (_, running) = runner.run_gui_cpu_slice(64, 100);
            assert!(running);
            if runner.idle_cycle_probe.is_some() {
                break;
            }
        }
        assert!(runner.idle_cycle_probe.is_some());
        if compose {
            runner.composite_frame();
        } else {
            runner.push_mouse_down(20, 30);
            // A single instruction cannot close another loop; it only tests
            // that entry rejects the stale host/input observation.
            runner.run_gui_cpu_slice(1, 100);
        }
        assert!(runner.idle_cycle_probe.is_none());
        assert!(runner.idle_cycle_sleep.is_none());
        assert_eq!(runner.guest_tick(), 100);
    }
}

#[test]
fn calendar_conversion_and_help_getters_preserve_an_exact_idle_probe() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let site = 0x0002_0000;
    let date = 0x0003_0000;
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.m68k.cpu.write_reg(Register::A0, date);
    runner.m68k.cpu.write_reg(Register::D0, 0);
    runner
        .dispatcher
        .dispatch(0xA9C6, &mut runner.m68k.cpu, &mut runner.bus)
        .unwrap();
    assert_eq!(runner.bus.read_word(date), 1904);
    assert_eq!(runner.bus.read_word(date + 2), 1);
    assert_eq!(runner.bus.read_word(date + 4), 1);
    runner.set_guest_tick_for_test(100);
    runner.bus.write_long(0x016A, 100);
    assert!(!runner.try_exact_idle_cycle_fastfwd(site, 101, Some(100)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(site, 101, Some(100)));
    assert!(runner.idle_cycle_probe.is_some());
    runner
        .dispatcher
        .dispatch(0xA9C6, &mut runner.m68k.cpu, &mut runner.bus)
        .unwrap();
    runner.note_idle_cycle_trap_result(0xA9C6, 0, false);
    assert!(runner.idle_cycle_probe.is_some());
    for selector in [0x0003, 0x0007] {
        runner.m68k.cpu.write_reg(Register::D0, selector);
        let input_selector = runner.m68k.cpu.read_reg(Register::D0);
        runner
            .dispatcher
            .dispatch(0xA830, &mut runner.m68k.cpu, &mut runner.bus)
            .unwrap();
        assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 0);
        assert_eq!(runner.bus.read_word(0x0010_0000), 0);
        runner.note_idle_cycle_trap_result(0xA830, input_selector, false);
        assert!(
            runner.idle_cycle_probe.is_some(),
            "use the input selector, not its FALSE result"
        );
    }
    assert!(runner.try_exact_idle_cycle_fastfwd(site, 101, Some(100)));
    assert!(runner.idle_cycle_sleep.is_some());
    assert_eq!(runner.guest_tick(), 100);
}

#[test]
fn help_mutations_and_unknown_selectors_still_reject_idle_probes() {
    for selector in [0x0104, 0x0200, 0xFFFF] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let site = 0x0002_0000;
        let sp = 0x0010_0000;
        runner.m68k.cpu.write_reg(Register::A7, sp);
        runner.set_guest_tick_for_test(100);
        assert!(!runner.try_exact_idle_cycle_fastfwd(site, 101, Some(100)));
        assert!(!runner.try_exact_idle_cycle_fastfwd(site, 101, Some(100)));
        runner.m68k.cpu.write_reg(Register::D0, selector);
        runner.bus.write_long(sp, 0x0003_0000);
        runner
            .dispatcher
            .dispatch(0xA830, &mut runner.m68k.cpu, &mut runner.bus)
            .unwrap();
        runner.note_idle_cycle_trap_result(0xA830, selector, false);
        assert!(
            runner.idle_cycle_probe.is_none(),
            "reject selector {selector:04X}"
        );
        assert!(runner.idle_cycle_sleep.is_none());
        assert_eq!(runner.guest_tick(), 100);
    }
}

#[test]
fn deferred_guest_calendar_help_loop_proves_with_clobbered_d0() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0002_0000;
    let event = 0x0003_0100;
    let mut words = vec![
        0x7000,
        0xA9C6, // MOVEQ #0,D0; Secs2Date
        0x4267,
        0x303C,
        0x0003,
        0xA830,
        0x548F, // HMGetBalloons; discard Boolean
        0x4267,
        0x3F3C,
        0xFFFF,
        0x4879,
        (event >> 16) as u16,
        event as u16,
        0xA970,
        0x548F,
        0xA9B4, // null GetNextEvent and idle SystemTask
    ];
    words.extend(std::iter::repeat_n(0x4E71, 70));
    words.push(0x6000);
    let displacement = -((words.len() * 2) as i16);
    words.push(displacement as u16);
    for (index, word) in words.into_iter().enumerate() {
        runner.bus.write_word(base + index as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.m68k.cpu.write_reg(Register::A0, 0x0003_0000);
    runner.set_guest_tick_for_test(100);
    runner.bus.write_long(0x016A, 100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    for _ in 0..12 {
        let (steps, running) = runner.run_gui_cpu_slice(64, 100);
        assert!(running);
        assert!(steps <= 64);
        if runner.idle_cycle_sleep.is_some() {
            break;
        }
    }
    assert!(runner.idle_cycle_sleep.is_some());
    assert_eq!(runner.guest_tick(), 100);
    runner.push_mouse_down(20, 30);
    for _ in 0..4 {
        runner.run_gui_cpu_slice(64, 100);
        if runner.bus.read_word(event) == 1 {
            break;
        }
    }
    assert_eq!(runner.bus.read_word(event), 1);
    assert!(runner.idle_cycle_sleep.is_none());
}

#[test]
fn deferred_guest_menu_clear_loop_parks_and_delivers_mouse_input() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0002_0000;
    let event = 0x0003_0100;
    let mut words = vec![
        0x4267,
        0xA938, // CLR.W -(SP); already-clear HiliteMenu(0)
        0xA9B4, // idle SystemTask
        0x4267,
        0x3F3C,
        0xFFFF,
        0x4879,
        (event >> 16) as u16,
        event as u16,
        0xA970,
        0x548F, // null GetNextEvent; discard Boolean
    ];
    words.extend(std::iter::repeat_n(0x4E71, 70));
    words.push(0x6000);
    let displacement = -((words.len() * 2) as i16);
    words.push(displacement as u16);
    for (index, word) in words.into_iter().enumerate() {
        runner.bus.write_word(base + index as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.m68k.cpu.write_reg(Register::A0, 0x0003_0000);
    runner.set_guest_tick_for_test(100);
    runner.bus.write_long(0x016A, 100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    for _ in 0..12 {
        let (steps, running) = runner.run_gui_cpu_slice(64, 100);
        assert!(running);
        assert!(steps <= 64);
        if runner.idle_cycle_sleep.is_some() {
            break;
        }
    }
    assert!(runner.idle_cycle_sleep.is_some());
    assert_eq!(runner.guest_tick(), 100);
    runner.push_mouse_down(20, 30);
    for _ in 0..4 {
        runner.run_gui_cpu_slice(64, 100);
        if runner.bus.read_word(event) == 1 {
            break;
        }
    }
    assert_eq!(runner.bus.read_word(event), 1);
    assert!(runner.idle_cycle_sleep.is_none());
}

#[test]
fn changing_menu_clear_cancels_an_idle_probe_before_it_can_park() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let site = 0x0002_0000;
    let sp = 0x0010_0000;
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.bus.write_word(sp, 0);
    runner
        .bus
        .write_word(crate::memory::globals::addr::THE_MENU, 243);
    runner.set_guest_tick_for_test(100);
    assert!(!runner.try_exact_idle_cycle_fastfwd(site, 101, Some(100)));
    assert!(!runner.try_exact_idle_cycle_fastfwd(site, 101, Some(100)));
    let was_noop = runner.dispatcher.hilite_menu_clear_is_noop(&runner.bus, 0);
    assert!(!was_noop);
    runner
        .dispatcher
        .dispatch(0xA938, &mut runner.m68k.cpu, &mut runner.bus)
        .unwrap();
    assert_eq!(
        runner.bus.read_word(crate::memory::globals::addr::THE_MENU),
        0
    );
    runner.note_idle_cycle_trap_result(0xA938, 0, was_noop);
    assert!(runner.idle_cycle_probe.is_none());
    assert!(runner.idle_cycle_sleep.is_none());
    assert!(!idle_cycle_trap_is_journal_complete(
        0xA938, true, true, true, 0, false, false
    ));
    assert!(!idle_cycle_trap_is_journal_complete(
        0xAD38, true, true, true, 0, false, false
    ));
    assert!(idle_cycle_trap_is_journal_complete(
        0xA938, true, true, true, 0, true, false
    ));
    assert!(idle_cycle_trap_is_journal_complete(
        0xAD38, true, true, true, 0, true, false
    ));
}

#[test]
fn dialog_host_snapshot_changes_with_front_and_membership() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let initial = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    runner.dispatcher.front_window = 0x1234;
    let front_changed = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    assert_ne!(initial, front_changed);
    runner.dispatcher.dialog_items.insert(0x1234, Vec::new());
    let dialog_added = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    assert_ne!(front_changed, dialog_added);
    runner.dispatcher.dialog_items.remove(&0x1234);
    assert_eq!(front_changed, IdleCycleHostSnapshot::capture(&runner.dispatcher));
}

#[test]
fn setcursor_idle_cycle_checks_cursor_state_memory_and_patches() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let image = 0x0020_0000u32;
    // TickCount; discard; SetCursor(image); branch to TickCount.
    let words = [0x594F, 0xA975, 0x588F, 0x4879, (image >> 16) as u16,
                 image as u16, 0xA851, 0x6000, 0xFFF0];
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + i as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x0010_0000, image);
    assert!(runner.idle_cursor_call_guards().is_some());
    runner.bus.write_long(0x0010_0000, u32::MAX - 16);
    assert!(runner.idle_cursor_call_guards().is_none(), "unmapped cursor records must not be elided");
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(100_000);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    let (_, running) = runner.run_steps_internal(
        20_000, Some(100), 0, true, false, FrameFinalization::Deferred,
    );
    assert!(running);
    assert!(runner.idle_cycle_sleep.is_some(), "stable cursor cycle should park");
    runner.bus.write_byte(image, 0x80);
    assert!(!runner.try_resume_proven_idle_cycle(Some(102)), "guest cursor edits must revoke the proof");
    assert!(runner.idle_cycle_sleep.is_none());
    runner.dispatcher.install_trap_address(&mut runner.bus, 0xA851, 0x0030_0000).unwrap();
    assert!(runner.idle_query_has_unsafe_dispatch(0xA851));
    assert!(runner.idle_query_has_unsafe_dispatch(0xAC51));
}

#[test]
fn dialog_state_changes_cancel_a_parked_idle_cycle() {
    for change_membership in [false, true] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let trap_pc = 0x0002_0000;
        runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
        runner.m68k.cpu.core.ppc = trap_pc;
        runner.m68k.cpu.core.ir = 0xA975;
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        runner.park_proven_idle_cycle(trap_pc, 103);
        if change_membership {
            runner.dispatcher.dialog_items.insert(0x1234, Vec::new());
        } else {
            runner.dispatcher.front_window = 0x1234;
        }
        assert!(!runner.try_resume_proven_idle_cycle(Some(102)));
        assert_eq!(runner.guest_tick(), 100);
        assert!(runner.idle_cycle_sleep.is_none());
    }
}
#[test]
fn exact_idle_cycle_admits_real_dialog_and_bit_queries() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let event = 0x0020_0000u32;
    let stack = 0x0010_0000u32;
    // TickCount; discard result; IsDialogEvent(null); discard result;
    // BitAnd(1, 1); discard result; branch back to TickCount.
    let words = [
        0x594F, 0xA975, 0x588F,
        0x554F, 0x4879, (event >> 16) as u16, event as u16, 0xA97F, 0x4A1F,
        0x594F, 0x2F3C, 0, 1, 0x2F3C, 0, 1, 0xA858, 0x588F, 0x6000, 0xFFDA,
    ];
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + (i as u32 * 2), word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, stack);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    let (_, running) = runner.run_steps_internal(
        2_000, Some(100), 0, true, false, FrameFinalization::Deferred,
    );
    assert!(running);
    assert!(runner.idle_cycle_sleep.is_some(), "the real query cycle must be proven");
}

#[test]
fn exact_idle_cycle_admits_null_event_dialog_select() {
    for event in [0u32, 0x0020_0000u32] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let code = 0x0002_0000u32;
        let dialog_out = 0x0020_0100u32;
        let item_out = 0x0020_0104u32;
        let stack = 0x0010_0000u32;
        if event != 0 {
            runner.bus.write_word(event, 0); // nullEvent
        }
        // TickCount; discard result; IsDialogEvent(event); discard result;
        // DialogSelect(event, &dialog_out, &item_out); discard result;
        // branch back to TickCount.
        let mut words = vec![
            0x594F, 0xA975, 0x588F,
            0x554F, 0x4879, (event >> 16) as u16, event as u16, 0xA97F, 0x4A1F,
            0x554F,
            0x4879, (event >> 16) as u16, event as u16,
            0x4879, (dialog_out >> 16) as u16, dialog_out as u16,
            0x4879, (item_out >> 16) as u16, item_out as u16,
            0xA980, 0x4A1F,
            0x6000,
        ];
        let disp = -((words.len() as i32) * 2) as i16 as u16;
        words.push(disp);
        for (i, word) in words.into_iter().enumerate() {
            runner.bus.write_word(code + (i as u32 * 2), word);
        }
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, stack);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        let (_, running) = runner.run_steps_internal(
            2_000, Some(100), 0, true, false, FrameFinalization::Deferred,
        );
        assert!(running);
        assert!(
            runner.idle_cycle_sleep.is_some(),
            "null-event DialogSelect cycle (event=${event:08X}) must be proven",
        );
    }
}

#[test]
fn dialog_select_non_null_event_or_input_trace_cancels_idle_probe() {
    for (event_what, trace_enabled) in [(1u16, false), (6u16, false), (0u16, true)] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let code = 0x0002_0000u32;
        let event = 0x0020_0000u32;
        let dialog_out = 0x0020_0100u32;
        let item_out = 0x0020_0104u32;
        let stack = 0x0010_0000u32;
        runner.bus.write_word(event, event_what);
        // Same TickCount + DialogSelect + BRA loop as the positive test:
        // only the non-null event or enabled input trace keeps it unparked.
        let mut words = vec![
            0x594F, 0xA975, 0x588F,
            0x554F,
            0x4879, (event >> 16) as u16, event as u16,
            0x4879, (dialog_out >> 16) as u16, dialog_out as u16,
            0x4879, (item_out >> 16) as u16, item_out as u16,
            0xA980, 0x4A1F,
            0x6000,
        ];
        let disp = -((words.len() as i32) * 2) as i16 as u16;
        words.push(disp);
        for (i, word) in words.into_iter().enumerate() {
            runner.bus.write_word(code + (i as u32 * 2), word);
        }
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, stack);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        runner.dispatcher.input_trace_enabled = trace_enabled;
        let (_, running) = runner.run_steps_internal(
            2_000, Some(100), 0, true, false, FrameFinalization::Deferred,
        );
        assert!(running);
        assert!(
            runner.idle_cycle_sleep.is_none() && runner.idle_cycle_probe.is_none(),
            "DialogSelect (what={event_what}, trace={trace_enabled}) must never park",
        );
    }
}

#[test]
fn dialog_select_autopop_uses_post_return_address_event_slot() {
    let stub = 0x0002_0000u32;
    let code = 0x0002_0200u32;
    let event = 0x0020_0000u32;
    let dialog_out_buf = 0x0020_0100u32;
    let item_out = 0x0020_0104u32;
    let sp = 0x0010_0000u32;

    // Non-null event via auto-pop DialogSelect ($AD80) with dialog_out == 0
    // (or *dialog_out == 0) must still inspect sp+12 and stay unparked even
    // though DialogSelect returns FALSE for updateEvt (6).
    for dialog_out in [0u32, dialog_out_buf] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.bus.write_word(stub, 0xAD80);
        runner.bus.write_word(event, 6); // updateEvt (returns FALSE)
        runner.bus.write_long(dialog_out_buf, 0);
        let mut words = vec![
            0x594F, 0xA975, 0x588F,
            0x554F,
            0x4879, (event >> 16) as u16, event as u16,
            0x4879, (dialog_out >> 16) as u16, dialog_out as u16,
            0x4879, (item_out >> 16) as u16, item_out as u16,
            0x4EB9, (stub >> 16) as u16, stub as u16,
            0x4A1F,
            0x6000,
        ];
        let disp = -((words.len() as i32) * 2) as i16 as u16;
        words.push(disp);
        for (i, word) in words.into_iter().enumerate() {
            runner.bus.write_word(code + (i as u32 * 2), word);
        }
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, sp);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        let (_, running) = runner.run_steps_internal(
            2_000, Some(100), 0, true, false, FrameFinalization::Deferred,
        );
        assert!(running);
        assert!(
            runner.idle_cycle_sleep.is_none() && runner.idle_cycle_probe.is_none(),
            "auto-pop $AD80 with non-null event (dialog_out=${dialog_out:08X}) must not park",
        );
    }

    // Null event via auto-pop $AD80 with nonzero *dialog_out must park.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.bus.write_word(stub, 0xAD80);
    runner.bus.write_word(event, 0); // nullEvent
    runner.bus.write_long(dialog_out_buf, 0x1234_5678);
    let mut words = vec![
        0x594F, 0xA975, 0x588F,
        0x554F,
        0x4879, (event >> 16) as u16, event as u16,
        0x4879, (dialog_out_buf >> 16) as u16, dialog_out_buf as u16,
        0x4879, (item_out >> 16) as u16, item_out as u16,
        0x4EB9, (stub >> 16) as u16, stub as u16,
        0x4A1F,
        0x6000,
    ];
    let disp = -((words.len() as i32) * 2) as i16 as u16;
    words.push(disp);
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + (i as u32 * 2), word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    let (_, running) = runner.run_steps_internal(
        2_000, Some(100), 0, true, false, FrameFinalization::Deferred,
    );
    assert!(running);
    assert!(
        runner.idle_cycle_sleep.is_some(),
        "null-event auto-pop $AD80 cycle must be proven",
    );
}

#[test]
fn patched_sound_dialog_and_bit_queries_cancel_an_idle_probe() {
    for opcode in [0xA800u16, 0xA858, 0xA97F, 0xA980] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let code = 0x0002_0000u32;
        let handler = 0x0020_0000u32;
        let anchor = 0x0003_0000u32;
        runner.bus.write_word(code, opcode);
        runner.bus.write_word(handler, 0x4E75); // RTS from a guest patch.
        assert!(!runner.idle_query_has_unsafe_dispatch(opcode));
        runner.dispatcher.install_trap_address(&mut runner.bus, opcode, handler).unwrap();
        assert!(runner.idle_query_has_unsafe_dispatch(opcode));
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        assert!(!runner.try_exact_idle_cycle_fastfwd(anchor, 101, Some(100)));
        assert!(!runner.try_exact_idle_cycle_fastfwd(anchor, 101, Some(100)));
        assert!(runner.idle_cycle_probe.is_some());
        let (_, running) = runner.run_steps_internal(
            1, Some(100), 0, true, false, FrameFinalization::Deferred,
        );
        assert!(running);
        assert_eq!(runner.m68k.cpu.read_reg(Register::PC), handler);
        assert!(runner.idle_cycle_probe.is_none(), "patched {opcode:04X} must cancel");
    }
}

#[test]
fn quickdraw_mirror_and_cached_port_changes_revoke_idle_proofs() {
    for mutate_cache in [false, true] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let trap_pc = 0x0002_0000;
        let port = 0x0020_0000;
        runner.dispatcher.current_port.with_mut(|current| *current = port);
        runner.dispatcher.process_quickdraw_port_state_attached = true;
        runner.m68k.cpu.write_reg(Register::PC, trap_pc + 2);
        runner.m68k.cpu.core.ppc = trap_pc;
        runner.m68k.cpu.core.ir = 0xA975;
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        runner.park_proven_idle_cycle(trap_pc, 103);
        if mutate_cache {
            runner.dispatcher.port_draw_states.insert(port, Default::default());
        } else {
            runner.dispatcher.fg_color = (123, 456, 789);
        }
        assert!(!runner.try_resume_proven_idle_cycle(Some(102)));
        assert_eq!(runner.guest_tick(), 100);
        assert!(runner.idle_cycle_sleep.is_none());
    }
}

#[test]
fn dialog_event_dispatch_syncs_quickdraw_mirror_before_handler() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let port = 0x0020_0000u32;
    let event = 0x0021_0000u32;
    let sp = 0x0010_0000u32;
    runner.dispatcher.current_port.with_mut(|current| *current = port);
    runner.dispatcher.process_quickdraw_port_state_attached = true;
    runner.dispatcher.port_draw_states.insert(port, Default::default());
    runner.dispatcher.fg_color = (1, 2, 3);
    runner.bus.write_word(port + 6, 0xC000);
    runner.bus.write_word(port + 36, 123);
    runner.bus.write_word(port + 38, 456);
    runner.bus.write_word(port + 40, 789);
    runner.bus.write_word(event, 0);
    runner.bus.write_long(sp, event);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    let before = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    runner.dispatcher.dispatch(0xA97F, &mut runner.m68k.cpu, &mut runner.bus).unwrap();
    assert_eq!(runner.dispatcher.fg_color, (123, 456, 789));
    assert_ne!(before, IdleCycleHostSnapshot::capture(&runner.dispatcher));
}

#[test]
fn pending_manager_calls_keep_dialog_queries_out_of_idle_proofs() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    assert!(!runner.idle_query_has_unsafe_dispatch(0xA97F));
    assert!(!runner.idle_query_has_unsafe_dispatch(0xA980));
    runner.dispatcher.input_trace_enabled = true;
    assert!(runner.idle_query_has_unsafe_dispatch(0xA980));
    runner.dispatcher.input_trace_enabled = false;
    let before = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    assert!(runner.dispatcher.guest_calls.begin_m68k(
        crate::guest_call::GuestCallTarget {
            isa: crate::guest_procedure::GuestIsa::M68k,
            entry: 0x1000,
            rtoc: 0,
        },
        0x2000,
        0x3000,
    ));
    assert!(runner.idle_query_has_unsafe_dispatch(0xA97F));
    assert!(runner.idle_query_has_unsafe_dispatch(0xA980));
    assert!(!runner.idle_query_has_unsafe_dispatch(0xA858));
    assert_ne!(before, IdleCycleHostSnapshot::capture(&runner.dispatcher));
}

#[test]
fn pending_guest_call_cancels_dialog_query_pass_recording() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let anchor = 0x0003_0000u32;
    let event = 0x0020_0000u32;
    let sp = 0x0010_0000u32;
    runner.bus.write_word(code, 0xA97F);
    runner.bus.write_long(sp, event);
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    assert!(runner.dispatcher.guest_calls.begin_m68k(
        crate::guest_call::GuestCallTarget {
            isa: crate::guest_procedure::GuestIsa::M68k,
            entry: 0x1000,
            rtoc: 0,
        },
        0x4000,
        0x5000,
    ));
    runner.idle_cycle_sites[0].site = anchor;
    runner.idle_cycle_sites[0].tick = 100;
    runner.idle_cycle_sites[0].probes = IDLE_CYCLE_MAX_PROBES_PER_TICK + 1;
    runner.note_virtual_anchor_arrival(anchor);
    assert!(runner.pass_recorder.is_some());
    let (_, running) = runner.run_steps_internal(
        1, Some(100), 0, true, false, FrameFinalization::Deferred,
    );
    assert!(running);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), code + 2);
    assert!(runner.pass_recorder.is_none());
}

#[test]
fn virtual_idle_rejects_a_pass_that_changes_quickdraw_mirrors() {
    for mutate_mirror in [false, true] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let anchor = 0x0002_0000u32;
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.idle_cycle_sites[0].site = anchor;
        runner.idle_cycle_sites[0].tick = 100;
        runner.idle_cycle_sites[0].probes = IDLE_CYCLE_MAX_PROBES_PER_TICK + 1;
        runner.note_virtual_anchor_arrival(anchor);
        assert!(runner.pass_recorder.is_some());
        runner.total_instructions += 1;
        runner.tick_budget -= 1;
        runner.pass_recorder.as_mut().unwrap().executed = 1;
        if mutate_mirror {
            runner.dispatcher.fg_color = (123, 456, 789);
        }
        runner.note_virtual_anchor_arrival(anchor);
        assert_eq!(runner.virtual_idle_cycle.is_some(), !mutate_mirror);
    }
}

#[test]
fn virtual_device_loop_preserves_cursor_and_guest_state_across_slices() {
    fn arm(enabled: bool) -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.virtual_idle_enabled = enabled;
        let code = 0x0002_0000u32;
        let rect = 0x0030_0000u32;
        let mut words = vec![
            0x42A7, 0xAA32, 0x205F, 0x2F08, 0xAA31, // GetGDevice; SetGDevice
            0x4879, (rect >> 16) as u16, rect as u16, // rect pointer
            0x42A7, 0xA855, 0xA853, // zero offset; ShieldCursor; ShowCursor
            0x6000,
        ];
        words.push((-((words.len() as i16 - 1) * 2 + 2)) as u16);
        for (i, word) in words.into_iter().enumerate() {
            runner.bus.write_word(code + i as u32 * 2, word);
        }
        for (i, value) in [0, 0, 100, 100].into_iter().enumerate() {
            runner.bus.write_word(rect + i as u32 * 2, value);
        }
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.set_instructions_per_tick(20_000);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        runner.dispatcher.input_state.set_mouse_position_for_test((20, 20));
        runner
    }
    for browser_slices in [false, true] {
        let mut plain = arm(false);
        let mut cursor = arm(true);
        let rounds = if browser_slices { 100 } else { 16 };
        for round in 0..rounds {
            if round == 6 {
                for runner in [&mut plain, &mut cursor] {
                    runner.dispatcher.input_state.set_mouse_position_for_test((200, 200));
                }
            }
            let run = |runner: &mut FixtureRunner| {
                if browser_slices {
                    runner.run_gui_cpu_slice_until_host_work(3_331, runner.guest_tick() + 1)
                } else {
                    runner.run_steps(3_331, None)
                }
            };
            assert_eq!(run(&mut plain), run(&mut cursor));
            assert_eq!(plain.guest_tick(), cursor.guest_tick(),
                       "round={round} browser={browser_slices} plain_budget={} cursor_budget={} plain_steps={} cursor_steps={} entries={}",
                       plain.tick_budget, cursor.tick_budget, plain.total_instructions,
                       cursor.total_instructions, cursor.virtual_idle_entries);
            assert_eq!(plain.tick_budget, cursor.tick_budget);
            assert_eq!(plain.total_instructions, cursor.total_instructions);
            assert_eq!(CpuArchitecturalSnapshot::capture(&plain.m68k.cpu.core),
                       CpuArchitecturalSnapshot::capture(&cursor.m68k.cpu.core));
            assert_eq!(plain.dispatcher.cursor_state.snapshot(), cursor.dispatcher.cursor_state.snapshot());
            assert_eq!(plain.bus.ram_slice(0, plain.bus.ram_size()),
                       cursor.bus.ram_slice(0, cursor.bus.ram_size()));
        }
        assert!(cursor.virtual_idle_entries > 0, "the repeated device loop should be recorded (browser={browser_slices})");
    }
}

#[test]
fn virtual_device_recording_rejects_unbalanced_cursor_changes() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let anchor = 0x0002_0000;
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.note_virtual_device_anchor_arrival(anchor);
    assert!(runner.pass_recorder.is_some());
    runner.total_instructions += 1;
    runner.tick_budget -= 1;
    runner.pass_recorder.as_mut().unwrap().executed = 1;
    runner.dispatcher.cursor_state.hide();
    runner.note_virtual_device_anchor_arrival(anchor);
    assert!(runner.virtual_idle_cycle.is_none(), "a changed cursor cannot be elided");
}

#[test]
fn patched_device_and_cursor_traps_cancel_virtual_recordings() {
    for opcode in [0xA853u16, 0xA855, 0xAA31, 0xAA32] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.dispatcher.install_trap_address(&mut runner.bus, opcode, 0x0020_0000).unwrap();
        runner.note_virtual_device_anchor_arrival(0x0002_0000);
        assert!(runner.pass_recorder.is_some());
        runner.record_pass_trap(opcode, true, 0, 0);
        assert!(runner.pass_recorder.is_none(), "patched {opcode:04X} must cancel");
    }
}

#[test]
fn virtual_pass_with_unbounded_trap_respects_browser_slice_boundaries() {
    fn arm(enabled: bool) -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.virtual_idle_enabled = enabled;
        let code = 0x0002_0000u32;
        let port_out = 0x0030_0000u32;
        let mut words = vec![
            0x42A7, 0xAA32, 0x588F, // GetGDevice; discard result
            0x4879, (port_out >> 16) as u16, port_out as u16, 0xA874, // GetPort
            0x6000,
        ];
        words.push((-((words.len() as i16 - 1) * 2 + 2)) as u16);
        for (i, word) in words.into_iter().enumerate() {
            runner.bus.write_word(code + i as u32 * 2, word);
        }
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.set_instructions_per_tick(20_000);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        runner
    }
    for stop_at_any_trap in [false, true] {
        let mut plain = arm(false);
        let mut cursor = arm(true);
        for _ in 0..12 {
            let cap = plain.guest_tick() + 1;
            assert_eq!(plain.run_gui_cpu_slice(3_331, cap), cursor.run_gui_cpu_slice(3_331, cap));
            assert_eq!(plain.guest_tick(), cursor.guest_tick());
            assert_eq!(plain.tick_budget, cursor.tick_budget);
            assert_eq!(CpuArchitecturalSnapshot::capture(&plain.m68k.cpu.core),
                       CpuArchitecturalSnapshot::capture(&cursor.m68k.cpu.core));
        }
        assert!(cursor.virtual_idle_entries > 0, "the unbounded pass must first be recorded");
        for _ in 0..80 {
            let cap = plain.guest_tick() + 1;
            let run = |runner: &mut FixtureRunner| {
                if stop_at_any_trap {
                    runner.run_gui_cpu_slice_until_trap(3_331, cap)
                } else {
                    runner.run_gui_cpu_slice_until_host_work(3_331, cap)
                }
            };
            assert_eq!(run(&mut plain), run(&mut cursor));
            assert_eq!(plain.guest_tick(), cursor.guest_tick());
            assert_eq!(plain.tick_budget, cursor.tick_budget);
            assert_eq!(CpuArchitecturalSnapshot::capture(&plain.m68k.cpu.core),
                       CpuArchitecturalSnapshot::capture(&cursor.m68k.cpu.core));
            assert_eq!(plain.bus.ram_slice(0, plain.bus.ram_size()),
                       cursor.bus.ram_slice(0, cursor.bus.ram_size()));
        }
    }
}

#[test]
fn sound_status_idle_snapshot_tracks_queued_work_and_callbacks() {
    for selector in [0x0010_0008, 0x0510_0008] {
        assert!(!idle_cycle_trap_is_journal_complete(0xA800, true, true, true, selector, false, false));
        assert!(virtual_idle_trap_is_journal_complete(0xA800, true, true, true, selector, false));
        assert!(!virtual_idle_trap_is_journal_complete(0xA800, true, true, true, selector, true));
    }
    for selector in [0x0014_0008, 0x0510_0009, 0x0000_0008] {
        assert!(!idle_cycle_trap_is_journal_complete(0xA800, true, true, true, selector, false, false));
        assert!(!virtual_idle_trap_is_journal_complete(0xA800, true, true, true, selector, false));
    }
    let runner = FixtureRunner::new(1024 * 1024, FixtureRunnerConfig::default());
    let initial = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    runner.dispatcher.sound_manager.with_mut(|sound| {
        sound.channels.push(crate::sound::SndChannel::new(0x1234, false));
    });
    let channel = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    assert_ne!(initial, channel);
    runner.dispatcher.sound_manager.with_mut(|sound| {
        assert!(sound.enqueue_command(0x1234, crate::sound::SndCommand { cmd: 1, param1: 0, param2: 0 }));
    });
    assert_ne!(channel, IdleCycleHostSnapshot::capture(&runner.dispatcher));
    let queued = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    runner.dispatcher.sound_manager.with_mut(|sound| {
        sound.pending_callbacks.push(PendingDoubleBackCallback {
            callback_addr: 0, chan_ptr: 0x4321, header_ptr: 0, exhausted_buffer_index: 0,
        });
    });
    assert_ne!(queued, IdleCycleHostSnapshot::capture(&runner.dispatcher));
}

#[test]
fn sound_status_poll_cursor_preserves_slices_and_observes_new_work() {
    fn arm(virtual_idle: bool) -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.virtual_idle_enabled = virtual_idle;
        let code = 0x0002_0000u32;
        let channel = 0x0030_0000u32;
        let status = 0x0030_1000u32;
        let mut words = vec![
            0x594F, 0xA975, 0x588F, // TickCount; discard result
            0x554F, // reserve OSErr
            0x2F3C, (channel >> 16) as u16, channel as u16,
            0x3F3C, 24,
            0x4879, (status >> 16) as u16, status as u16,
            0x203C, 0x0510, 0x0008, 0xA800, 0x4A5F, 0x6000,
        ];
        let branch_offset = -((words.len() as i32 - 1) * 2 + 2);
        words.push(branch_offset as i16 as u16);
        for (i, word) in words.into_iter().enumerate() {
            runner.bus.write_word(code + i as u32 * 2, word);
        }
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.set_instructions_per_tick(20_000);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        runner.dispatcher.event_queue.push_back(crate::event_queue::QueuedEvent {
            what: 1, message: 0, when: 0, where_v: 10, where_h: 20, modifiers: 0,
        });
        runner.dispatcher.sound_manager.with_mut(|sound| {
            sound.channels.push(crate::sound::SndChannel::new(channel, false));
        });
        runner
    }
    let mut plain = arm(false);
    let mut cursor = arm(true);
    for round in 0..12 {
        if round == 5 {
            for runner in [&mut plain, &mut cursor] {
                runner.dispatcher.sound_manager.with_mut(|sound| {
                    assert!(sound.enqueue_command(0x0030_0000, crate::sound::SndCommand {
                        cmd: 1, param1: 0, param2: 0,
                    }));
                });
            }
        }
        let a = plain.run_steps(3_331, None);
        let b = cursor.run_steps(3_331, None);
        assert_eq!(a, b);
        assert_eq!(plain.guest_tick(), cursor.guest_tick());
        assert_eq!(plain.tick_budget, cursor.tick_budget);
        assert_eq!(plain.total_instructions, cursor.total_instructions);
        assert_eq!(CpuArchitecturalSnapshot::capture(&plain.m68k.cpu.core),
                   CpuArchitecturalSnapshot::capture(&cursor.m68k.cpu.core));
        assert_eq!(plain.bus.ram_slice(0, plain.bus.ram_size()),
                   cursor.bus.ram_slice(0, cursor.bus.ram_size()));
    }
    assert_eq!(plain.virtual_idle_entries, 0);
    assert_eq!(plain.dispatcher.event_queue.len(), cursor.dispatcher.event_queue.len());
    assert_eq!(cursor.dispatcher.event_queue.len(), 1, "the queued event must remain available");
    assert!(cursor.virtual_idle_entries > 0, "the status poll must use the cursor");
    assert_eq!(cursor.bus.read_byte(0x0030_1000 + 12), 1, "new queued work must reach the guest");
}

#[test]
fn sound_status_idle_snapshot_tracks_file_pause_while_channel_stays_busy() {
    let runner = FixtureRunner::new(1024 * 1024, FixtureRunnerConfig::default());
    let channel = 0x1234;
    runner.dispatcher.sound_manager.with_mut(|sound| {
        sound.play_file_buffer(channel, vec![0x90; 64], 22_050 << 16, None);
    });
    let playing = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    assert!(playing.sound_channels_busy.iter().any(|&(ptr, busy)| ptr == channel && busy));
    runner.dispatcher.sound_manager.with_mut(|sound| {
        assert_eq!(sound.toggle_file_paused(channel), Some(true));
    });
    let paused = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    assert_eq!(playing.sound_channels_busy, paused.sound_channels_busy);
    assert_ne!(playing, paused, "the separately visible paused bit must revoke a proof");
}

#[test]
fn virtual_idle_held_key_repeat_matches_unoptimized_across_due_and_release() {
    fn arm(enabled: bool) -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.virtual_idle_enabled = enabled;
        let code = 0x0002_0000u32;
        let channel = 0x0030_0000u32;
        let status = 0x0030_1000u32;
        let mut words = vec![
            0x594F,
            0xA975,
            0x588F, // TickCount; discard result
            0x554F,
            0x2F3C,
            (channel >> 16) as u16,
            channel as u16,
            0x3F3C,
            24,
            0x4879,
            (status >> 16) as u16,
            status as u16,
            0x203C,
            0x0510,
            0x0008,
            0xA800,
            0x4A5F,
            0x6000,
        ];
        let branch_offset = -((words.len() as i32 - 1) * 2 + 2);
        words.push(branch_offset as i16 as u16);
        for (i, word) in words.into_iter().enumerate() {
            runner.bus.write_word(code + i as u32 * 2, word);
        }
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.set_instructions_per_tick(20_000);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        runner.dispatcher.sound_manager.with_mut(|sound| {
            sound
                .channels
                .push(crate::sound::SndChannel::new(channel, false));
        });
        runner.push_key_down(0x7b, 0x1c);
        runner
            .dispatcher
            .input_state
            .arm_key_repeat(0x7b, 0x1c, 101);
        runner
    }
    let mut plain = arm(false);
    let mut cursor = arm(true);
    let mut saw_auto_key = false;
    for round in 0..18 {
        if round == 9 {
            plain.push_key_up(0x7b, 0x1c);
            cursor.push_key_up(0x7b, 0x1c);
        }
        if round == 12 {
            plain.push_key_down(0x7c, 0x1d);
            cursor.push_key_down(0x7c, 0x1d);
        }
        assert_eq!(plain.run_steps(3_331, None), cursor.run_steps(3_331, None));
        assert_eq!(plain.guest_tick(), cursor.guest_tick());
        assert_eq!(plain.tick_budget, cursor.tick_budget);
        assert_eq!(plain.total_instructions, cursor.total_instructions);
        let mut plain_cpu = CpuArchitecturalSnapshot::capture(&plain.m68k.cpu.core);
        let mut cursor_cpu = CpuArchitecturalSnapshot::capture(&cursor.m68k.cpu.core);
        // An armed write probe selects a different CPU execution path and can
        // change rollback scratch even when virtual idle is disabled. The
        // adjacent probe and exception tests exercise that distinction.
        plain_cpu.dar_save = [0; 16];
        cursor_cpu.dar_save = [0; 16];
        plain_cpu.sr_save = 0;
        cursor_cpu.sr_save = 0;
        assert_eq!(plain_cpu, cursor_cpu, "round {round}");
        assert_eq!(
            plain.bus.ram_slice(0, plain.bus.ram_size()),
            cursor.bus.ram_slice(0, cursor.bus.ram_size())
        );
        assert_eq!(
            plain.dispatcher.input_state.key_repeat(),
            cursor.dispatcher.input_state.key_repeat()
        );
        assert_eq!(
            plain.dispatcher.key_map_bytes(),
            cursor.dispatcher.key_map_bytes()
        );
        let events = |runner: &FixtureRunner| {
            runner
                .dispatcher
                .event_queue
                .iter()
                .map(|e| (e.what, e.message, e.when, e.where_v, e.where_h, e.modifiers))
                .collect::<Vec<_>>()
        };
        assert_eq!(events(&plain), events(&cursor));
        saw_auto_key |= events(&plain).iter().any(|event| event.0 == 5);
    }
    assert!(saw_auto_key, "the due auto-key must actually be posted");
    assert!(
        cursor.virtual_idle_entries > 0,
        "held key should not prevent a future-repeat proof"
    );
}

#[test]
fn held_repeat_stale_rollback_is_overwritten_before_operand_address_error() {
    fn runner(stale: u32) -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.m68k.cpu.core.set_cpu_type(m68k::CpuType::M68000);
        runner.bus.write_long(3 * 4, 0x0003_0000);
        runner.bus.write_word(0x0003_0000, 0x4e71); // exception handler NOP
        runner.bus.write_word(0x0002_0000, 0x3018); // MOVE.W (A0)+,D0
        runner.m68k.cpu.write_reg(Register::PC, 0x0002_0000);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.m68k.cpu.write_reg(Register::A0, 0x0021_0001); // odd word read faults
        runner.m68k.cpu.write_reg(Register::D0, 0x1234_5678);
        runner.m68k.cpu.core.dar_save = [stale; 16];
        runner.m68k.cpu.core.sr_save = stale as u16;
        runner
    }
    let mut a = runner(0xaaaa_aaaa);
    let mut b = runner(0x5555_5555);
    let _ = a.m68k.cpu.run_batch(&mut a.bus, 1, &[0]);
    let _ = b.m68k.cpu.run_batch(&mut b.bus, 1, &[0]);
    assert_eq!(a.m68k.cpu.read_reg(Register::PC), 0x0003_0000);
    assert_eq!(a.m68k.cpu.read_reg(Register::A0), 0x0021_0001);
    assert_eq!(a.m68k.cpu.read_reg(Register::D0), 0x1234_5678);
    assert_eq!(
        CpuArchitecturalSnapshot::capture(&a.m68k.cpu.core),
        CpuArchitecturalSnapshot::capture(&b.m68k.cpu.core)
    );
    assert_eq!(
        a.bus.ram_slice(0, a.bus.ram_size()),
        b.bus.ram_slice(0, b.bus.ram_size())
    );
}

#[test]
fn held_repeat_stale_rollback_does_not_change_fetch_exception() {
    fn runner(stale: u32, cpu_type: m68k::CpuType) -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.m68k.cpu.core.set_cpu_type(cpu_type);
        runner.bus.write_long(3 * 4, 0x0003_0000);
        runner.bus.write_word(0x0003_0000, 0x4e71);
        runner.m68k.cpu.write_reg(Register::PC, 0x0002_0001);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.m68k.cpu.write_reg(Register::A0, 0x0021_0001);
        runner.m68k.cpu.write_reg(Register::D0, 0x1234_5678);
        runner.m68k.cpu.core.dar_save = [stale; 16];
        runner.m68k.cpu.core.sr_save = stale as u16;
        runner
    }
    for cpu in [m68k::CpuType::M68000, m68k::CpuType::M68020] {
        let mut a = runner(0xaaaa_aaaa, cpu);
        let mut b = runner(0x5555_5555, cpu);
        let _ = a.m68k.cpu.run_batch(&mut a.bus, 1, &[0]);
        let _ = b.m68k.cpu.run_batch(&mut b.bus, 1, &[0]);
        assert_eq!(a.m68k.cpu.read_reg(Register::PC), 0x0003_0002, "{cpu:?}");
        assert_eq!(a.m68k.cpu.read_reg(Register::D0), 0x1234_5678);
        let mut a_state = CpuArchitecturalSnapshot::capture(&a.m68k.cpu.core);
        let mut b_state = CpuArchitecturalSnapshot::capture(&b.m68k.cpu.core);
        // Faults before operand execution do not need to rewrite scratch;
        // compare the architectural result and the complete exception frame.
        a_state.dar_save = [0; 16];
        b_state.dar_save = [0; 16];
        a_state.sr_save = 0;
        b_state.sr_save = 0;
        assert_eq!(a_state, b_state, "{cpu:?}");
        assert_eq!(
            a.bus.ram_slice(0, a.bus.ram_size()),
            b.bus.ram_slice(0, b.bus.ram_size())
        );
    }
}

#[test]
fn held_repeat_stale_rollback_does_not_change_interrupt_entry() {
    fn runner(stale: u32, cpu_type: m68k::CpuType) -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.m68k.cpu.core.set_cpu_type(cpu_type);
        runner.bus.write_long(25 * 4, 0x0003_0000); // level-1 autovector
        runner.bus.write_word(0x0002_0000, 0x4e71);
        runner.bus.write_word(0x0003_0000, 0x4e71);
        runner.m68k.cpu.core.set_sr(0x2000);
        runner.m68k.cpu.write_reg(Register::PC, 0x0002_0000);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.m68k.cpu.write_reg(Register::D0, 0x1234_5678);
        runner.m68k.cpu.core.dar_save = [stale; 16];
        runner.m68k.cpu.core.sr_save = stale as u16;
        runner.m68k.cpu.core.set_irq(1);
        runner
    }
    for cpu in [m68k::CpuType::M68000, m68k::CpuType::M68020] {
        let mut a = runner(0xaaaa_aaaa, cpu);
        let mut b = runner(0x5555_5555, cpu);
        let _ = a.m68k.cpu.run_batch(&mut a.bus, 1, &[0]);
        let _ = b.m68k.cpu.run_batch(&mut b.bus, 1, &[0]);
        assert!(
            matches!(a.m68k.cpu.read_reg(Register::PC), 0x0003_0000 | 0x0003_0002),
            "interrupt handler must run: {cpu:?}"
        );
        assert_ne!(a.m68k.cpu.read_reg(Register::A7), 0x0010_0000);
        assert_eq!(a.m68k.cpu.read_reg(Register::D0), 0x1234_5678);
        let mut a_state = CpuArchitecturalSnapshot::capture(&a.m68k.cpu.core);
        let mut b_state = CpuArchitecturalSnapshot::capture(&b.m68k.cpu.core);
        a_state.dar_save = [0; 16];
        b_state.dar_save = [0; 16];
        a_state.sr_save = 0;
        b_state.sr_save = 0;
        assert_eq!(a_state, b_state, "{cpu:?}");
        assert_eq!(
            a.bus.ram_slice(0, a.bus.ram_size()),
            b.bus.ram_slice(0, b.bus.ram_size())
        );
    }
}

#[test]
fn held_repeat_stale_rollback_does_not_change_trace_exception() {
    fn runner(stale: u32, cpu_type: m68k::CpuType, sr: u16, instruction: u16) -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.m68k.cpu.core.set_cpu_type(cpu_type);
        runner.bus.write_long(9 * 4, 0x0003_0000); // trace exception vector
        runner.bus.write_word(0x0002_0000, instruction);
        runner.bus.write_word(0x0002_0002, 0x4e71);
        runner.bus.write_word(0x0003_0000, 0x4e71);
        runner.m68k.cpu.core.set_sr(sr);
        runner.m68k.cpu.write_reg(Register::PC, 0x0002_0000);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.m68k.cpu.write_reg(Register::D0, 0x1234_5678);
        runner.m68k.cpu.core.dar_save = [stale; 16];
        runner.m68k.cpu.core.sr_save = stale as u16;
        runner
    }
    for (cpu, sr, instruction) in [
        (m68k::CpuType::M68000, 0xa000, 0x4e71), // T1, NOP
        (m68k::CpuType::M68020, 0xa000, 0x4e71), // T1, NOP
        (m68k::CpuType::M68020, 0x6000, 0x6002), // T0, BRA.S
    ] {
        let mut a = runner(0xaaaa_aaaa, cpu, sr, instruction);
        let mut b = runner(0x5555_5555, cpu, sr, instruction);
        let _ = a.m68k.cpu.run_batch(&mut a.bus, 1, &[0]);
        let _ = b.m68k.cpu.run_batch(&mut b.bus, 1, &[0]);
        assert_eq!(
            a.m68k.cpu.read_reg(Register::PC),
            0x0003_0000,
            "{cpu:?} SR={sr:04x}"
        );
        assert_ne!(a.m68k.cpu.read_reg(Register::A7), 0x0010_0000);
        let mut a_state = CpuArchitecturalSnapshot::capture(&a.m68k.cpu.core);
        let mut b_state = CpuArchitecturalSnapshot::capture(&b.m68k.cpu.core);
        a_state.dar_save = [0; 16];
        b_state.dar_save = [0; 16];
        a_state.sr_save = 0;
        b_state.sr_save = 0;
        assert_eq!(a_state, b_state, "{cpu:?} SR={sr:04x}");
        assert_eq!(
            a.bus.ram_slice(0, a.bus.ram_size()),
            b.bus.ram_slice(0, b.bus.ram_size())
        );
    }
}

#[test]
fn held_repeat_isolate_write_probe_and_cpu_rollback_scratch() {
    fn runner(probed: bool) -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.virtual_idle_enabled = false;
        let code = 0x0002_0000u32;
        // MOVEQ #1,D0; MOVE.L D0,-(A7); MOVE.L (A7)+,D1; BRA.S loop.
        for (i, word) in [0x7001, 0x2f00, 0x221f, 0x60f8].into_iter().enumerate() {
            runner.bus.write_word(code + i as u32 * 2, word);
        }
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        assert!(
            runner.bus.fast_mem_window().is_some(),
            "unprobed fixture must expose direct RAM"
        );
        if probed {
            runner.bus.begin_write_probe();
            assert!(
                runner.bus.fast_mem_window().is_none(),
                "probe must withdraw direct RAM"
            );
        }
        runner
    }
    let mut plain = runner(false);
    let mut probed = runner(true);
    let mut first_scratch_difference = None;
    for round in 0..20 {
        let a = plain.m68k.cpu.run_batch(&mut plain.bus, 3_331, &[0]);
        let b = probed.m68k.cpu.run_batch(&mut probed.bus, 3_331, &[0]);
        assert_eq!(a.instructions, b.instructions, "round {round}");
        let mut a = CpuArchitecturalSnapshot::capture(&plain.m68k.cpu.core);
        let mut b = CpuArchitecturalSnapshot::capture(&probed.m68k.cpu.core);
        if (a.dar_save != b.dar_save || a.sr_save != b.sr_save)
            && first_scratch_difference.is_none()
        {
            first_scratch_difference = Some(round);
        }
        a.dar_save = [0; 16];
        b.dar_save = [0; 16];
        a.sr_save = 0;
        b.sr_save = 0;
        assert_eq!(a, b, "architectural state at round {round}");
        assert_eq!(
            plain.bus.ram_slice(0, plain.bus.ram_size()),
            probed.bus.ram_slice(0, probed.bus.ram_size())
        );
    }
    println!("first rollback scratch difference with write probe: {first_scratch_difference:?}");
}

#[test]
fn blockmove_idle_cycle_requires_unobserved_ram_and_unpatched_trap() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let source = 0x0020_0000u32;
    let destination = 0x0020_0100u32;
    runner.bus.write_long(source, 0x1234_5678);
    runner.bus.write_long(destination, 0x1234_5678);
    // TickCount; discard; BlockMove(source, destination, 4); repeat.
    let words = [
        0x594F,
        0xA975,
        0x588F,
        0x207C,
        (source >> 16) as u16,
        source as u16,
        0x227C,
        (destination >> 16) as u16,
        destination as u16,
        0x7004,
        0xA02E,
        0x6000,
        0xFFE8,
    ];
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + i as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(100_000);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    let (_, running) = runner.run_steps_internal(
        20_000,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(running);
    assert!(
        runner.idle_cycle_sleep.is_some(),
        "stable copy cycle should park"
    );
    runner.bus.write_byte(source, 0xFF);
    assert!(
        !runner.try_resume_proven_idle_cycle(Some(102)),
        "source edits must revoke the proof"
    );
    assert!(!runner
        .bus
        .idle_memory_range_is_journal_safe(source, 0x07FF_FFFF, 4));
    assert!(!runner
        .bus
        .idle_memory_range_is_journal_safe(source, destination, 4097));
    assert!(!runner
        .bus
        .idle_memory_range_is_journal_safe(source, destination, u32::MAX));
    assert!(
        runner
            .bus
            .idle_memory_range_is_journal_safe(source, source + 1, 4),
        "overlap in ordinary RAM is supported"
    );
    runner.m68k.cpu.write_reg(Register::A0, source);
    runner.m68k.cpu.write_reg(Register::A1, destination);
    runner.m68k.cpu.write_reg(Register::D0, 4);
    assert!(!runner.idle_query_has_unsafe_dispatch(0xA02E));
    runner
        .dispatcher
        .install_trap_address(&mut runner.bus, 0xA02E, 0x0030_0000)
        .unwrap();
    assert!(runner.idle_query_has_unsafe_dispatch(0xA02E));
    assert!(runner.idle_query_has_unsafe_dispatch(0xA22E));

    // With a quiet presentation, ordinary RAM copies can park. A pending
    // superseded write is host-only state, so it must revoke that sleep.
    let mut presented = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    presented
        .bus
        .enable_outline_presentation((0x0070_0000, 16, 16, 16, 8), [[0; 3]; 256], 2);
    assert!(presented
        .bus
        .idle_memory_range_is_journal_safe(source, destination, 4));
    for (i, word) in words.into_iter().enumerate() {
        presented.bus.write_word(code + i as u32 * 2, word);
    }
    presented.bus.write_long(source, 0x1234_5678);
    presented.bus.write_long(destination, 0x1234_5678);
    presented.m68k.cpu.write_reg(Register::PC, code);
    presented.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    presented.bus.write_long(0x016A, 100);
    presented.set_guest_tick_for_test(100);
    presented.set_instructions_per_tick(100_000);
    presented.dispatcher.set_sent_open_app_event_for_test(true);
    let (_, running) = presented.run_steps_internal(
        20_000,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(running);
    assert!(
        presented.idle_cycle_sleep.is_some(),
        "unobserved presentation copy should park"
    );
    presented
        .bus
        .set_idle_test_superseded_store(Some(destination));
    assert!(
        !presented.try_resume_proven_idle_cycle(Some(102)),
        "pending presentation store must revoke the proof"
    );
    assert!(!presented
        .bus
        .idle_memory_range_is_journal_safe(source, destination, 4));
    presented.bus.set_idle_test_superseded_store(None);
    presented
        .bus
        .enable_outline_presentation((source, 16, 16, 16, 8), [[0; 3]; 256], 2);
    assert!(!presented
        .bus
        .idle_memory_range_is_journal_safe(source, destination, 4));

    let mut foreign = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    assert!(foreign
        .bus
        .idle_memory_range_is_journal_safe(source, destination, 4));
    let memory = PpcSectionMem::new();
    foreign.bus.attach_guest_address_space(memory.shared_view());
    assert!(
        !foreign
            .bus
            .idle_memory_range_is_journal_safe(source, destination, 4),
        "cross-ISA writes can bypass the classic bus journal"
    );
}

#[test]
fn resident_getresource_cycle_rechecks_shared_state_and_guest_pointer() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let ptr = 0x0020_0000u32;
    let handle = 0x0020_0100u32;
    let kind = *b"STR#";
    let id = 150;
    runner.dispatcher.register_empty_resource_file(5);
    runner
        .dispatcher
        .set_current_resource_refnum(&mut runner.bus, 5);
    runner
        .dispatcher
        .insert_resource_pointer_for_test(5, (kind, id), ptr);
    runner
        .dispatcher
        .insert_loaded_resource_handle_for_test(handle, (ptr, kind, id));
    runner
        .dispatcher
        .insert_resource_handle_file_for_test(handle, 5);
    runner
        .dispatcher
        .remember_resource_handle_index(handle, 5, kind, id);
    runner.dispatcher.with_resource_manager_mut(|manager| {
        manager.resident_resources.insert((5, kind, id));
    });
    runner.dispatcher.track_handle_ptr(ptr, handle);
    runner.dispatcher.set_handle_state_bits(handle, 0x20);
    runner.bus.write_long(handle, ptr);
    let proof = runner
        .idle_resident_resource(kind, id)
        .expect("resident fixed point");
    runner.dispatcher.register_empty_resource_file(9);
    runner
        .dispatcher
        .set_current_resource_refnum(&mut runner.bus, 9);
    runner
        .dispatcher
        .insert_resource_backing_data_for_test((9, kind, id), vec![1]);
    assert!(
        runner.idle_resident_resource(kind, id).is_none(),
        "a higher-priority file may need a reload"
    );
    runner.dispatcher.with_resource_manager_mut(|manager| {
        manager.resource_backing_data.remove(&(9, kind, id));
    });
    assert_eq!(runner.idle_resident_resource(kind, id), Some(proof.clone()));
    runner
        .dispatcher
        .set_current_resource_refnum(&mut runner.bus, 5);
    assert!(runner.idle_memory_guard(u32::MAX - 4, 10).is_none());
    runner.dispatcher.set_handle_state_bits(handle, 0);
    assert!(runner.idle_resident_resource(kind, id).is_none());
    runner.dispatcher.set_handle_state_bits(handle, 0x20);
    runner.dispatcher.untrack_handle_ptr(ptr);
    assert!(runner.idle_resident_resource(kind, id).is_none());
    runner.dispatcher.track_handle_ptr(ptr, handle);
    runner.dispatcher.with_resource_manager_mut(|manager| {
        manager.resident_resources.remove(&(5, kind, id));
    });
    assert!(runner.idle_resident_resource(kind, id).is_none());
    runner.dispatcher.with_resource_manager_mut(|manager| {
        manager.resident_resources.insert((5, kind, id));
    });
    runner.bus.write_long(handle, 0);
    assert!(runner.idle_resident_resource(kind, id).is_none());
    runner.bus.write_long(handle, ptr);
    assert_eq!(runner.idle_resident_resource(kind, id), Some(proof.clone()));

    // TickCount; GetResource('STR#', 150); discard result; repeat.
    let words = [
        0x594F, 0xA975, 0x588F, 0x598F, 0x2F3C, 0x5354, 0x5223, 0x3F3C, 150, 0xA9A0, 0x588F,
        0x6000, 0xFFE8,
    ];
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + i as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(100_000);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    let (_, running) = runner.run_steps_internal(
        20_000,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(running);
    assert!(
        runner.idle_cycle_sleep.is_some(),
        "stable resource cycle should park"
    );
    runner.dispatcher.untrack_handle_ptr(ptr);
    assert!(
        !runner.try_resume_proven_idle_cycle(Some(102)),
        "host handle changes must revoke the proof"
    );
    runner.dispatcher.track_handle_ptr(ptr, handle);
    assert_eq!(runner.idle_resident_resource(kind, id), Some(proof));
    runner
        .dispatcher
        .install_trap_address(&mut runner.bus, 0xA9A0, 0x0030_0000)
        .unwrap();
    assert!(runner.idle_query_has_unsafe_dispatch(0xA9A0));
    assert!(runner.idle_query_has_unsafe_dispatch(0xADA0));
}

#[test]
fn stable_menu_mutations_park_and_recheck_host_mirror() {
    use crate::trap::menu::{IdleMenuMutation, Menu, MenuItem};
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let text = 0x0021_0000u32;
    let handle = runner.bus.alloc(4);
    let pointer = runner.bus.alloc(128);
    let mut record = crate::menu_manager::new_standard_menu_record(100, 0, b"Edit");
    record.pop();
    record.extend_from_slice(&[4, b'U', b'n', b'd', b'o', 0, 0, 0, 0, 0]);
    record[10..14].copy_from_slice(&0xFFFF_FFFDu32.to_be_bytes());
    runner.bus.write_long(handle, pointer);
    runner.bus.write_bytes(pointer, &record);
    runner.bus.write_bytes(text, &[4, b'U', b'n', b'd', b'o']);
    runner.dispatcher.menus.push(Menu {
        id: 100,
        title: "Edit".into(),
        items: vec![MenuItem {
            text: "Undo".into(),
            icon: 0,
            key_equiv: 0,
            mark: 0,
            style: 0,
            enabled: false,
        }],
        enabled: true,
        handle,
        in_menu_bar: true,
        hierarchical: false,
        visible_in_menu_bar: true,
    });
    let disabled = IdleMenuMutation::Disable(1);
    let set_text = IdleMenuMutation::SetText(1, b"Undo".to_vec());
    assert!(runner
        .dispatcher
        .idle_menu_proof(&runner.bus, handle, disabled.clone())
        .is_some());
    assert!(runner
        .dispatcher
        .idle_menu_proof(&runner.bus, handle, set_text.clone())
        .is_some());
    assert!(runner
        .dispatcher
        .idle_menu_proof(
            &runner.bus,
            handle,
            IdleMenuMutation::SetText(1, b"Redo".to_vec())
        )
        .is_none());
    runner.dispatcher.menus[0].items[0].text = "Stale".into();
    assert!(runner
        .dispatcher
        .idle_menu_proof(&runner.bus, handle, disabled.clone())
        .is_none());
    runner.dispatcher.menus[0].items[0].text = "Undo".into();
    runner.bus.write_long(pointer + 10, 0xFFFF_FFFF);
    assert!(runner
        .dispatcher
        .idle_menu_proof(&runner.bus, handle, disabled.clone())
        .is_none());
    runner.bus.write_long(pointer + 10, 0xFFFF_FFFD);

    // TickCount; DisableItem(menu, 1); SetItem(menu, 1, "Undo"); repeat.
    let mut words = vec![
        0x594F,
        0xA975,
        0x588F,
        0x2F3C,
        (handle >> 16) as u16,
        handle as u16,
        0x3F3C,
        1,
        0xA93A,
        0x2F3C,
        (handle >> 16) as u16,
        handle as u16,
        0x3F3C,
        1,
        0x4879,
        (text >> 16) as u16,
        text as u16,
        0xA947,
        0x6000,
    ];
    words.push((-(words.len() as i32 * 2) as i16) as u16);
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + i as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(100_000);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    let (_, running) = runner.run_steps_internal(
        20_000,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(running);
    assert!(
        runner.idle_cycle_sleep.is_some(),
        "stable menu loop should park"
    );
    runner.dispatcher.menus[0].items[0].enabled = true;
    assert!(
        !runner.try_resume_proven_idle_cycle(Some(102)),
        "host menu changes must revoke the proof"
    );
    runner
        .dispatcher
        .install_trap_address(&mut runner.bus, 0xA93A, 0x0030_0000)
        .unwrap();
    assert!(runner.idle_query_has_unsafe_dispatch(0xA93A));
    assert!(runner.idle_query_has_unsafe_dispatch(0xAD3A));
    runner
        .dispatcher
        .install_trap_address(&mut runner.bus, 0xA947, 0x0030_0100)
        .unwrap();
    assert!(runner.idle_query_has_unsafe_dispatch(0xA947));
    assert!(runner.idle_query_has_unsafe_dispatch(0xAD47));
}

#[test]
fn deferred_idle_probe_guards_slice_exit_state_and_pending_events() {
    fn arm() -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let code = 0x0002_0000u32;
        runner.bus.write_word(code, 0x4E71); // NOP
        runner.bus.write_word(code + 2, 0x4E71);
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        assert!(!runner.try_exact_idle_cycle_fastfwd(code, 101, Some(100)));
        assert!(!runner.try_exact_idle_cycle_fastfwd(code, 101, Some(100)));
        assert!(runner.idle_cycle_probe.is_some());
        runner
    }
    let mut runner = arm();
    // Model a guest SetPort before the slice ends: its intermediate state may
    // differ from the anchor, but the frontend must leave it untouched.
    runner
        .dispatcher
        .current_port
        .with_mut(|port| *port = 0x0020_0000);
    let slice_host = IdleCycleHostSnapshot::capture(&runner.dispatcher);
    runner.idle_cycle_probe.as_mut().unwrap().slice_host = Some(slice_host);
    let (_, running) =
        runner.run_steps_internal(1, Some(100), 0, true, false, FrameFinalization::Deferred);
    assert!(running);
    assert!(
        runner.idle_cycle_probe.is_some(),
        "unchanged intermediate state must survive a deferred boundary"
    );
    runner
        .dispatcher
        .current_port
        .with_mut(|port| *port = 0x0020_0100);
    runner.run_steps_internal(1, Some(100), 0, true, false, FrameFinalization::Deferred);
    assert!(
        runner.idle_cycle_probe.is_none(),
        "frontend host changes must cancel the proof"
    );

    let queued = crate::event_queue::QueuedEvent {
        what: 2, message: 0, when: 99, where_v: 10, where_h: 20, modifiers: 0,
    };
    let mut unchanged = arm();
    unchanged.dispatcher.event_queue.push_back(queued);
    unchanged.idle_cycle_probe.as_mut().unwrap().slice_host =
        Some(IdleCycleHostSnapshot::capture(&unchanged.dispatcher));
    unchanged.run_steps_internal(1, Some(100), 0, true, false, FrameFinalization::Deferred);
    assert!(unchanged.idle_cycle_probe.is_some(), "an unchanged queue must not revoke the in-progress proof");

    let mut replaced = arm();
    replaced.dispatcher.event_queue.push_back(queued);
    replaced.idle_cycle_probe.as_mut().unwrap().slice_host =
        Some(IdleCycleHostSnapshot::capture(&replaced.dispatcher));
    replaced.dispatcher.event_queue.clear();
    replaced.dispatcher.event_queue.push_back(crate::event_queue::QueuedEvent { when: 100, ..queued });
    replaced.run_steps_internal(1, Some(100), 0, true, false, FrameFinalization::Deferred);
    assert!(replaced.idle_cycle_probe.is_none(), "a same-length queue with changed contents must revoke the proof");

    let mut pending = arm();
    let slice_host = IdleCycleHostSnapshot::capture(&pending.dispatcher);
    pending.idle_cycle_probe.as_mut().unwrap().slice_host = Some(slice_host);
    pending
        .dispatcher
        .event_queue
        .push_back(crate::event_queue::QueuedEvent {
            what: 1,
            message: 0,
            when: 0,
            where_v: 10,
            where_h: 20,
            modifiers: 0,
        });
    pending.run_steps_internal(1, Some(100), 0, true, false, FrameFinalization::Deferred);
    assert!(
        pending.idle_cycle_probe.is_none(),
        "a newly pending event must cancel the proof"
    );

    let launch = arm();
    launch
        .dispatcher
        .apple_event_launch_state
        .reset_for_launch(true);
    assert!(!launch
        .dispatcher
        .apple_event_launch_state
        .is_open_application_event_sent());
    assert!(launch.idle_slice_has_nonqueue_pending_events());
    assert!(
        !launch
            .dispatcher
            .apple_event_launch_state
            .is_open_application_event_sent(),
        "the guard must not claim the launch event"
    );
    assert!(
        launch.dispatcher.event_queue.is_empty(),
        "the guard must not enqueue events"
    );

    let mut stale = arm();
    stale
        .dispatcher
        .flushed_update_events
        .push_back(crate::event_queue::QueuedEvent {
            what: 6,
            message: 0x0030_0000,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        });
    assert!(!stale.idle_slice_has_nonqueue_pending_events());
    assert_eq!(
        stale.dispatcher.flushed_update_events.len(),
        1,
        "the guard must not prune stale update markers"
    );
}

#[test]
fn real_setport_cycle_can_close_across_single_instruction_slices() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let original = 0x0020_0000u32;
    let temporary = 0x0020_0100u32;
    runner
        .dispatcher
        .current_port
        .with_mut(|port| *port = original);
    // TickCount; SetPort(temporary); SetPort(original); repeat.
    let mut words = vec![
        0x594F,
        0xA975,
        0x588F,
        0x4879,
        (temporary >> 16) as u16,
        temporary as u16,
        0xA873,
        0x4879,
        (original >> 16) as u16,
        original as u16,
        0xA873,
        0x6000,
    ];
    words.push((-(words.len() as i32 * 2) as i16) as u16);
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + i as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(100_000);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    let mut saw_temporary_probe = false;
    for _ in 0..4_000 {
        let (_, running) = runner.run_gui_cpu_slice_until_host_work(1, 100);
        assert!(running);
        saw_temporary_probe |=
            runner.idle_cycle_probe.is_some() && *runner.dispatcher.current_port == temporary;
        if runner.idle_cycle_sleep.is_some() {
            break;
        }
    }
    assert!(
        saw_temporary_probe,
        "the real SetPort must cross a deferred boundary"
    );
    assert!(
        runner.idle_cycle_sleep.is_some(),
        "restored port cycle should close and park"
    );
    assert_eq!(*runner.dispatcher.current_port, original);
}

#[test]
fn spin_fastfwd_template_h_saved_tick_plus_constant_frame_limiter() {
    // Continuum 1.03's frame limiter:
    //   CLR.L -(A7); _TickCount; MOVE.L (A7)+,D0
    //   MOVE.L (-$2144,A5),D1; ADDQ.L #3,D1; CMP.L D1,D0; BLT.S back
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    let a5 = 0x0004_0000u32;
    for (offset, word) in [
        0x42A7, 0xA975, 0x201F, 0x222D, 0xDEBC, 0x5681, 0xB081, 0x6DF0, 0x4E71,
    ]
    .into_iter()
    .enumerate()
    {
        runner.bus.write_word(base + offset as u32 * 2, word);
    }
    let saved = a5.wrapping_add(0xDEBC_u16 as i16 as i32 as u32);
    runner.bus.write_long(saved, 100);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A5, a5);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);
    runner.bus.write_long(sp - 4, 100);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);

    assert!(!hit_cap);
    assert_eq!(runner.guest_tick(), 103);
    assert_eq!(runner.bus.read_long(sp - 4), 103);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 4);
    assert_eq!(count, 0, "post-trap body remains for exact CPU execution");

    for _ in 0..5 {
        assert!(matches!(
            runner.m68k.cpu.step(&mut runner.bus),
            crate::cpu::StepResult::Ok
        ));
    }
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 103);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 16);
}

#[test]
fn spin_fastfwd_template_h_ignores_an_expired_deadline() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    let a5 = 0x0004_0000u32;
    for (offset, word) in [
        0x42A7, 0xA975, 0x201F, 0x222D, 0xDEBC, 0x5681, 0xB081, 0x6DF0, 0x4E71,
    ]
    .into_iter()
    .enumerate()
    {
        runner.bus.write_word(base + offset as u32 * 2, word);
    }
    runner
        .bus
        .write_long(a5.wrapping_add(0xDEBC_u16 as i16 as i32 as u32), 90);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::A5, a5);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.bus.write_long(sp - 4, 100);

    let mut count = 0usize;
    assert!(!runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count));
    assert_eq!(runner.guest_tick(), 100);
    assert_eq!(runner.bus.read_long(sp - 4), 100);
}

fn subq_signed_deadline_wait(word: u16, tick: u32, deadline: u32) -> FixtureRunner {
    // Missions of the Reliant 2.2's delay routine:
    //   SUBQ.W #4,A7; _TickCount; CMP.L (A7)+,D7; BGT.S back-to-SUBQ
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    for (offset, w) in [0x594F, 0xA975, 0xBE9F, word, 0x4E71]
        .into_iter()
        .enumerate()
    {
        runner.bus.write_word(base + offset as u32 * 2, w);
    }
    runner.bus.write_long(0x016A, tick);
    runner.set_guest_tick_for_test(tick);
    runner.m68k.cpu.write_reg(Register::D7, deadline);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);
    runner.bus.write_long(sp - 4, tick);
    runner
}

#[test]
fn spin_fastfwd_template_d_subq_bgt_waits_until_the_deadline() {
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    let mut runner = subq_signed_deadline_wait(0x6EF8, 100, 160);
    let mut count = 0usize;

    assert!(!runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count));
    assert_eq!(runner.guest_tick(), 160);
    assert_eq!(runner.bus.read_long(sp - 4), 160);

    for _ in 0..2 {
        assert!(matches!(
            runner.m68k.cpu.step(&mut runner.bus),
            crate::cpu::StepResult::Ok
        ));
    }
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 8);
}

#[test]
fn spin_fastfwd_template_d_subq_bge_exits_after_the_deadline() {
    let base = 0x0001_0000u32;
    let mut runner = subq_signed_deadline_wait(0x6CF8, 100, 160);
    let mut count = 0usize;

    assert!(!runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count));
    assert_eq!(runner.guest_tick(), 161);
}

#[test]
fn spin_fastfwd_template_d_signed_ignores_an_expired_deadline() {
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    let mut runner = subq_signed_deadline_wait(0x6EF8, 100, 90);
    let mut count = 0usize;

    assert!(!runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count));
    assert_eq!(runner.guest_tick(), 100);
    assert_eq!(runner.bus.read_long(sp - 4), 100);
}

#[test]
fn deferred_eventavail_loop_ignores_unchanged_masked_queue_entry() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let event = 0x0010_0100u32;
    // EventAvail(mask = mouseDown | keyDown) followed by a branch on false.
    let words = [0x4227, 0x3f3c, 0x000a, 0x4879, (event >> 16) as u16,
        event as u16, 0xa971, 0x4a1f, 0x67ee];
    for (index, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + index as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.set_guest_tick_for_test(100);
    runner.bus.write_long(0x016a, 100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    runner.dispatcher.event_queue.push_back(crate::event_queue::QueuedEvent {
        what: 2, message: 0, when: 99, where_v: 0, where_h: 0, modifiers: 0,
    });
    for _ in 0..100 {
        let (_, running) = runner.run_gui_cpu_slice_until_host_work(64, 100);
        assert!(running);
        if runner.idle_cycle_sleep.is_some() { break; }
    }
    assert!(runner.idle_cycle_sleep.is_some(), "unchanged mask-excluded event must not prevent an exact proof");
    assert_eq!(runner.dispatcher.event_queue.len(), 1, "EventAvail must not consume the excluded event");
    runner.push_mouse_down(20, 30);
    for _ in 0..30 {
        let (_, running) = runner.run_gui_cpu_slice_until_host_work(64, 100);
        assert!(running);
        if runner.bus.read_word(event) == 1 { break; }
    }
    assert_eq!(runner.bus.read_word(event), 1, "new matching input must reach the guest");
    assert!(runner.idle_cycle_sleep.is_none());
}

fn query_poll_loop(get_trap_address: u16) -> FixtureRunner {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let requested = if get_trap_address == 0xA346 { 0x0030 } else { 0xA975 };
    // A real guest loop: TickCount, trap lookup, null OSEventAvail,
    // SysEnvirons and SystemTask. All query outputs reach ordinary RAM.
    let mut words = vec![
        0x594F, 0xA975, 0x588F,
        0x303C, requested, get_trap_address,
        0x23C8, 0x0021, 0x0200, // MOVE.L A0,$00210200
        0x70FF, 0x207C, 0x0021, 0x0100, 0xA030,
        0x7001, 0x207C, 0x0021, 0x0000, 0xA090,
        0xA9B4,
    ];
    let back = (-(words.len() as i32 * 2 + 2)) as u16;
    words.extend([0x6000, back]);
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + i as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.m68k.cpu.write_reg(Register::A5, 0x0024_0000);
    runner.set_guest_tick_for_test(100);
    runner.bus.write_long(0x016A, 100);
    runner.set_instructions_per_tick(100_000);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    runner
}

#[test]
fn query_poll_cycles_park_and_wake_for_table_edits_and_events() {
    for lookup in [0xA146, 0xA346, 0xA746] {
        let mut runner = query_poll_loop(lookup);
        let (_, running) = runner.run_steps_internal(
            20_000, Some(100), 0, true, false, FrameFinalization::Deferred,
        );
        assert!(running);
        assert!(runner.idle_cycle_sleep.is_some(), "lookup {lookup:04x} must allow a proven idle cycle");
        assert_eq!(runner.guest_tick(), 100, "the frontend cap must hold");
        assert_eq!(runner.bus.read_word(0x0021_0000), 2);
        assert_eq!(runner.bus.read_word(0x0021_0100), 0);
        assert_eq!(runner.bus.read_long(0x0021_0106), 100);
        let key = if lookup == 0xA346 { 0xA030 } else { 0xA975 };
        assert_eq!(runner.bus.read_long(0x0021_0200), runner.dispatcher.trap_table_address(&runner.bus, key).unwrap());

        runner.dispatcher.install_trap_address(&mut runner.bus, key, 0x0030_0000).unwrap();
        assert!(!runner.try_resume_proven_idle_cycle(Some(101)), "a changed queried table entry must revoke the proof");

        let mut event = query_poll_loop(lookup);
        event.run_steps_internal(20_000, Some(100), 0, true, false, FrameFinalization::Deferred);
        event.dispatcher.event_queue.push_back(crate::event_queue::QueuedEvent {
            what: 1, message: 0, when: 100, where_v: 10, where_h: 20, modifiers: 0,
        });
        assert!(!event.try_resume_proven_idle_cycle(Some(101)), "new input must wake a parked query cycle");
        event.run_steps_internal(20_000, Some(100), 0, true, false, FrameFinalization::Deferred);
        assert!(event.idle_cycle_sleep.is_none(), "a non-null OS event must not be classified as idle");
        assert_eq!(event.bus.read_word(0x0021_0100), 1);
    }
}

#[test]
fn query_poll_cycles_reject_patched_queries_and_unsafe_output_buffers() {
    let mut runner = query_poll_loop(0xA746);
    runner.m68k.cpu.write_reg(Register::A0, 0x0021_0000);
    for opcode in [0xA146, 0xA346, 0xA746, 0xA030, 0xA090] {
        assert!(!runner.idle_query_has_unsafe_dispatch(opcode));
    }
    for key in [0xA046, 0xA030, 0xA090] {
        runner.dispatcher.install_trap_address(&mut runner.bus, key, 0x0030_0000).unwrap();
    }
    for opcode in [0xA146, 0xA346, 0xA746, 0xA030, 0xA090] {
        assert!(runner.idle_query_has_unsafe_dispatch(opcode), "patched query {opcode:04x} must cancel");
    }
    let mut clean = query_poll_loop(0xA746);
    clean.m68k.cpu.write_reg(Register::A0, 0x07FF_FFFF);
    assert!(clean.idle_query_has_unsafe_dispatch(0xA030));
    assert!(clean.idle_query_has_unsafe_dispatch(0xA090));
}

fn main_device_poll_loop() -> FixtureRunner {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let event = 0x0021_0100u32;
    let mut words = vec![
        0x42A7, 0xA975, 0x588F, // TickCount
        0x42A7, 0xAA2A, 0x23DF, 0x0021, 0x0200, // GetMainDevice; save result
        0x4267, 0xA938, // already-clear HiliteMenu(0)
        0x4267, 0x3F3C, 0xFFFF, 0x4879,
        (event >> 16) as u16, event as u16, 0xA970, 0x548F,
        0xA9B4,
    ];
    let back = (-(words.len() as i32 * 2 + 2)) as u16;
    words.extend([0x6000, back]);
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + i as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.set_guest_tick_for_test(100);
    runner.bus.write_long(0x016A, 100);
    runner.set_instructions_per_tick(100_000);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    runner
}

#[test]
fn exact_idle_cycle_admits_same_tick_noop_moviestask_and_rejects_work() {
    use crate::trap::dispatch::MovieState;
    use crate::trap::movie_media::{MediaSample, VideoTrack};

    // Poll loop calling _TickCount and MoviesTask(0, 0) while TickCount < D7:
    //   loop: SUBQ.W #4,A7; _TickCount; MOVE.L (A7)+,D1
    //         CLR.L -(A7); CLR.L -(A7); MOVE.W #5,D0; _MovieToolbox ($AAAA)
    //         CMP.L D7,D1; BCS.S loop
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    for (offset, word) in [
        0x594F, 0xA975, 0x221F, 0x42A7, 0x42A7, 0x303C, 0x0005, 0xAAAA, 0xB287, 0x65EC, 0x4E71,
    ]
    .into_iter()
    .enumerate()
    {
        runner.bus.write_word(base + offset as u32 * 2, word);
    }
    let movie = 0x0020_0000u32;
    let mut state = MovieState::new(0, 128, 0, (0, 0, 16, 16), 600, 600);
    state.active = true;
    state.rate = 0x0001_0000;
    state.current_time = 10;
    state.last_service_tick = Some(99);
    runner.dispatcher.movie_states.insert(movie, state);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(100_000);
    runner.m68k.cpu.write_reg(Register::D7, 102);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.m68k.cpu.write_reg(Register::PC, base);

    // Before tick 100 is serviced, MoviesTask has work to do and must not be
    // treated as a no-op.
    assert!(!runner.dispatcher.movies_task_is_noop(&runner.bus, 0));

    // Running up to tick_cap=101 services tick 100 on the first pass (advancing
    // current_time 10 -> 20), then proves the same-tick no-op cycle and jumps
    // straight to tick 101 in a handful of instructions rather than burning the
    // 100,000-instruction tick budget.
    let (steps, running) = runner.run_steps_internal(
        100_000,
        Some(101),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(running);
    assert_eq!(runner.guest_tick(), 101);
    assert!(
        steps < 100,
        "expected same-tick MoviesTask loop to prove and fast-forward; ran {steps} steps"
    );
    assert_eq!(
        runner.dispatcher.movie_states[&movie].current_time, 20,
        "first pass on tick 100 must advance the movie clock"
    );

    // Verify all rejection cases on movies_task_is_noop / unsafe_dispatch:
    runner.bus.write_long(0x016A, 101);
    runner.dispatcher.movie_states.get_mut(&movie).unwrap().last_service_tick = Some(101);
    assert!(runner.dispatcher.movies_task_is_noop(&runner.bus, 0));
    assert!(runner.dispatcher.movies_task_is_noop(&runner.bus, movie));

    // 1. Mismatched movie_error (invalid handle while movie_error == 0).
    assert!(!runner.dispatcher.movies_task_is_noop(&runner.bus, 0x0020_9999));

    // 2. Unrendered video sample due at current_time must not be treated as no-op.
    let s = runner.dispatcher.movie_states.get_mut(&movie).unwrap();
    s.media = Some(VideoTrack {
        width: 16,
        height: 16,
        depth: 16,
        time_scale: 600,
        codec: *b"cvid",
        clut: None,
        edits: Vec::new(),
        samples: vec![MediaSample {
            offset: 0,
            size: 4,
            start_time: 0,
            duration: 600,
            sync: true,
        }],
    });
    s.rendered_sample = None;
    assert!(!runner.dispatcher.movies_task_is_noop(&runner.bus, 0));
    runner.dispatcher.movie_states.get_mut(&movie).unwrap().rendered_sample = Some(0);
    assert!(runner.dispatcher.movies_task_is_noop(&runner.bus, 0));

    // 3. Non-MoviesTask selector ($0001 EnterMovies) and patched $AAAA trap
    // must be rejected as unsafe dispatch.
    runner.bus.write_long(sp.wrapping_add(4), 0);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.m68k.cpu.write_reg(Register::D0, 0x0001);
    assert!(runner.idle_query_has_unsafe_dispatch(0xAAAA));
    runner.m68k.cpu.write_reg(Register::D0, 0x0005);
    assert!(!runner.idle_query_has_unsafe_dispatch(0xAAAA));
    runner
        .dispatcher
        .install_trap_address(&mut runner.bus, 0xAAAA, 0x0030_0000)
        .unwrap();
    assert!(runner.idle_query_has_unsafe_dispatch(0xAAAA));
}

#[test]
fn main_device_poll_parks_and_wakes_for_input_and_device_changes() {
    for change in 0..4 {
        let mut runner = main_device_poll_loop();
        assert_eq!(runner.dispatcher.main_gdevice_handle, 0);
        runner.run_steps_internal(20_000, Some(100), 0, true, false, FrameFinalization::Deferred);
        let handle = runner.dispatcher.main_gdevice_handle;
        assert_ne!(handle, 0, "cold getter must allocate the real device");
        assert_eq!(runner.bus.read_long(0x0021_0200), handle);
        assert!(runner.idle_cycle_sleep.is_some(), "stable getter loop should park");
        assert_eq!(runner.guest_tick(), 100);
        if change != 0 {
            match change {
                1 => runner.dispatcher.main_gdevice_handle = handle + 4,
                2 => runner.dispatcher.screen_mode.2 += 1,
                _ => runner.dispatcher.install_trap_address(&mut runner.bus, 0xAA2A, 0x0030_0000).unwrap(),
            }
            assert!(!runner.try_resume_proven_idle_cycle(Some(101)), "change {change} must wake the getter");
        } else {
            runner.push_mouse_down(20, 30);
            for _ in 0..32 {
                runner.run_steps_internal(8, Some(100), 0, true, false, FrameFinalization::Deferred);
                if runner.bus.read_word(0x0021_0100) == 1 { break; }
            }
            assert_eq!(runner.bus.read_word(0x0021_0100), 1);
            assert!(runner.idle_cycle_sleep.is_none());
        }
    }
}

#[test]
fn main_device_poll_rejects_patched_dispatch_and_unsafe_result_slots() {
    let mut runner = main_device_poll_loop();
    assert!(!runner.idle_query_has_unsafe_dispatch(0xAA2A));
    runner.dispatcher.install_trap_address(&mut runner.bus, 0xAA2A, 0x0030_0000).unwrap();
    assert!(runner.idle_query_has_unsafe_dispatch(0xAA2A));
    let mut clean = main_device_poll_loop();
    clean.m68k.cpu.write_reg(Register::A7, 0x07FF_FFFF);
    assert!(clean.idle_query_has_unsafe_dispatch(0xAA2A));
}

/// Monkey Shines plays a synchronous click sound between FindControl and
/// TrackControl and passes the mouse-down event's global `where` as startPt.
/// A short click is released before TrackControl starts; the custom CDEF must
/// still be asked about the local point under the resting mouse, so New Game
/// opens on screens where the game window is not at the global origin.
#[test]
fn exact_idle_cycle_parks_across_pure_quickdraw_point_ops() {
    // A poll loop calling SetPt/AddPt/SubPt/EqualPt ($A87E..=$A881) around
    // TickCount leaves CPU and RAM identical across passes and must park.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.virtual_idle_enabled = false;
    let code = 0x0002_0000u32;
    let pt_addr = 0x0003_0000u32;
    let mut words: Vec<u16> = vec![
        0x42A7, // CLR.L -(A7)
        0xA975, // _TickCount
        0x588F, // ADDQ.L #4, A7
        // SetPt(&pt, 10, 20): push pt_ptr (4), h (2), v (2)
        0x4879,
        (pt_addr >> 16) as u16,
        pt_addr as u16,
        0x3F3C,
        10,
        0x3F3C,
        20,
        0xA880, // _SetPt
        // AddPt((5, 7), &pt): push srcPt (v, h) = (5, 7), dst_ptr
        0x2F3C,
        5,
        7,
        0x4879,
        (pt_addr >> 16) as u16,
        pt_addr as u16,
        0xA87E, // _AddPt
        // SubPt((5, 7), &pt): restore pt back to (20, 10)
        0x2F3C,
        5,
        7,
        0x4879,
        (pt_addr >> 16) as u16,
        pt_addr as u16,
        0xA87F, // _SubPt
        // EqualPt(pt, (20, 10)): push result slot (2), pt1 (4), pt2 (4)
        0x4267, // CLR.W -(A7)
        0x2F39,
        (pt_addr >> 16) as u16,
        pt_addr as u16,
        0x2F3C,
        20,
        10,
        0xA881, // _EqualPt
        0x548F, // ADDQ.L #2, A7 (discard Boolean)
        0x6000, // BRA.W loop_top
    ];
    words.push((-(words.len() as i32 * 2) as i16) as u16);
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + i as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(100_000);
    runner.dispatcher.set_sent_open_app_event_for_test(true);

    for _ in 0..200 {
        let (_, running) = runner.run_gui_cpu_slice_until_host_work(2_000, 100);
        assert!(running);
        if runner.idle_cycle_sleep.is_some() {
            break;
        }
    }
    assert!(
        runner.idle_cycle_sleep.is_some(),
        "poll loop with SetPt/AddPt/SubPt/EqualPt must prove and park"
    );
    assert_eq!(runner.bus.read_word(pt_addr), 20);
    assert_eq!(runner.bus.read_word(pt_addr + 2), 10);
}

#[test]
fn virtual_idle_excludes_point_ops_during_ui_tracking() {
    for opcode in 0xA87E..=0xA881 {
        assert!(virtual_idle_trap_is_journal_complete(opcode, false, false, false, 0, false));
        assert!(!virtual_idle_trap_is_journal_complete(opcode, false, false, false, 0, true));
    }
}

#[test]
fn track_control_custom_cdef_released_global_start_point_hits_local_part() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    let port = runner.bus.alloc(200);
    let handle = runner.bus.alloc(4);
    let pointer = runner.bus.alloc(36);
    let cdef_handle = runner.bus.alloc(4);
    let cdef = runner.bus.alloc(96);
    let tested_point = runner.bus.alloc(4);
    let calls = runner.bus.alloc(2);
    runner.bus.write_word(base, 0xA968);
    runner.bus.write_word(base + 2, 0x60FE);
    // testCntl: part 42 when the local point lies in (10,10)-(50,80), else 0.
    let code: [u16; 32] = [
        0x4E56, 0x0000, // LINK A6,#0
        0x7000, // MOVEQ #0,D0
        0x0C6E, 0x0001, 0x000C, // CMPI.W #1,12(A6)
        0x6632, // BNE.S done
        0x23EE, 0x0008, 0, 0, // MOVE.L 8(A6),tested_point (patched below)
        0x322E, 0x0008, // MOVE.W 8(A6),D1 (v)
        0x0C41, 0x000A, // CMPI.W #10,D1
        0x6D20, // BLT.S done
        0x0C41, 0x0032, // CMPI.W #50,D1
        0x6C1A, // BGE.S done
        0x322E, 0x000A, // MOVE.W 10(A6),D1 (h)
        0x0C41, 0x000A, // CMPI.W #10,D1
        0x6D10, // BLT.S done
        0x0C41, 0x0050, // CMPI.W #80,D1
        0x6C0A, // BGE.S done
        0x702A, // MOVEQ #42,D0
        0x4E71, 0x4E71, 0x4E71, 0x4E71, // NOPs up to done
    ];
    for (i, word) in code.iter().enumerate() {
        runner.bus.write_word(cdef + 2 * i as u32, *word);
    }
    runner.bus.write_long(cdef + 18, tested_point);
    let done = cdef + 64;
    // done: MOVE.L D0,20(A6); ADDQ.W #1,calls; UNLK A6; RTD #12
    for (i, word) in [0x2D40u16, 20, 0x5279, 0, 0, 0x4E5E, 0x4E74, 12].iter().enumerate() {
        runner.bus.write_word(done + 2 * i as u32, *word);
    }
    runner.bus.write_long(done + 6, calls);
    runner.bus.write_long(cdef_handle, cdef);
    runner.bus.write_long(handle, pointer);
    runner.bus.write_long(pointer + 4, port);
    runner.bus.write_word(port + 8, (-100i16) as u16);
    runner.bus.write_word(port + 10, (-120i16) as u16);
    for (offset, value) in [(8, 10), (10, 10), (12, 50), (14, 80)] {
        runner.bus.write_word(pointer + offset, value);
    }
    runner.bus.write_byte(pointer + 16, 255);
    runner.bus.write_long(pointer + 24, cdef_handle);
    runner
        .dispatcher
        .control_manager
        .register(handle, pointer, 160 << 4, 0);
    runner
        .dispatcher
        .input_state
        .set_mouse_button_for_test(false);
    runner
        .dispatcher
        .input_state
        .set_mouse_position_for_test((120, 140));
    runner
        .bus
        .write_byte(crate::memory::globals::addr::MB_STATE, 0x80);
    runner.bus.write_long(sp, 0);
    runner.bus.write_word(sp + 4, 120); // the event's global where
    runner.bus.write_word(sp + 6, 140);
    runner.bus.write_long(sp + 8, handle);
    runner.m68k.cpu.write_reg(Register::PC, base);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    let (_, running) = runner.run_steps(1024, None);
    assert!(running);
    assert!(!runner.dispatcher.is_control_tracking());
    assert_eq!(runner.bus.read_long(tested_point), (20 << 16) | 20);
    assert_eq!(runner.bus.read_word(sp + 12), 42, "released click must select the part");
    assert_eq!(runner.bus.read_byte(pointer + 17), 0);
    assert_eq!(runner.m68k.cpu.read_reg(Register::A7), sp + 12);
}

#[test]
fn counted_idle_loop_skips_unaligned_long_counter_adjacent_to_read_only_field() {
    // A 2-byte-aligned 32-bit counter at $00030002..$00030006 (`ADDQ.L #1`)
    // shares its low aligned word $00030004 with an adjacent read-only 16-bit
    // field at $00030006..$00030008. Reads of the adjacent field must not
    // reject skipping.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.virtual_idle_enabled = false;
    let code = 0x0002_0000u32;
    let counter_addr = 0x0003_0002u32;
    let adjacent_addr = 0x0003_0006u32;
    runner.bus.write_long(counter_addr, 0x0000_0100);
    runner.bus.write_word(adjacent_addr, 0x0028);
    let mut words: Vec<u16> = vec![
        0x42A7, // CLR.L -(A7)
        0xA975, // _TickCount
        0x588F, // ADDQ.L #4, A7
        // Read adjacent 16-bit field at counter_addr + 4 into D0 (does not touch counter)
        0x3039,
        (adjacent_addr >> 16) as u16,
        adjacent_addr as u16,
        // ADDQ.L #1, (counter_addr).L
        0x52B9,
        (counter_addr >> 16) as u16,
        counter_addr as u16,
        0x6000, // BRA.W loop_top
    ];
    words.push((-(words.len() as i32 * 2) as i16) as u16);
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + i as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(50_000);
    runner.dispatcher.set_sent_open_app_event_for_test(true);

    let mut total_steps = 0usize;
    for _ in 0..200 {
        let (steps, running) = runner.run_gui_cpu_slice_until_host_work(2_000, 100);
        assert!(running);
        total_steps += steps;
        if runner.tick_budget < 2_000 {
            break;
        }
    }
    let final_count = runner.bus.read_long(counter_addr);
    assert!(
        final_count > 0x0000_0500,
        "counted skip must advance counter well past executed passes (final={final_count:#x}, steps={total_steps})"
    );
    assert!(
        total_steps < 500,
        "counted skip must advance counter without executing thousands of steps (steps={total_steps})"
    );
    assert_eq!(runner.bus.read_word(adjacent_addr), 0x0028);
}

#[test]
fn counted_idle_loop_rejects_read_of_unaligned_long_counters_unchanged_high_word() {
    // Reading the unchanged high word of a 2-byte-aligned 32-bit counter at
    // $00030002 must be caught by the wider access watch and reject skipping.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.virtual_idle_enabled = false;
    let code = 0x0002_0000u32;
    let counter_addr = 0x0003_0002u32;
    runner.bus.write_long(counter_addr, 0x0000_0100);
    let mut words: Vec<u16> = vec![
        0x42A7, // CLR.L -(A7)
        0xA975, // _TickCount
        0x588F, // ADDQ.L #4, A7
        // Read the counter's unchanged high word at counter_addr (2 bytes below changed word)
        0x3039,
        (counter_addr >> 16) as u16,
        counter_addr as u16,
        // ADDQ.L #1, (counter_addr).L
        0x52B9,
        (counter_addr >> 16) as u16,
        counter_addr as u16,
        0x6000, // BRA.W loop_top
    ];
    words.push((-(words.len() as i32 * 2) as i16) as u16);
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + i as u32 * 2, word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.set_instructions_per_tick(50_000);
    runner.dispatcher.set_sent_open_app_event_for_test(true);

    let mut total_steps = 0usize;
    for _ in 0..40 {
        let (steps, running) = runner.run_gui_cpu_slice_until_host_work(200, 100);
        assert!(running);
        total_steps += steps;
    }
    let passes = runner.bus.read_long(counter_addr) - 0x0000_0100;
    // Each unskipped pass executes 6 instructions; if skipping had fired,
    // passes would jump to thousands.
    assert!(
        passes <= (total_steps as u32 / 5) + 2,
        "high-word read must reject counted skip (passes={passes}, steps={total_steps})"
    );
}

fn self_posted_event_poll_loop(
    event_mask: u16,
    post_trap: u16,
    post_what: u16,
) -> FixtureRunner {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let event = 0x0021_0100u32;
    // loop:
    //   CLR.W -(A7)              ; result slot
    //   MOVE.W #event_mask, -(A7)
    //   PEA event
    //   CLR.L -(A7)              ; sleep = 0
    //   CLR.L -(A7)              ; mouseRgn = NULL
    //   _WaitNextEvent ($A860)
    //   TST.W (A7)+
    //   BNE.S loop
    //   MOVEA.W #post_what, A0
    //   MOVEQ #0, D0
    //   post_trap ($A02F PostEvent or $A12F PPostEvent)
    //   BRA.S loop
    let mut words = vec![
        0x4267,
        0x3F3C,
        event_mask,
        0x4879,
        (event >> 16) as u16,
        event as u16,
        0x42A7,
        0x42A7,
        0xA860,
        0x4A5F,
    ];
    let bne_disp = (-(words.len() as i32 * 2 + 2)) as i8 as u8;
    words.push(0x6600 | u16::from(bne_disp));
    words.extend([0x307C, post_what, 0x7000, post_trap]);
    let bra_disp = (-(words.len() as i32 * 2 + 2)) as i8 as u8;
    words.push(0x6000 | u16::from(bra_disp));
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + i as u32 * 2, word);
    }
    runner
        .bus
        .write_word(crate::memory::globals::addr::SYS_EVT_MASK, 0xFFFF);
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
    runner.set_guest_tick_for_test(100);
    runner.bus.write_long(0x016A, 100);
    runner.set_instructions_per_tick(100_000);
    runner.dispatcher.set_sent_open_app_event_for_test(true);
    runner
}

#[test]
fn self_posted_app_event_wait_next_event_loop_parks_and_wakes_for_input() {
    let mut runner = self_posted_event_poll_loop(0xFFFF, 0xA02F, 12);
    runner.run_steps_internal(
        20_000,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(
        runner.idle_cycle_sleep.is_some(),
        "self-pumping WaitNextEvent(null) -> PostEvent(app1Evt) -> WaitNextEvent(app1Evt) loop should park"
    );
    assert_eq!(runner.guest_tick(), 100);
    assert!(runner.dispatcher.event_queue.is_empty());
    assert!(runner.dispatcher.os_event_queue_nodes.is_empty());

    // A real host event must immediately wake the parked sleep and be delivered.
    runner.push_mouse_down(20, 30);
    for _ in 0..32 {
        runner.run_steps_internal(
            8,
            Some(100),
            0,
            true,
            false,
            FrameFinalization::Deferred,
        );
        if runner.bus.read_word(0x0021_0100) == 1 {
            break;
        }
    }
    assert_eq!(runner.bus.read_word(0x0021_0100), 1);
    assert!(runner.idle_cycle_sleep.is_none());

    // Input tracing must preserve every observed event without parking.
    let mut traced = self_posted_event_poll_loop(0xFFFF, 0xA02F, 12);
    traced.dispatcher.input_trace_enabled = true;
    traced.run_steps_internal(
        20_000,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(
        traced.idle_cycle_sleep.is_none(),
        "input tracing must disable self-posted-event idle parking"
    );
}

#[test]
fn probe_promotion_preserves_pre_promotion_write_for_replay_and_invalidation() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let scratch = 0x0020_0000u32;
    let stack = 0x0010_0000u32;
    let initial = 0x1122_3344u32;
    runner.bus.write_long(scratch, initial);
    // TickCount; flip scratch BEFORE promotion; BitXor ($A859, virtual-only ->
    // promotes IdleCycleProbe -> PassRecorder in place); read & unflip scratch
    // AFTER promotion; branch back to TickCount.
    let mut words = vec![
        0x594F, 0xA975, 0x588F, // SUBQ.W #4,A7; _TickCount; ADDQ.L #4,A7
        0x2039, (scratch >> 16) as u16, scratch as u16, // MOVE.L (scratch).L, D0
        0x4680, // NOT.L D0
        0x23C0, (scratch >> 16) as u16, scratch as u16, // MOVE.L D0, (scratch).L
        0x594F, 0x42A7, 0x42A7, 0xA859, 0x588F, // BitXor(0, 0) + discard
        0x2039, (scratch >> 16) as u16, scratch as u16, // MOVE.L (scratch).L, D0
        0x4680, // NOT.L D0
        0x23C0, (scratch >> 16) as u16, scratch as u16, // MOVE.L D0, (scratch).L
        0x6000,
    ];
    let disp = -((words.len() as i32) * 2) as i16 as u16;
    words.push(disp);
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + (i as u32 * 2), word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, stack);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);

    // 15 instructions per loop iteration. Warm-up pass 1 (15) + promoted
    // pass 2 (15) + TickCount #3 (2) = 32 instructions to prove & enter virtual
    // idle. Running 39 steps stops at offset 7 — right AFTER the pre-promotion
    // NOT.L flipped `scratch` to `!initial` and BEFORE the post-promotion NOT.L
    // restores it. A non-promoted path would need >60 steps before recording.
    let (ran, running) = runner.run_steps_internal(
        39, Some(100), 0, true, false, FrameFinalization::Deferred,
    );
    assert!(running);
    assert_eq!(ran, 39);
    assert_eq!(
        runner.virtual_idle_entries, 1,
        "loop must prove on pass 1 via in-place promotion (ran={ran})",
    );
    assert!(runner.virtual_idle_kept.is_some());
    assert_eq!(
        runner.bus.read_long(scratch),
        !initial,
        "slice 1 must materialize mid-pass after the pre-promotion write",
    );
    // The pre-promotion write to `scratch` must have survived journal handoff
    // into `start_values` so replay guards depend on it.
    let kept = runner.virtual_idle_kept.as_ref().unwrap();
    assert!(
        kept.pass.start_values.iter().any(|&(addr, val)| addr == scratch && val == initial),
        "pre-promotion write at ${scratch:08X} must be recorded in start_values: {:?}",
        kept.pass.start_values,
    );

    // Slice 2 (12 steps, less than one full 15-step pass so it cannot re-record
    // from scratch): finishes the post-promotion restore (`!initial -> initial`)
    // and returns to TickCount. `resume_kept_idle_recording` sees `scratch`
    // changed from `!initial` to `initial`, so resuming strictly depends on
    // `(scratch, initial)` being present in `start_values` from BEFORE promotion!
    let (replayed, running) = runner.run_steps_internal(
        12, Some(100), 0, true, false, FrameFinalization::Deferred,
    );
    assert!(running);
    assert_eq!(replayed, 12);
    assert_eq!(
        runner.virtual_idle_entries, 2,
        "kept cycle must resume and replay using pre-promotion start_values",
    );
    assert!(runner.virtual_idle_kept.is_some());

    // Now test the converse: mutating `scratch` to an unexpected value between
    // slices must cause `resume_kept_idle_recording` to reject when TickCount
    // arrives (< 15 steps, so no fresh pass can complete).
    runner.bus.write_long(scratch, 0xDEAD_BEEF);
    let (_, running) = runner.run_steps_internal(
        14, Some(100), 0, true, false, FrameFinalization::Deferred,
    );
    assert!(running);
    assert_eq!(
        runner.virtual_idle_entries, 2,
        "external mutation of pre-promotion scratch word must reject kept resume",
    );
    assert!(
        runner.virtual_idle_cycle.is_none() && runner.virtual_idle_kept.is_none(),
        "external mutation of pre-promotion scratch word must invalidate replay",
    );
}

#[test]
fn trapless_spin_cleans_up_write_probe_on_trap_during_probe() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0001_0000u32;
    let sp = 0x0030_0000u32;

    // 9,000 NOPs (past the 8,192 first-probe threshold) followed by TickCount
    // ($A975) and STOP so slice 2 arms the trapless probe and immediately hits
    // an A-line trap inside the probe.
    for i in 0..10_050u32 {
        runner.bus.write_word(code + 2 * i, 0x4E71); // NOP
    }
    let trap_pc = code + 2 * 10_050;
    runner.bus.write_word(trap_pc, 0xA975); // _TickCount
    runner.bus.write_word(trap_pc + 2, 0x4E72);
    runner.bus.write_word(trap_pc + 4, 0x2000);

    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.bus.write_long(0x016A, 600);
    runner.set_guest_tick_for_test(600);
    runner.set_instructions_per_tick(100_000);

    // Slice 1: 10,000 NOPs -> arms ready_to_probe for slice 2.
    let (steps1, running1) = runner.run_gui_cpu_slice(10_000, 601);
    assert!(running1);
    assert_eq!(steps1, 10_000);
    assert!(!runner.bus.write_probe_active());

    // Slice 2: arms probe at NOP #10,000, hits _TickCount 50 instructions later.
    // _TickCount writes its 32-bit Pascal result into the caller's slot at (SP).
    let (_steps2, _running2) = runner.run_gui_cpu_slice(10_000, 601);
    assert_eq!(runner.bus.read_long(sp), 600);
    assert!(!runner.bus.write_probe_active());
    assert!(runner.trapless_spin_probe.is_none());
}

#[test]
fn trapless_spin_elides_nested_ram_poll_and_matches_vbl_exit() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let outer = 0x0001_0000u32;
    let poll_sub = 0x0001_0100u32;
    let vbl_proc = 0x0001_0200u32;
    let flag_table = 0x0010_0000u32;
    let vbl_task_ptr = 0x0020_2000u32;
    let sp = 0x0030_0000u32;

    // Outer loop: while (poll_channels() != 0) {} ; D1 = 42; STOP #$2000
    let outer_words: [u16; 8] = [
        0x4EB9, 0x0001, 0x0100, // JSR ($00010100).L
        0x4A40, // TST.W D0
        0x66F6, // BNE.S outer (-10)
        0x722A, // MOVEQ #42, D1
        0x4E72, 0x2000, // STOP #$2000
    ];
    for (i, &w) in outer_words.iter().enumerate() {
        runner.bus.write_word(outer + 2 * i as u32, w);
    }

    // Inner helper mimicking a 6-channel audio poll with LINK/UNLK stack scratch:
    //   LINK A6,#-4; CLR.W -2(A6); CLR.W -4(A6);
    //   loop: MOVE.W -4(A6),D0; LEA ($00100000).L,A0; MOVE.B (0,A0,D0.W),D0;
    //         EXT.W D0; OR.W D0,-2(A6); ADDQ.W #1,-4(A6); CMPI.W #6,-4(A6); BNE.S loop;
    //   MOVE.W -2(A6),D0; UNLK A6; RTS
    let poll_words: [u16; 26] = [
        0x4E56, 0xFFFC, // LINK A6, #-4
        0x426E, 0xFFFE, // CLR.W -2(A6)
        0x426E, 0xFFFC, // CLR.W -4(A6)
        0x302E, 0xFFFC, // MOVE.W -4(A6), D0
        0x41F9, 0x0010, 0x0000, // LEA ($00100000).L, A0
        0x1030, 0x0000, // MOVE.B (0, A0, D0.W), D0
        0x4880, // EXT.W D0
        0x816E, 0xFFFE, // OR.W D0, -2(A6)
        0x526E, 0xFFFC, // ADDQ.W #1, -4(A6)
        0x0C6E, 0x0006, 0xFFFC, // CMPI.W #6, -4(A6)
        0x66E0, // BNE.S $010C (-32)
        0x302E, 0xFFFE, // MOVE.W -2(A6), D0
        0x4E5E, // UNLK A6
        0x4E75, // RTS
    ];
    for (i, &w) in poll_words.iter().enumerate() {
        runner.bus.write_word(poll_sub + 2 * i as u32, w);
    }

    // VBL callback clears the active channel flag at flag_table + 2 and returns.
    let vbl_words: [u16; 4] = [
        0x4239, 0x0010, 0x0002, // CLR.B ($00100002).L
        0x4E75, // RTS
    ];
    for (i, &w) in vbl_words.iter().enumerate() {
        runner.bus.write_word(vbl_proc + 2 * i as u32, w);
    }

    runner.bus.write_byte(flag_table + 2, 1);
    runner.bus.write_word(vbl_task_ptr + 4, 1); // qType = vType
    runner.bus.write_long(vbl_task_ptr + 6, vbl_proc);
    runner.bus.write_word(vbl_task_ptr + 10, 2); // vblCount = 2 ticks
    runner.bus.write_word(vbl_task_ptr + 12, 0);
    runner.dispatcher.vbl_tasks.push(VblTask {
        task_ptr: vbl_task_ptr,
        architecture: CallbackTaskArchitecture::M68k,
        slot: None,
        pending: false,
    });

    runner.m68k.cpu.write_reg(Register::PC, outer);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.m68k.cpu.core.set_sr_noint_nosp(0x2000);
    runner.bus.write_long(0x016A, 600);
    runner.set_guest_tick_for_test(600);
    runner.set_instructions_per_tick(100_000);

    // Drive 10,000-step slices across ticks (matching headless_time/GUI).
    for tick_offset in 1..=3u32 {
        let target = 600 + tick_offset;
        for _ in 0..20 {
            let (_steps, running) = runner.run_gui_cpu_slice(10_000, target);
            if !running || runner.guest_tick() >= target || runner.m68k.cpu.core.stopped != 0 {
                break;
            }
        }
        if runner.m68k.cpu.core.stopped != 0 {
            break;
        }
    }

    assert_eq!(runner.m68k.cpu.read_reg(Register::D1), 42);
    assert_eq!(runner.bus.read_byte(flag_table + 2), 0);
    assert_eq!(runner.guest_tick(), 602);
    assert!(!runner.bus.write_probe_active());
    assert!(runner.trapless_spin_probe.is_none());
    // Without trapless spin elision, 2 ticks × 100,000 instructions execute ~200,000 instructions.
    assert!(
        runner.total_instructions() < 40_000,
        "expected trapless spin elision to execute far fewer than 40k instructions, got {}",
        runner.total_instructions()
    );
}

#[test]
fn trapless_spin_does_not_skip_ram_mutating_loop() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0001_0000u32;
    let counter = 0x0010_0000u32;
    let sp = 0x0030_0000u32;

    // Tight 2-instruction compute loop incrementing RAM on every pass.
    let words: [u16; 4] = [
        0x52B9, 0x0010, 0x0000, // ADDQ.L #1, ($00100000).L
        0x60F8, // BRA.S code (-8)
    ];
    for (i, &w) in words.iter().enumerate() {
        runner.bus.write_word(code + 2 * i as u32, w);
    }

    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.bus.write_long(0x016A, 600);
    runner.set_guest_tick_for_test(600);
    runner.set_instructions_per_tick(200_000);

    for _ in 0..3 {
        let (steps, running) = runner.run_steps(10_000, None);
        assert!(running);
        assert_eq!(steps, 10_000);
    }
    assert_eq!(runner.bus.read_long(counter), 15_000);
    assert_eq!(runner.total_instructions(), 30_000);
    assert!(!runner.bus.write_probe_active());
    assert!(runner.trapless_spin_probe.is_none());
}

#[test]
fn trapless_spin_stops_strictly_before_m68k_timer_task() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0001_0000u32;
    let timer_proc = 0x0001_0200u32;
    let flag = 0x0010_0000u32;
    let sp = 0x0030_0000u32;

    // Pure-RAM spin waiting for a mid-tick Time Manager task to clear `flag`.
    let spin_words: [u16; 7] = [
        0x4A39, 0x0010, 0x0000, // TST.B ($00100000).L
        0x66F8, // BNE.S code (-8)
        0x724D, // MOVEQ #77, D1
        0x4E72, 0x2000, // STOP #$2000
    ];
    for (i, &w) in spin_words.iter().enumerate() {
        runner.bus.write_word(code + 2 * i as u32, w);
    }
    let timer_words: [u16; 4] = [
        0x4239, 0x0010, 0x0000, // CLR.B ($00100000).L
        0x4E75, // RTS
    ];
    for (i, &w) in timer_words.iter().enumerate() {
        runner.bus.write_word(timer_proc + 2 * i as u32, w);
    }

    runner.bus.write_byte(flag, 1);
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, sp);
    runner.m68k.cpu.core.set_sr_noint_nosp(0x2000);
    runner.bus.write_long(0x016A, 600);
    runner.set_guest_tick_for_test(600);
    runner.set_instructions_per_tick(100_000);
    runner.dispatcher.timer_tasks.push(TimerTask {
        task_ptr: 0x0020_3000,
        architecture: CallbackTaskArchitecture::M68k,
        extended: false,
        callback: timer_proc,
        active: true,
        fire_at_tick: 600,
        // Halfway through tick 600 (~50,000 instructions in).
        fire_at_subtick: 600_500_000,
        last_fired_tick: None,
    });

    for _ in 0..12 {
        let (_steps, running) = runner.run_gui_cpu_slice(10_000, 601);
        if !running || runner.m68k.cpu.core.stopped != 0 {
            break;
        }
    }

    assert_eq!(runner.m68k.cpu.read_reg(Register::D1), 77);
    assert_eq!(runner.bus.read_byte(flag), 0);
    // Must exit mid-tick on tick 600, proving the skip stopped strictly before
    // the mid-tick Time Manager task rather than jumping to tick 601.
    assert_eq!(runner.guest_tick(), 600);
    assert!(!runner.bus.write_probe_active());
    assert!(
        runner.total_instructions() < 20_000,
        "expected trapless skip before mid-tick timer to execute <20k instructions, got {}",
        runner.total_instructions()
    );
}

#[test]
fn probe_promotion_rejects_unrestored_pre_promotion_write() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let scratch = 0x0020_0000u32;
    let stack = 0x0010_0000u32;
    runner.bus.write_long(scratch, 0x10);
    // TickCount; ADDQ.L #1,(scratch).L (unrestored write BEFORE promotion);
    // BitXor ($A859, promotes probe -> recorder); BRA loop.
    let mut words = vec![
        0x594F, 0xA975, 0x588F,
        0x52B9, (scratch >> 16) as u16, scratch as u16, // ADDQ.L #1, (scratch).L
        0x594F, 0x42A7, 0x42A7, 0xA859, 0x588F,
        0x6000,
    ];
    let disp = -((words.len() as i32) * 2) as i16 as u16;
    words.push(disp);
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + (i as u32 * 2), word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, stack);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);

    let (_, running) = runner.run_steps_internal(
        200, Some(100), 0, true, false, FrameFinalization::Deferred,
    );
    assert!(running);
    assert_eq!(runner.virtual_idle_entries, 0, "unrestored pre-promotion write must reject replay");
    assert!(runner.virtual_idle_cycle.is_none());
    assert!(runner.virtual_idle_kept.is_none());
    assert!(runner.bus.read_long(scratch) > 0x10);
}

#[test]
fn probe_promotion_write_before_promotion_followed_by_cancellation_cleans_up_journal() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let code = 0x0002_0000u32;
    let scratch = 0x0020_0000u32;
    let stack = 0x0010_0000u32;
    runner.bus.write_long(scratch, 0);
    // TickCount; ADDQ.L #1,(scratch).L (write BEFORE promotion);
    // BitXor ($A859 -> promotes IdleCycleProbe -> PassRecorder in place);
    // PenNormal ($A89E -> unadmitted trap cancels PassRecorder); BRA loop.
    let mut words = vec![
        0x594F, 0xA975, 0x588F,
        0x52B9, (scratch >> 16) as u16, scratch as u16,
        0x594F, 0x42A7, 0x42A7, 0xA859, 0x588F,
        0xA89E, // PenNormal (unadmitted -> cancels promoted PassRecorder)
        0x6000,
    ];
    let disp = -((words.len() as i32) * 2) as i16 as u16;
    words.push(disp);
    for (i, word) in words.into_iter().enumerate() {
        runner.bus.write_word(code + (i as u32 * 2), word);
    }
    runner.m68k.cpu.write_reg(Register::PC, code);
    runner.m68k.cpu.write_reg(Register::A7, stack);
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.dispatcher.set_sent_open_app_event_for_test(true);

    // 11 instructions per iteration:
    // - Iter 1 (steps 1..=11): warm-up (`scratch = 1`, `last_seen = code+2`).
    // - Iter 2 (steps 12..=22): TickCount starts `IdleCycleProbe` (`gen = 1`),
    //   ADDQ writes `scratch = 2` BEFORE promotion, EqualPt promotes in place
    //   (`gen` stays 1 and `code+2` is marked busy), PenNormal cancels the
    //   promoted `PassRecorder` and closes the bus write journal.
    // - Iter 3 (steps 23..=32): TickCount sees `code+2` busy, so virtual_idle
    //   starts a fresh `PassRecorder` (`gen = 2`, `tick_failures = 1`), ADDQ
    //   writes `scratch = 3`, and PenNormal cancels it.
    // Running exactly 32 steps fails if promotion is reverted (`gen` / busy /
    // `tick_failures` mismatch) or if PenNormal fails to cancel before TickCount #3.
    let (ran, running) = runner.run_steps_internal(
        32, Some(100), 0, true, false, FrameFinalization::Deferred,
    );
    assert!(running);
    assert_eq!(ran, 32);
    assert!(runner.idle_cycle_probe.is_none());
    assert!(runner.pass_recorder.is_none());
    assert!(runner.virtual_idle_cycle.is_none());
    assert!(runner.virtual_idle_kept.is_none());
    assert!(
        runner.idle_cycle_site_is_busy(code + 2, 100),
        "in-place promotion on iter 2 must mark the anchor busy for parking",
    );
    assert!(
        runner
            .virtual_idle_attempts
            .iter()
            .any(|e| e.site == code + 2 && e.tick_failures == 1),
        "iter 3 must record exactly 1 direct virtual_idle attempt after iter 2 promoted and canceled",
    );
    assert_eq!(
        runner.bus.write_probe_generation(),
        2,
        "iter 2 must hand off the probe journal in place (gen 1) and iter 3 arm once (gen 2)",
    );
    assert!(
        runner.bus.finish_write_probe_changes().is_none(),
        "bus write journal must be cleanly closed after promoted recorder cancels",
    );
    assert_eq!(
        runner.bus.read_long(scratch),
        3,
        "pre-promotion guest writes must persist across promotion and cancellation",
    );
}

#[test]
fn parking_only_trap_blocks_in_place_probe_promotion() {
    // Both GetToolTrapAddress ($A746, excluded pre-dispatch + trap_queries) and
    // HiliteMenu(0) ($A938, parking-only noop excluded in record_pass_trap_active)
    // must block in-place promotion when followed by BitXor ($A859).
    let cases: [(&str, Vec<u16>); 2] = [
        ("GetToolTrapAddress", vec![0x303C, 0x0175, 0xA746]),
        ("HiliteMenu(0)", vec![0x4267, 0xA938]),
    ];
    for (label, parking_only_ops) in cases {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let code = 0x0002_0000u32;
        let stack = 0x0010_0000u32;
        let mut words = vec![0x594F, 0xA975, 0x588F];
        words.extend(parking_only_ops);
        words.extend([0x594F, 0x42A7, 0x42A7, 0xA859, 0x588F, 0x6000]);
        let disp = -((words.len() as i32) * 2) as i16 as u16;
        words.push(disp);
        for (i, word) in words.into_iter().enumerate() {
            runner.bus.write_word(code + (i as u32 * 2), word);
        }
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, stack);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.dispatcher.set_sent_open_app_event_for_test(true);

        let (_, running) = runner.run_steps_internal(
            200, Some(100), 0, true, false, FrameFinalization::Deferred,
        );
        assert!(running);
        assert_eq!(
            runner.virtual_idle_entries, 0,
            "parking-only {label} must block promotion",
        );
        assert!(runner.virtual_idle_cycle.is_none());
        assert!(runner.virtual_idle_kept.is_none());
    }
}

#[test]
fn spin_fastfwd_non_monotone_early_exit_stops_at_first_exit_tick() {
    // while (elapsed != 3 && elapsed < 8): exponential probing at offsets
    // 1, 2, 4, 8 would skip over offset 3 and jump straight to 8.
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let base = 0x0001_0000u32;
    let sp = 0x0010_0000u32;
    let words: [u16; 13] = [
        0x594F, // SUBQ.W #4, A7
        0xA975, // _TickCount
        0x201F, // MOVE.L (A7)+, D0
        0x9087, // SUB.L D7, D0
        0x0C80, 0x0000, 0x0003, // CMPI.L #3, D0
        0x6708, // BEQ.S done (+8 -> base+24)
        0x0C80, 0x0000, 0x0008, // CMPI.L #8, D0
        0x6DE8, // BLT.S base (-24 -> base+0)
        0x4E71, // done: NOP
    ];
    for (i, w) in words.into_iter().enumerate() {
        runner.bus.write_word(base + (i as u32) * 2, w);
    }
    runner.bus.write_long(0x016A, 100);
    runner.set_guest_tick_for_test(100);
    runner.m68k.cpu.write_reg(Register::D7, 100);
    runner.m68k.cpu.write_reg(Register::A7, sp - 4);
    runner.m68k.cpu.write_reg(Register::PC, base + 4);
    runner.bus.write_long(sp - 4, 100);

    let mut count = 0usize;
    let hit_cap = runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count);
    assert!(!hit_cap);
    assert_eq!(
        runner.guest_tick(),
        103,
        "non-monotone exit at elapsed == 3 must stop at 103, not skip to 108",
    );
    assert_eq!(runner.bus.read_long(sp - 4), 103);

    // Executing the exit pass on the real CPU reaches `done` with D0 == 3.
    let (_, running) = runner.run_steps(4, None);
    assert!(running);
    assert_eq!(runner.m68k.cpu.read_reg(Register::PC), base + 24);
    assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 3);
}

#[test]
fn spin_fastfwd_rejects_intermediate_tick_persistent_ram_mutation() {
    // if (elapsed == 3) *(u16 *)flag = 1; while (elapsed < 8);
    // Skipping from tick 100 to 108 (or to cap 105) would lose the write at 103.
    let flag = 0x0020_0000u32;
    for tick_cap in [None, Some(105)] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let base = 0x0001_0000u32;
        let sp = 0x0010_0000u32;
        let words: [u16; 17] = [
            0x594F, // SUBQ.W #4, A7
            0xA975, // _TickCount
            0x201F, // MOVE.L (A7)+, D0
            0x9087, // SUB.L D7, D0
            0x0C80, 0x0000, 0x0003, // CMPI.L #3, D0
            0x6608, // BNE.S +8 -> base+24
            0x33FC, 0x0001, (flag >> 16) as u16, flag as u16, // MOVE.W #1, (flag).L
            0x0C80, 0x0000, 0x0008, // CMPI.L #8, D0
            0x6DE0, // BLT.S -32 -> base+0
            0x4E71, // done: NOP
        ];
        for (i, w) in words.into_iter().enumerate() {
            runner.bus.write_word(base + (i as u32) * 2, w);
        }
        runner.bus.write_word(flag, 0);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.m68k.cpu.write_reg(Register::D7, 100);
        runner.m68k.cpu.write_reg(Register::A7, sp - 4);
        runner.m68k.cpu.write_reg(Register::PC, base + 4);
        runner.bus.write_long(sp - 4, 100);

        let mut count = 0usize;
        assert!(
            !runner.try_tickcount_spin_fastfwd(base + 4, tick_cap, &mut count),
            "persistent RAM mutation at intermediate tick 103 must be rejected (cap={tick_cap:?})",
        );
        assert_eq!(runner.guest_tick(), 100);
        assert_eq!(runner.bus.read_word(flag), 0);
    }
}

#[test]
fn probe_handoff_tracks_nested_native_calls_sharing_return_pc() {
    let setup = || {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let handler = 0x0020_0100u32;
        let call_site = 0x0020_0000u32;
        let return_pc = call_site + 2;
        let sp = 0x007F_FF00u32;
        runner.bus.write_word(call_site, 0xA975);
        runner.bus.write_word(handler, 0x4E71);
        runner
            .dispatcher
            .install_trap_address(&mut runner.bus, 0xA975, handler)
            .unwrap();
        // Enter the same native trap twice from the same call_site so two nested
        // calls share one distinct return_pc (`call_count == 2`, `returns.len() == 1`).
        for i in 0..2u32 {
            runner.m68k.cpu.write_reg(Register::PC, return_pc);
            runner.m68k.cpu.write_reg(Register::A7, sp - i * 16);
            runner
                .dispatcher
                .dispatch(0xA975, &mut runner.m68k.cpu, &mut runner.bus)
                .unwrap();
        }
        assert_eq!(runner.dispatcher.pending_native_trap_call_count(), 2);
        let mut watch = Vec::new();
        runner
            .dispatcher
            .append_pending_native_trap_return_pcs(&mut watch);
        assert_eq!(watch, vec![return_pc]);

        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        let cpu = CpuArchitecturalSnapshot::capture(&runner.m68k.cpu.core);
        runner.begin_idle_cycle_probe(0x0002_0002, 100, cpu);
        (runner, return_pc)
    };

    // 1. Balanced nested pair sharing one return PC: probe remains eligible
    // across traps and promotes in place carrying `native_call_count == 2` and
    // distinct `native_returns == [return_pc]`.
    {
        let (mut runner, return_pc) = setup();
        {
            let vp = runner
                .idle_cycle_probe
                .as_ref()
                .unwrap()
                .virtual_pass
                .as_ref()
                .unwrap();
            assert_eq!(vp.native_call_count, 2);
            assert_eq!(vp.native_returns, vec![return_pc]);
            assert!(vp.eligible);
        }
        runner.record_pass_trap(0xA975, false, 0, 0);
        assert!(
            runner
                .idle_cycle_probe
                .as_ref()
                .unwrap()
                .virtual_pass
                .as_ref()
                .unwrap()
                .eligible,
            "balanced nested calls sharing one return PC must remain eligible"
        );
        assert!(
            runner.try_promote_probe_to_virtual_recorder(0xA859, false, 0),
            "balanced nested calls sharing one return PC must promote"
        );
        let recorder = runner.pass_recorder.as_ref().expect("promoted recorder");
        assert_eq!(recorder.native_call_count, 2);
        assert_eq!(recorder.native_returns, vec![return_pc]);
    }

    // 2. Unbalanced nested pair: one call disappears while the second keeps the
    // same return PC watched (`call_count` drops 2 -> 1, `returns` stays `[return_pc]`).
    // Both `try_promote_probe_to_virtual_recorder` and `record_pass_trap` must fail.
    {
        let (mut runner, return_pc) = setup();
        assert!(runner.dispatcher.take_latest_native_trap_call(0xA975).is_some());
        assert_eq!(runner.dispatcher.pending_native_trap_call_count(), 1);
        let mut watch = Vec::new();
        runner
            .dispatcher
            .append_pending_native_trap_return_pcs(&mut watch);
        assert_eq!(watch, vec![return_pc]);

        assert!(
            !runner.try_promote_probe_to_virtual_recorder(0xA859, false, 0),
            "losing one of two nested calls sharing a return PC must block promotion"
        );
        runner.record_pass_trap(0xA975, false, 0, 0);
        assert!(
            !runner
                .idle_cycle_probe
                .as_ref()
                .unwrap()
                .virtual_pass
                .as_ref()
                .unwrap()
                .eligible,
            "losing one of two nested calls sharing a return PC must fail trap validation"
        );
    }
}

#[test]
fn virtual_idle_skips_multi_anchor_empty_flush_loop_and_wakes_on_os_event() {
    use crate::event_queue::QueuedEvent;

    fn arm(enabled: bool) -> FixtureRunner {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.virtual_idle_enabled = enabled;
        let code = 0x0002_0000u32;
        let pt_buf = 0x0030_0000u32;
        let rect_buf = 0x0030_0010u32;
        let mut words: Vec<u16> = vec![
            // GetMouse(&pt_buf)
            0x4879, (pt_buf >> 16) as u16, pt_buf as u16, 0xA972,
            // SetRect(&rect_buf, 10, 20, 30, 40)
            0x4879, (rect_buf >> 16) as u16, rect_buf as u16,
            0x3F3C, 10, 0x3F3C, 20, 0x3F3C, 30, 0x3F3C, 40,
            0xA8A7,
            // PtInRect(pt, &rect_buf) -> Boolean on stack
            0x4267,
            0x2F39, (pt_buf >> 16) as u16, pt_buf as u16,
            0x4879, (rect_buf >> 16) as u16, rect_buf as u16,
            0xA8AD, 0x548F,
            // Second GetMouse (sibling poll anchors in the same loop)
            0x4879, (pt_buf >> 16) as u16, pt_buf as u16, 0xA972,
            // FlushEvents(everyEvent, 0): D0 = 0x0000_FFFF
            0x203C, 0x0000, 0xFFFF, 0xA032,
            // TickCount() -> discard
            0x42A7, 0xA975, 0x588F,
            // BRA.W code
            0x6000,
        ];
        let disp = -((words.len() as i16) * 2);
        words.push(disp as u16);
        for (i, word) in words.into_iter().enumerate() {
            runner.bus.write_word(code + i as u32 * 2, word);
        }
        runner.m68k.cpu.write_reg(Register::PC, code);
        runner.m68k.cpu.write_reg(Register::A7, 0x0010_0000);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.set_instructions_per_tick(40_000);
        // Leave a flushed updateEvt pending on a visible dirty window so
        // `peek_toolbox_event` returns `Some(updateEvt)` while the OS event
        // queue is empty — the exact condition that occurs when an app calls
        // `FlushEvents(everyEvent, 0)` in a GetMouse wait loop.
        let window = runner.bus.alloc(160);
        runner.bus.write_byte(window + 110, 0xFF); // WindowRecord.visible
        let region = runner.bus.alloc(10);
        runner.bus.write_word(region, 10);
        runner.bus.write_word(region + 2, 0);
        runner.bus.write_word(region + 4, 0);
        runner.bus.write_word(region + 6, 20);
        runner.bus.write_word(region + 8, 20);
        let update_handle = runner.bus.alloc(4);
        runner.bus.write_long(update_handle, region);
        runner.bus.write_long(window + 122, update_handle); // WindowRecord.updateRgn
        runner.dispatcher.window_list.push(window);
        runner
            .dispatcher
            .flushed_update_events
            .push_back(QueuedEvent {
                what: 6,
                message: window,
                when: 100,
                where_v: 0,
                where_h: 0,
                modifiers: 0,
            });
        assert!(runner.dispatcher.event_queue.is_empty());
        assert_eq!(
            runner
                .dispatcher
                .peek_toolbox_event(&runner.bus, u16::MAX)
                .map(|ev| ev.what),
            Some(6)
        );
        runner
    }

    let mut plain = arm(false);
    let mut cursor = arm(true);
    let cap = plain.guest_tick() + 1;
    for _ in 0..8 {
        assert_eq!(
            plain.run_gui_cpu_slice_until_host_work(4_001, cap),
            cursor.run_gui_cpu_slice_until_host_work(4_001, cap),
        );
        assert_eq!(plain.guest_tick(), cursor.guest_tick());
        assert_eq!(plain.tick_budget, cursor.tick_budget);
        assert_eq!(plain.total_instructions, cursor.total_instructions);
        assert_eq!(
            CpuArchitecturalSnapshot::capture(&plain.m68k.cpu.core),
            CpuArchitecturalSnapshot::capture(&cursor.m68k.cpu.core),
        );
    }
    assert!(
        cursor.virtual_idle_entries > 0,
        "multi-anchor empty-FlushEvents loop must enter virtual_idle under ExceptBoundedQueries"
    );

    // Injecting a real OS mouseDown event must materialize the cursor and let
    // FlushEvents actually drain the event identically to plain execution.
    let click = QueuedEvent {
        what: 1,
        message: 0,
        when: 100,
        where_v: 15,
        where_h: 25,
        modifiers: 0,
    };
    plain.dispatcher.event_queue.push_back(click);
    cursor.dispatcher.event_queue.push_back(click);
    for _ in 0..4 {
        assert_eq!(
            plain.run_gui_cpu_slice_until_host_work(4_001, cap),
            cursor.run_gui_cpu_slice_until_host_work(4_001, cap),
        );
        assert_eq!(plain.total_instructions, cursor.total_instructions);
        assert_eq!(plain.dispatcher.event_queue.len(), cursor.dispatcher.event_queue.len());
    }
    assert!(
        cursor.dispatcher.event_queue.is_empty(),
        "real OS event must be flushed rather than skipped over by virtual_idle"
    );
}

#[test]
fn spin_fastfwd_rejects_intermediate_tick_register_mutation() {
    // if (elapsed == 3) D5 = 1; while (elapsed < 8);
    // Skipping from tick 100 to 108 (or to cap 105) would leave D5 == 0.
    for tick_cap in [None, Some(105)] {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let base = 0x0001_0000u32;
        let sp = 0x0010_0000u32;
        let words: [u16; 14] = [
            0x594F, // SUBQ.W #4, A7
            0xA975, // _TickCount
            0x201F, // MOVE.L (A7)+, D0
            0x9087, // SUB.L D7, D0
            0x0C80, 0x0000, 0x0003, // CMPI.L #3, D0
            0x6602, // BNE.S +2 -> base+18
            0x7A01, // MOVEQ #1, D5
            0x0C80, 0x0000, 0x0008, // CMPI.L #8, D0
            0x6DE6, // BLT.S -26 -> base+0
            0x4E71, // done: NOP
        ];
        for (i, w) in words.into_iter().enumerate() {
            runner.bus.write_word(base + (i as u32) * 2, w);
        }
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.m68k.cpu.write_reg(Register::D5, 0);
        runner.m68k.cpu.write_reg(Register::D7, 100);
        runner.m68k.cpu.write_reg(Register::A7, sp - 4);
        runner.m68k.cpu.write_reg(Register::PC, base + 4);
        runner.bus.write_long(sp - 4, 100);

        let mut count = 0usize;
        assert!(
            !runner.try_tickcount_spin_fastfwd(base + 4, tick_cap, &mut count),
            "register mutation at intermediate tick 103 must be rejected (cap={tick_cap:?})",
        );
        assert_eq!(runner.guest_tick(), 100);
        assert_eq!(runner.m68k.cpu.read_reg(Register::D5), 0);
    }
}

#[test]
fn spin_fastfwd_rejects_intermediate_tick_non_idempotent_increment_and_time_global() {
    // Case 1: if (elapsed == 3) D5 += 1; while (elapsed < 8);
    // Fails 2-pass idempotency at tick 103.
    {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let base = 0x0001_0000u32;
        let sp = 0x0010_0000u32;
        let words: [u16; 14] = [
            0x594F, // SUBQ.W #4, A7
            0xA975, // _TickCount
            0x201F, // MOVE.L (A7)+, D0
            0x9087, // SUB.L D7, D0
            0x0C80, 0x0000, 0x0003, // CMPI.L #3, D0
            0x6602, // BNE.S +2 -> base+18
            0x5285, // ADDQ.L #1, D5
            0x0C80, 0x0000, 0x0008, // CMPI.L #8, D0
            0x6DE6, // BLT.S -26 -> base+0
            0x4E71, // done: NOP
        ];
        for (i, w) in words.into_iter().enumerate() {
            runner.bus.write_word(base + (i as u32) * 2, w);
        }
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.m68k.cpu.write_reg(Register::D5, 0);
        runner.m68k.cpu.write_reg(Register::D7, 100);
        runner.m68k.cpu.write_reg(Register::A7, sp - 4);
        runner.m68k.cpu.write_reg(Register::PC, base + 4);
        runner.bus.write_long(sp - 4, 100);

        let mut count = 0usize;
        assert!(!runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count));
        assert_eq!(runner.guest_tick(), 100);
    }

    // Case 2: while (TickCount() < 200 && *(u32 *)0x020C == start_time)
    // Reading low-memory Time ($020C), which `advance_guest_tick` increments
    // every 60 ticks, must be rejected so we never skip past tick 120.
    {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let base = 0x0001_0000u32;
        let sp = 0x0010_0000u32;
        let words: [u16; 11] = [
            0x594F, // SUBQ.W #4, A7
            0xA975, // _TickCount
            0x201F, // MOVE.L (A7)+, D0
            0xB087, // CMP.L D7, D0
            0x6C08, // BGE.S +8 -> base+18 (NOP)
            0x2238, 0x020C, // MOVE.L ($020C).W, D1
            0xB286, // CMP.L D6, D1
            0x67EE, // BEQ.S -18 -> base+0
            0x4E71, // done: NOP
            0x4E71,
        ];
        for (i, w) in words.into_iter().enumerate() {
            runner.bus.write_word(base + (i as u32) * 2, w);
        }
        runner.bus.write_long(0x016A, 100);
        runner.bus.write_long(0x020C, 5000);
        runner.set_guest_tick_for_test(100);
        // Steady-state registers after iteration 1 so only the `$020C` read
        // guard prevents fast-forwarding past tick 120 (where `Time` increments).
        runner.m68k.cpu.write_reg(Register::D1, 5000);
        runner.m68k.cpu.write_reg(Register::D6, 5000);
        runner.m68k.cpu.write_reg(Register::D7, 200);
        runner.m68k.cpu.write_reg(Register::A7, sp - 4);
        runner.m68k.cpu.write_reg(Register::PC, base + 4);
        runner.bus.write_long(sp - 4, 100);

        let mut count = 0usize;
        assert!(
            !runner.try_tickcount_spin_fastfwd(base + 4, None, &mut count),
            "reading host-mutated Time ($020C) must be rejected",
        );
        assert_eq!(runner.guest_tick(), 100);
    }
}

#[test]
fn spin_fastfwd_end_to_end_trap_dispatch_honors_non_monotone_and_ram_mutation() {
    // End-to-end via `run_steps` (exercising `_TickCount` trap dispatch and the
    // two-arrival `spin_last_tickcount` gate).
    // Part 1: non-monotone early exit `while (elapsed != 3 && elapsed < 8)`
    // reaches `done` at tick 103 in far fewer steps than executing 3 full ticks.
    {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let base = 0x0001_0000u32;
        let sp = 0x0010_0000u32;
        let words: [u16; 14] = [
            0x594F, // SUBQ.W #4, A7
            0xA975, // _TickCount
            0x201F, // MOVE.L (A7)+, D0
            0x9087, // SUB.L D7, D0
            0x0C80, 0x0000, 0x0003, // CMPI.L #3, D0
            0x6708, // BEQ.S done (+8 -> base+24)
            0x0C80, 0x0000, 0x0008, // CMPI.L #8, D0
            0x6DE8, // BLT.S base (-24 -> base+0)
            0x4E72, 0x2000, // done: STOP #$2000
        ];
        for (i, w) in words.into_iter().enumerate() {
            runner.bus.write_word(base + (i as u32) * 2, w);
        }
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.set_instructions_per_tick(5_000);
        runner.m68k.cpu.write_reg(Register::D7, 100);
        runner.m68k.cpu.write_reg(Register::A7, sp);
        runner.m68k.cpu.write_reg(Register::PC, base);

        // Pass 1 primes `spin_last_tickcount`, pass 2 fast-forwards 100 -> 103
        // and executes the exit pass into STOP — well under 100 steps total.
        let (steps, running) = runner.run_steps(200, None);
        assert!(!running, "loop should reach STOP");
        assert!(steps < 50, "fastfwd should skip 3 ticks in <50 steps, took {steps}");
        assert_eq!(runner.guest_tick(), 103);
        assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 3);
    }

    // Part 2: `if (elapsed == 3) flag = 1; while (elapsed < 8);`
    // Fast-forward rejects so ordinary execution runs tick 103 and sets `flag = 1`.
    {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let base = 0x0001_0000u32;
        let flag = 0x0020_0000u32;
        let sp = 0x0010_0000u32;
        let words: [u16; 18] = [
            0x594F, // SUBQ.W #4, A7
            0xA975, // _TickCount
            0x201F, // MOVE.L (A7)+, D0
            0x9087, // SUB.L D7, D0
            0x0C80, 0x0000, 0x0003, // CMPI.L #3, D0
            0x6608, // BNE.S +8 -> base+24
            0x33FC, 0x0001, (flag >> 16) as u16, flag as u16, // MOVE.W #1, (flag).L
            0x0C80, 0x0000, 0x0008, // CMPI.L #8, D0
            0x6DE0, // BLT.S -32 -> base+0
            0x4E72, 0x2000, // done: STOP #$2000
        ];
        for (i, w) in words.into_iter().enumerate() {
            runner.bus.write_word(base + (i as u32) * 2, w);
        }
        runner.bus.write_word(flag, 0);
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner.set_instructions_per_tick(50);
        runner.m68k.cpu.write_reg(Register::D7, 100);
        runner.m68k.cpu.write_reg(Register::A7, sp);
        runner.m68k.cpu.write_reg(Register::PC, base);

        let (_, running) = runner.run_steps(2_000, None);
        assert!(!running, "loop should reach STOP");
        assert_eq!(runner.guest_tick(), 108);
        assert_eq!(runner.bus.read_word(flag), 1, "intermediate write at tick 103 must execute");
    }
}

#[test]
fn self_posted_app_event_rejects_os_evt_ppost_event_patched_and_unconsumed_posts() {
    // app4Evt (15) shares its code with MultiFinder osEvt and must not park.
    let mut os_evt = self_posted_event_poll_loop(0xFFFF, 0xA02F, 15);
    os_evt.run_steps_internal(
        20_000,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(os_evt.idle_cycle_sleep.is_none());

    // PPostEvent ($A12F) returns a guest queue-element pointer and must not park.
    let mut ppost = self_posted_event_poll_loop(0xFFFF, 0xA12F, 12);
    ppost.run_steps_internal(
        20_000,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(ppost.idle_cycle_sleep.is_none());

    // A native trap patch on PostEvent must disqualify the fast path.
    let mut patched = self_posted_event_poll_loop(0xFFFF, 0xA02F, 12);
    patched.m68k.cpu.write_reg(Register::A0, 12);
    assert!(!patched.idle_query_has_unsafe_dispatch(0xA02F));
    patched
        .dispatcher
        .install_trap_address(&mut patched.bus, 0xA02F, 0x0030_0000)
        .unwrap();
    assert!(patched.idle_query_has_unsafe_dispatch(0xA02F));

    // Unconsumed posts (eventMask = 0 leaves app1Evt queued) must never park.
    let mut unconsumed = self_posted_event_poll_loop(0x0000, 0xA02F, 12);
    unconsumed.run_steps_internal(
        4_000,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(unconsumed.idle_cycle_sleep.is_none());
    assert!(!unconsumed.dispatcher.event_queue.is_empty());
}

#[test]
fn self_posted_app_event_cancels_on_preexisting_host_app_event() {
    let mut runner = self_posted_event_poll_loop(0xFFFF, 0xA02F, 12);
    // Start a probe manually with a pre-existing app1Evt already in the queue
    // (NOT recorded in `probe.self_posted_events`), then dequeue it via WNE.
    let cpu = CpuArchitecturalSnapshot::capture(&runner.m68k.cpu.core);
    runner.begin_idle_cycle_probe(0x0002_0010, 100, cpu);
    runner
        .dispatcher
        .event_queue
        .push_back(crate::trap::dispatch::QueuedEvent {
            what: 12,
            message: 0xDEAD_BEEF,
            when: 100,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        });
    assert!(runner.idle_cycle_probe.is_some());
    // Execute one iteration through WaitNextEvent (which dequeues the pre-existing event).
    runner.run_steps_internal(
        8,
        Some(100),
        0,
        true,
        false,
        FrameFinalization::Deferred,
    );
    assert!(
        runner.idle_cycle_probe.is_none(),
        "dequeuing an event not posted during the probe must cancel it"
    );
    assert_eq!(runner.bus.read_word(0x0021_0100), 12);
    assert_eq!(runner.bus.read_long(0x0021_0102), 0xDEAD_BEEF);
}
