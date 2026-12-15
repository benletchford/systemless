//! Idle cycle detection, probing, and execution acceleration.

use crate::trap::TrapDispatcher;

// Cap how many ticks the fast-forward will advance in one shot,
// to protect against pathological target values (e.g. overflowed
// unsigned register values being misinterpreted as huge-future
// ticks). If the cap trips, we fall back to normal spin — still
// correct, just not fast.
pub(crate) const SPIN_FASTFWD_MAX_TICKS: u32 = 1_000_000;

/// Outcome of `advance_until_tick`. Used to distinguish the "we
/// advanced, please synthesise the exit state" happy path from
/// the abort paths: tick_cap reached (caller must break the
/// outer run loop), pathological target difference (caller must
/// NOT synthesise — let the guest spin normally), and interrupt
/// callback injection (caller must leave the CPU at the callback
/// trampoline).
pub(crate) enum AdvanceResult {
    Advanced,
    CapHit,
    Interrupted,
    TooFar,
}

/// Processor state that can affect guest execution at a candidate idle-cycle
/// boundary. JIT/decode caches and remaining host batch cycles are deliberately
/// excluded, while precise prefetch and loop-mode state remain part of the
/// proof.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CpuArchitecturalSnapshot {
    pub(crate) dar: [u32; 16],
    pub(crate) dar_save: [u32; 16],
    pub(crate) sr_save: u16,
    pub(crate) ppc: u32,
    pub(crate) stack_pointers: [u32; 8],
    pub(crate) pc: u32,
    pub(crate) sr: u16,
    pub(crate) vbr: u32,
    pub(crate) sfc: u32,
    pub(crate) dfc: u32,
    pub(crate) cacr: u32,
    pub(crate) caar: u32,
    pub(crate) cacr_pending_ops: u32,
    pub(crate) itt: [u32; 2],
    pub(crate) dtt: [u32; 2],
    pub(crate) ir: u32,
    pub(crate) fpr: [m68k::fpu::FloatX80; 8],
    pub(crate) fpiar: u32,
    pub(crate) fpsr: u32,
    pub(crate) fpcr: u32,
    pub(crate) mmu: [u32; 14],
    pub(crate) pmmu_enabled: bool,
    pub(crate) int_level: u32,
    pub(crate) stopped: u32,
    pub(crate) change_of_flow: bool,
    pub(crate) loop_mode: bool,
    pub(crate) loop_body_word: u16,
    pub(crate) loop_dbcc_word: u16,
    pub(crate) prefetch: [u16; 2],
    pub(crate) prefetch_count: u8,
    pub(crate) consume_without_prefetch: bool,
    pub(crate) pending_sync_clocks: u32,
    pub(crate) run_mode: u32,
    pub(crate) fpu_just_reset: bool,
    pub(crate) reset_cycles: u32,
    pub(crate) virq_state: u32,
    pub(crate) nmi_pending: u32,
    pub(crate) exception_processing: bool,
}

impl CpuArchitecturalSnapshot {
    pub(crate) fn capture(cpu: &m68k::CpuCore) -> Self {
        Self {
            dar: cpu.dar,
            dar_save: cpu.dar_save,
            sr_save: cpu.sr_save,
            ppc: cpu.ppc,
            stack_pointers: cpu.sp,
            pc: cpu.pc,
            sr: cpu.get_sr(),
            vbr: cpu.vbr,
            sfc: cpu.sfc,
            dfc: cpu.dfc,
            cacr: cpu.cacr,
            caar: cpu.caar,
            cacr_pending_ops: cpu.cacr_pending_ops,
            itt: [cpu.itt0, cpu.itt1],
            dtt: [cpu.dtt0, cpu.dtt1],
            ir: cpu.ir,
            fpr: cpu.fpr,
            fpiar: cpu.fpiar,
            fpsr: cpu.fpsr,
            fpcr: cpu.fpcr,
            mmu: [
                cpu.mmu_crp_aptr,
                cpu.mmu_crp_limit,
                cpu.mmu_srp_aptr,
                cpu.mmu_srp_limit,
                cpu.mmu_tc,
                cpu.mmu_sr,
                cpu.mmu_tt0,
                cpu.mmu_tt1,
                cpu.dacr0,
                cpu.dacr1,
                cpu.iacr0,
                cpu.iacr1,
                cpu.pcr,
                cpu.buscr,
            ],
            pmmu_enabled: cpu.pmmu_enabled,
            int_level: cpu.int_level,
            stopped: cpu.stopped,
            // Deliberately normalized: `change_of_flow` is the m68k core's
            // internal did-the-last-instruction-branch bookkeeping (a trace
            // and loop-mode heuristic input), not architectural state. Its
            // value at a trap site depends on whether execution arrived via
            // the interpreter or a compiled trace, so comparing it makes
            // wait-identity proofs fail whenever the JIT compiles part of a
            // wait loop: measured on the SC2K boot census, the flag was the
            // sole differing field in every sampled proof failure, and each
            // lost proof is a lost tick fast-forward.
            change_of_flow: false,
            loop_mode: cpu.loop_mode,
            loop_body_word: cpu.loop_body_word,
            loop_dbcc_word: cpu.loop_dbcc_word,
            prefetch: cpu.prefetch_queue,
            prefetch_count: cpu.prefetch_count,
            consume_without_prefetch: cpu.consume_without_prefetch,
            pending_sync_clocks: cpu.pending_sync_clocks,
            run_mode: cpu.run_mode,
            fpu_just_reset: cpu.fpu_just_reset,
            reset_cycles: cpu.reset_cycles,
            virq_state: cpu.virq_state,
            nmi_pending: cpu.nmi_pending,
            exception_processing: cpu.exception_processing,
        }
    }

    /// Restore this architectural snapshot onto `cpu` for read-only
    /// speculative execution of short spin-wait bodies.
    pub(crate) fn apply_to(&self, cpu: &mut m68k::CpuCore) {
        cpu.set_sr(self.sr);
        cpu.dar = self.dar;
        cpu.dar_save = self.dar_save;
        cpu.sr_save = self.sr_save;
        cpu.ppc = self.ppc;
        cpu.sp = self.stack_pointers;
        cpu.pc = self.pc;
        cpu.vbr = self.vbr;
        cpu.sfc = self.sfc;
        cpu.dfc = self.dfc;
        cpu.cacr = self.cacr;
        cpu.caar = self.caar;
        cpu.cacr_pending_ops = self.cacr_pending_ops;
        cpu.itt0 = self.itt[0];
        cpu.itt1 = self.itt[1];
        cpu.dtt0 = self.dtt[0];
        cpu.dtt1 = self.dtt[1];
        cpu.ir = self.ir;
        cpu.fpr = self.fpr;
        cpu.fpiar = self.fpiar;
        cpu.fpsr = self.fpsr;
        cpu.fpcr = self.fpcr;
        cpu.mmu_crp_aptr = self.mmu[0];
        cpu.mmu_crp_limit = self.mmu[1];
        cpu.mmu_srp_aptr = self.mmu[2];
        cpu.mmu_srp_limit = self.mmu[3];
        cpu.mmu_tc = self.mmu[4];
        cpu.mmu_sr = self.mmu[5];
        cpu.mmu_tt0 = self.mmu[6];
        cpu.mmu_tt1 = self.mmu[7];
        cpu.dacr0 = self.mmu[8];
        cpu.dacr1 = self.mmu[9];
        cpu.iacr0 = self.mmu[10];
        cpu.iacr1 = self.mmu[11];
        cpu.pcr = self.mmu[12];
        cpu.buscr = self.mmu[13];
        cpu.pmmu_enabled = self.pmmu_enabled;
        cpu.int_level = self.int_level;
        cpu.stopped = self.stopped;
        cpu.change_of_flow = false;
        cpu.loop_mode = self.loop_mode;
        cpu.loop_body_word = self.loop_body_word;
        cpu.loop_dbcc_word = self.loop_dbcc_word;
        cpu.prefetch_queue = self.prefetch;
        cpu.prefetch_count = self.prefetch_count;
        cpu.consume_without_prefetch = self.consume_without_prefetch;
        cpu.pending_sync_clocks = self.pending_sync_clocks;
        cpu.run_mode = self.run_mode;
        cpu.fpu_just_reset = self.fpu_just_reset;
        cpu.reset_cycles = self.reset_cycles;
        cpu.virq_state = self.virq_state;
        cpu.nmi_pending = self.nmi_pending;
        cpu.exception_processing = self.exception_processing;
    }
}

/// Bounded read-only overlay bus for speculative evaluation of pure
/// `_TickCount` spin-wait loops. Never mutates the live `MacMemoryBus`.
struct DryRunBus<'a> {
    bus: &'a crate::memory::MacMemoryBus,
    writes: [(u32, u8); 32],
    len: usize,
    overflowed: bool,
}

impl<'a> DryRunBus<'a> {
    fn new(bus: &'a crate::memory::MacMemoryBus, seed: &[(u32, u8)]) -> Self {
        let mut writes = [(0u32, 0u8); 32];
        let len = seed.len().min(32);
        writes[..len].copy_from_slice(&seed[..len]);
        Self {
            bus,
            writes,
            len,
            overflowed: seed.len() > 32,
        }
    }

    fn seed_long(&mut self, addr: u32, value: u32) {
        for (i, b) in value.to_be_bytes().into_iter().enumerate() {
            self.record_write(addr.wrapping_add(i as u32), b);
        }
    }

    fn record_write(&mut self, addr: u32, val: u8) {
        let addr = self.bus.translate_guest_address(addr);
        if !self.bus.is_guest_address_writable(addr, 1) {
            self.overflowed = true;
            return;
        }
        for slot in &mut self.writes[..self.len] {
            if slot.0 == addr {
                slot.1 = val;
                return;
            }
        }
        if self.len < self.writes.len() {
            self.writes[self.len] = (addr, val);
            self.len += 1;
        } else {
            self.overflowed = true;
        }
    }

    fn sorted_writes(&self) -> ([(u32, u8); 32], usize) {
        let mut out = self.writes;
        out[..self.len].sort_unstable_by_key(|&(a, _)| a);
        (out, self.len)
    }
}

impl m68k::AddressBus for DryRunBus<'_> {
    fn read_byte(&mut self, addr: u32) -> u8 {
        let translated = self.bus.translate_guest_address(addr);
        // Reject reads of low-memory globals that `advance_guest_tick` mutates
        // outside `Ticks` ($016A): OS EventQueue header ($014A..$0154),
        // `MBState` ($0172), and 1-second `Time` ($020C..$0210).
        if matches!(translated, 0x014A..=0x0153 | 0x0172 | 0x020C..=0x020F) {
            self.overflowed = true;
            return 0;
        }
        for &(a, v) in self.writes[..self.len].iter().rev() {
            if a == translated {
                return v;
            }
        }
        crate::memory::MemoryBus::read_byte(self.bus, translated)
    }

    fn write_byte(&mut self, addr: u32, val: u8) {
        self.record_write(addr, val);
    }

    fn read_word(&mut self, addr: u32) -> u16 {
        let hi = self.read_byte(addr) as u16;
        let lo = self.read_byte(addr.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    fn write_word(&mut self, addr: u32, val: u16) {
        self.write_byte(addr, (val >> 8) as u8);
        self.write_byte(addr.wrapping_add(1), val as u8);
    }

    fn read_long(&mut self, addr: u32) -> u32 {
        let hi = self.read_word(addr) as u32;
        let lo = self.read_word(addr.wrapping_add(2)) as u32;
        (hi << 16) | lo
    }

    fn write_long(&mut self, addr: u32, val: u32) {
        self.write_word(addr, (val >> 16) as u16);
        self.write_word(addr.wrapping_add(2), val as u16);
    }
}

enum DryRunOutcome {
    Looped {
        cpu: CpuArchitecturalSnapshot,
        writes: ([(u32, u8); 32], usize),
        loop_range: (u32, u32),
    },
    Exited {
        cpu: CpuArchitecturalSnapshot,
        writes: ([(u32, u8); 32], usize),
    },
    Unsafe,
}

const SPECULATIVE_SPIN_MAX_STEPS: usize = 16;

fn eval_tickcount_pass(
    dry_cpu: &mut m68k::CpuCore,
    base_cpu: &CpuArchitecturalSnapshot,
    cpu_type: m68k::CpuType,
    bus: &crate::memory::MacMemoryBus,
    sp: u32,
    trap_pc: u32,
    pc_after_trap: u32,
    tick_value: u32,
    seed_writes: &[(u32, u8)],
    loop_range: Option<(u32, u32)>,
) -> DryRunOutcome {
    if dry_cpu.cpu_type != cpu_type {
        dry_cpu.set_cpu_type(cpu_type);
    }
    base_cpu.apply_to(dry_cpu);
    dry_cpu.pc = pc_after_trap;
    dry_cpu.ppc = pc_after_trap;
    dry_cpu.prefetch_count = 0;
    dry_cpu.consume_without_prefetch = false;
    let mut dry_bus = DryRunBus::new(bus, seed_writes);
    dry_bus.seed_long(0x016A, tick_value);
    dry_bus.seed_long(sp, tick_value);
    if dry_bus.overflowed {
        return DryRunOutcome::Unsafe;
    }

    let mut min_pc = trap_pc.min(pc_after_trap);
    let mut max_pc = trap_pc.max(pc_after_trap);
    for _ in 0..SPECULATIVE_SPIN_MAX_STEPS {
        if let Some((lo_pc, hi_pc)) = loop_range {
            if dry_cpu.pc < lo_pc || dry_cpu.pc > hi_pc {
                return DryRunOutcome::Exited {
                    cpu: CpuArchitecturalSnapshot::capture(dry_cpu),
                    writes: dry_bus.sorted_writes(),
                };
            }
        }
        let step_pc = dry_cpu.pc;
        min_pc = min_pc.min(step_pc);
        max_pc = max_pc.max(step_pc);
        match dry_cpu.step(&mut dry_bus) {
            m68k::StepResult::Ok { .. } => {
                if dry_bus.overflowed {
                    return DryRunOutcome::Unsafe;
                }
            }
            m68k::StepResult::AlineTrap { opcode } => {
                if dry_bus.overflowed {
                    return DryRunOutcome::Unsafe;
                }
                if opcode == 0xA975 && dry_cpu.ppc == trap_pc {
                    if dry_cpu.a(7) != sp || (dry_cpu.get_sr() & 0xFF00) != (base_cpu.sr & 0xFF00) {
                        return DryRunOutcome::Unsafe;
                    }
                    return DryRunOutcome::Looped {
                        cpu: CpuArchitecturalSnapshot::capture(dry_cpu),
                        writes: dry_bus.sorted_writes(),
                        loop_range: (min_pc, max_pc),
                    };
                }
                return DryRunOutcome::Unsafe;
            }
            _ => return DryRunOutcome::Unsafe,
        }
    }
    if let Some((lo_pc, hi_pc)) = loop_range {
        if dry_cpu.pc < lo_pc || dry_cpu.pc > hi_pc {
            return DryRunOutcome::Exited {
                cpu: CpuArchitecturalSnapshot::capture(dry_cpu),
                writes: dry_bus.sorted_writes(),
            };
        }
    }
    DryRunOutcome::Unsafe
}

fn writes_match_effective(
    bus: &crate::memory::MacMemoryBus,
    a: &[(u32, u8)],
    b: &[(u32, u8)],
) -> bool {
    let read_eff = |overlay: &[(u32, u8)], addr: u32| -> u8 {
        overlay
            .binary_search_by_key(&addr, |&(k, _)| k)
            .map(|i| overlay[i].1)
            .unwrap_or_else(|_| crate::memory::MemoryBus::read_byte(bus, addr))
    };
    a.iter().all(|&(addr, val)| read_eff(b, addr) == val)
        && b.iter().all(|&(addr, val)| read_eff(a, addr) == val)
}

/// Maximum number of consecutive ticks checked exhaustively by the speculative
/// `_TickCount` evaluator (60 simulated seconds). Checking every tick in the
/// interval avoids any monotonicity assumption on the loop predicate or
/// intermediate-tick side effects.
const SPECULATIVE_SPIN_MAX_TICKS: u32 = 3_600;

/// Speculatively evaluate a `_TickCount` spin-wait loop directly on the 68K
/// ISA (without mutating guest RAM or CPU state) and return the exact first
/// tick in `(now, now + scan_limit]` at which the loop exits (or `tick_cap`
/// when every tick in `(now, cap]` is proven pure and bisimilar).
///
/// Replaces all hardcoded `_TickCount` opcode templates (A–I) with one
/// ISA-faithful bounded sequential bisimulation proof (zero monotonicity
/// assumptions):
/// 1. At `now`, two consecutive passes must loop back to `trap_pc` idempotently.
/// 2. Every tick `t` in `now + 1 ..= now + scan_limit` is evaluated
///    sequentially by threading both the resulting CPU state and cumulative
///    memory overlay `(cur_cpu, cur_writes)`:
///    - Any spinning tick `t` must itself be 2-pass idempotent.
///    - On the first tick `t` that exits `loop_range`, exiting directly from
///      the live starting state `(start, &[])` must produce the exact same CPU
///      state and effective RAM values as exiting from `(cur_cpu, cur_writes)`,
///      automatically rejecting any intermediate-tick register or persistent
///      RAM mutation (while allowing overwritten frame locals like Template G).
///    - If `tick_cap` is reached while every tick in `(now, cap]` stayed
///      idempotently in the loop, jumping directly from `(start, &[])` to `cap`
///      must match `(cur_cpu, cur_writes)`.
pub(crate) fn find_speculative_tickcount_exit_tick(
    dry_cpu: &mut m68k::CpuCore,
    live_cpu: &m68k::CpuCore,
    bus: &crate::memory::MacMemoryBus,
    pc_after_trap: u32,
    now: u32,
    tick_cap: Option<u32>,
) -> Option<u32> {
    let trap_pc = pc_after_trap.wrapping_sub(2);
    if crate::memory::MemoryBus::read_word(bus, trap_pc) != 0xA975 {
        return None;
    }
    let sp = live_cpu.a(7);
    if !bus.is_guest_address_writable(sp, 4) || !bus.is_guest_address_writable(0x016A, 4) {
        return None;
    }
    let sp_t = bus.translate_guest_address(sp);
    let tick_t = bus.translate_guest_address(0x016A);
    if sp_t.abs_diff(tick_t) < 4 {
        return None;
    }
    let scan_limit = match tick_cap {
        Some(cap) if cap <= now => return None,
        Some(cap) => cap.wrapping_sub(now).min(SPECULATIVE_SPIN_MAX_TICKS),
        None => SPECULATIVE_SPIN_MAX_TICKS,
    };

    let start = CpuArchitecturalSnapshot::capture(live_cpu);
    let cpu_type = live_cpu.cpu_type;

    // Pass 1 & 2 at `now`: verify it loops back to `_TickCount` idempotently.
    let DryRunOutcome::Looped {
        cpu: cpu1,
        writes: (w1, w1_len),
        loop_range,
    } = eval_tickcount_pass(
        dry_cpu,
        &start,
        cpu_type,
        bus,
        sp,
        trap_pc,
        pc_after_trap,
        now,
        &[],
        None,
    )
    else {
        return None;
    };
    let DryRunOutcome::Looped {
        cpu: cpu2,
        writes: (w2, w2_len),
        ..
    } = eval_tickcount_pass(
        dry_cpu,
        &cpu1,
        cpu_type,
        bus,
        sp,
        trap_pc,
        pc_after_trap,
        now,
        &w1[..w1_len],
        None,
    )
    else {
        return None;
    };
    if cpu2 != cpu1 || w2_len != w1_len || w2[..w2_len] != w1[..w1_len] {
        return None;
    }

    // Check every tick sequentially by threading `(cur_cpu, cur_writes)` so
    // non-monotone early exits (e.g. `elapsed == 3 || elapsed >= 8`) and
    // intermediate-tick RAM or register mutations can never be skipped.
    let mut cur_cpu = cpu1;
    let mut cur_w = w1;
    let mut cur_w_len = w1_len;
    for offset in 1..=scan_limit {
        let t = now.wrapping_add(offset);
        match eval_tickcount_pass(
            dry_cpu,
            &cur_cpu,
            cpu_type,
            bus,
            sp,
            trap_pc,
            pc_after_trap,
            t,
            &cur_w[..cur_w_len],
            Some(loop_range),
        ) {
            DryRunOutcome::Exited {
                cpu: exit_seq_cpu,
                writes: (exit_seq_w, exit_seq_len),
            } => {
                let DryRunOutcome::Exited {
                    cpu: exit_direct_cpu,
                    writes: (exit_direct_w, exit_direct_len),
                } = eval_tickcount_pass(
                    dry_cpu,
                    &start,
                    cpu_type,
                    bus,
                    sp,
                    trap_pc,
                    pc_after_trap,
                    t,
                    &[],
                    Some(loop_range),
                )
                else {
                    return None;
                };
                if exit_direct_cpu == exit_seq_cpu
                    && writes_match_effective(
                        bus,
                        &exit_direct_w[..exit_direct_len],
                        &exit_seq_w[..exit_seq_len],
                    )
                {
                    return Some(t);
                }
                return None;
            }
            DryRunOutcome::Looped {
                cpu: t_cpu1,
                writes: (t_w1, t_w1_len),
                ..
            } => {
                let DryRunOutcome::Looped {
                    cpu: t_cpu2,
                    writes: (t_w2, t_w2_len),
                    ..
                } = eval_tickcount_pass(
                    dry_cpu,
                    &t_cpu1,
                    cpu_type,
                    bus,
                    sp,
                    trap_pc,
                    pc_after_trap,
                    t,
                    &t_w1[..t_w1_len],
                    Some(loop_range),
                )
                else {
                    return None;
                };
                if t_cpu2 != t_cpu1 || t_w2_len != t_w1_len || t_w2[..t_w2_len] != t_w1[..t_w1_len]
                {
                    return None;
                }
                cur_cpu = t_cpu1;
                cur_w = t_w1;
                cur_w_len = t_w1_len;
            }
            DryRunOutcome::Unsafe => return None,
        }
    }

    // Reached `tick_cap` with every tick in `(now, cap]` verified idempotent:
    // confirm jumping directly from `(start, &[])` to `cap` produces the exact
    // same CPU and effective memory state as stepping through every tick.
    if let Some(cap) = tick_cap {
        if cap > now && cap.wrapping_sub(now) == scan_limit {
            let DryRunOutcome::Looped {
                cpu: dir_cpu,
                writes: (dir_w, dir_len),
                ..
            } = eval_tickcount_pass(
                dry_cpu,
                &start,
                cpu_type,
                bus,
                sp,
                trap_pc,
                pc_after_trap,
                cap,
                &[],
                Some(loop_range),
            )
            else {
                return None;
            };
            if dir_cpu == cur_cpu
                && writes_match_effective(bus, &dir_w[..dir_len], &cur_w[..cur_w_len])
            {
                return Some(cap);
            }
        }
    }
    None
}

/// An already-resident resource whose lookup was proven idempotent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct IdleResidentResource {
    pub(crate) resource_type: [u8; 4],
    pub(crate) resource_id: i16,
    pub(crate) file: u16,
    pub(crate) ptr: u32,
    pub(crate) handle: u32,
    pub(crate) handle_state: u8,
}

/// A Trap Manager lookup result, including protected chain links whose
/// privileged updates do not pass through the ordinary RAM write journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IdleTrapAddressQuery {
    pub(crate) key: u16,
    pub(crate) address: u32,
}

/// Guest ranges whose routing, presentation and sound-watch conditions must stay safe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IdleMemoryGuard {
    pub(crate) src: u32,
    pub(crate) dst: u32,
    pub(crate) count: u32,
}

/// Virtual-pass metadata carried alongside an active [`IdleCycleProbe`] so
/// that if the pass encounters a journal-complete non-quiescent trap (such as
/// a sound-status or device query), the live write journal can promote
/// directly into a [`super::virtual_idle::PassRecorder`] on pass 1 instead of
/// canceling two parking probes and re-probing a third time.
pub(crate) struct ProbeVirtualTracking {
    pub(crate) start_instructions: u64,
    pub(crate) executed: u64,
    pub(crate) extra_units: Vec<(u64, i64)>,
    pub(crate) reads_event_queue: bool,
    pub(crate) reads_toolbox_events: bool,
    pub(crate) browser_bounded: bool,
    pub(crate) native_returns: Vec<u32>,
    pub(crate) native_call_count: usize,
    pub(crate) eligible: bool,
}

pub(crate) struct IdleCycleProbe {
    pub(crate) trap_pc: u32,
    pub(crate) tick: u32,
    pub(crate) cpu: CpuArchitecturalSnapshot,
    pub(crate) host: IdleCycleHostSnapshot,
    /// Host state at a deferred slice exit, checked before guest execution resumes.
    pub(crate) slice_host: Option<IdleCycleHostSnapshot>,
    pub(crate) resources: Vec<IdleResidentResource>,
    pub(crate) trap_queries: Vec<IdleTrapAddressQuery>,
    pub(crate) memory_guards: Vec<IdleMemoryGuard>,
    pub(crate) menus: Vec<crate::trap::menu::IdleMenuProof>,
    /// Application-defined events (`app1Evt..=app3Evt`) posted via plain
    /// `PostEvent` (`$A02F`) during this probe that have not yet been dequeued
    /// by a matching `GetNextEvent`/`WaitNextEvent`.
    pub(crate) self_posted_events: Vec<crate::trap::dispatch::QueuedEvent>,
    /// Same-site arrivals observed since the probe began without matching
    /// the starting CPU state. A wait cycle may have a small period (EV
    /// Override's crawl alternates two polled keycodes through D5, a
    /// strict period-2 cycle); the proof closes when an arrival matches
    /// the probe's origin with the write journal -- kept open across the
    /// whole period -- restored, and aborts past `IDLE_CYCLE_MAX_PERIOD`.
    pub(crate) arrivals: u8,
    /// Tick budget when the probe began, so a closing cycle knows the
    /// instruction units one pass costs.
    pub(crate) budget: i32,
    /// Unified virtual-idle tracking for single-pass promotion on
    /// journal-complete non-quiescent traps.
    pub(crate) virtual_pass: Option<ProbeVirtualTracking>,
}

/// A same-site pass that returned to its origin CPU state having changed
/// only a few words of RAM, awaiting a verification pass with those words
/// watched (see `verified_idle_counter`).
pub(crate) struct IdleCounterCandidate {
    pub(crate) trap_pc: u32,
    pub(crate) tick: u32,
    pub(crate) changes: Vec<(u32, u32, u32)>,
    pub(crate) units: i32,
    pub(crate) watch_start: u32,
    pub(crate) watch_end: u32,
}

/// Compute the `[start, end)` access-watch range covering every byte of any
/// 1-, 2-, or 4-byte counter that contains the bytes modified by `changes`.
/// Watching 3 bytes before the first changed byte and 3 bytes after the last
/// ensures 2-byte-aligned 32-bit counters (whose unchanged high word sits
/// outside the changed 4-byte aligned word) are watched in full.
pub(crate) fn idle_counter_watch_span(changes: &[(u32, u32, u32)]) -> Option<(u32, u32)> {
    let mut first = u32::MAX;
    let mut last_excl = 0u32;
    for &(word, old, new) in changes {
        for i in 0..4u32 {
            let shift = 24 - 8 * i;
            if ((old >> shift) & 0xFF) != ((new >> shift) & 0xFF) {
                let addr = word.checked_add(i)?;
                first = first.min(addr);
                last_excl = last_excl.max(addr.checked_add(1)?);
            }
        }
    }
    (first < last_excl).then(|| (first.saturating_sub(3), last_excl.saturating_add(3)))
}

/// A loop counter proven to be touched only by one add- or
/// subtract-immediate instruction per pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IdleCounter {
    pub(crate) address: u32,
    pub(crate) width: u32,
    pub(crate) step: u32,
}

/// Whether two passes changed the same words by the same amounts.
pub(crate) fn same_idle_steps(a: &[(u32, u32, u32)], b: &[(u32, u32, u32)]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(&(wa, oa, na), &(wb, ob, nb))| {
            wa == wb && na.wrapping_sub(oa) == nb.wrapping_sub(ob)
        })
}

/// Operand width of an ADDQ, SUBQ, ADDI or SUBI whose destination is a
/// memory operand, the only instructions admitted to update an idle
/// counter: each reads its destination, writes the sum back and sets flags,
/// and touches nothing else. M68000 Programmer's Reference Manual (1992),
/// pp. 4-4, 4-9, 4-174, 4-179.
pub(crate) fn add_immediate_to_memory_width(opcode: u16) -> Option<u32> {
    let size = (opcode >> 6) & 3;
    let mode = (opcode >> 3) & 7;
    let reg = opcode & 7;
    let add_quick = opcode & 0xF000 == 0x5000;
    let add_immediate = matches!(opcode & 0xFF00, 0x0400 | 0x0600);
    let memory = matches!(mode, 2..=6) || (mode == 7 && reg <= 1);
    ((add_quick || add_immediate) && size != 3 && memory).then(|| [1, 2, 4][size as usize])
}

/// Decide from a verification pass's watched accesses whether the words a
/// pass changes form one counter that nothing but its own update reads:
/// every access overlapping the counter comes from the same add/subtract-
/// immediate instruction, which first reads its whole operand and then writes
/// within it (the bus may store only the bytes that changed), and the operand
/// covers every changed byte. Accesses completely disjoint from the counter's
/// byte range (such as reads of an adjacent struct field sharing the same
/// 4-byte aligned word or watch window) are ignored. `old_and_new_byte` gives
/// each byte's value before and after the pass (from the journal) so the
/// per-pass step can be recovered.
#[cfg(test)]
pub(crate) fn verified_idle_counter(
    hits: &[crate::memory::AccessHit],
    changes: &[(u32, u32, u32)],
    opcode_at: impl Fn(u32) -> u16,
    old_and_new_byte: impl Fn(u32) -> (u8, u8),
) -> Option<IdleCounter> {
    verified_idle_counter_in_watch(hits, changes, None, opcode_at, old_and_new_byte)
}

/// Same as `verified_idle_counter`, additionally requiring the inferred
/// counter `[address, address + width)` to lie completely inside `watch` so
/// every byte of the counter (including unchanged high bytes of a 2-byte-
/// aligned 32-bit counter) is guaranteed to have been observed.
pub(crate) fn verified_idle_counter_in_watch(
    hits: &[crate::memory::AccessHit],
    changes: &[(u32, u32, u32)],
    watch: Option<(u32, u32)>,
    opcode_at: impl Fn(u32) -> u16,
    old_and_new_byte: impl Fn(u32) -> (u8, u8),
) -> Option<IdleCounter> {
    use crate::memory::AccessSource;
    let overlaps = |hit: &crate::memory::AccessHit, start: u32, end: u64| {
        hit.len > 0 && u64::from(hit.address) < end && u64::from(hit.address) + u64::from(hit.len) > u64::from(start)
    };
    let covers_changes = |address: u32, width: u32| {
        changes.iter().all(|&(word, old, new)| {
            (0..4).all(|i| {
                let shift = 24 - 8 * i;
                (old >> shift) & 0xFF == (new >> shift) & 0xFF
                    || (address..address.saturating_add(width)).contains(&(word + i))
            })
        })
    };
    let mut candidate_read: Option<(usize, &crate::memory::AccessHit)> = None;
    for (idx, hit) in hits.iter().enumerate() {
        if hit.write {
            continue;
        }
        let AccessSource::Instruction(pc) = hit.source else {
            continue;
        };
        if add_immediate_to_memory_width(opcode_at(pc)) != Some(hit.len) {
            continue;
        }
        let Some(end_u32) = hit.address.checked_add(hit.len) else {
            continue;
        };
        if let Some((watch_start, watch_end)) = watch {
            if hit.address < watch_start || end_u32 > watch_end {
                continue;
            }
        }
        if !covers_changes(hit.address, hit.len) {
            continue;
        }
        if candidate_read.is_some() {
            return None;
        }
        candidate_read = Some((idx, hit));
    }
    let (read_idx, read) = candidate_read?;
    let (address, width) = (read.address, read.len);
    let end = u64::from(address) + u64::from(width);
    let mut saw_write = false;
    for (idx, hit) in hits.iter().enumerate() {
        if idx == read_idx {
            continue;
        }
        if !overlaps(hit, address, end) {
            if hit.write && hit.source == read.source {
                return None;
            }
            continue;
        }
        let inside_write = idx > read_idx
            && hit.write
            && hit.source == read.source
            && hit.address >= address
            && u64::from(hit.address) + u64::from(hit.len) <= end;
        if !inside_write {
            return None;
        }
        saw_write = true;
    }
    if !saw_write {
        return None;
    }
    let (mut old, mut new) = (0u32, 0u32);
    for i in 0..width {
        let (o, n) = old_and_new_byte(address + i);
        old = (old << 8) | u32::from(o);
        new = (new << 8) | u32::from(n);
    }
    let mask = if width == 4 { u32::MAX } else { (1 << (8 * width)) - 1 };
    let step = new.wrapping_sub(old) & mask;
    (step != 0).then_some(IdleCounter { address, width, step })
}

/// How many more passes may add `step` to a counter now holding `value`
/// while every one of them sets the same condition codes as the pass just
/// observed: the results stay nonzero, on the same side of the sign bit,
/// and never carry or borrow out of `width` bytes.
pub(crate) fn passes_with_unchanged_flags(value: u32, step: u32, width: u32) -> u32 {
    let mask = if width == 4 { u32::MAX } else { (1u32 << (8 * width)) - 1 };
    let sign = 1u32 << (8 * width - 1);
    let (value, step) = (value & mask, step & mask);
    if step & sign == 0 {
        // Adding: the observed pass computed value from value - step.
        let Some(previous) = value.checked_sub(step) else {
            return 0;
        };
        if value == 0 || previous & sign != value & sign {
            return 0;
        }
        let limit = if value & sign == 0 { sign - 1 } else { mask };
        (limit - value) / step
    } else {
        // Subtracting `magnitude` each pass.
        let magnitude = (mask - step) + 1;
        let previous = u64::from(value) + u64::from(magnitude);
        if previous > u64::from(mask) || (previous as u32) & sign != value & sign {
            return 0;
        }
        let floor = if value & sign == 0 { 1 } else { sign };
        if value < floor {
            return 0;
        }
        (value - floor) / magnitude
    }
}

/// Longest wait-cycle period the exact-state prover will chase. Period-2
/// covers the measured EV Override crawl; 4 leaves headroom without
/// letting genuinely progressing loops hold a write journal open long.
pub(crate) const IDLE_CYCLE_MAX_PERIOD: u8 = 4;

/// Probes the prover will start at one poll site within one tick. A genuine
/// wait proves on its first probe (or its second, when the loop's first
/// iteration still carries setup); a site whose probes keep failing on
/// changed memory or CPU state is polling while it works. Without a budget
/// such a site re-arms a fresh write journal on every arrival -- EV
/// Override's boot started 928,781 probes in 17 s, 926,295 of them failing
/// on memory -- and each journal costs a hash insert per store plus fastmem
/// withdrawn for the whole core. Past the budget the site is left alone
/// until the tick changes.
pub(crate) const IDLE_CYCLE_MAX_PROBES_PER_TICK: u8 = 2;

/// Host-side Event Manager inputs that are not stored in guest RAM. A proven
/// idle cycle may remain parked across frontend calls only while these inputs
/// are unchanged and the Event Manager still has no deliverable event.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct IdleCycleHostSnapshot {
    /// Exact event-queue contents, including pending menu-bar invalidation.
    /// A mask-excluded event can remain queued across an identity proof, but
    /// any added, removed or changed event must revoke it.
    pub(crate) event_queue: crate::event_queue::EventQueue,
    pub(crate) os_event_queue_published: bool,
    pub(crate) os_event_queue_nodes: Vec<(u32, crate::trap::dispatch::QueuedEvent)>,
    pub(crate) task: crate::execution_kernel::ExecutionTaskId,
    pub(crate) trap_table_profile: Option<crate::trap::dispatch::TrapTableProfile>,
    pub(crate) mouse_pos: (i16, i16),
    pub(crate) mouse_button: bool,
    pub(crate) cursor: crate::process_context::ProcessCursorState,
    pub(crate) key_map: [u8; 16],
    /// Repeat identity and deadline must invalidate retained input proofs.
    pub(crate) key_repeat: Option<crate::process_context::ProcessKeyRepeatState>,
    pub(crate) caps_lock_physically_pressed: bool,
    /// Host mirror of the guest window chain, read by the admitted Window
    /// Manager queries. Every mutation of it is also written into the guest
    /// chain (journaled), so this is belt-and-braces: a parked cycle must
    /// not resume across a reordering the journal somehow missed.
    pub(crate) window_list: Vec<u32>,
    /// IsDialogEvent consults the front window and dialog membership held by
    /// the dispatcher. Preserve both across a recorded or parked cycle.
    pub(crate) front_window: u32,
    pub(crate) dialog_windows: Vec<u32>,
    /// Declining adapters on the IsDialogEvent path can sync QuickDraw
    /// mirrors and retire a manager return before the handler runs.
    pub(crate) guest_calls_idle: bool,
    pub(crate) quickdraw_attached: bool,
    pub(crate) quickdraw_port_known: bool,
    /// A native menu selection staged for MenuSelect. It is always paired
    /// with a pending event the resume gate sees; recorded here so the
    /// pairing is not the only thing standing between it and a proof.
    pub(crate) pending_native_menu_selection: Option<(i16, i16)>,
    /// Each sound channel's activity, which decides whether SndDoCommand
    /// queues a command or executes it. Playback ends only in frame-boundary
    /// audio servicing, so a parked cycle must not resume across a change.
    pub(crate) sound_channels_busy: Vec<(u32, bool)>,
    /// All host inputs to the admitted SndChannelStatus query.
    pub(crate) sound_channel_status: Vec<(u32, bool, bool, bool)>,
    /// PBGetVInfo reads these host-side volume and working-directory records.
    pub(crate) volumes: Vec<crate::process_context::ProcessVfsVolumeRecord>,
    pub(crate) working_directories: std::collections::HashMap<i16, crate::process_context::ProcessWorkingDirectory>,
    pub(crate) app_wd_refnum: i16,
    pub(crate) current_port: u32,
    pub(crate) current_gdevice: u32,
    pub(crate) main_gdevice_handle: u32,
    pub(crate) screen_mode: (u32, u32, u16, u16, u16),
    pub(crate) draw_state: crate::trap::dispatch::PortDrawState,
    pub(crate) port_draw_states: crate::fast_hash::FastHashMap<u32, crate::trap::dispatch::PortDrawState>,
    pub(crate) qddone_seen_ports: crate::fast_hash::FastHashSet<u32>,
    pub(crate) gworld_devices: crate::fast_hash::FastHashMap<u32, u32>,
    pub(crate) disposed_gworld_portbits: crate::fast_hash::FastHashMap<u32, crate::trap::dispatch::CachedCopyBitmapInfo>,
    pub(crate) movie_state_snapshot: (i16, i16, Vec<(u32, bool, i32, i32, Option<u32>, Option<usize>)>),
}

impl IdleCycleHostSnapshot {
    pub(crate) fn capture(dispatcher: &TrapDispatcher) -> Self {
        let mut dialog_windows: Vec<_> = dispatcher.dialog_items.keys().copied().collect();
        dialog_windows.sort_unstable();
        Self {
            event_queue: dispatcher.event_queue.with_ref(Clone::clone),
            os_event_queue_published: dispatcher.os_event_queue_published,
            os_event_queue_nodes: dispatcher.os_event_queue_nodes.clone(),
            task: dispatcher.guest_calls.current_task(),
            trap_table_profile: dispatcher.trap_table_profile,
            mouse_pos: dispatcher.input_state.mouse_position(),
            mouse_button: dispatcher.input_state.mouse_button_pressed(),
            cursor: dispatcher.cursor_state.snapshot(),
            key_map: dispatcher.key_map_bytes(),
            key_repeat: dispatcher.input_state.key_repeat(),
            caps_lock_physically_pressed: dispatcher
                .input_state
                .caps_lock_physically_pressed(),
            window_list: dispatcher.window_list.to_vec(),
            front_window: dispatcher.front_window,
            dialog_windows,
            guest_calls_idle: dispatcher.guest_calls.is_empty(),
            quickdraw_attached: dispatcher.process_quickdraw_port_state_attached,
            quickdraw_port_known: dispatcher.known_port(*dispatcher.current_port),
            pending_native_menu_selection: dispatcher.pending_native_menu_selection.snapshot(),
            sound_channels_busy: dispatcher.sound_channels_busy(),
            sound_channel_status: dispatcher.sound_channel_status_snapshot(),
            volumes: dispatcher.vfs_volumes.to_vec(),
            working_directories: (*dispatcher.working_directories).clone(),
            app_wd_refnum: *dispatcher.app_wd_refnum,
            current_port: *dispatcher.current_port,
            current_gdevice: *dispatcher.current_gdevice,
            main_gdevice_handle: dispatcher.main_gdevice_handle,
            screen_mode: dispatcher.screen_mode,
            draw_state: dispatcher.current_draw_state(),
            port_draw_states: dispatcher.port_draw_states.clone(),
            qddone_seen_ports: dispatcher.qddone_seen_ports.clone(),
            gworld_devices: dispatcher.gworld_devices.clone(),
            disposed_gworld_portbits: dispatcher.disposed_gworld_portbits.clone(),
            movie_state_snapshot: dispatcher.movie_idle_snapshot(),
        }
    }
}

/// A complete null-event cycle that has already been proven to be an exact
/// identity operation. The bus write journal remains armed while the frontend
/// owns execution, so any guest-memory mutation invalidates the parked state
/// without hashing the whole emulated address space every frame.
pub(crate) struct ProvenIdleCycleSleep {
    pub(crate) trap_pc: u32,
    pub(crate) wake_tick: u32,
    pub(crate) tick: u32,
    pub(crate) cpu: CpuArchitecturalSnapshot,
    pub(crate) host: IdleCycleHostSnapshot,
    pub(crate) resources: Vec<IdleResidentResource>,
    pub(crate) trap_queries: Vec<IdleTrapAddressQuery>,
    pub(crate) memory_guards: Vec<IdleMemoryGuard>,
    pub(crate) menus: Vec<crate::trap::menu::IdleMenuProof>,
}
