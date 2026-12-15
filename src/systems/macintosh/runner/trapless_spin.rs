//! Exact cycle detection for trapless 68K pure-RAM spin loops.
//!
//! Some classic 68K applications wait for a VBL, Time Manager, or sound
//! completion callback by polling a RAM flag in a tight loop without calling
//! any Toolbox trap (e.g. `while (IsMusicPlaying()) {}`). Because no A-line
//! trap executes inside the loop, trap-anchored idle detectors never observe
//! it, and the guest burns its entire per-tick instruction budget spinning.
//!
//! When foreground 68K execution retires a full batch without hitting a trap,
//! this module arms a short, bounded write-journaled probe watching the
//! current PC (`anchor_pc`). If execution returns to `anchor_pc` within the
//! step/hit budget with:
//! - zero traps, interrupts, or exceptions,
//! - bit-for-bit identical [`CpuArchitecturalSnapshot`],
//! - zero net RAM changes (including zero out-of-RAM writes or journal
//!   overflow),
//! - unchanged presentation epoch and mouse position,
//! then the `K` instructions between entry and return form an exact identity
//! cycle. Because the 68K CPU is deterministic and nothing can mutate RAM
//! until the next VBL tick or M68k Time Manager boundary, skipping any whole
//! multiple `m * K` strictly before both boundaries (and the caller's step
//! budget) leaves the CPU and RAM in the exact state they would have reached
//! by executing those `m` iterations.

use super::idle::CpuArchitecturalSnapshot;

/// Consecutive trapless foreground instructions on one tick before the first
/// identity-cycle probe is attempted. Sized to one `BATCH_CHUNK` (8,192) so
/// normal trap-driven code never probes.
pub(super) const TRAPLESS_SPIN_FIRST_PROBE_STEPS: u32 = 8_192;

/// Maximum guest instructions a single trapless probe may run before giving up.
pub(super) const TRAPLESS_SPIN_PROBE_MAX_STEPS: u32 = 2_048;

/// Maximum times `anchor_pc` may be revisited during one probe. Allowing
/// multiple hits lets a probe that starts inside a short inner helper loop
/// (such as a 6-channel scan inside `IsMusicPlaying`) still close the outer
/// identity cycle without requiring the anchor to land at the outer header.
pub(super) const TRAPLESS_SPIN_PROBE_MAX_HITS: u32 = 16;

/// Per-tick backoff tracker for trapless spin-loop probing.
///
/// After a failed probe (e.g., during genuine compute such as decompression or
/// software rendering), the threshold quadruples (`8k -> 32k -> 128k -> 512k`),
/// capping probe overhead to at most 3 short probes (<1.5%) across a 415k-step
/// pure-compute tick.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct TraplessSpinDetector {
    tick: u32,
    trapless_steps: u32,
    next_probe_steps: u32,
}

impl TraplessSpinDetector {
    pub(super) fn reset(&mut self) {
        self.trapless_steps = 0;
        self.next_probe_steps = TRAPLESS_SPIN_FIRST_PROBE_STEPS;
    }

    /// Record `steps` trapless foreground instructions retired on `tick`.
    pub(super) fn note_trapless_steps(&mut self, tick: u32, steps: u32) {
        if self.tick != tick || self.next_probe_steps == 0 {
            self.tick = tick;
            self.trapless_steps = 0;
            self.next_probe_steps = TRAPLESS_SPIN_FIRST_PROBE_STEPS;
        }
        self.trapless_steps = self.trapless_steps.saturating_add(steps);
    }

    /// Whether enough trapless foreground instructions have accumulated on
    /// `tick` to attempt an identity-cycle probe.
    pub(super) fn ready_to_probe(&self, tick: u32) -> bool {
        self.tick == tick
            && self.next_probe_steps > 0
            && self.trapless_steps >= self.next_probe_steps
    }

    /// Keep probing immediately on subsequent slices of `tick` after a proven
    /// skip so slice-bounded callers (e.g. 10,000-step audio-interleaved GUI
    /// slices) do not re-burn `TRAPLESS_SPIN_FIRST_PROBE_STEPS` on every slice.
    pub(super) fn note_skip_succeeded(&mut self, tick: u32) {
        self.tick = tick;
        self.trapless_steps = 1;
        self.next_probe_steps = 1;
    }

    /// Back off after an unsuccessful probe on `tick`.
    pub(super) fn note_probe_failed(&mut self, tick: u32) {
        if self.tick != tick {
            self.tick = tick;
            self.trapless_steps = 0;
            self.next_probe_steps = TRAPLESS_SPIN_FIRST_PROBE_STEPS;
            return;
        }
        let base = self
            .next_probe_steps
            .max(self.trapless_steps)
            .max(TRAPLESS_SPIN_FIRST_PROBE_STEPS);
        self.next_probe_steps = base.saturating_mul(4);
    }
}

/// Capture the architectural CPU state for a trapless cycle check, zeroing
/// internal per-instruction scratch (`dar_save`, `sr_save`, `ppc`, `ir`) that
/// is overwritten at the start of every instruction and differs when
/// `begin_write_probe()` disables fastmem (matching `change_of_flow` in
/// [`CpuArchitecturalSnapshot::capture`]).
pub(super) fn capture_trapless_cpu_snapshot(cpu: &m68k::CpuCore) -> CpuArchitecturalSnapshot {
    let mut snap = CpuArchitecturalSnapshot::capture(cpu);
    snap.dar_save = [0; 16];
    snap.sr_save = 0;
    snap.ppc = 0;
    snap.ir = 0;
    snap
}

/// Active write-journaled probe for a trapless 68K identity cycle.
#[derive(Debug, Clone)]
pub(super) struct TraplessSpinProbe {
    pub(super) anchor_pc: u32,
    pub(super) anchor_cpu: CpuArchitecturalSnapshot,
    pub(super) write_probe_generation: u64,
    pub(super) presentation_epoch: Option<u64>,
    pub(super) previous_mouse: u32,
    pub(super) steps_taken: u32,
    pub(super) hits: u32,
}

/// Compute how many whole-cycle instruction units (`m * cycle_len`) can be
/// skipped safely without crossing:
/// 1. the current tick's remaining `tick_budget` (leaving at least 1 unit so
///    the tick boundary runs normally),
/// 2. the caller's `remaining_steps` budget (leaving at least 1 step so
///    audio-interleaved GUI/headless slices preserve exact sample alignment),
///    and
/// 3. the next active M68k Time Manager task (`next_m68k_timer_subtick`), if
///    any.
pub(super) fn allowed_trapless_skip_units(
    cycle_len: u32,
    tick_budget: i32,
    remaining_steps: usize,
    instructions_per_tick: u32,
    guest_tick: u32,
    next_m68k_timer_subtick: Option<u64>,
) -> usize {
    if cycle_len == 0 || tick_budget <= 1 || remaining_steps <= 1 {
        return 0;
    }
    let cycle = u64::from(cycle_len);
    let budget_limit = (tick_budget - 1) as u64;
    let step_limit = (remaining_steps - 1) as u64;
    let mut passes = budget_limit.min(step_limit) / cycle;
    if let Some(due) = next_m68k_timer_subtick {
        // Stay strictly before the task's subtick, matching
        // `FixtureRunner::try_skip_counted_idle_passes`.
        let per_tick = i128::from(instructions_per_tick.max(1));
        let tick_base = u64::from(guest_tick) * 1_000_000;
        let room = i128::from(due.saturating_sub(tick_base)) * per_tick - 1;
        let elapsed = per_tick - i128::from(tick_budget);
        let allowed = (room - elapsed * 1_000_000).div_euclid(i128::from(cycle_len) * 1_000_000);
        let timer_passes = allowed.clamp(0, i128::from(u64::MAX)) as u64;
        passes = passes.min(timer_passes);
    }
    usize::try_from(passes.saturating_mul(cycle)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detector_triggers_at_threshold_and_backs_off_quadratically() {
        let mut detector = TraplessSpinDetector::default();
        detector.note_trapless_steps(10, 4_096);
        assert!(!detector.ready_to_probe(10));
        detector.note_trapless_steps(10, 4_096);
        assert!(detector.ready_to_probe(10));
        detector.note_probe_failed(10);
        // Backed off to 32_768 on tick 10.
        detector.note_trapless_steps(10, 16_384);
        assert!(!detector.ready_to_probe(10));
        detector.note_trapless_steps(10, 8_192);
        assert!(detector.ready_to_probe(10));
        detector.note_probe_failed(10);
        // Backed off to 131_072 on tick 10.
        detector.note_trapless_steps(10, 65_536);
        assert!(!detector.ready_to_probe(10));
        // Successful skip re-arms immediately on the same tick.
        detector.note_skip_succeeded(10);
        assert!(detector.ready_to_probe(10));
        assert!(!detector.ready_to_probe(11));
        // New tick resets to the initial 8,192 threshold.
        detector.note_trapless_steps(11, 4_096);
        assert!(!detector.ready_to_probe(11));
        detector.note_trapless_steps(11, 4_096);
        assert!(detector.ready_to_probe(11));
    }

    #[test]
    fn allowed_skip_units_preserves_exact_cycle_phase_and_boundaries() {
        // Cycle length 72, budget 1000, plenty of remaining steps, no timer.
        // max_units = 999 -> floor(999 / 72) * 72 = 13 * 72 = 936, leaving 64 >= 1.
        assert_eq!(
            allowed_trapless_skip_units(72, 1_000, 5_000, 415_628, 600, None),
            936
        );
        // Caller remaining_steps tighter than tick_budget.
        // step_limit = 299 -> floor(299 / 72) * 72 = 4 * 72 = 288.
        assert_eq!(
            allowed_trapless_skip_units(72, 10_000, 300, 415_628, 600, None),
            288
        );
        // Boundary conditions: zero cycle or budget <= 1 skips nothing.
        assert_eq!(
            allowed_trapless_skip_units(0, 10_000, 10_000, 415_628, 600, None),
            0
        );
        assert_eq!(
            allowed_trapless_skip_units(72, 1, 10_000, 415_628, 600, None),
            0
        );
        assert_eq!(
            allowed_trapless_skip_units(72, 10_000, 1, 415_628, 600, None),
            0
        );
    }

    #[test]
    fn allowed_skip_units_stops_strictly_before_m68k_timer_due_subtick() {
        // per_tick = 100_000, tick = 10 -> tick_base = 10_000_000.
        // tick_budget = 90_000 -> elapsed = 10_000 (subtick = 10_100_000).
        // Timer due at subtick 10_250_000 (elapsed 25_000 -> room 15_000 units).
        // Strictly before 25_000 => max advance 14_999 -> floor(14_999 / 100) * 100 = 14_900.
        assert_eq!(
            allowed_trapless_skip_units(100, 90_000, 90_000, 100_000, 10, Some(10_250_000)),
            14_900
        );
        // Already-due timer skips nothing.
        assert_eq!(
            allowed_trapless_skip_units(100, 90_000, 90_000, 100_000, 10, Some(10_100_000)),
            0
        );
    }
}
