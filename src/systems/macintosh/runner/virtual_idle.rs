//! Skipping passes of a proven idle cycle without changing anything the
//! guest, the runner or the frame driver can observe.
//!
//! A proven cycle returns to the same CPU state with every byte it writes
//! restored, so executing another pass changes nothing but time. Parking to
//! the next tick (`ProvenIdleCycleSleep`) saves that time for the cycles it
//! has always covered, but it ends CPU slices at different points than
//! executing them would, and the frame drivers mix audio and run Sound
//! Manager callbacks at slice boundaries. Cycles newly admitted to the proof
//! instead take a *virtual cursor*:
//!
//! 1. At a poll site where the exact-cycle prover that parks cycles has
//!    given up for the tick, one pass is observed at full speed and recorded
//!    as it runs ([`RecordedPass`]: its steps, the tick units each trap adds,
//!    and the starting value of every word it writes). It is kept only if it
//!    returns to its starting CPU state with every written word restored,
//!    calls only admitted traps, runs no interrupt code, leaves that
//!    prover's state untouched, and accounts for itself exactly: every
//!    counted step executed, and the budget it spent equal to those steps
//!    plus its traps' units. The prover itself is not changed: it still
//!    decides every park exactly as before, and a cycle it leaves alone for
//!    a whole pass is one it leaves alone for the rest of the tick (its
//!    per-site state is keyed by the tick), so skipping those passes skips
//!    only no-ops of its own.
//! 2. The real CPU then stays at the pass start while the slice advances a
//!    cursor through the recording. The slice reports exactly the steps it
//!    would have executed and charges exactly their units; the cursor stops
//!    before the tick boundary and before a Time Manager task falls due.
//! 3. Before anything could observe the CPU or change what the loop reads --
//!    a callback, pending interrupt work, changed input, the tick boundary,
//!    and in any case the end of the slice -- the cursor *materializes*:
//!    memory returns to the pass start, the steps up to the cursor execute
//!    for real without being counted again, and execution continues from
//!    the exact state. Code outside the slice loop therefore never sees a
//!    virtual cursor (a sound callback entered between slices saves the CPU
//!    as the context it returns to), and the next slice observes afresh.

use super::*;

/// Observations a poll site may start per tick without one being recorded.
/// A recorded one resets the count: carried across slices, it is resumed
/// rather than observed again, so only sites that keep failing are capped.
const VIRTUAL_IDLE_FAILED_ATTEMPTS_PER_TICK: u8 = 3;

/// Maximum exponential backoff shift (64 ticks, ~1.07s) for a site whose
/// pass observations keep failing without producing a recorded cycle.
const VIRTUAL_IDLE_MAX_BACKOFF_SHIFT: u8 = 6;

/// Per-site failed observation tracking and cross-tick cooldown for
/// [`FixtureRunner::pass_recorder`].
/// Maximum number of per-tick retries refunded when a poll-anchor recording
/// fails solely because the parking prover is still settling across sibling
/// poll sites in the same loop (or preempted the journal to probe one).
const VIRTUAL_IDLE_MAX_PROVER_SETTLE_RETRIES: u8 = 24;

#[derive(Clone, Copy, Default)]
pub(crate) struct VirtualIdleSiteAttempt {
    pub(crate) site: u32,
    pub(crate) tick: u32,
    pub(crate) tick_failures: u8,
    pub(crate) prover_settle_retries: u8,
    pub(crate) consecutive_failures: u8,
    pub(crate) backoff_shift: u8,
    pub(crate) retry_tick: u32,
}

/// Longest pass observed or recorded. Poll loops are a few hundred steps;
/// an observation still open well past that is following ordinary code
/// with the write journal (and so the slow store paths) armed.
const VIRTUAL_IDLE_MAX_PASS_STEPS: u64 = 1 << 13;

/// Traps a recorded pass may call: the parking prover’s set outside UI tracking,
/// plus pure transforms and save/restore pairs whose effects are all
/// journaled guest writes or stack results. The additions are withheld
/// during Toolbox UI tracking, whose frames end on tracking refires rather
/// than instruction counts.
pub(crate) fn virtual_idle_trap_is_journal_complete(
    opcode: u16,
    null_event: bool,
    system_task_idle: bool,
    sound_command_rejected: bool,
    selector: u32,
    ui_tracking: bool,
) -> bool {
    // Point operations are safe for exact parking, but the virtual recorder
    // must still stop at them during Toolbox tracking refires.
    if ui_tracking && matches!(canonical_trap_number(opcode), (true, 0x007E..=0x0081)) {
        return false;
    }
    idle_cycle_trap_is_journal_complete(
        opcode,
        null_event,
        system_task_idle,
        sound_command_rejected,
        selector,
        // This recorder lacks the pre-dispatch menu-clear and DialogSelect
        // null-event facts and does not track self-posted application events.
        // Keep both in the exact parking prover only.
        false,
        false,
    ) || (!ui_tracking
        && canonical_trap_number(opcode) == (true, 0x0000)
        // SndChannelStatus writes only journaled guest memory. Its host
        // playback, queue, callback and pause dependencies are captured by
        // IdleCycleHostSnapshot. The virtual cursor preserves slice timing;
        // the parking prover must not admit this poll.
        && matches!(selector, 0x0010_0008 | 0x0510_0008))
        || (!ui_tracking
        && matches!(
            canonical_trap_number(opcode),
            // EqualRect .. Pt2Rect, EmptyRect (quickdraw.rs): operands from
            // the stack and the records it points to, results on the stack or
            // in VAR records. (AddPt..=EqualPt are already admitted by
            // `idle_cycle_trap_is_journal_complete`.)
            (true, 0x00A6..=0x00AC)
                | (true, 0x00AE)
                // BitAnd .. BitClr (toolbox.rs): pure bit arithmetic.
                | (true, 0x0058..=0x005F)
                // SetPort, GetPort, SetGDevice, GetGDevice: ThePort and
                // TheGDevice are journaled; the dispatcher mirrors are pure
                // functions of them and guest RAM.
                | (true, 0x0073)
                | (true, 0x0074)
                | (true, 0x0231)
                | (true, 0x0232)
                // ShieldCursor and ShowCursor can change the host cursor
                // level. The pass-start host snapshot includes the entire
                // cursor state, and a pass must restore it before recording.
                | (true, 0x0053)
                | (true, 0x0055)
                // CopyMask: stores destination pixels through the bus only.
                | (true, 0x0017)
        ))
}

/// These admitted traps read or consume the host OS event queue. In particular,
/// StillDown, Button, and FlushEvents inspect queued OS events even though they
/// are not GetNextEvent/WaitNextEvent polls and never see synthesized Toolbox
/// events (such as updateEvt or pending native menu selections).
fn virtual_idle_trap_reads_event_queue(opcode: u16) -> bool {
    event_manager_yield_trap(opcode)
        || matches!(
            canonical_trap_number(opcode),
            (true, 0x0173 | 0x0174) | (false, 0x0032)
        )
}

/// Admitted Toolbox Event Manager polls that can observe synthesized Toolbox
/// events (updateEvt, open-application high-level events, native menu events)
/// beyond the OS event queue itself.
fn virtual_idle_trap_reads_toolbox_events(opcode: u16) -> bool {
    event_manager_yield_trap(opcode)
}

/// The parking prover's state, which a recorded pass must leave unchanged.
#[derive(Clone, PartialEq)]
pub(crate) struct IdleProverState {
    probe: bool,
    counter: bool,
    sleep: bool,
    last_seen: Option<(u32, u32)>,
    other_site_arrivals: u8,
    sites: [IdleCycleSiteRecord; IDLE_CYCLE_SITE_SLOTS],
}

/// One pass of a proven idle cycle, recorded step by step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RecordedPass {
    /// Steps in the pass, as the runner counts them (instructions plus the
    /// opcode word of each A-line exit).
    pub(crate) steps: u64,
    /// Units a trap charges beyond its step, by the offset of that step.
    pub(crate) extra_units: Vec<(u64, i64)>,
    /// Every word the pass writes, with its value at the pass start.
    pub(crate) start_values: Vec<(u32, u32)>,
    /// The pass reads or consumes the host OS event queue.
    pub(crate) reads_event_queue: bool,
    /// The pass calls a Toolbox Event Manager poll that sees synthesized events.
    pub(crate) reads_toolbox_events: bool,
    /// Every trap in the pass may run within a browser CPU slice.
    pub(crate) browser_bounded: bool,
}

impl RecordedPass {
    /// Tick units charged by the first `offset` steps of a pass.
    pub(crate) fn units_to(&self, offset: u64) -> i64 {
        offset as i64
            + self
                .extra_units
                .iter()
                .take_while(|(at, _)| *at <= offset)
                .map(|(_, units)| *units)
                .sum::<i64>()
    }

    /// Tick units charged by the `count` steps after `offset` (which may
    /// run into later passes).
    pub(crate) fn units_after(&self, offset: u64, count: u64) -> i64 {
        let end = offset + count;
        let passes = (end / self.steps) as i64;
        passes * self.units_to(self.steps) + self.units_to(end % self.steps) - self.units_to(offset)
    }

    /// The most steps, up to `limit`, after `offset` whose units stay within
    /// `units`.
    pub(crate) fn steps_within(&self, offset: u64, limit: u64, units: i64) -> u64 {
        if units <= 0 {
            return 0;
        }
        let (mut low, mut high) = (0u64, limit);
        while low < high {
            let mid = low + (high - low).div_ceil(2);
            if self.units_after(offset, mid) <= units {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        low
    }
}

/// A pass being observed from a poll site.
pub(crate) struct PassRecorder {
    pub(crate) prover: IdleProverState,
    /// Host mirrors must also return to their starting state.
    pub(crate) host: IdleCycleHostSnapshot,
    pub(crate) trap_pc: u32,
    pub(crate) tick: u32,
    pub(crate) cpu: CpuArchitecturalSnapshot,
    pub(crate) arrivals: u8,
    pub(crate) start_instructions: u64,
    /// Tick budget at the pass start.
    pub(crate) start_budget: i32,
    /// Steps the slice loop actually executed during the pass. Anything
    /// that advanced the instruction count without executing (a spin
    /// fast-forward) makes it fall short, and the pass is not recorded.
    pub(crate) executed: u64,
    /// `(offset, units)` for each trap that charged extra units.
    pub(crate) extra_units: Vec<(u64, i64)>,
    /// Event Manager polls, mouse-button queries, and FlushEvents read the host OS queue.
    pub(crate) reads_event_queue: bool,
    /// Toolbox Event Manager polls also observe synthesized Toolbox events.
    pub(crate) reads_toolbox_events: bool,
    pub(crate) browser_bounded: bool,
    /// Return PCs of trap-patch calls into native traps that were in flight
    /// when the pass began. A pass that starts or retires one is not a
    /// repeatable cycle; a call merely pending throughout it (a patch
    /// further up the guest's call stack) cannot retire during a skipped
    /// pass, because that takes executing its return PC.
    pub(crate) native_returns: Vec<u32>,
    pub(crate) native_call_count: usize,
}

/// A proven cycle whose passes are being skipped: the CPU is held at the
/// pass start while `offset` counts the steps taken into the current pass.
pub(crate) struct VirtualIdleCycle {
    pub(crate) tick: u32,
    pub(crate) pass: RecordedPass,
    pub(crate) offset: u64,
    pub(crate) host: IdleCycleHostSnapshot,
    pub(crate) start: PassStart,
}

/// The state a recorded pass starts from, beyond the memory it writes.
pub(crate) struct PassStart {
    pub(crate) trap_pc: u32,
    pub(crate) cpu: CpuArchitecturalSnapshot,
    pub(crate) prover: IdleProverState,
    pub(crate) native_returns: Vec<u32>,
    pub(crate) native_call_count: usize,
}

/// A recording carried across a slice boundary, with a write journal armed
/// from the end of that slice. When the next slice arrives back at the
/// pass start in the same tick and the whole machine provably equals the
/// recorded start, the cursor resumes without observing the pass again.
pub(crate) struct KeptIdleRecording {
    pub(crate) tick: u32,
    pub(crate) pass: RecordedPass,
    pub(crate) host: IdleCycleHostSnapshot,
    pub(crate) start: PassStart,
    /// The journal it armed (`MacMemoryBus::write_probe_generation`).
    pub(crate) journal: u64,
}

impl FixtureRunner {
    /// Whether a proven cycle may be recorded and skipped at all. Anything
    /// that watches individual instructions, a debugger, or address
    /// translation that the word rewrites do not model keeps executing.
    pub(crate) fn virtual_idle_allowed(&self) -> bool {
        self.virtual_idle_enabled
            && !per_instruction_diagnostics_active()
            && !trace_opcode_counts_enabled()
            && !trace_hot_pc_enabled()
            && self.debug_step_units_remaining().is_none()
            && self.bus.guest_ram_is_identity_mapped()
    }

    fn idle_prover_state(&self) -> IdleProverState {
        IdleProverState {
            probe: self.idle_cycle_probe.is_some(),
            counter: self.idle_counter.is_some(),
            sleep: self.idle_cycle_sleep.is_some(),
            last_seen: self.idle_cycle_last_seen,
            other_site_arrivals: self.idle_cycle_other_site_arrivals,
            sites: self.idle_cycle_sites,
        }
    }

    /// Whether the parking prover holds the write journal.
    fn idle_prover_owns_journal(&self) -> bool {
        self.idle_cycle_probe.is_some() || self.idle_cycle_sleep.is_some()
    }

    pub(crate) fn capture_probe_virtual_tracking(&self) -> Option<idle::ProbeVirtualTracking> {
        if !self.virtual_idle_allowed() || self.virtual_idle_cycle.is_some() {
            return None;
        }
        let native_call_count = self.native_trap_call_count();
        let native_returns = if native_call_count == 0 {
            Vec::new()
        } else {
            self.native_trap_return_pcs()
        };
        Some(idle::ProbeVirtualTracking {
            start_instructions: self.total_instructions,
            executed: 0,
            extra_units: Vec::new(),
            reads_event_queue: false,
            reads_toolbox_events: false,
            browser_bounded: true,
            native_returns,
            native_call_count,
            eligible: true,
        })
    }

    /// Promote an active parking probe directly into a `PassRecorder` when a
    /// non-quiescent trap is still journal-complete for `virtual_idle`. Keeps
    /// the bus's armed write journal open so the loop proves on pass 1 instead
    /// of burning two failed parking probes and re-probing a third time.
    pub(crate) fn try_promote_probe_to_virtual_recorder(
        &mut self,
        opcode: u16,
        null_event: bool,
        input_selector: u32,
    ) -> bool {
        if !self.virtual_idle_allowed()
            || self.virtual_idle_cycle.is_some()
            || self.pass_recorder.is_some()
            || self.idle_counter.is_some()
        {
            return false;
        }
        let can_promote = self.idle_cycle_probe.as_ref().is_some_and(|probe| {
            probe.slice_host.is_none()
                && probe.resources.is_empty()
                && probe.trap_queries.is_empty()
                && probe.memory_guards.is_empty()
                && probe.menus.is_empty()
                && probe.virtual_pass.as_ref().is_some_and(|vp| {
                    vp.eligible
                        && self.total_instructions.saturating_sub(vp.start_instructions)
                            <= VIRTUAL_IDLE_MAX_PASS_STEPS
                        && self.native_trap_call_count() == vp.native_call_count
                })
        });
        let flush_events_noop = self
            .idle_cycle_probe
            .as_ref()
            .is_some_and(|probe| probe.host.event_queue.is_empty())
            && self.dispatcher.event_queue.is_empty();
        if !can_promote
            || !self.virtual_pass_trap_is_plain_ignoring_journal(
                opcode,
                null_event,
                input_selector,
                flush_events_noop,
            )
            || self.bus.take_write_probe_overflow()
        {
            return false;
        }
        let Some(probe) = self.idle_cycle_probe.take() else {
            return false;
        };
        let Some(vp) = probe.virtual_pass else {
            self.idle_cycle_probe = Some(probe);
            return false;
        };
        self.mark_idle_cycle_site_busy(probe.trap_pc, probe.tick);
        let prover = self.idle_prover_state();
        self.pass_recorder = Some(Box::new(PassRecorder {
            prover,
            host: probe.host,
            trap_pc: probe.trap_pc,
            tick: probe.tick,
            cpu: probe.cpu,
            arrivals: probe.arrivals,
            start_instructions: vp.start_instructions,
            start_budget: probe.budget,
            executed: vp.executed,
            extra_units: vp.extra_units,
            reads_event_queue: vp.reads_event_queue,
            reads_toolbox_events: vp.reads_toolbox_events,
            browser_bounded: vp.browser_bounded,
            native_returns: vp.native_returns,
            native_call_count: vp.native_call_count,
        }));
        true
    }

    /// Start observing a pass from the poll site at `trap_pc`.
    fn begin_pass_recording(&mut self, trap_pc: u32, tick: u32, cpu: CpuArchitecturalSnapshot) {
        self.bus.begin_write_probe();
        self.pass_recorder = Some(Box::new(PassRecorder {
            prover: self.idle_prover_state(),
            host: IdleCycleHostSnapshot::capture(&self.dispatcher),
            trap_pc,
            tick,
            cpu,
            arrivals: 0,
            start_instructions: self.total_instructions,
            start_budget: self.tick_budget,
            executed: 0,
            extra_units: Vec::new(),
            reads_event_queue: false,
            reads_toolbox_events: false,
            browser_bounded: true,
            native_returns: self.native_trap_return_pcs(),
            native_call_count: self.native_trap_call_count(),
        }));
    }

    fn native_trap_call_count(&self) -> usize {
        self.dispatcher.pending_native_trap_call_count()
    }

    fn native_trap_return_pcs(&self) -> Vec<u32> {
        let mut pcs = Vec::new();
        self.dispatcher.append_pending_native_trap_return_pcs(&mut pcs);
        pcs.sort_unstable();
        pcs
    }

    pub(crate) fn cancel_pass_recording(&mut self) {
        if self.pass_recorder.take().is_some() && !self.idle_prover_owns_journal() {
            self.bus.cancel_write_probe();
        }
    }

    /// Check a trap dispatched during an observed pass: an unadmitted trap
    /// or outcome, a callback, a guest patch, or the parking prover taking
    /// the journal ends the observation.
    #[inline]
    pub(crate) fn record_pass_trap(
        &mut self,
        opcode: u16,
        null_event: bool,
        input_selector: u32,
        extra_units: i32,
    ) {
        if self.pass_recorder.is_none() && self.idle_cycle_probe.is_none() {
            return;
        }
        self.record_pass_trap_active(opcode, null_event, input_selector, extra_units);
    }

    #[inline(never)]
    fn record_pass_trap_active(
        &mut self,
        opcode: u16,
        null_event: bool,
        input_selector: u32,
        extra_units: i32,
    ) {
        if let Some((start_instructions, native_call_count)) = self
            .idle_cycle_probe
            .as_ref()
            .and_then(|probe| probe.virtual_pass.as_ref())
            .filter(|vp| vp.eligible)
            .map(|vp| (vp.start_instructions, vp.native_call_count))
        {
            // `note_idle_cycle_trap_result` already verified parking
            // quiescence (otherwise `idle_cycle_probe` would have been
            // promoted or canceled). Only check the virtual_idle-specific
            // restrictions here: step cap, native-return balance, no active
            // interrupt callback, and excluding parking-only `HiliteMenu(0)`.
            let offset = self.total_instructions.saturating_sub(start_instructions);
            let reads_event_queue = virtual_idle_trap_reads_event_queue(opcode);
            let reads_toolbox_events = virtual_idle_trap_reads_toolbox_events(opcode);
            let browser_bounded = self.dispatcher.last_trap_is_bounded_query(&self.bus);
            let plain = offset <= VIRTUAL_IDLE_MAX_PASS_STEPS
                && self.native_trap_call_count() == native_call_count
                && self.active_interrupt_callback.is_none()
                && canonical_trap_number(opcode) != (true, 0x0138);
            if let Some(vp) = self
                .idle_cycle_probe
                .as_mut()
                .and_then(|probe| probe.virtual_pass.as_mut())
            {
                vp.reads_event_queue |= reads_event_queue;
                vp.reads_toolbox_events |= reads_toolbox_events;
                vp.browser_bounded &= browser_bounded;
                if extra_units > 0 {
                    vp.extra_units.push((offset, i64::from(extra_units)));
                }
                if !plain {
                    vp.eligible = false;
                }
            }
            return;
        }
        let Some((start_instructions, native_call_count)) = self
            .pass_recorder
            .as_ref()
            .map(|r| (r.start_instructions, r.native_call_count))
        else {
            return;
        };
        let offset = self.total_instructions - start_instructions;
        let reads_event_queue = virtual_idle_trap_reads_event_queue(opcode);
        let reads_toolbox_events = virtual_idle_trap_reads_toolbox_events(opcode);
        let browser_bounded = self.dispatcher.last_trap_is_bounded_query(&self.bus);
        let plain = offset <= VIRTUAL_IDLE_MAX_PASS_STEPS
            && self.native_trap_call_count() == native_call_count
            && self.virtual_pass_trap_is_plain(opcode, null_event, input_selector);
        if !plain {
            self.cancel_pass_recording();
            return;
        }
        if let Some(recorder) = self.pass_recorder.as_deref_mut() {
            recorder.reads_event_queue |= reads_event_queue;
            recorder.reads_toolbox_events |= reads_toolbox_events;
            recorder.browser_bounded &= browser_bounded;
            if extra_units > 0 {
                recorder.extra_units.push((offset, i64::from(extra_units)));
            }
        }
    }

    fn virtual_pass_trap_is_plain(
        &self,
        opcode: u16,
        null_event: bool,
        input_selector: u32,
    ) -> bool {
        !self.idle_prover_owns_journal()
            && self.virtual_pass_trap_is_plain_ignoring_journal(
                opcode,
                null_event,
                input_selector,
                self.dispatcher.last_flush_events_noop,
            )
    }

    fn virtual_pass_trap_is_plain_ignoring_journal(
        &self,
        opcode: u16,
        null_event: bool,
        input_selector: u32,
        flush_events_noop: bool,
    ) -> bool {
        let sound_command_rejected = canonical_trap_number(opcode) == (true, 0x0003)
            && self.bus.read_word(self.m68k.cpu.core.a(7)) as i16 == SOUND_QUEUE_FULL;
        let ui_tracking = self.is_ui_tracking_active();
        let empty_flush_events = !ui_tracking
            && flush_events_noop
            && canonical_trap_number(opcode) == (false, 0x0032);
        self.active_interrupt_callback.is_none()
            && !(matches!(
                canonical_trap_number(opcode),
                (true, 0x0053 | 0x0055 | 0x0231 | 0x0232) | (false, 0x0032)
            )
                && self.dispatcher.has_native_trap_patch(&self.bus, opcode))
            && !self.idle_query_has_unsafe_dispatch(opcode)
            && (empty_flush_events
                || virtual_idle_trap_is_journal_complete(
                    opcode,
                    null_event,
                    !self.dispatcher.system_task_has_periodic_work(&self.bus),
                    sound_command_rejected,
                    input_selector,
                    ui_tracking,
                ))
    }

    /// An arrival at a poll site, after the parking prover has seen it.
    /// Closes a recording that returned to its starting state, or starts
    /// one here when the parking prover holds no journal.
    pub(crate) fn note_virtual_anchor_arrival(&mut self, trap_pc: u32) {
        self.note_virtual_anchor_arrival_inner(trap_pc, false);
    }

    pub(crate) fn note_virtual_device_anchor_arrival(&mut self, trap_pc: u32) {
        self.note_virtual_anchor_arrival_inner(trap_pc, true);
    }

    fn refund_prover_settle_attempt(&mut self, site: u32, tick: u32) {
        if let Some(entry) = self
            .virtual_idle_attempts
            .iter_mut()
            .find(|entry| entry.site == site && entry.tick == tick)
        {
            if entry.retry_tick == tick
                && entry.tick_failures > 0
                && entry.prover_settle_retries < VIRTUAL_IDLE_MAX_PROVER_SETTLE_RETRIES
            {
                entry.tick_failures -= 1;
                entry.consecutive_failures = entry.consecutive_failures.saturating_sub(1);
                entry.prover_settle_retries += 1;
            }
        }
    }

    fn note_virtual_anchor_arrival_inner(&mut self, trap_pc: u32, device_anchor: bool) {
        if self.pass_recorder.is_some() && self.idle_prover_owns_journal() {
            // The parking prover began a probe at another site and took the
            // journal. Do not burn this site's per-tick retry budget while the
            // parking prover is still settling across sibling poll sites.
            if let Some(recorder) = self.pass_recorder.take() {
                self.refund_prover_settle_attempt(recorder.trap_pc, recorder.tick);
            }
        }
        if !self.virtual_idle_allowed() || self.virtual_idle_cycle.is_some() {
            return;
        }
        // Poll sites are hit constantly, so the CPU snapshot is taken only
        // on the paths that compare or keep it.
        let tick = self.guest_tick();
        let snapshot = |runner: &Self| CpuArchitecturalSnapshot::capture(&runner.m68k.cpu.core);
        if self
            .virtual_idle_kept
            .as_ref()
            .is_some_and(|kept| kept.start.trap_pc == trap_pc || kept.tick != tick)
        {
            let kept = self.virtual_idle_kept.take().unwrap();
            if self.resume_kept_idle_recording(kept, tick, &snapshot(self)) {
                return;
            }
        }
        if let Some(recorder) = self.pass_recorder.as_ref() {
            if recorder.trap_pc != trap_pc || recorder.tick != tick {
                return;
            }
            if snapshot(self) != self.pass_recorder.as_ref().unwrap().cpu {
                let recorder = self.pass_recorder.as_mut().unwrap();
                recorder.arrivals += 1;
                if recorder.arrivals >= IDLE_CYCLE_MAX_PERIOD {
                    self.cancel_pass_recording();
                }
                return;
            }
            self.close_pass_recording(tick);
            return;
        }
        // Poll sites wait until the parking prover has given up for this
        // tick, so the two observers do not compete for the journal. Device
        // anchors are virtual-only and can begin without a parking probe.
        if self.idle_prover_owns_journal()
            || self.idle_counter.is_some()
            || (!device_anchor && !self.idle_cycle_site_is_busy(trap_pc, tick))
        {
            return;
        }
        // Failed observations per site, one slot per recent site (several poll
        // sites interleave within a tick). Device anchors bypass the parking
        // prover's per-site backoff, so back off repeatedly failing device
        // anchors across ticks instead of re-arming the write journal every
        // tick during active rendering. Poll anchors already wait for the
        // parking prover and must stay ready on the next tick.
        let slot = self
            .virtual_idle_attempts
            .iter()
            .position(|entry| entry.site == trap_pc)
            .unwrap_or_else(|| {
                self.virtual_idle_attempts
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, entry)| entry.tick)
                    .map(|(index, _)| index)
                    .unwrap()
            });
        let entry = self.virtual_idle_attempts[slot];
        let (tick_failures, prover_settle_retries, consecutive_failures, backoff_shift) =
            if entry.site == trap_pc {
                if entry.retry_tick.wrapping_sub(tick) as i32 > 0 {
                    return;
                }
                if entry.tick == tick && entry.tick_failures >= VIRTUAL_IDLE_FAILED_ATTEMPTS_PER_TICK
                {
                    return;
                }
                (
                    if entry.tick == tick {
                        entry.tick_failures
                    } else {
                        0
                    },
                    if entry.tick == tick {
                        entry.prover_settle_retries
                    } else {
                        0
                    },
                    entry.consecutive_failures,
                    entry.backoff_shift,
                )
            } else {
                (0, 0, 0, 0)
            };
        let next_tick_failures = tick_failures + 1;
        let next_consecutive_failures = consecutive_failures.saturating_add(1);
        let (next_backoff_shift, next_retry_tick) =
            if device_anchor && next_consecutive_failures >= VIRTUAL_IDLE_FAILED_ATTEMPTS_PER_TICK {
                let cooldown = 1u32 << backoff_shift.min(VIRTUAL_IDLE_MAX_BACKOFF_SHIFT);
                (
                    backoff_shift
                        .saturating_add(1)
                        .min(VIRTUAL_IDLE_MAX_BACKOFF_SHIFT),
                    tick.wrapping_add(cooldown),
                )
            } else {
                (backoff_shift, tick)
            };
        self.virtual_idle_attempts[slot] = VirtualIdleSiteAttempt {
            site: trap_pc,
            tick,
            tick_failures: next_tick_failures,
            prover_settle_retries,
            consecutive_failures: next_consecutive_failures,
            backoff_shift: next_backoff_shift,
            retry_tick: next_retry_tick,
        };
        let cpu = snapshot(self);
        self.begin_pass_recording(trap_pc, tick, cpu);
    }

    fn close_pass_recording(&mut self, tick: u32) {
        let recorder = self.pass_recorder.take().unwrap();
        let recorder_site = recorder.trap_pc;
        let mut start_values = Vec::new();
        let journal_ok = self.bus.write_probe_words(&mut start_values);
        let restored = self.bus.finish_write_probe_changes();
        let steps = self.total_instructions - recorder.start_instructions;
        let extra: i64 = recorder.extra_units.iter().map(|&(_, units)| units).sum();
        // The pass is recorded only when its own accounting closes: every
        // counted step was executed, and the budget it spent is exactly
        // those steps plus its traps' extra units.
        let pass_valid = journal_ok
            && restored.as_ref().is_some_and(Vec::is_empty)
            && recorder.host == IdleCycleHostSnapshot::capture(&self.dispatcher)
            && recorder.native_call_count == self.native_trap_call_count()
            && recorder.native_returns == self.native_trap_return_pcs()
            && steps > 0
            && steps <= VIRTUAL_IDLE_MAX_PASS_STEPS
            && recorder.executed == steps
            && i64::from(recorder.start_budget) - i64::from(self.tick_budget)
                == steps as i64 + extra;
        if !pass_valid {
            return;
        }
        if recorder.prover != self.idle_prover_state() {
            // The pass itself was an exact idle cycle, but the parking prover's
            // per-tick state is still settling across sibling poll sites in the
            // same loop. Refund this attempt so the site can record once the
            // parking prover reaches its fixed point for the tick.
            self.refund_prover_settle_attempt(recorder_site, tick);
            return;
        }
        start_values.sort_unstable();
        if let Some(slot) = self
            .virtual_idle_attempts
            .iter_mut()
            .find(|entry| entry.site == recorder_site)
        {
            slot.tick_failures = 0;
            slot.prover_settle_retries = 0;
            slot.consecutive_failures = 0;
            slot.backoff_shift = 0;
            slot.retry_tick = tick;
        }
        self.virtual_idle_entries += 1;
        self.virtual_idle_cycle = Some(VirtualIdleCycle {
            tick,
            pass: RecordedPass {
                steps,
                extra_units: recorder.extra_units,
                start_values,
                reads_event_queue: recorder.reads_event_queue,
                reads_toolbox_events: recorder.reads_toolbox_events,
                browser_bounded: recorder.browser_bounded,
            },
            offset: 0,
            host: IdleCycleHostSnapshot::capture(&self.dispatcher),
            start: PassStart {
                trap_pc: recorder.trap_pc,
                cpu: recorder.cpu,
                prover: recorder.prover,
                native_returns: recorder.native_returns,
                native_call_count: recorder.native_call_count,
            },
        });
    }

    /// Whether nothing acts at the next loop top: no callback or interrupt
    /// work is pending, no task is due, the clock is running, and the input
    /// and events the cycle reads are unchanged.
    fn virtual_idle_cycle_is_quiet(&mut self, sound_work_only: bool) -> bool {
        let Some(cycle) = self.virtual_idle_cycle.as_ref() else {
            return false;
        };
        let (tick, host, reads_event_queue, reads_toolbox_events) = (
            cycle.tick,
            cycle.host.clone(),
            cycle.pass.reads_event_queue,
            cycle.pass.reads_toolbox_events,
        );
        !sound_work_only
            && !self.halted
            && self.guest_tick() == tick
            && self.active_interrupt_callback.is_none()
            && self.frozen_ticks.is_none()
            && !self.callback_suspends_guest_clock()
            && !self.has_pending_sound_work()
            && !self.dispatcher.vbl_tasks.with_ref(|tasks| {
                tasks
                    .iter()
                    .any(|task| task.architecture == CallbackTaskArchitecture::M68k && task.pending)
            })
            && self.dispatcher.pending_file_completions.is_empty()
            && !self.dispatcher.adb.has_pending_packet()
            && self.dispatcher.deferred_tasks.is_empty()
            && self.dispatcher.pending_wait_sleep_ticks == 0
            && self.dispatcher.pending_delay_ticks == 0
            && self.dispatcher.pending_launch_app.is_none()
            && self.deferred_tracking_refire_pc.is_none()
            && !self.dispatcher.has_ready_menu_tracking()
            // A future repeat cannot fire within this tick; due repeats must
            // materialize before the event manager can post them.
            && self.dispatcher.input_state.key_repeat().is_none_or(|repeat| {
                self.guest_tick().wrapping_sub(repeat.next_tick()) >= 0x8000_0000
            })
            && !self.dispatcher.system_task_has_periodic_work(&self.bus)
            && self
                .next_m68k_timer_subtick()
                .is_none_or(|due| due > self.current_timer_subtick())
            && host == IdleCycleHostSnapshot::capture(&self.dispatcher)
            && (!reads_event_queue || self.dispatcher.event_queue.is_empty())
            && (!reads_toolbox_events
                || self.dispatcher.peek_toolbox_event(&self.bus, u16::MAX).is_none())
    }

    /// Units that can be charged before the next M68k Time Manager task
    /// falls due at a loop top.
    fn units_before_next_m68k_timer(&self) -> Option<i64> {
        const SUBTICKS_PER_TICK: i128 = 1_000_000;
        let due = self.next_m68k_timer_subtick()?;
        let per_tick = i128::from(self.instructions_per_tick.max(1));
        let tick_base = i128::from(self.guest_tick()) * SUBTICKS_PER_TICK;
        let room = i128::from(due) - tick_base;
        if room >= SUBTICKS_PER_TICK {
            return None;
        }
        let elapsed = per_tick - i128::from(self.tick_budget.max(0)).min(per_tick);
        // The subtick after charging u units stays below `due` while
        // (elapsed + u) * SUBTICKS < room * per_tick.
        let limit = (room * per_tick + SUBTICKS_PER_TICK - 1) / SUBTICKS_PER_TICK - 1 - elapsed;
        Some(limit.clamp(0, i128::from(i64::MAX)) as i64)
    }

    /// Advance a virtual cycle by up to `limit` steps at a loop top. Returns
    /// the steps taken, already counted in `total_instructions` and charged
    /// to the tick budget. Takes nothing (and materializes) when anything
    /// would act at this loop top.
    pub(crate) fn advance_virtual_idle_cycle(&mut self, limit: usize, sound_work_only: bool) -> usize {
        if self.virtual_idle_cycle.is_none() {
            return 0;
        }
        if !self.virtual_idle_cycle_is_quiet(sound_work_only) {
            self.materialize_virtual_idle_cycle();
            return 0;
        }
        // Stop while at least two units remain: the loop top charges the
        // tick boundary's instruction ahead of it once one remains.
        let mut units = i64::from(self.tick_budget) - 2;
        if let Some(timer) = self.units_before_next_m68k_timer() {
            units = units.min(timer);
        }
        let cycle = self.virtual_idle_cycle.as_mut().unwrap();
        let steps = cycle.pass.steps_within(cycle.offset, limit as u64, units);
        if steps == 0 {
            self.materialize_virtual_idle_cycle();
            return 0;
        }
        let charged = cycle.pass.units_after(cycle.offset, steps);
        cycle.offset = (cycle.offset + steps) % cycle.pass.steps;
        self.total_instructions = self.total_instructions.wrapping_add(steps);
        self.tick_budget -= charged as i32;
        if (steps as usize) < limit {
            // Stopped for the tick boundary or a timer: execute from here.
            self.materialize_virtual_idle_cycle();
        }
        steps as usize
    }

    /// Make the cursor's position real: memory returns to the pass start,
    /// and the steps up to the cursor execute again without being counted
    /// or charged a second time.
    pub(crate) fn materialize_virtual_idle_cycle(&mut self) {
        let _ = self.take_materialized_virtual_idle_cycle();
    }

    /// End a slice: materialize, and keep the recording with a journal
    /// armed so the next slice can resume it without observing again.
    pub(crate) fn keep_virtual_idle_cycle_across_slice(&mut self) {
        let Some(cycle) = self.take_materialized_virtual_idle_cycle() else {
            return;
        };
        if self.idle_prover_owns_journal() {
            return;
        }
        self.bus.begin_write_probe();
        self.virtual_idle_kept = Some(KeptIdleRecording {
            tick: cycle.tick,
            pass: cycle.pass,
            host: cycle.host,
            start: cycle.start,
            journal: self.bus.write_probe_generation(),
        });
    }

    /// Drop a kept recording, closing its journal if that is still armed.
    pub(crate) fn drop_kept_idle_recording(&mut self) {
        if let Some(kept) = self.virtual_idle_kept.take() {
            if self.kept_journal_is_armed(&kept) {
                self.bus.cancel_write_probe();
            }
        }
    }

    fn kept_journal_is_armed(&self, kept: &KeptIdleRecording) -> bool {
        self.bus.write_probe_generation() == kept.journal && !self.idle_prover_owns_journal()
    }

    /// Resume a kept recording at its pass start when the machine provably
    /// equals the recorded start: same tick, CPU, parking-prover state,
    /// trap-patch calls and host input, and every word written since the
    /// journal was armed holding its pass-start value (a word the pass
    /// writes) or its value before (any other word). A word the journal did
    /// not see is either outside the pass, and so unchanged since the pass
    /// start, or written by the pass only before the slice ended, and so
    /// already back at its start value.
    fn resume_kept_idle_recording(
        &mut self,
        kept: KeptIdleRecording,
        tick: u32,
        cpu: &CpuArchitecturalSnapshot,
    ) -> bool {
        let armed = self.kept_journal_is_armed(&kept);
        let mut journaled = Vec::new();
        let journal_ok = armed && self.bus.write_probe_words(&mut journaled);
        if armed {
            self.bus.cancel_write_probe();
        }
        if !journal_ok
            || tick != kept.tick
            || *cpu != kept.start.cpu
            || self.idle_prover_state() != kept.start.prover
            || self.native_trap_call_count() != kept.start.native_call_count
            || self.native_trap_return_pcs() != kept.start.native_returns
            || IdleCycleHostSnapshot::capture(&self.dispatcher) != kept.host
        {
            return false;
        }
        let at_start = journaled.iter().all(|&(word, before)| {
            let start = match kept.pass.start_values.binary_search_by_key(&word, |&(w, _)| w) {
                Ok(index) => kept.pass.start_values[index].1,
                Err(_) => before,
            };
            self.bus.journaled_word(word) == start
        });
        if !at_start {
            return false;
        }
        self.virtual_idle_entries += 1;
        self.virtual_idle_cycle = Some(VirtualIdleCycle {
            tick,
            pass: kept.pass,
            offset: 0,
            host: kept.host,
            start: kept.start,
        });
        true
    }

    fn take_materialized_virtual_idle_cycle(&mut self) -> Option<VirtualIdleCycle> {
        let cycle = self.virtual_idle_cycle.take()?;
        for &(word, value) in &cycle.pass.start_values {
            if self.bus.journaled_word(word) != value {
                self.bus.write_long(word, value);
            }
        }
        let expected_budget = self.tick_budget;
        self.tick_budget += cycle.pass.units_to(cycle.offset) as i32;
        self.replay_idle_steps(cycle.offset);
        debug_assert_eq!(self.tick_budget, expected_budget);
        self.tick_budget = expected_budget;
        Some(cycle)
    }

    /// Execute `steps` steps of a recorded pass without counting them: they
    /// were counted when the cursor advanced over them. The recorded pass
    /// contained only admitted traps returning straight to their callers.
    fn replay_idle_steps(&mut self, mut steps: u64) {
        while steps > 0 && !self.halted {
            let previous_mouse = self.bus.read_long(crate::memory::globals::addr::MOUSE_LOC2);
            let limit = self.dispatcher.native_trap_batch_limit(steps.min(u64::from(u32::MAX)) as u32);
            let batch = self.m68k.cpu.run_batch(&mut self.bus, limit, &[0]);
            self.sync_guest_mouse_position(previous_mouse);
            self.dispatcher
                .retire_returned_native_trap_call(&mut self.m68k.cpu, &self.bus);
            let executed = u64::from(batch.instructions)
                + u64::from(matches!(
                    batch.exit,
                    BatchExit::AlineTrap { .. } | BatchExit::FlineTrap { .. }
                ));
            steps = steps.saturating_sub(executed);
            self.tick_budget -= executed as i32;
            match batch.exit {
                BatchExit::BudgetExhausted | BatchExit::WatchedPc { .. } => {}
                BatchExit::AlineTrap { opcode } => {
                    if self.dispatch_classic_with_process_services(opcode).is_err() {
                        self.halted = true;
                        return;
                    }
                    let extra = hle_trap_extra_tick_cost(opcode)
                        .saturating_add(self.dispatcher.take_hle_tick_cost());
                    self.tick_budget -= extra;
                }
                _ => return,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event_queue::QueuedEvent;

    #[test]
    fn pending_event_blocks_only_recordings_that_read_the_queue() {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner.dispatcher.set_sent_open_app_event_for_test(true);
        runner.dispatcher.event_queue.push_back(QueuedEvent {
            what: 1, message: 0, when: 0, where_v: 10, where_h: 20, modifiers: 0,
        });
        assert!(runner.dispatcher.peek_toolbox_event(&runner.bus, u16::MAX).is_some());
        runner.virtual_idle_cycle = Some(VirtualIdleCycle {
            tick: runner.guest_tick(),
            pass: RecordedPass { steps: 1, ..RecordedPass::default() },
            offset: 0,
            host: IdleCycleHostSnapshot::capture(&runner.dispatcher),
            start: PassStart {
                trap_pc: 0,
                cpu: CpuArchitecturalSnapshot::capture(&runner.m68k.cpu.core),
                prover: runner.idle_prover_state(),
                native_returns: runner.native_trap_return_pcs(),
                native_call_count: runner.native_trap_call_count(),
            },
        });
        assert!(runner.virtual_idle_cycle_is_quiet(false), "a cycle that never reads events can proceed");
        runner.virtual_idle_cycle.as_mut().unwrap().pass.reads_event_queue = true;
        assert!(!runner.virtual_idle_cycle_is_quiet(false), "an event-reading cycle must materialize");
        for trap in [0xA860u16, 0xA970, 0xA971, 0xA973, 0xA974, 0xA032] {
            assert!(virtual_idle_trap_reads_event_queue(trap), "{trap:04x}");
        }
        for trap in [0xA800u16, 0xA972, 0xA975, 0xA976] {
            assert!(!virtual_idle_trap_reads_event_queue(trap), "{trap:04x}");
        }
        for trap in [0xA860u16, 0xA970, 0xA971] {
            assert!(virtual_idle_trap_reads_toolbox_events(trap), "{trap:04x}");
        }
        for trap in [0xA030u16, 0xA032, 0xA973, 0xA974, 0xA975, 0xA976] {
            assert!(!virtual_idle_trap_reads_toolbox_events(trap), "{trap:04x}");
        }
        // Synthesized Toolbox events (a flushed updateEvt on a visible dirty
        // window while the OS event queue itself is empty) must block only
        // Toolbox event polls, not OS-queue-only loops (`Button` / `StillDown`
        // / `FlushEvents`).
        runner.dispatcher.event_queue.clear();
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
                when: runner.guest_tick(),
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
        runner.virtual_idle_cycle.as_mut().unwrap().host =
            IdleCycleHostSnapshot::capture(&runner.dispatcher);
        runner.virtual_idle_cycle.as_mut().unwrap().pass.reads_event_queue = true;
        runner.virtual_idle_cycle.as_mut().unwrap().pass.reads_toolbox_events = false;
        assert!(
            runner.virtual_idle_cycle_is_quiet(false),
            "OS-queue-only loop must not be blocked by synthesized Toolbox events"
        );
        runner.virtual_idle_cycle.as_mut().unwrap().pass.reads_toolbox_events = true;
        assert!(
            !runner.virtual_idle_cycle_is_quiet(false),
            "Toolbox-event loop must materialize for synthesized Toolbox events"
        );
    }

    #[test]
    fn virtual_idle_requires_repeat_not_due_and_invalidates_repeat_changes() {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        runner
            .dispatcher
            .set_tick_count_for_test(&mut runner.bus, u32::MAX - 4);
        let tick = runner.guest_tick();
        runner
            .dispatcher
            .input_state
            .arm_key_repeat(0x7b, 0x1c, tick.wrapping_add(10));
        runner.virtual_idle_cycle = Some(VirtualIdleCycle {
            tick,
            pass: RecordedPass {
                steps: 1,
                ..RecordedPass::default()
            },
            offset: 0,
            host: IdleCycleHostSnapshot::capture(&runner.dispatcher),
            start: PassStart {
                trap_pc: 0,
                cpu: CpuArchitecturalSnapshot::capture(&runner.m68k.cpu.core),
                prover: runner.idle_prover_state(),
                native_returns: runner.native_trap_return_pcs(),
                native_call_count: runner.native_trap_call_count(),
            },
        });
        assert!(
            runner.virtual_idle_cycle_is_quiet(false),
            "future repeat across wrap"
        );
        runner.tick_budget = 100;
        let before = runner.total_instructions;
        assert_eq!(runner.advance_virtual_idle_cycle(3, false), 3);
        assert_eq!(runner.total_instructions, before + 3);
        runner
            .dispatcher
            .input_state
            .arm_key_repeat(0x7c, 0x1d, tick.wrapping_add(10));
        assert!(
            !runner.virtual_idle_cycle_is_quiet(false),
            "re-arming invalidates host snapshot"
        );
        runner.virtual_idle_cycle.as_mut().unwrap().host =
            IdleCycleHostSnapshot::capture(&runner.dispatcher);
        runner.dispatcher.input_state.clear_key_repeat();
        assert!(
            !runner.virtual_idle_cycle_is_quiet(false),
            "release invalidates host snapshot"
        );
        for due in [tick, tick.wrapping_sub(1)] {
            runner
                .dispatcher
                .input_state
                .arm_key_repeat(0x7b, 0x1c, due);
            runner.virtual_idle_cycle.as_mut().unwrap().host =
                IdleCycleHostSnapshot::capture(&runner.dispatcher);
            assert!(
                !runner.virtual_idle_cycle_is_quiet(false),
                "due or past repeat must materialize"
            );
        }
    }

    /// Ten steps; the trap at step 3 adds five units, the one ending the
    /// pass (step 10) adds two: 17 units a pass.
    fn pass() -> RecordedPass {
        RecordedPass {
            steps: 10,
            extra_units: vec![(3, 5), (10, 2)],
            start_values: Vec::new(),
            reads_event_queue: false,
            reads_toolbox_events: false,
            browser_bounded: true,
        }
    }

    #[test]
    fn a_trap_charges_its_extra_units_at_its_own_step() {
        let pass = pass();
        assert_eq!(pass.units_to(0), 0);
        assert_eq!(pass.units_to(2), 2);
        assert_eq!(pass.units_to(3), 8);
        assert_eq!(pass.units_to(9), 14);
        assert_eq!(pass.units_to(10), 17);
    }

    #[test]
    fn units_after_cross_pass_boundaries() {
        let pass = pass();
        // Steps 9 and 10 (1 + 3), then steps 1..=3 of the next pass (3 + 5).
        assert_eq!(pass.units_after(8, 5), 12);
        // Two whole passes, then steps 1..=5 (5 + 5).
        assert_eq!(pass.units_after(0, 25), 2 * 17 + 10);
        assert_eq!(pass.units_after(7, 0), 0);
        for offset in 0..10 {
            assert_eq!(pass.units_after(offset, 10), 17, "a whole pass from {offset}");
        }
    }

    #[test]
    fn steps_within_is_the_longest_run_that_fits() {
        let pass = pass();
        for offset in 0..10 {
            for units in 0..60 {
                for limit in [0, 7, 40] {
                    let steps = pass.steps_within(offset, limit, units);
                    assert!(steps <= limit);
                    assert!(steps == 0 || pass.units_after(offset, steps) <= units);
                    assert!(
                        steps == limit || pass.units_after(offset, steps + 1) > units,
                        "offset {offset}, {units} units, limit {limit}: {steps} is not the longest"
                    );
                }
            }
        }
    }

    #[test]
    fn device_anchor_backs_off_across_ticks_while_poll_anchors_retry_each_tick() {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let dev_anchor = 0x0002_0000u32;
        let poll_anchor = 0x0002_0100u32;
        let set_tick = |runner: &mut FixtureRunner, tick: u32| {
            runner.bus.write_long(0x016A, tick);
            runner.set_guest_tick_for_test(tick);
        };

        // Device anchor: 3 failed observations on tick 100 arm 1-tick cooldown
        // (retry_tick = 101); subsequent failures double cooldown (2, 4, ...).
        set_tick(&mut runner, 100);
        for _ in 0..VIRTUAL_IDLE_FAILED_ATTEMPTS_PER_TICK {
            runner.note_virtual_device_anchor_arrival(dev_anchor);
            assert!(runner.pass_recorder.is_some());
            // Plain trap records metadata in place, unadmitted trap cancels.
            runner.record_pass_trap(0xA975, false, 0, 5); // TickCount (admitted)
            assert!(runner.pass_recorder.is_some());
            assert_eq!(runner.pass_recorder.as_ref().unwrap().extra_units, vec![(0, 5)]);
            runner.record_pass_trap(0xA8EC, false, 0, 0); // CopyBits (unadmitted)
            assert!(runner.pass_recorder.is_none());
        }
        // 4th arrival on tick 100 is capped.
        runner.note_virtual_device_anchor_arrival(dev_anchor);
        assert!(runner.pass_recorder.is_none());

        // Tick 101: 1 retry allowed; failure sets cooldown = 2 -> retry_tick = 103.
        set_tick(&mut runner, 101);
        runner.note_virtual_device_anchor_arrival(dev_anchor);
        assert!(runner.pass_recorder.is_some());
        runner.cancel_pass_recording();
        set_tick(&mut runner, 102);
        runner.note_virtual_device_anchor_arrival(dev_anchor);
        assert!(runner.pass_recorder.is_none(), "tick 102 must stay in cooldown");

        // Tick 103: retry allowed; failure sets cooldown = 4 -> retry_tick = 107.
        set_tick(&mut runner, 103);
        runner.note_virtual_device_anchor_arrival(dev_anchor);
        assert!(runner.pass_recorder.is_some());
        runner.cancel_pass_recording();
        for skipped in 104..=106 {
            set_tick(&mut runner, skipped);
            runner.note_virtual_device_anchor_arrival(dev_anchor);
            assert!(runner.pass_recorder.is_none(), "tick {skipped} must stay in cooldown");
        }

        // Tick 107: a successful pass recording resets backoff completely.
        set_tick(&mut runner, 107);
        runner.note_virtual_device_anchor_arrival(dev_anchor);
        assert!(runner.pass_recorder.is_some());
        runner.total_instructions += 1;
        runner.tick_budget -= 1;
        runner.pass_recorder.as_mut().unwrap().executed = 1;
        runner.note_virtual_device_anchor_arrival(dev_anchor);
        assert!(runner.virtual_idle_cycle.is_some());
        runner.virtual_idle_cycle = None;
        set_tick(&mut runner, 108);
        runner.note_virtual_device_anchor_arrival(dev_anchor);
        assert!(runner.pass_recorder.is_some(), "backoff must reset after a recorded pass");
        runner.cancel_pass_recording();

        // Poll anchor (device_anchor == false): per-tick cap still applies,
        // but next tick retries immediately without cross-tick cooldown.
        let arm_busy_poll = |runner: &mut FixtureRunner, tick: u32| {
            set_tick(runner, tick);
            runner.idle_cycle_sites[0].site = poll_anchor;
            runner.idle_cycle_sites[0].tick = tick;
            runner.idle_cycle_sites[0].probes = IDLE_CYCLE_MAX_PROBES_PER_TICK + 1;
        };
        arm_busy_poll(&mut runner, 200);
        for _ in 0..VIRTUAL_IDLE_FAILED_ATTEMPTS_PER_TICK {
            runner.note_virtual_anchor_arrival(poll_anchor);
            assert!(runner.pass_recorder.is_some());
            runner.cancel_pass_recording();
        }
        runner.note_virtual_anchor_arrival(poll_anchor);
        assert!(runner.pass_recorder.is_none(), "poll anchor capped within tick 200");

        arm_busy_poll(&mut runner, 201);
        for attempt in 0..VIRTUAL_IDLE_FAILED_ATTEMPTS_PER_TICK {
            runner.note_virtual_anchor_arrival(poll_anchor);
            assert!(
                runner.pass_recorder.is_some(),
                "poll anchor must retry immediately on tick 201 (attempt {attempt})"
            );
            runner.cancel_pass_recording();
        }
    }

    #[test]
    fn virtual_idle_pass_succeeds_with_duplicate_pending_native_return_pcs() {
        let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
        let dev_anchor = 0x0002_0000u32;
        let shared_return = 0x0003_0000u32;
        let handler = 0x0004_0000u32;
        runner.bus.write_long(0x016A, 100);
        runner.set_guest_tick_for_test(100);
        runner
            .dispatcher
            .install_trap_address(&mut runner.bus, 0xA975, handler)
            .unwrap();

        // Dispatch two nested native calls sharing the same return PC so
        // pending_native_trap_call_count() (2) != native_trap_return_pcs().len() (1).
        runner.m68k.cpu.write_reg(Register::PC, shared_return);
        runner.m68k.cpu.write_reg(Register::A7, 0x007F_FF00);
        runner
            .dispatcher
            .dispatch(0xA975, &mut runner.m68k.cpu, &mut runner.bus)
            .unwrap();
        runner.m68k.cpu.write_reg(Register::PC, shared_return);
        runner.m68k.cpu.write_reg(Register::A7, 0x007F_FE00);
        runner
            .dispatcher
            .dispatch(0xA975, &mut runner.m68k.cpu, &mut runner.bus)
            .unwrap();
        assert_eq!(runner.native_trap_call_count(), 2);
        assert_eq!(runner.native_trap_return_pcs(), vec![shared_return]);

        runner.note_virtual_device_anchor_arrival(dev_anchor);
        assert!(runner.pass_recorder.is_some());
        runner.total_instructions += 1;
        runner.tick_budget -= 1;
        runner.pass_recorder.as_mut().unwrap().executed = 1;
        // Dispatching a plain admitted trap during the pass must not cancel
        // solely because duplicate pending calls collapse to 1 distinct return PC.
        runner.record_pass_trap(0xA881, false, 0, 0);
        assert!(
            runner.pass_recorder.is_some(),
            "PassRecorder must compare total native_call_count, not distinct native_returns.len()"
        );
        runner.note_virtual_device_anchor_arrival(dev_anchor);
        assert!(runner.virtual_idle_cycle.is_some());
    }
}
