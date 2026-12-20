//! Browser WebAssembly exports and worker bridge for `m68k`'s `jit-wasm` backend.

fn parse_bool_flag(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "on"
    )
}

/// Parse the explicit, default-off browser opt-in for the 68K WebAssembly JIT
/// from `window.location.search`.
///
/// Recognized query parameters:
/// - `m68k_wasm_jit=1|true|on` enables the 68K Wasm JIT; any other explicit
///   value (such as `0`, `false`, `off`, or an unrecognized string) keeps it
///   disabled and overrides `wasm_jit`.
/// - `wasm_jit=1|true|on` enables the 68K Wasm JIT unless `m68k_wasm_jit` is
///   explicitly present.
pub fn m68k_wasm_jit_from_query(search: &str) -> bool {
    let mut specific: Option<bool> = None;
    let mut shared: Option<bool> = None;
    for part in search.trim_start_matches('?').split('&') {
        if part.is_empty() {
            continue;
        }
        let (key, value) = part.split_once('=').unwrap_or((part, ""));
        match key {
            "m68k_wasm_jit" => specific = Some(parse_bool_flag(value)),
            "wasm_jit" => shared = Some(parse_bool_flag(value)),
            _ => {}
        }
    }
    specific.or(shared).unwrap_or(false)
}

#[cfg(all(feature = "m68k-jit-wasm", target_arch = "wasm32"))]
mod imp {
    use std::cell::Cell;
    use js_sys::{Array, Object, Reflect, Uint8Array};
    use systemless::systems::macintosh::cpu::wasm_jit::{
        self, WasmCompileJob, WasmInstallOutcome, WasmJitStats,
    };
    use systemless::systems::macintosh::runner::{FixtureRunner, MenuBarPolicy};
    use systemless::systems::macintosh::{display, game};
    use wasm_bindgen::prelude::*;

    const FIXED_MAC_TIME: u32 = 3_786_912_000;

    thread_local! {
        static USE_TABLE_DISPATCH: Cell<bool> = const { Cell::new(false) };
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = systemlessM68kJitRun)]
        fn js_m68k_jit_run(handle: u32, state_ptr: u32, ctx_ptr: u32) -> u32;
    }

    /// Invoke a compiled 68K region directly through Rust's exported
    /// `__indirect_function_table` (`table[0]`) using a single Wasm
    /// `call_indirect`, avoiding any JS trampoline crossing per run.
    fn dispatch_wasm_region_table(handle: u32, state_ptr: u32, ctx_ptr: u32) -> u32 {
        if handle == 0 {
            return 0;
        }
        // SAFETY: Table dispatch is only enabled when the host worker installs
        // each region's `run: (i32, i32) -> i32` export into
        // `__indirect_function_table[handle]` before `completeM68kWasmJitCompile`
        // and clears/recycles slots only after `takeM68kWasmJitRetired` or stop.
        let run: extern "C" fn(u32, u32) -> u32 = unsafe { core::mem::transmute(handle as usize) };
        run(state_ptr, ctx_ptr)
    }

    fn dispatch_wasm_region_js(handle: u32, state_ptr: u32, ctx_ptr: u32) -> u32 {
        js_m68k_jit_run(handle, state_ptr, ctx_ptr)
    }

    pub fn set_table_dispatch(use_table: bool) {
        USE_TABLE_DISPATCH.with(|flag| flag.set(use_table));
    }

    pub fn register_worker_dispatch() {
        let dispatch = if USE_TABLE_DISPATCH.with(Cell::get) {
            dispatch_wasm_region_table
        } else {
            dispatch_wasm_region_js
        };
        wasm_jit::set_m68k_wasm_jit_dispatch_fn(Some(dispatch));
    }

    // Raw Wasm-to-Wasm helper exports imported directly by dynamically compiled
    // 68K region modules (`{ env: { memory, read_u8, read_u16, ... } }`).
    #[no_mangle]
    pub extern "C" fn m68k_wasm_jit_read_u8(ctx: u32, addr: u32) -> u64 {
        wasm_jit::helper_read_u8(ctx, addr)
    }

    #[no_mangle]
    pub extern "C" fn m68k_wasm_jit_read_u16(ctx: u32, addr: u32) -> u64 {
        wasm_jit::helper_read_u16(ctx, addr)
    }

    #[no_mangle]
    pub extern "C" fn m68k_wasm_jit_read_u32(ctx: u32, addr: u32) -> u64 {
        wasm_jit::helper_read_u32(ctx, addr)
    }

    #[no_mangle]
    pub extern "C" fn m68k_wasm_jit_write_u8(ctx: u32, addr: u32, val: u32) -> u64 {
        wasm_jit::helper_write_u8(ctx, addr, val)
    }

    #[no_mangle]
    pub extern "C" fn m68k_wasm_jit_write_u16(ctx: u32, addr: u32, val: u32) -> u64 {
        wasm_jit::helper_write_u16(ctx, addr, val)
    }

    #[no_mangle]
    pub extern "C" fn m68k_wasm_jit_write_u32(ctx: u32, addr: u32, val: u32) -> u64 {
        wasm_jit::helper_write_u32(ctx, addr, val)
    }

    #[no_mangle]
    pub extern "C" fn m68k_wasm_jit_code_changed(ctx: u32) -> u32 {
        wasm_jit::helper_code_changed(ctx)
    }

    fn set_num(obj: &Object, key: &str, value: f64) {
        let _ = Reflect::set(
            obj.as_ref(),
            &JsValue::from_str(key),
            &JsValue::from_f64(value),
        );
    }

    pub fn compile_jobs_to_js(jobs: Vec<WasmCompileJob>) -> Array {
        let arr = Array::new();
        for job in jobs {
            let obj = Object::new();
            set_num(&obj, "id", job.id as f64);
            set_num(&obj, "entryPc", job.entry_pc as f64);
            set_num(&obj, "epoch", job.epoch as f64);
            let _ = Reflect::set(
                obj.as_ref(),
                &JsValue::from_str("wasmBytes"),
                &Uint8Array::from(job.wasm_bytes.as_slice()),
            );
            arr.push(&obj);
        }
        arr
    }

    pub fn stats_to_js(stats: WasmJitStats) -> Object {
        let obj = Object::new();
        set_num(&obj, "regionsQueued", stats.regions_queued as f64);
        set_num(&obj, "regionsCompiled", stats.regions_compiled as f64);
        set_num(&obj, "regionsInstalled", stats.regions_installed as f64);
        set_num(&obj, "regionsDeclined", stats.regions_declined as f64);
        set_num(&obj, "staleDiscarded", stats.stale_discarded as f64);
        set_num(&obj, "regionsInvalidated", stats.regions_invalidated as f64);
        set_num(&obj, "regionRuns", stats.region_runs as f64);
        set_num(&obj, "regionInstructions", stats.region_instructions as f64);
        obj
    }

    /// Headless benchmark session for comparing cold/warm frame times and
    /// replay hashes on real 68K applications inside V8/browser WebAssembly.
    #[wasm_bindgen]
    pub struct M68kWasmJitBenchSession {
        runner: FixtureRunner,
    }

    #[wasm_bindgen]
    impl M68kWasmJitBenchSession {
        #[wasm_bindgen(js_name = functionTable)]
        pub fn function_table() -> JsValue {
            wasm_bindgen::function_table()
        }

        #[wasm_bindgen(js_name = setTableDispatch)]
        pub fn set_bench_table_dispatch(use_table: bool) {
            set_table_dispatch(use_table);
        }

        #[wasm_bindgen(js_name = create)]
        pub fn create(
            game_bytes: Uint8Array,
            enable_jit: bool,
        ) -> Result<M68kWasmJitBenchSession, JsValue> {
            register_worker_dispatch();
            let mut runner = game::new_runner();
            runner.set_prefer_powerpc_executables(false);
            runner.set_menu_bar_policy(MenuBarPolicy::InitialKiosk);
            runner.set_app_start_time(FIXED_MAC_TIME);
            let bytes = game_bytes.to_vec();
            let app = game::load_game(&mut runner, &bytes).map_err(|e| JsValue::from_str(&e))?;
            game::init_game(&mut runner, &app);
            if runner.is_powerpc_app() {
                return Err(JsValue::from_str(
                    "loaded game booted as a PowerPC app instead of 68K",
                ));
            }
            runner.set_m68k_wasm_jit_enabled(enable_jit);
            Ok(Self { runner })
        }

        #[wasm_bindgen(js_name = runSlice)]
        pub fn run_slice(&mut self, max_steps: u32, compute_hash: bool) -> Object {
            let (steps, running) = self.runner.run_steps(max_steps as usize, None);
            let hex = if compute_hash {
                self.runner.composite_frame();
                let screen_clut = *self.runner.dispatcher().device_clut;
                let rgba = display::render_screen(
                    self.runner.bus(),
                    self.runner.dispatcher().screen_mode,
                    &screen_clut,
                );
                wasm_jit::replay_sha256_hex(
                    &rgba,
                    self.runner.total_instructions(),
                    self.runner.guest_tick(),
                )
            } else {
                String::new()
            };
            let obj = Object::new();
            set_num(&obj, "steps", steps as f64);
            let _ = Reflect::set(
                obj.as_ref(),
                &JsValue::from_str("running"),
                &JsValue::from_bool(running),
            );
            set_num(&obj, "guestTick", self.runner.guest_tick() as f64);
            set_num(
                &obj,
                "totalInstructions",
                self.runner.total_instructions() as f64,
            );
            let _ = Reflect::set(
                obj.as_ref(),
                &JsValue::from_str("replayHash"),
                &JsValue::from_str(&hex),
            );
            obj
        }

        #[wasm_bindgen(js_name = takeCompiles)]
        pub fn take_compiles(&mut self) -> Array {
            compile_jobs_to_js(self.runner.take_m68k_wasm_jit_compiles())
        }

        #[wasm_bindgen(js_name = completeCompile)]
        pub fn complete_compile(&mut self, job_id: f64, handle: u32) -> bool {
            matches!(
                self.runner
                    .complete_m68k_wasm_jit_compile(job_id as u64, handle),
                WasmInstallOutcome::Installed { .. }
            )
        }

        #[wasm_bindgen(js_name = cancelCompile)]
        pub fn cancel_compile(&mut self, job_id: f64) -> bool {
            self.runner.cancel_m68k_wasm_jit_compile(job_id as u64)
        }

        #[wasm_bindgen(js_name = takeRetired)]
        pub fn take_retired(&mut self) -> Vec<u32> {
            self.runner.take_m68k_wasm_jit_retired()
        }

        #[wasm_bindgen(js_name = stats)]
        pub fn stats(&self) -> Object {
            stats_to_js(self.runner.m68k_wasm_jit_stats())
        }
    }
}

#[cfg(all(feature = "m68k-jit-wasm", target_arch = "wasm32"))]
pub use imp::*;

#[cfg(test)]
mod tests {
    use super::m68k_wasm_jit_from_query;

    #[test]
    fn query_opt_in_is_default_off() {
        assert!(!m68k_wasm_jit_from_query(""));
        assert!(!m68k_wasm_jit_from_query("?"));
        assert!(!m68k_wasm_jit_from_query("?renderer=wgpu&gpu_compute=on"));
        assert!(!m68k_wasm_jit_from_query("?m68k_wasm_jit"));
        assert!(!m68k_wasm_jit_from_query("?m68k_wasm_jit=0"));
        assert!(!m68k_wasm_jit_from_query("?m68k_wasm_jit=false"));
        assert!(!m68k_wasm_jit_from_query("?m68k_wasm_jit=off"));
        assert!(!m68k_wasm_jit_from_query("?m68k_wasm_jit=bogus"));
    }

    #[test]
    fn query_opt_in_accepts_specific_and_shared_flags_with_specific_override() {
        assert!(m68k_wasm_jit_from_query("?m68k_wasm_jit=1"));
        assert!(m68k_wasm_jit_from_query("?m68k_wasm_jit=true"));
        assert!(m68k_wasm_jit_from_query("?foo=bar&m68k_wasm_jit=ON"));
        assert!(m68k_wasm_jit_from_query("?wasm_jit=1"));
        assert!(m68k_wasm_jit_from_query("?wasm_jit=true"));
        assert!(!m68k_wasm_jit_from_query("?wasm_jit=1&m68k_wasm_jit=0"));
        assert!(!m68k_wasm_jit_from_query("?wasm_jit=1&m68k_wasm_jit=off"));
        assert!(!m68k_wasm_jit_from_query("?wasm_jit=1&m68k_wasm_jit=bogus"));
        assert!(m68k_wasm_jit_from_query("?wasm_jit=0&m68k_wasm_jit=1"));
    }
}
