//! Opt-in WebAssembly region JIT integration for 68K execution in browser
//! workers (`feature = "m68k-jit-wasm"`).

use std::cell::Cell;

use m68k::jit_wasm::{
    WASM_FAULT_BIT, WasmCpuState, WasmExecCtx, WasmJitConfig, WasmJitManager, WasmRegionHandle,
};
pub use m68k::jit_wasm::{WasmCompileJob, WasmInstallOutcome, WasmJitStats};
use m68k::{AddressBus, BatchResult, CpuCore, CpuType};
use sha2::{Digest, Sha256};

use crate::memory::MacMemoryBus;

const FAULT: u64 = 1u64 << WASM_FAULT_BIT;

/// Compute a lowercase SHA-256 hex digest for replay-hash verification.
pub fn replay_sha256_hex(rgba: &[u8], total_instructions: u64, guest_tick: u32) -> String {
    let mut hasher = Sha256::new();
    hasher.update(rgba);
    hasher.update(total_instructions.to_le_bytes());
    hasher.update(guest_tick.to_le_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

/// Host dispatch callback invoked to run an installed WebAssembly region:
/// `(handle, state_ptr, ctx_ptr) -> retired_instructions`.
pub type M68kWasmJitDispatchFn = fn(u32, u32, u32) -> u32;

#[derive(Clone, Copy)]
struct ActiveWasmJitSession {
    bus: *mut MacMemoryBus,
    #[cfg(test)]
    state: *mut WasmCpuState,
    ctx: *mut WasmExecCtx,
}

thread_local! {
    static DISPATCH_FN: Cell<Option<M68kWasmJitDispatchFn>> = const { Cell::new(None) };
    static ACTIVE_SESSION: Cell<Option<ActiveWasmJitSession>> = const { Cell::new(None) };
}

/// Register the host callback that invokes an instantiated WebAssembly region
/// module by handle.
pub fn set_m68k_wasm_jit_dispatch_fn(dispatch: Option<M68kWasmJitDispatchFn>) {
    DISPATCH_FN.with(|slot| slot.set(dispatch));
}

struct SessionGuard {
    previous: Option<ActiveWasmJitSession>,
}

impl SessionGuard {
    fn enter(session: ActiveWasmJitSession) -> Self {
        let previous = ACTIVE_SESSION.with(|slot| slot.replace(Some(session)));
        Self { previous }
    }
}

impl Drop for SessionGuard {
    fn drop(&mut self) {
        ACTIVE_SESSION.with(|slot| slot.set(self.previous));
    }
}

#[cfg(all(target_arch = "wasm32", target_endian = "little"))]
fn configure_direct_ram(ctx: &mut WasmExecCtx, bus: &mut MacMemoryBus) {
    // When epoch tracking is active, prefer `tracked_mem` + `tracked_store_filter`
    // so marked code pages stay intercepted by the store filter instead of
    // handing out an unfiltered writable `fast_mem` window (which invalidates
    // `code_page_epoch`).
    if ctx.epoch() != 0 {
        if let Some(tm) = AddressBus::tracked_mem(bus) {
            let filter = AddressBus::tracked_store_filter(bus);
            if !filter.is_null() && tm.base == 0 {
                ctx.set_direct_ram(
                    tm.ptr as usize as u32,
                    tm.base,
                    tm.len,
                    filter as usize as u32,
                    false,
                );
                return;
            }
            ctx.set_direct_ram(tm.ptr as usize as u32, tm.base, tm.len, 0, true);
            return;
        }
    }
    if let Some(fm) = AddressBus::fast_mem(bus) {
        ctx.set_direct_ram(fm.ptr as usize as u32, fm.base, fm.len, 0, false);
    } else if let Some(tm) = AddressBus::tracked_mem(bus) {
        let filter = AddressBus::tracked_store_filter(bus);
        if !filter.is_null() && tm.base == 0 {
            ctx.set_direct_ram(
                tm.ptr as usize as u32,
                tm.base,
                tm.len,
                filter as usize as u32,
                false,
            );
        } else {
            ctx.set_direct_ram(tm.ptr as usize as u32, tm.base, tm.len, 0, true);
        }
    } else {
        ctx.clear_direct_ram();
    }
}

#[cfg(not(all(target_arch = "wasm32", target_endian = "little")))]
fn configure_direct_ram(ctx: &mut WasmExecCtx, _bus: &mut MacMemoryBus) {
    ctx.clear_direct_ram();
}

/// Per-`M68kCpu` WebAssembly JIT controller.
#[derive(Debug, Clone)]
pub(crate) struct M68kWasmJitState {
    enabled: bool,
    manager: WasmJitManager,
}

impl Default for M68kWasmJitState {
    fn default() -> Self {
        Self {
            enabled: false,
            manager: WasmJitManager::new(WasmJitConfig::default()),
        }
    }
}

impl M68kWasmJitState {
    #[inline]
    pub(crate) fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub(crate) fn set_enabled(&mut self, enabled: bool) {
        if self.enabled && !enabled {
            self.manager.invalidate_all();
        }
        self.enabled = enabled;
    }

    pub(crate) fn invalidate_all(&mut self) {
        self.manager.invalidate_all();
    }

    pub(crate) fn take_pending_compiles(&mut self) -> Vec<WasmCompileJob> {
        self.manager.take_pending_compiles()
    }

    pub(crate) fn complete_compile(
        &mut self,
        job_id: u64,
        handle: u32,
        bus: &mut MacMemoryBus,
        cpu_type: CpuType,
        address_mask: u32,
    ) -> WasmInstallOutcome {
        self.manager.complete_compile(
            job_id,
            WasmRegionHandle(handle),
            bus,
            cpu_type,
            address_mask,
        )
    }

    pub(crate) fn cancel_compile(&mut self, job_id: u64) -> bool {
        self.manager.cancel_compile(job_id)
    }

    pub(crate) fn take_retired_handles(&mut self) -> Vec<u32> {
        self.manager
            .take_retired_handles()
            .into_iter()
            .map(|h| h.0)
            .collect()
    }

    pub(crate) fn stats(&self) -> WasmJitStats {
        self.manager.stats()
    }

    pub(crate) fn run_batch(
        &mut self,
        cpu: &mut CpuCore,
        bus: &mut MacMemoryBus,
        max_instructions: u32,
        watch_pcs: &[u32],
    ) -> BatchResult {
        self.manager.run_batch(
            cpu,
            bus,
            max_instructions,
            watch_pcs,
            |handle, state, ctx, _cpu, bus| {
                let Some(dispatch) = DISPATCH_FN.with(Cell::get) else {
                    return 0;
                };
                configure_direct_ram(ctx, bus);
                let state_ptr = state as *mut WasmCpuState as usize as u32;
                let ctx_ptr = ctx as *mut WasmExecCtx as usize as u32;
                let _guard = SessionGuard::enter(ActiveWasmJitSession {
                    bus: bus as *mut MacMemoryBus,
                    #[cfg(test)]
                    state: state as *mut WasmCpuState,
                    ctx: ctx as *mut WasmExecCtx,
                });
                dispatch(handle.0, state_ptr, ctx_ptr)
            },
        )
    }
}

fn with_active_session<R>(default: R, f: impl FnOnce(ActiveWasmJitSession) -> R) -> R {
    ACTIVE_SESSION.with(|slot| match slot.get() {
        Some(session) => f(session),
        None => default,
    })
}

/// Imported host helper: `read_u8(ctx, addr) -> u64` (`value` or `FAULT`).
pub fn helper_read_u8(_ctx: u32, addr: u32) -> u64 {
    with_active_session(FAULT, |session| {
        // SAFETY: `session.bus` is live for the duration of the synchronous
        // `dispatch(...)` call inside `M68kWasmJitState::run_batch`.
        let bus = unsafe { &mut *session.bus };
        match AddressBus::try_read_byte(bus, addr) {
            Ok(v) => u64::from(v),
            Err(_) => FAULT,
        }
    })
}

/// Imported host helper: `read_u16(ctx, addr) -> u64` (`value` or `FAULT`).
pub fn helper_read_u16(_ctx: u32, addr: u32) -> u64 {
    with_active_session(FAULT, |session| {
        // SAFETY: `session.bus` is live for the duration of `dispatch(...)`.
        let bus = unsafe { &mut *session.bus };
        match AddressBus::try_read_word(bus, addr) {
            Ok(v) => u64::from(v),
            Err(_) => FAULT,
        }
    })
}

/// Imported host helper: `read_u32(ctx, addr) -> u64` (`value` or `FAULT`).
pub fn helper_read_u32(_ctx: u32, addr: u32) -> u64 {
    with_active_session(FAULT, |session| {
        // SAFETY: `session.bus` is live for the duration of `dispatch(...)`.
        let bus = unsafe { &mut *session.bus };
        match AddressBus::try_read_long(bus, addr) {
            Ok(v) => u64::from(v),
            Err(_) => FAULT,
        }
    })
}

/// Imported host helper: `write_u8(ctx, addr, val) -> u64` (`0` or `FAULT`).
pub fn helper_write_u8(_ctx: u32, addr: u32, val: u32) -> u64 {
    with_active_session(FAULT, |session| {
        // SAFETY: `session.bus` is live for the duration of `dispatch(...)`.
        let bus = unsafe { &mut *session.bus };
        match AddressBus::try_write_byte(bus, addr, val as u8) {
            Ok(()) => {
                bus.refresh_store_filter();
                0
            }
            Err(_) => FAULT,
        }
    })
}

/// Imported host helper: `write_u16(ctx, addr, val) -> u64` (`0` or `FAULT`).
pub fn helper_write_u16(_ctx: u32, addr: u32, val: u32) -> u64 {
    with_active_session(FAULT, |session| {
        // SAFETY: `session.bus` is live for the duration of `dispatch(...)`.
        let bus = unsafe { &mut *session.bus };
        match AddressBus::try_write_word(bus, addr, val as u16) {
            Ok(()) => {
                bus.refresh_store_filter();
                0
            }
            Err(_) => FAULT,
        }
    })
}

/// Imported host helper: `write_u32(ctx, addr, val) -> u64` (`0` or `FAULT`).
pub fn helper_write_u32(_ctx: u32, addr: u32, val: u32) -> u64 {
    with_active_session(FAULT, |session| {
        // SAFETY: `session.bus` is live for the duration of `dispatch(...)`.
        let bus = unsafe { &mut *session.bus };
        match AddressBus::try_write_long(bus, addr, val) {
            Ok(()) => {
                bus.refresh_store_filter();
                0
            }
            Err(_) => FAULT,
        }
    })
}

/// Imported host helper: `code_changed(ctx) -> u32` (`1` if code epoch changed).
pub fn helper_code_changed(_ctx: u32) -> u32 {
    with_active_session(1, |session| {
        // SAFETY: `session.bus` and `session.ctx` are live for `dispatch(...)`.
        let bus = unsafe { &mut *session.bus };
        let ctx = unsafe { &mut *session.ctx };
        let off = WasmExecCtx::OFF_CALLED_MEMORY as usize;
        ctx.as_bytes_mut()[off..off + 4].fill(0);
        let epoch = ctx.epoch();
        if epoch == 0 {
            return 1;
        }
        u32::from(AddressBus::code_page_epoch(bus) != Some(epoch))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::{M68kCpu, Register};
    use std::cell::RefCell;

    const LOOP_PC: u32 = 0x0010_0000;
    const SCRATCH_ADDR: u32 = 0x0011_0000;

    thread_local! {
        static TEST_OBSERVED_HANDLES: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    }

    fn test_dispatch(handle: u32, _state_ptr: u32, _ctx_ptr: u32) -> u32 {
        TEST_OBSERVED_HANDLES.with(|v| v.borrow_mut().push(handle));
        // Exercise the live-session read/write/code_changed helpers through the
        // exact exported helper entry points.
        assert_eq!(helper_write_u8(0, SCRATCH_ADDR, 0xAB), 0);
        assert_eq!(helper_read_u8(0, SCRATCH_ADDR), 0xAB);
        assert_eq!(helper_write_u16(0, SCRATCH_ADDR + 4, 0x1234), 0);
        assert_eq!(helper_read_u16(0, SCRATCH_ADDR + 4), 0x1234);
        assert_eq!(helper_write_u32(0, SCRATCH_ADDR + 8, 0xDEAD_BEEF), 0);
        assert_eq!(helper_read_u32(0, SCRATCH_ADDR + 8), 0xDEAD_BEEF);
        // Writing to a non-code scratch page leaves `code_page_epoch` unchanged,
        // so `helper_code_changed` returns 0.
        assert_eq!(helper_code_changed(0), 0);
        // Writing to the marked code page containing `LOOP_PC` bumps the epoch
        // and flips `helper_code_changed` to 1.
        let saved = helper_read_u16(0, LOOP_PC) as u32;
        assert_eq!(helper_write_u16(0, LOOP_PC, saved), 0);
        assert_eq!(helper_code_changed(0), 1);

        // Advance D0 by 10 iterations and consume 20 instructions, staying at LOOP_PC.
        // We access `ACTIVE_SESSION` indirectly via `ctx` only; here return 0
        // so the interpreter retires the architectural loop with exact parity,
        // or verify the state via a dedicated counting dispatch below.
        0
    }

    #[test]
    fn helpers_fail_closed_outside_active_session() {
        assert_eq!(helper_read_u8(0, SCRATCH_ADDR), FAULT);
        assert_eq!(helper_read_u16(0, SCRATCH_ADDR), FAULT);
        assert_eq!(helper_read_u32(0, SCRATCH_ADDR), FAULT);
        assert_eq!(helper_write_u8(0, SCRATCH_ADDR, 1), FAULT);
        assert_eq!(helper_write_u16(0, SCRATCH_ADDR, 1), FAULT);
        assert_eq!(helper_write_u32(0, SCRATCH_ADDR, 1), FAULT);
        assert_eq!(helper_code_changed(0), 1);
    }

    #[test]
    fn cpu_run_batch_profiles_emits_installs_dispatches_and_invalidates() {
        let mut cpu = M68kCpu::new();
        let mut bus = MacMemoryBus::new(0x0040_0000);
        // Enter `TrackedMem` mode (withdrawing unfiltered `FastMem`), matching
        // desktop/browser runs where a presentation is attached so `WasmJitManager`
        // activates `code_page_epoch` + `mark_code_page` tracking.
        let _ = bus.watch_legacy_sound();
        // 0x0010_0000: ADDQ.L #1, D0 (0x5280); DBRA D1, 0x0010_0000 (0x51C9, 0xFFFC); RTS (0x4E75)
        bus.write_word(LOOP_PC, 0x5280);
        bus.write_word(LOOP_PC + 2, 0x51C9);
        bus.write_word(LOOP_PC + 4, 0xFFFC);
        bus.write_word(LOOP_PC + 6, 0x4E75);

        cpu.write_reg(Register::PC, LOOP_PC);
        cpu.write_reg(Register::D0, 0);
        cpu.write_reg(Register::D1, 2000);
        cpu.set_m68k_wasm_jit_enabled(true);
        assert!(cpu.m68k_wasm_jit_enabled());

        // Warm the hot loop enough to trigger a WasmCompileJob (64 samples x 32 insns).
        let warm = cpu.run_batch(&mut bus, 4096, &[]);
        assert!(warm.instructions > 0);
        let jobs = cpu.take_m68k_wasm_jit_compiles();
        assert_eq!(jobs.len(), 1, "hot 68K loop should queue one WasmCompileJob");
        let job = &jobs[0];
        assert_eq!(job.entry_pc, LOOP_PC);
        assert!(
            job.wasm_bytes.starts_with(b"\0asm\x01\0\0\0"),
            "emitted payload must be a valid Wasm binary header"
        );

        // Cancel flow releases the pending slot so the PC can re-queue cleanly.
        assert!(cpu.cancel_m68k_wasm_jit_compile(job.id));
        assert!(!cpu.cancel_m68k_wasm_jit_compile(job.id));

        // Re-warm and install handle 7.
        cpu.write_reg(Register::PC, LOOP_PC);
        cpu.write_reg(Register::D1, 2000);
        let _ = cpu.run_batch(&mut bus, 4096, &[]);
        let jobs2 = cpu.take_m68k_wasm_jit_compiles();
        assert_eq!(jobs2.len(), 1);
        let job2 = &jobs2[0];

        let outcome = cpu.complete_m68k_wasm_jit_compile(job2.id, 7, &mut bus);
        assert_eq!(
            outcome,
            WasmInstallOutcome::Installed {
                entry_pc: LOOP_PC,
                handle: WasmRegionHandle(7),
                replaced: None,
            }
        );

        // Dispatch through `M68kCpu::run_batch` with our test callback.
        TEST_OBSERVED_HANDLES.with(|v| v.borrow_mut().clear());
        set_m68k_wasm_jit_dispatch_fn(Some(test_dispatch));
        cpu.write_reg(Register::PC, LOOP_PC);
        cpu.write_reg(Register::D1, 5);
        let _ = cpu.run_batch(&mut bus, 64, &[]);
        set_m68k_wasm_jit_dispatch_fn(None);

        let handles = TEST_OBSERVED_HANDLES.with(|v| v.borrow().clone());
        assert!(
            handles.contains(&7),
            "installed handle 7 must be dispatched by M68kCpu::run_batch"
        );
        assert_eq!(bus.read_byte(SCRATCH_ADDR), 0xAB);
        assert_eq!(bus.read_word(SCRATCH_ADDR + 4), 0x1234);
        assert_eq!(bus.read_long(SCRATCH_ADDR + 8), 0xDEAD_BEEF);

        // Mutating guest code invalidates the installed region on next lookup
        // and surfaces its handle for host cleanup.
        bus.write_word(LOOP_PC, 0x5480); // ADDQ.L #2, D0
        cpu.write_reg(Register::PC, LOOP_PC);
        cpu.write_reg(Register::D1, 1);
        let _ = cpu.run_batch(&mut bus, 8, &[]);
        assert_eq!(cpu.take_m68k_wasm_jit_retired(), vec![7]);
        assert!(cpu.m68k_wasm_jit_stats().regions_invalidated >= 1);

        // Disabling cleanly clears state.
        cpu.set_m68k_wasm_jit_enabled(false);
        assert!(!cpu.m68k_wasm_jit_enabled());
    }

    fn retiring_loop_dispatch(_handle: u32, _state_ptr: u32, _ctx_ptr: u32) -> u32 {
        // Execute the installed hot loop (`ADDQ.L #1, D0; DBRA D1, LOOP_PC`)
        // directly against the live `WasmCpuState` and retire the loop's
        // instructions, exercising the full `M68kCpu::run_batch` -> installed
        // region execution -> stats accounting path on native test hosts.
        with_active_session(0, |session| {
            // SAFETY: `session.state` and `session.ctx` are live for the
            // synchronous `dispatch(...)` call inside `M68kWasmJitState::run_batch`.
            let state = unsafe { &mut *session.state };
            let ctx = unsafe { &*session.ctx };
            let budget_off = WasmExecCtx::OFF_BUDGET as usize;
            let budget =
                u32::from_le_bytes(ctx.as_bytes()[budget_off..budget_off + 4].try_into().unwrap());
            let mut d0 = u32::from_le_bytes(state.as_bytes()[0..4].try_into().unwrap());
            let mut d1 = u32::from_le_bytes(state.as_bytes()[4..8].try_into().unwrap());
            let mut retired = 0u32;
            let mut pc = LOOP_PC;
            while retired + 2 <= budget {
                d0 = d0.wrapping_add(1);
                let low = (d1 as u16).wrapping_sub(1);
                d1 = (d1 & 0xFFFF_0000) | u32::from(low);
                retired += 2;
                if low == 0xFFFF {
                    pc = LOOP_PC + 6;
                    break;
                }
            }
            state.as_bytes_mut()[0..4].copy_from_slice(&d0.to_le_bytes());
            state.as_bytes_mut()[4..8].copy_from_slice(&d1.to_le_bytes());
            let pc_off = WasmCpuState::OFF_PC as usize;
            state.as_bytes_mut()[pc_off..pc_off + 4].copy_from_slice(&pc.to_le_bytes());
            retired
        })
    }

    #[test]
    fn cpu_run_batch_executes_installed_hot_loop_region_with_parity() {
        let setup = |enable_jit: bool| {
            let mut cpu = M68kCpu::new();
            let mut bus = MacMemoryBus::new(0x0040_0000);
            let _ = bus.watch_legacy_sound();
            // 0x0010_0000: ADDQ.L #1, D0; DBRA D1, 0x0010_0000; RTS
            bus.write_word(LOOP_PC, 0x5280);
            bus.write_word(LOOP_PC + 2, 0x51C9);
            bus.write_word(LOOP_PC + 4, 0xFFFC);
            bus.write_word(LOOP_PC + 6, 0x4E75);
            cpu.write_reg(Register::PC, LOOP_PC);
            cpu.write_reg(Register::D0, 0);
            cpu.write_reg(Register::D1, 3_000);
            cpu.set_m68k_wasm_jit_enabled(enable_jit);
            (cpu, bus)
        };

        let (mut ref_cpu, mut ref_bus) = setup(false);
        let ref_warm = ref_cpu.run_batch(&mut ref_bus, 4_096, &[]);
        let ref_hot = ref_cpu.run_batch(&mut ref_bus, 1_000, &[]);

        let (mut jit_cpu, mut jit_bus) = setup(true);
        let jit_warm = jit_cpu.run_batch(&mut jit_bus, 4_096, &[]);
        assert_eq!(jit_warm.instructions, ref_warm.instructions);
        let jobs = jit_cpu.take_m68k_wasm_jit_compiles();
        assert_eq!(jobs.len(), 1);
        assert!(matches!(
            jit_cpu.complete_m68k_wasm_jit_compile(jobs[0].id, 11, &mut jit_bus),
            WasmInstallOutcome::Installed { .. }
        ));

        set_m68k_wasm_jit_dispatch_fn(Some(retiring_loop_dispatch));
        let jit_hot = jit_cpu.run_batch(&mut jit_bus, 1_000, &[]);
        set_m68k_wasm_jit_dispatch_fn(None);

        let stats = jit_cpu.m68k_wasm_jit_stats();
        assert_eq!(stats.regions_installed, 1);
        assert!(
            stats.region_runs >= 1,
            "hot loop must execute installed region (stats={stats:?})"
        );
        assert!(
            stats.region_instructions > 0,
            "installed region must retire guest instructions (stats={stats:?})"
        );
        assert_eq!(jit_hot.instructions, ref_hot.instructions);
        assert_eq!(jit_cpu.read_reg(Register::D0), ref_cpu.read_reg(Register::D0));
        assert_eq!(jit_cpu.read_reg(Register::D1), ref_cpu.read_reg(Register::D1));
        assert_eq!(jit_cpu.read_reg(Register::PC), ref_cpu.read_reg(Register::PC));
    }
}
