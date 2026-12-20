//! Opt-in WebAssembly region JIT integration for PowerPC execution in browser
//! workers (`feature = "ppc-jit-wasm"`).

use std::cell::Cell;

use ppc::jit_wasm::{
    WASM_DIRECT_ENTRIES, WASM_DIRECT_PAGE_SHIFT, WASM_FAULT_BIT, WasmCpuState, WasmDirectTlb,
    WasmExecCtx, WasmJitConfig, WasmJitManager, WasmRegionHandle,
};
pub use ppc::jit_wasm::{WasmCompileJob, WasmInstallOutcome, WasmJitStats};
use ppc::{PpcAlignmentPolicy, PpcCpu, PpcMemory, PpcStepResult};
use sha2::{Digest, Sha256};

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

use crate::memory::GuestAddressSpace;

const FAULT: u64 = 1u64 << WASM_FAULT_BIT;

/// Host dispatch callback invoked to run an installed WebAssembly region:
/// `(handle, state_ptr, ctx_ptr) -> raw_return (completed | optional WASM_STOPPED)`.
pub type PpcWasmJitDispatchFn = fn(u32, u32, u32) -> u32;

#[derive(Clone, Copy)]
struct ActiveWasmJitSession {
    cpu: *mut PpcCpu,
    mem: *mut GuestAddressSpace,
    state: *mut WasmCpuState,
    ctx: *mut WasmExecCtx,
    tlb: *mut WasmDirectTlbCache,
}

thread_local! {
    static DISPATCH_FN: Cell<Option<PpcWasmJitDispatchFn>> = const { Cell::new(None) };
    static ACTIVE_SESSION: Cell<Option<ActiveWasmJitSession>> = const { Cell::new(None) };
}

/// Register the host callback that invokes an instantiated WebAssembly region
/// module by handle.
pub fn set_ppc_wasm_jit_dispatch_fn(dispatch: Option<PpcWasmJitDispatchFn>) {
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

#[derive(Debug, Clone)]
pub(crate) struct WasmDirectTlbCache {
    tlb: WasmDirectTlb,
    refused: [u32; WASM_DIRECT_ENTRIES],
    write_refused: [u32; WASM_DIRECT_ENTRIES],
    read_epoch: Option<[u64; 2]>,
    write_epoch: Option<[u64; 4]>,
}

impl Default for WasmDirectTlbCache {
    fn default() -> Self {
        Self::new()
    }
}

impl WasmDirectTlbCache {
    pub(crate) fn new() -> Self {
        Self {
            tlb: WasmDirectTlb::new(),
            refused: [0; WASM_DIRECT_ENTRIES],
            write_refused: [0; WASM_DIRECT_ENTRIES],
            read_epoch: None,
            write_epoch: None,
        }
    }

    pub(crate) fn validate(&mut self, mem: &GuestAddressSpace) {
        let direct_supported = cfg!(all(target_arch = "wasm32", target_endian = "little"));
        let read_epoch = mem.direct_read_epoch().filter(|_| direct_supported);
        if read_epoch != self.read_epoch {
            // Clear read tags while preserving write tags if their epoch held.
            self.tlb.as_bytes_mut()[0..WasmDirectTlb::OFF_WRITE_TAGS as usize].fill(0);
            self.refused.fill(0);
            self.read_epoch = read_epoch;
        }
        let write_epoch = mem.direct_write_epoch().filter(|_| direct_supported);
        if write_epoch != self.write_epoch {
            self.tlb.clear_writes();
            self.write_refused.fill(0);
            self.write_epoch = write_epoch;
        }
    }

    fn fill_read(&mut self, mem: &mut GuestAddressSpace, addr: u32) {
        if self.read_epoch.is_none() {
            return;
        }
        let page = addr >> WASM_DIRECT_PAGE_SHIFT;
        let slot = (page as usize) & (WASM_DIRECT_ENTRIES - 1);
        let tag = page + 1;
        if self.refused[slot] == tag {
            return;
        }
        match mem.direct_read_page(page) {
            Some(base) => self.tlb.set_read_page(page, base as usize as u32),
            None => self.refused[slot] = tag,
        }
    }

    fn fill_write(&mut self, mem: &mut GuestAddressSpace, addr: u32) {
        if self.write_epoch.is_none() {
            return;
        }
        let page = addr >> WASM_DIRECT_PAGE_SHIFT;
        let slot = (page as usize) & (WASM_DIRECT_ENTRIES - 1);
        let tag = page + 1;
        if self.write_refused[slot] == tag {
            return;
        }
        match mem.direct_write_page(page) {
            Some(base) => self.tlb.set_write_page(page, base as usize as u32),
            None => self.write_refused[slot] = tag,
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn linear_ptr(&self) -> u32 {
        if self.read_epoch.is_some() || self.write_epoch.is_some() {
            self.tlb.as_bytes().as_ptr() as usize as u32
        } else {
            0
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn linear_ptr(&self) -> u32 {
        0
    }
}

/// Per-`PpcLoadedApp` WebAssembly JIT controller and direct-TLB cache.
#[derive(Debug, Clone)]
pub(crate) struct PpcWasmJitState {
    enabled: bool,
    manager: WasmJitManager,
    tlb: WasmDirectTlbCache,
}

impl Default for PpcWasmJitState {
    fn default() -> Self {
        Self {
            enabled: false,
            manager: WasmJitManager::new(WasmJitConfig::default()),
            tlb: WasmDirectTlbCache::new(),
        }
    }
}

impl PpcWasmJitState {
    pub(crate) fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub(crate) fn set_enabled(&mut self, enabled: bool) {
        if self.enabled && !enabled {
            self.manager.invalidate_all();
        }
        self.enabled = enabled;
    }

    pub(crate) fn take_pending_compiles(&mut self) -> Vec<WasmCompileJob> {
        self.manager.take_pending_compiles()
    }

    pub(crate) fn complete_compile(
        &mut self,
        job_id: u64,
        handle: u32,
        mem: &mut GuestAddressSpace,
        emulate_data: bool,
    ) -> WasmInstallOutcome {
        self.manager
            .complete_compile(job_id, WasmRegionHandle(handle), mem, emulate_data)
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

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn trace_hook(
        &mut self,
        cpu: &mut PpcCpu,
        mem: &mut GuestAddressSpace,
        remaining: u64,
        halt_pc: u32,
        trap_base: u32,
        import_count: u32,
    ) -> Option<u64> {
        let tlb = &mut self.tlb;
        self.manager.trace_hook(
            cpu,
            mem,
            remaining,
            halt_pc,
            trap_base,
            import_count,
            |handle, state, ctx, cpu, mem| {
                let Some(dispatch) = DISPATCH_FN.with(|slot| slot.get()) else {
                    return 0;
                };
                tlb.validate(mem);
                ctx.set_tlb_ptr(tlb.linear_ptr());
                let state_ptr = state as *mut WasmCpuState as usize as u32;
                let ctx_ptr = ctx as *mut WasmExecCtx as usize as u32;
                let _guard = SessionGuard::enter(ActiveWasmJitSession {
                    cpu: cpu as *mut PpcCpu,
                    mem: mem as *mut GuestAddressSpace,
                    state: state as *mut WasmCpuState,
                    ctx: ctx as *mut WasmExecCtx,
                    tlb: tlb as *mut WasmDirectTlbCache,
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

fn misaligned(cpu: &PpcCpu, ea: u32, size: u32) -> bool {
    cpu.alignment_policy == PpcAlignmentPolicy::Trap && (ea & (size - 1)) != 0
}

/// Host helper for `env.lbz(ctx, ea, pc) -> i64`.
pub fn helper_lbz(_ctx: u32, ea: u32, _pc: u32) -> u64 {
    with_active_session(FAULT, |s| unsafe {
        (*s.ctx).set_called_memory(true);
        let mem = &mut *s.mem;
        match mem.read_u8(ea) {
            Some(v) => {
                (*s.tlb).fill_read(mem, ea);
                u64::from(v)
            }
            None => FAULT,
        }
    })
}

/// Host helper for `env.lhz(ctx, ea, pc) -> i64`.
pub fn helper_lhz(_ctx: u32, ea: u32, _pc: u32) -> u64 {
    with_active_session(FAULT, |s| unsafe {
        (*s.ctx).set_called_memory(true);
        if misaligned(&*s.cpu, ea, 2) {
            return FAULT;
        }
        let mem = &mut *s.mem;
        match mem.read_u16_be(ea) {
            Some(v) => {
                (*s.tlb).fill_read(mem, ea);
                u64::from(v)
            }
            None => FAULT,
        }
    })
}

/// Host helper for `env.lha(ctx, ea, pc) -> i64`.
pub fn helper_lha(_ctx: u32, ea: u32, _pc: u32) -> u64 {
    with_active_session(FAULT, |s| unsafe {
        (*s.ctx).set_called_memory(true);
        if misaligned(&*s.cpu, ea, 2) {
            return FAULT;
        }
        let mem = &mut *s.mem;
        match mem.read_u16_be(ea) {
            Some(v) => {
                (*s.tlb).fill_read(mem, ea);
                u64::from(v as i16 as i32 as u32)
            }
            None => FAULT,
        }
    })
}

/// Host helper for `env.lwz(ctx, ea, pc) -> i64`.
pub fn helper_lwz(_ctx: u32, ea: u32, _pc: u32) -> u64 {
    with_active_session(FAULT, |s| unsafe {
        (*s.ctx).set_called_memory(true);
        if misaligned(&*s.cpu, ea, 4) {
            return FAULT;
        }
        let mem = &mut *s.mem;
        match mem.read_u32_be(ea) {
            Some(v) => {
                (*s.tlb).fill_read(mem, ea);
                u64::from(v)
            }
            None => FAULT,
        }
    })
}

/// Host helper for `env.stb(ctx, ea, val, pc) -> i64`.
pub fn helper_stb(_ctx: u32, ea: u32, val: u32, _pc: u32) -> u64 {
    with_active_session(FAULT, |s| unsafe {
        (*s.ctx).set_called_memory(true);
        let mem = &mut *s.mem;
        match mem.write_u8(ea, val as u8) {
            Some(()) => {
                (*s.tlb).fill_write(mem, ea);
                0
            }
            None => FAULT,
        }
    })
}

/// Host helper for `env.sth(ctx, ea, val, pc) -> i64`.
pub fn helper_sth(_ctx: u32, ea: u32, val: u32, _pc: u32) -> u64 {
    with_active_session(FAULT, |s| unsafe {
        (*s.ctx).set_called_memory(true);
        if misaligned(&*s.cpu, ea, 2) {
            return FAULT;
        }
        let mem = &mut *s.mem;
        match mem.write_u16_be(ea, val as u16) {
            Some(()) => {
                (*s.tlb).fill_write(mem, ea);
                0
            }
            None => FAULT,
        }
    })
}

/// Host helper for `env.stw(ctx, ea, val, pc) -> i64`.
pub fn helper_stw(_ctx: u32, ea: u32, val: u32, _pc: u32) -> u64 {
    with_active_session(FAULT, |s| unsafe {
        (*s.ctx).set_called_memory(true);
        if misaligned(&*s.cpu, ea, 4) {
            return FAULT;
        }
        let mem = &mut *s.mem;
        match mem.write_u32_be(ea, val) {
            Some(()) => {
                (*s.tlb).fill_write(mem, ea);
                0
            }
            None => FAULT,
        }
    })
}

/// Host helper for `env.step(ctx, word, pc) -> i64`.
pub fn helper_step(_ctx: u32, word: u32, pc: u32) -> u64 {
    with_active_session(FAULT, |s| unsafe {
        (*s.ctx).set_called_memory(true);
        let cpu = &mut *s.cpu;
        let mem = &mut *s.mem;
        (*s.state).apply_to_cpu(cpu);
        cpu.pc = pc;
        match cpu.step(mem, word) {
            PpcStepResult::Stepped => {
                *s.state = WasmCpuState::from_cpu(cpu);
                (*s.tlb).validate(mem);
                0
            }
            _ => {
                // `emit_step_fallback` already flushed the exact pre-instruction
                // architectural state into `*s.state`. Restore live `cpu` from
                // `*s.state` without copying back any partial in-place register
                // mutations (e.g. `lswi`/`lswx`/`lmw` faulting mid-load) so
                // `PpcCpu` re-executes the faulting instruction cleanly.
                (*s.state).apply_to_cpu(cpu);
                cpu.pc = pc;
                FAULT
            }
        }
    })
}

/// Host helper for `env.code_changed(ctx) -> i32`.
pub fn helper_code_changed(_ctx: u32) -> u32 {
    with_active_session(1, |s| unsafe {
        (*s.ctx).set_called_memory(false);
        let mem = &*s.mem;
        u32::from(mem.code_epoch().unwrap_or(0) != (*s.ctx).epoch())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helper_step_fault_preserves_pre_instruction_state_for_lswi() {
        // `lswi r2, r3, 8` loads 8 bytes into r2 and r3 starting at EA = r3.
        // Map only the first 4 bytes at 0x2000_0FFCu32 so loading r2 succeeds
        // (zeroing r2 and writing 4 bytes) and loading r3 zeros r3 before
        // faulting at unmapped 0x2000_1000. On fault rollback, neither
        // `WasmCpuState` nor live `PpcCpu` may have `r2` or `r3` clobbered.
        let mut mem = GuestAddressSpace::new();
        mem.add_region(0x2000_0000, vec![0xAA; 0x1000]);

        let mut cpu = PpcCpu::new();
        cpu.pc = 0x1000;
        cpu.gpr[2] = 0xDEAD_BEEF;
        cpu.gpr[3] = 0x2000_0FFC;

        let mut state = WasmCpuState::from_cpu(&cpu);
        let initial_state = state;
        let mut ctx = WasmExecCtx::new(10, 0, 1);
        let mut tlb = WasmDirectTlbCache::new();

        // lswi rt=2, ra=3, nb=8: opcd=31, xo=597
        let lswi_word: u32 = (31 << 26) | (2 << 21) | (3 << 16) | (8 << 11) | (597 << 1);

        let _guard = SessionGuard::enter(ActiveWasmJitSession {
            cpu: &mut cpu,
            mem: &mut mem,
            state: &mut state,
            ctx: &mut ctx,
            tlb: &mut tlb,
        });
        let ret = helper_step(0, lswi_word, 0x1000);
        drop(_guard);

        assert_eq!(ret, FAULT);
        assert_eq!(
            state, initial_state,
            "WasmCpuState must not keep partial lswi mutations"
        );
        assert_eq!(cpu.gpr[2], 0xDEAD_BEEF, "live cpu r2 must be restored");
        assert_eq!(
            cpu.gpr[3], 0x2000_0FFC,
            "live cpu base register r3 must be restored"
        );
        assert_eq!(cpu.pc, 0x1000);
    }

    #[test]
    fn session_guard_clears_active_session_after_panic() {
        let mut mem = GuestAddressSpace::new();
        let mut cpu = PpcCpu::new();
        let mut state = WasmCpuState::from_cpu(&cpu);
        let mut ctx = WasmExecCtx::new(1, 0, 1);
        let mut tlb = WasmDirectTlbCache::new();

        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = SessionGuard::enter(ActiveWasmJitSession {
                cpu: &mut cpu,
                mem: &mut mem,
                state: &mut state,
                ctx: &mut ctx,
                tlb: &mut tlb,
            });
            assert!(ACTIVE_SESSION.with(|slot| slot.get().is_some()));
            panic!("simulated host dispatch unwind");
        }));
        assert!(res.is_err());
        assert!(ACTIVE_SESSION.with(|slot| slot.get().is_none()));
    }

    #[test]
    fn direct_tlb_cache_clears_entries_when_epochs_change() {
        let mut tlb = WasmDirectTlbCache::new();
        let mut mem = GuestAddressSpace::new();
        mem.add_region(0x1000_0000, vec![0; 0x2000]);
        tlb.read_epoch = Some([1, 2]);
        tlb.write_epoch = Some([1, 2, 3, 4]);
        tlb.tlb.set_read_page(0x10000, 0x4000);
        tlb.tlb.set_write_page(0x10000, 0x4000);
        tlb.refused[0] = 0x10001;
        tlb.write_refused[0] = 0x10001;

        tlb.validate(&mem);
        // Any epoch mismatch (including non-wasm32 -> None) must clear tags and refused entries.
        assert!(tlb.tlb.as_bytes().iter().all(|&b| b == 0));
        assert_eq!(tlb.refused[0], 0);
        assert_eq!(tlb.write_refused[0], 0);
    }

    fn retiring_ppc_loop_dispatch(_handle: u32, _state_ptr: u32, _ctx_ptr: u32) -> u32 {
        with_active_session(0, |s| unsafe {
            let state = &mut *s.state;
            let ctx = &*s.ctx;
            let budget_off = WasmExecCtx::OFF_BUDGET as usize;
            let budget =
                u64::from_le_bytes(ctx.as_bytes()[budget_off..budget_off + 8].try_into().unwrap())
                    as u32;
            let mut r3 = u32::from_le_bytes(state.as_bytes()[12..16].try_into().unwrap());
            let ctr_off = WasmCpuState::OFF_CTR as usize;
            let pc_off = WasmCpuState::OFF_PC as usize;
            let mut ctr =
                u32::from_le_bytes(state.as_bytes()[ctr_off..ctr_off + 4].try_into().unwrap());
            let mut pc =
                u32::from_le_bytes(state.as_bytes()[pc_off..pc_off + 4].try_into().unwrap());
            let mut retired = 0u32;
            while retired + 2 <= budget && pc == 0x1000_0000 {
                r3 = r3.wrapping_add(1);
                ctr = ctr.wrapping_sub(1);
                retired += 2;
                if ctr == 0 {
                    pc = 0x1000_0008;
                    break;
                }
            }
            state.as_bytes_mut()[12..16].copy_from_slice(&r3.to_le_bytes());
            state.as_bytes_mut()[ctr_off..ctr_off + 4].copy_from_slice(&ctr.to_le_bytes());
            state.as_bytes_mut()[pc_off..pc_off + 4].copy_from_slice(&pc.to_le_bytes());
            retired
        })
    }

    #[test]
    fn trace_hook_profiles_installs_and_executes_hot_loop_region_with_parity() {
        let loop_pc = 0x1000_0000u32;
        let halt_pc = 0x1000_0008u32;
        let setup = || {
            let mut mem = GuestAddressSpace::new();
            let mut code = vec![0u8; 0x1000];
            // 0x1000_0000: addi r3, r3, 1; bdnz 0x1000_0000; blr
            code[0..4].copy_from_slice(&0x3863_0001u32.to_be_bytes());
            code[4..8].copy_from_slice(&0x4200_FFFCu32.to_be_bytes());
            code[8..12].copy_from_slice(&0x4E80_0020u32.to_be_bytes());
            mem.add_region(loop_pc, code);
            let mut cpu = PpcCpu::new();
            cpu.pc = loop_pc;
            cpu.gpr[3] = 0;
            cpu.ctr = 2_000;
            (cpu, mem)
        };

        // Reference run with interpreter only.
        let (mut ref_cpu, mut ref_mem) = setup();
        let mut no_import = |_: u64, _: u32, _: &mut PpcCpu, _: &mut GuestAddressSpace| -> ppc::PpcImportAction {
            unreachable!("hot loop does not invoke imports")
        };
        let _ = ref_cpu.run_with_imports_and_cycle_handler(
            &mut ref_mem,
            1_000,
            halt_pc,
            0xFFFF_0000,
            0,
            &mut no_import,
        );

        // Enabled Wasm JIT run: warm loop via the real PPC run loop to queue a
        // compile job, install the handle, then execute the installed region.
        let (mut jit_cpu, mut jit_mem) = setup();
        let mut jit = PpcWasmJitState::default();
        jit.set_enabled(true);
        let _ = jit_cpu.run_with_imports_and_cycle_handler_and_trace(
            &mut jit_mem,
            500,
            halt_pc,
            0xFFFF_0000,
            0,
            &mut no_import,
            |cpu, mem, rem, halt, trap, imp| jit.trace_hook(cpu, mem, rem, halt, trap, imp),
        );
        let queued = jit.take_pending_compiles();
        assert_eq!(queued.len(), 1, "hot PPC loop must queue one WasmCompileJob");
        assert!(queued[0].wasm_bytes.starts_with(b"\0asm\x01\0\0\0"));
        assert!(matches!(
            jit.complete_compile(queued[0].id, 17, &mut jit_mem, false),
            WasmInstallOutcome::Installed { .. }
        ));

        set_ppc_wasm_jit_dispatch_fn(Some(retiring_ppc_loop_dispatch));
        let _ = jit_cpu.run_with_imports_and_cycle_handler_and_trace(
            &mut jit_mem,
            500,
            halt_pc,
            0xFFFF_0000,
            0,
            &mut no_import,
            |cpu, mem, rem, halt, trap, imp| jit.trace_hook(cpu, mem, rem, halt, trap, imp),
        );
        set_ppc_wasm_jit_dispatch_fn(None);

        let stats = jit.stats();
        assert_eq!(stats.regions_installed, 1);
        assert!(stats.region_runs >= 1, "expected installed region run (stats={stats:?})");
        assert!(
            stats.region_instructions > 0,
            "expected retired region instructions (stats={stats:?})"
        );
        assert_eq!(jit_cpu.gpr[3], ref_cpu.gpr[3]);
        assert_eq!(jit_cpu.ctr, ref_cpu.ctr);
        assert_eq!(jit_cpu.pc, ref_cpu.pc);
    }
}
