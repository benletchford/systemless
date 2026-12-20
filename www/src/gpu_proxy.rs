//! Guest-visible GPU rendering from the emulation worker.
//!
//! The renderer traits are synchronous: guest execution resumes only after
//! results are committed to guest memory. A browser cannot wait for WebGPU on
//! the thread that owns the device, so the emulation worker sends a snapshot
//! to a dedicated compute worker and blocks on a shared reply buffer. Any
//! failure returns an error, which leaves guest pixels to the CPU path.
use crate::gpu_wire::{decode_response, RequestKind, RequestRef, Response};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use systemless::gpu_compute::{quickdraw_prefers_blit, quickdraw_prefers_raster, Qd3dWorkEstimate};
use systemless::systems::macintosh::loader::ppc::classic_gl::gpu::{
    ClassicGlGpuBatch, ClassicGlGpuFlushStats, ClassicGlGpuRenderer,
};
use systemless::systems::macintosh::loader::ppc::{
    PpcQ3GpuFrame, PpcQ3GpuRenderer, PpcQ3RasterFrame,
};
use systemless::systems::macintosh::quickdraw::gpu::{
    QuickDrawGpuBlit, QuickDrawGpuCommand, QuickDrawGpuPackedCopy, QuickDrawGpuPixel,
    QuickDrawGpuRenderer,
};

/// Blocking request/reply channel to the device owner.
pub trait GpuTransport {
    /// `capacity` bounds the encoded reply. An error means the reply is
    /// unavailable, including a timeout; the transport must then reject all
    /// later calls, because a late reply could otherwise be misattributed.
    fn call(&self, request: &[u8], capacity: usize) -> Result<Vec<u8>, String>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dispatch {
    /// No requests; guest drawing stays on the CPU.
    Off,
    /// The desktop heuristics: only work that amortizes a round trip.
    Adaptive,
    /// Every supported operation, for CPU/GPU equivalence checks.
    Forced,
}

impl Dispatch {
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Adaptive => "adaptive",
            Self::Forced => "force",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "off" | "cpu" | "0" => Some(Self::Off),
            "adaptive" | "gpu" | "1" => Some(Self::Adaptive),
            "force" | "forced" => Some(Self::Forced),
            _ => None,
        }
    }
}

/// Page options for guest-visible GPU compute. `?renderer=wgpu` enables
/// adaptive dispatch; `gpu_compute=adaptive|force|off` selects it explicitly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputeOptions {
    pub mode: &'static str,
    pub timeout_ms: Option<u32>,
    /// Test-only: fail the device this long after it becomes ready.
    pub inject_failure_after_ms: Option<u32>,
}

impl ComputeOptions {
    #[cfg(test)]
    pub fn from_query(search: &str) -> Option<Self> {
        Self::from_query_with_default(search, false)
    }

    pub fn from_query_with_default(search: &str, adaptive_default: bool) -> Option<Self> {
        let mut renderer_wgpu = false;
        let mut mode = None;
        let mut timeout_ms = None;
        let mut inject_failure_after_ms = None;
        for part in search.trim_start_matches('?').split('&') {
            let (key, value) = part.split_once('=').unwrap_or((part, ""));
            match key {
                "renderer" => renderer_wgpu = value == "wgpu",
                "gpu_compute" => mode = Some(Dispatch::parse(value)),
                "gpu_compute_timeout_ms" => timeout_ms = value.parse().ok(),
                "gpu_compute_inject_loss_ms" => inject_failure_after_ms = value.parse().ok(),
                _ => {}
            }
        }
        let dispatch = match mode {
            Some(Some(dispatch)) => dispatch,
            // An unrecognized explicit mode never enables GPU work.
            Some(None) => return None,
            None if renderer_wgpu || adaptive_default => Dispatch::Adaptive,
            None => return None,
        };
        (dispatch != Dispatch::Off).then_some(Self {
            mode: dispatch.name(),
            timeout_ms: timeout_ms.filter(|ms| (100..=60_000).contains(ms)),
            inject_failure_after_ms,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KindStats {
    pub completed: u64,
    pub failed: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProxyStats {
    pub raster: KindStats,
    pub blit: KindStats,
    pub qd3d: KindStats,
    pub classic_gl: KindStats,
    /// Sticky transport or device failure; all later work stays on the CPU.
    pub disabled: Option<String>,
    pub last_error: Option<String>,
}

struct Shared {
    transport: Box<dyn GpuTransport>,
    dispatch: Cell<Dispatch>,
    stats: RefCell<ProxyStats>,
    /// Authoritative `(fb_id, depth_revision, width, height)` currently
    /// resident on the GPU compute worker's Classic GL depth texture.
    resident_depth: Cell<Option<(u64, u64, u32, u32)>>,
}

/// Cloneable handle: one copy is installed for QuickDraw, one for QD3D, one
/// for Classic OpenGL, and the worker runtime keeps one for dispatch changes
/// and diagnostics.
#[derive(Clone)]
pub struct GpuProxy(Rc<Shared>);

impl GpuProxy {
    pub fn new(transport: Box<dyn GpuTransport>, dispatch: Dispatch) -> Self {
        Self(Rc::new(Shared {
            transport,
            dispatch: Cell::new(dispatch),
            stats: Default::default(),
            resident_depth: Cell::new(None),
        }))
    }

    pub fn set_dispatch(&self, dispatch: Dispatch) {
        self.0.dispatch.set(dispatch);
    }

    pub fn stats(&self) -> ProxyStats {
        self.0.stats.borrow().clone()
    }

    fn dispatch(&self) -> Dispatch {
        if self.0.stats.borrow().disabled.is_some() {
            Dispatch::Off
        } else {
            self.0.dispatch.get()
        }
    }

    /// One blocking round trip. `accept` checks the reply shape before the
    /// operation is counted as completed and its pixels reach guest memory.
    fn call<T>(
        &self,
        request: RequestRef<'_>,
        accept: impl FnOnce(Response) -> Option<T>,
    ) -> Result<T, String> {
        if let Some(reason) = &self.0.stats.borrow().disabled {
            return Err(reason.clone());
        }
        let kind = request.kind();
        let reply = self
            .0
            .transport
            .call(&request.encode(), request.response_capacity());
        let mut stats = self.0.stats.borrow_mut();
        let result = match reply.map(|bytes| decode_response(&bytes)) {
            Ok(Ok(response)) => {
                accept(response).ok_or_else(|| "GPU compute returned an unexpected response".into())
            }
            Ok(Err(failure)) => {
                if failure.fatal {
                    stats.disabled = Some(failure.message.clone());
                }
                Err(failure.message)
            }
            Err(error) => {
                let error = format!("GPU compute unavailable: {error}");
                stats.disabled = Some(error.clone());
                Err(error)
            }
        };
        let counter = match kind {
            RequestKind::Raster => &mut stats.raster,
            RequestKind::Blit => &mut stats.blit,
            RequestKind::Qd3d => &mut stats.qd3d,
            RequestKind::ClassicGl => &mut stats.classic_gl,
        };
        match &result {
            Ok(_) => counter.completed += 1,
            Err(error) => {
                counter.failed += 1;
                if stats.last_error.as_ref() != Some(error) {
                    web_log(&format!("[GPU] CPU fallback: {error}"));
                    stats.last_error = Some(error.clone());
                }
            }
        }
        result
    }
}

fn web_log(message: &str) {
    #[cfg(target_arch = "wasm32")]
    web_sys::console::warn_1(&message.into());
    #[cfg(not(target_arch = "wasm32"))]
    let _ = message;
}

impl QuickDrawGpuRenderer for GpuProxy {
    fn prefers_precomputed_raster(&self) -> bool {
        // Adaptive dispatch evaluates polygon coverage in the kernel. Forced
        // dispatch also sends CPU-built spans and glyph atlases, exercising
        // every raster shape, as the desktop forced writeback tests do.
        self.dispatch() == Dispatch::Forced
    }

    fn prefers_raster(&self, command: &QuickDrawGpuCommand) -> bool {
        match self.dispatch() {
            Dispatch::Off => false,
            Dispatch::Adaptive => quickdraw_prefers_raster(command),
            Dispatch::Forced => true,
        }
    }

    fn prefers_blit(&self, destination_pixels: usize, expensive_color: bool) -> bool {
        match self.dispatch() {
            Dispatch::Off => false,
            Dispatch::Adaptive => quickdraw_prefers_blit(destination_pixels, expensive_color),
            Dispatch::Forced => true,
        }
    }

    fn render_blit_cells(
        &mut self,
        command: &QuickDrawGpuBlit,
    ) -> Result<Vec<QuickDrawGpuPixel>, String> {
        self.call(RequestRef::BlitCells(command), |reply| match reply {
            Response::Pixels(pixels) => Some(pixels),
            _ => None,
        })
    }

    fn render_packed_blit(&mut self, command: &QuickDrawGpuPackedCopy) -> Result<Vec<u8>, String> {
        self.call(RequestRef::PackedBlit(command), |reply| match reply {
            Response::Bytes(bytes) => Some(bytes),
            _ => None,
        })
    }

    fn render_blit(&mut self, command: &QuickDrawGpuBlit) -> Result<Vec<u32>, String> {
        self.call(RequestRef::Blit(command), |reply| match reply {
            Response::Words(words) => Some(words),
            _ => None,
        })
    }

    fn render(
        &mut self,
        command: &QuickDrawGpuCommand,
        background: &[u32],
    ) -> Result<Vec<QuickDrawGpuPixel>, String> {
        self.call(
            RequestRef::Raster {
                command,
                background,
            },
            |reply| match reply {
                Response::Pixels(pixels) => Some(pixels),
                _ => None,
            },
        )
    }
}

impl GpuProxy {
    fn render_frame(
        &self,
        frame: &PpcQ3RasterFrame,
        background: &[u16],
        clut: Option<&[[u16; 3]; 256]>,
    ) -> Result<Vec<u16>, String> {
        self.call(
            RequestRef::Qd3d {
                frame,
                background,
                clut,
            },
            |reply| match reply {
                Response::Halfwords(pixels) if pixels.len() == background.len() => Some(pixels),
                _ => None,
            },
        )
    }
}

impl PpcQ3GpuRenderer for GpuProxy {
    fn prefers_native(&self, frame: &PpcQ3RasterFrame) -> bool {
        match self.dispatch() {
            Dispatch::Off => false,
            Dispatch::Adaptive => Qd3dWorkEstimate::of(frame).prefers_gpu(),
            Dispatch::Forced => true,
        }
    }

    fn render(&mut self, frame: &PpcQ3GpuFrame, background: &[u16]) -> Result<Vec<u16>, String> {
        self.render_native(&PpcQ3RasterFrame::from(frame), background)
    }

    fn render_native(
        &mut self,
        frame: &PpcQ3RasterFrame,
        background: &[u16],
    ) -> Result<Vec<u16>, String> {
        self.render_frame(frame, background, None)
    }

    fn render_indexed(
        &mut self,
        frame: &PpcQ3RasterFrame,
        background: &[u16],
        clut: &[[u16; 3]; 256],
    ) -> Result<Vec<u16>, String> {
        self.render_frame(frame, background, Some(clut))
    }
}

impl ClassicGlGpuRenderer for GpuProxy {
    fn is_available(&self) -> bool {
        self.dispatch() != Dispatch::Off
    }

    fn supports_deferred_depth_readback(&self) -> bool {
        self.is_available()
    }

    fn has_resident_depth(&self, fb_id: u64, depth_revision: u64, width: u32, height: u32) -> bool {
        fb_id != 0
            && self.is_available()
            && self.0.resident_depth.get() == Some((fb_id, depth_revision, width, height))
    }

    fn execute_batch(
        &mut self,
        batch: &ClassicGlGpuBatch,
        color: &mut [[u8; 4]],
        depth: &mut [f32],
    ) -> Result<ClassicGlGpuFlushStats, String> {
        if !self.is_available() {
            return Err("Classic GL GPU compute is disabled".into());
        }
        let pixel_count = (batch.width as usize)
            .checked_mul(batch.height as usize)
            .ok_or_else(|| "Classic GL framebuffer dimensions overflow".to_owned())?;
        if batch.width == 0
            || batch.height == 0
            || color.len() != pixel_count
            || depth.len() != pixel_count
        {
            return Err("Classic GL GPU batch dimensions mismatch framebuffer".into());
        }
        let depth_resident =
            self.has_resident_depth(batch.fb_id, batch.depth_revision, batch.width, batch.height);
        let color_len = color.len();
        let depth_len = depth.len();
        let writes_color = batch.writes_color;
        let result = self.call(
            RequestRef::ClassicGlBatch {
                batch,
                color: batch.needs_color_upload.then_some(&*color),
                depth: (batch.needs_depth_upload && !depth_resident).then_some(&*depth),
            },
            |reply| match reply {
                Response::ClassicGlBatch {
                    stats,
                    resident_depth,
                    color: out_color,
                    depth: out_depth,
                } => {
                    let color_ok = if writes_color {
                        out_color.as_ref().is_some_and(|c| c.len() == color_len)
                    } else {
                        out_color.is_none()
                    };
                    let depth_ok = if stats.readback_depth {
                        out_depth.as_ref().is_some_and(|d| d.len() == depth_len)
                    } else {
                        out_depth.is_none()
                    };
                    (color_ok && depth_ok).then_some((stats, resident_depth, out_color, out_depth))
                }
                _ => None,
            },
        );
        match result {
            Ok((stats, resident_depth, out_color, out_depth)) => {
                self.0.resident_depth.set(resident_depth);
                if let Some(out_color) = out_color {
                    color.copy_from_slice(&out_color);
                }
                if let Some(out_depth) = out_depth {
                    depth.copy_from_slice(&out_depth);
                }
                Ok(stats)
            }
            Err(error) => {
                self.0.resident_depth.set(None);
                Err(error)
            }
        }
    }

    fn readback_depth(
        &mut self,
        fb_id: u64,
        depth_revision: u64,
        width: u32,
        height: u32,
        depth: &mut [f32],
    ) -> Result<bool, String> {
        if !self.has_resident_depth(fb_id, depth_revision, width, height) {
            return Ok(false);
        }
        let pixel_count = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(|| "Classic GL depth readback dimensions overflow".to_owned())?;
        if width == 0 || height == 0 || depth.len() != pixel_count {
            return Err("Classic GL depth readback dimensions mismatch framebuffer".into());
        }
        let depth_len = depth.len();
        let result = self.call(
            RequestRef::ClassicGlReadbackDepth {
                fb_id,
                depth_revision,
                width,
                height,
            },
            |reply| match reply {
                Response::ClassicGlDepth(out_depth)
                    if out_depth.as_ref().is_none_or(|d| d.len() == depth_len) =>
                {
                    Some(out_depth)
                }
                _ => None,
            },
        );
        match result {
            Ok(Some(out_depth)) => {
                depth.copy_from_slice(&out_depth);
                Ok(true)
            }
            Ok(None) => {
                self.0.resident_depth.set(None);
                Ok(false)
            }
            Err(error) => {
                self.0.resident_depth.set(None);
                Err(error)
            }
        }
    }
}

/// The emulation worker's `systemlessGpuCompute(request, capacity)` global.
/// It returns the reply bytes, or throws once the compute worker is lost.
#[cfg(target_arch = "wasm32")]
pub struct WorkerTransport;

#[cfg(target_arch = "wasm32")]
impl GpuTransport for WorkerTransport {
    fn call(&self, request: &[u8], capacity: usize) -> Result<Vec<u8>, String> {
        use wasm_bindgen::JsCast;
        let function = js_sys::Reflect::get(
            &js_sys::global(),
            &wasm_bindgen::JsValue::from_str("systemlessGpuCompute"),
        )
        .ok()
        .and_then(|value| value.dyn_into::<js_sys::Function>().ok())
        .ok_or("compute bridge is not installed")?;
        let reply = function
            .call2(
                &wasm_bindgen::JsValue::UNDEFINED,
                &js_sys::Uint8Array::from(request),
                &wasm_bindgen::JsValue::from_f64(capacity as f64),
            )
            .map_err(|error| {
                error
                    .dyn_ref::<js_sys::Error>()
                    .map(|error| String::from(error.message()))
                    .or_else(|| error.as_string())
                    .unwrap_or_else(|| "compute bridge failed".into())
            })?;
        reply
            .dyn_into::<js_sys::Uint8Array>()
            .map(|bytes| bytes.to_vec())
            .map_err(|_| "compute bridge returned no reply".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu_wire::{encode_response, Failure, Request};

    /// Decodes each request and answers like a device that copies backgrounds.
    struct Loopback {
        calls: Rc<Cell<u32>>,
        fail_after: Option<u32>,
    }

    impl GpuTransport for Loopback {
        fn call(&self, request: &[u8], capacity: usize) -> Result<Vec<u8>, String> {
            self.calls.set(self.calls.get() + 1);
            if self
                .fail_after
                .is_some_and(|limit| self.calls.get() > limit)
            {
                return Err("timed out".into());
            }
            let reply = match Request::decode(request).map_err(|e| e.to_string())? {
                Request::Raster { background, .. } => Ok(Response::Pixels(
                    background
                        .into_iter()
                        .map(|value| QuickDrawGpuPixel {
                            value: !value,
                            covered: true,
                        })
                        .collect(),
                )),
                Request::Qd3d { background, .. } => Ok(Response::Halfwords(
                    background.into_iter().map(|v| v & 0x7fff).collect(),
                )),
                Request::Blit(_) => Ok(Response::Bytes(vec![1])),
                Request::PackedBlit(_) => Err(Failure {
                    fatal: true,
                    message: "device lost".into(),
                }),
                Request::BlitCells(_) => Err(Failure {
                    fatal: false,
                    message: "exceeds limits".into(),
                }),
                Request::ClassicGlBatch { batch, .. } => {
                    let pixels = (batch.width as usize) * (batch.height as usize);
                    let readback_depth = batch.writes_depth && !batch.skip_depth_readback;
                    Ok(Response::ClassicGlBatch {
                        stats: ClassicGlGpuFlushStats {
                            readback_depth,
                            ..Default::default()
                        },
                        resident_depth: (batch.fb_id != 0 && batch.writes_depth).then_some((
                            batch.fb_id,
                            batch.next_depth_revision,
                            batch.width,
                            batch.height,
                        )),
                        color: batch.writes_color.then(|| vec![[10, 20, 30, 255]; pixels]),
                        depth: readback_depth.then(|| vec![0.25; pixels]),
                    })
                }
                Request::ClassicGlReadbackDepth { width, height, .. } => {
                    Ok(Response::ClassicGlDepth(Some(vec![
                        0.5;
                        (width as usize)
                            * (height as usize)
                    ])))
                }
            };
            let bytes = encode_response(&reply);
            assert!(bytes.len() <= capacity);
            Ok(bytes)
        }
    }

    fn command() -> QuickDrawGpuCommand {
        QuickDrawGpuCommand {
            mask: None,
            clip_rows: None,
            polygon_edges: Some(vec![[0., 2., 0., 0.]]),
            area: [0, 0, 2, 1],
            rect: [0, 0, 2, 1],
            border: None,
            pattern: [0xff; 8],
            transfer: [[0, 0], [0, 0]],
        }
    }

    fn frame() -> PpcQ3RasterFrame {
        PpcQ3RasterFrame {
            width: 2,
            height: 1,
            viewport: [0, 0, 1, 0],
            clear_color: None,
            textures: vec![],
            draws: vec![],
        }
    }

    fn proxy(fail_after: Option<u32>, dispatch: Dispatch) -> (GpuProxy, Rc<Cell<u32>>) {
        let calls = Rc::new(Cell::new(0));
        let transport = Loopback {
            calls: calls.clone(),
            fail_after,
        };
        (GpuProxy::new(Box::new(transport), dispatch), calls)
    }

    #[test]
    fn replies_reach_the_guest_and_are_counted_by_kind() {
        let (mut proxy, _) = proxy(None, Dispatch::Forced);
        let pixels = QuickDrawGpuRenderer::render(&mut proxy, &command(), &[1, 2]).unwrap();
        assert_eq!(pixels[0].value, !1);
        let frame_pixels = proxy.render_native(&frame(), &[0x8001, 2]).unwrap();
        assert_eq!(frame_pixels, vec![1, 2]);
        // A mismatched reply variant is an error, never committed pixels.
        assert!(QuickDrawGpuRenderer::render_blit(&mut proxy, &blit()).is_err());
        let stats = proxy.stats();
        assert_eq!(stats.raster.completed, 1);
        assert_eq!(stats.qd3d.completed, 1);
        assert_eq!(stats.blit.failed, 1);
        assert!(stats.disabled.is_none());
        // Declined work is per operation; a fatal device failure is sticky.
        assert!(proxy.render_blit_cells(&blit()).is_err());
        assert!(proxy.prefers_blit(1, true));
        assert!(proxy.render_packed_blit(&packed()).is_err());
        assert!(!proxy.prefers_blit(1, true));
        assert_eq!(proxy.stats().disabled.as_deref(), Some("device lost"));
    }

    fn packed() -> QuickDrawGpuPackedCopy {
        QuickDrawGpuPackedCopy {
            depth: 8,
            width: 1,
            height: 1,
            source_stride: 1,
            source_bit: 0,
            source: vec![0],
            destination_stride: 1,
            destination_bit: 0,
            background: vec![0],
            palette: None,
        }
    }

    #[test]
    fn transport_failure_is_sticky_and_returns_work_to_the_cpu() {
        let (mut proxy, calls) = proxy(Some(1), Dispatch::Forced);
        assert!(proxy.prefers_raster(&command()));
        assert!(QuickDrawGpuRenderer::render(&mut proxy, &command(), &[0, 0]).is_ok());
        assert!(QuickDrawGpuRenderer::render(&mut proxy, &command(), &[0, 0]).is_err());
        assert_eq!(calls.get(), 2);
        // No further round trips are attempted, and no work is preferred.
        assert!(QuickDrawGpuRenderer::render(&mut proxy, &command(), &[0, 0]).is_err());
        assert_eq!(calls.get(), 2);
        assert!(!proxy.prefers_raster(&command()));
        assert!(!proxy.prefers_blit(1 << 20, true));
        assert!(!proxy.prefers_native(&frame()));
        assert!(proxy.stats().disabled.unwrap().contains("timed out"));
    }

    #[test]
    fn dispatch_modes_select_work_before_any_request() {
        let (proxy, calls) = proxy(None, Dispatch::Off);
        assert!(!proxy.prefers_raster(&command()));
        assert!(!proxy.prefers_native(&frame()));
        proxy.set_dispatch(Dispatch::Adaptive);
        // A two-pixel polygon cannot amortize a round trip.
        assert!(!proxy.prefers_raster(&command()));
        assert!(proxy.prefers_blit(16_384, true));
        assert!(!proxy.prefers_blit(16_384, false));
        assert!(!proxy.prefers_precomputed_raster());
        proxy.set_dispatch(Dispatch::Forced);
        assert!(proxy.prefers_raster(&command()));
        assert!(proxy.prefers_precomputed_raster());
        assert_eq!(calls.get(), 0);
        assert_eq!(Dispatch::parse("force"), Some(Dispatch::Forced));
        assert_eq!(Dispatch::parse("cpu"), Some(Dispatch::Off));
        assert_eq!(Dispatch::parse("nope"), None);
    }

    #[test]
    fn catalogue_default_respects_explicit_overrides() {
        assert_eq!(
            ComputeOptions::from_query_with_default("", true)
                .unwrap()
                .mode,
            "adaptive"
        );
        for mode in ["off", "cpu", "0", "bogus"] {
            assert_eq!(
                ComputeOptions::from_query_with_default(&format!("?gpu_compute={mode}"), true),
                None
            );
        }
        assert_eq!(
            ComputeOptions::from_query_with_default("?gpu_compute=force", true)
                .unwrap()
                .mode,
            "force"
        );
        assert_eq!(ComputeOptions::from_query_with_default("", false), None);
    }

    #[test]
    fn page_options_require_an_explicit_opt_in() {
        assert_eq!(ComputeOptions::from_query(""), None);
        assert_eq!(ComputeOptions::from_query("?renderer=worker"), None);
        let wgpu = ComputeOptions::from_query("?renderer=wgpu").unwrap();
        assert_eq!(wgpu.mode, "adaptive");
        assert_eq!(
            ComputeOptions::from_query("?renderer=wgpu&gpu_compute=off"),
            None
        );
        assert_eq!(
            ComputeOptions::from_query("?gpu_compute=bogus&renderer=wgpu"),
            None
        );
        let forced =
            ComputeOptions::from_query("?gpu_compute=force&gpu_compute_timeout_ms=9000").unwrap();
        assert_eq!(
            forced,
            ComputeOptions {
                mode: "force",
                timeout_ms: Some(9000),
                inject_failure_after_ms: None,
            }
        );
        // Out-of-range deadlines keep the default rather than hanging the guest.
        let unbounded = ComputeOptions::from_query("?gpu_compute=1&gpu_compute_timeout_ms=0");
        assert_eq!(unbounded.unwrap().timeout_ms, None);
        let loss = ComputeOptions::from_query("?gpu_compute=force&gpu_compute_inject_loss_ms=50");
        assert_eq!(loss.unwrap().inject_failure_after_ms, Some(50));
    }

    fn blit() -> QuickDrawGpuBlit {
        QuickDrawGpuBlit {
            width: 1,
            height: 1,
            pixels: vec![0],
            columns: vec![[0, 1]],
            rows: vec![[0, 1]],
            palette: None,
            direct: None,
            clip: None,
            arithmetic: None,
            deep_mask: None,
        }
    }

    #[test]
    fn classic_gl_wire_worker_mixed_draws_overlay_readback_and_fallback_match_software() {
        use systemless::systems::macintosh::loader::ppc::classic_gl::consts::{
            BLEND, COLOR_BUFFER_BIT, DEPTH_BUFFER_BIT, DEPTH_TEST, LINES, MODELVIEW,
            ONE_MINUS_SRC_ALPHA, PROJECTION, QUADS, SRC_ALPHA, TRIANGLES,
        };
        use systemless::systems::macintosh::loader::ppc::classic_gl::gpu::replay_batch_on_cpu;
        use systemless::systems::macintosh::loader::ppc::classic_gl::math::Mat4;
        use systemless::systems::macintosh::loader::ppc::classic_gl::{GlCall, GlContext};
        use systemless::systems::macintosh::loader::ppc::{
            ClassicGlColorBuffer, ClassicGlFramebuffer,
        };

        struct WorkerState {
            fb: ClassicGlFramebuffer,
            resident_depth: Option<(u64, u64, u32, u32)>,
            batch_calls: u32,
            depth_readback_calls: u32,
            omitted_depth_uploads: u32,
            fail_on_call: Option<u32>,
        }

        struct ClassicGlWireWorker(Rc<RefCell<WorkerState>>);

        impl GpuTransport for ClassicGlWireWorker {
            fn call(&self, request: &[u8], capacity: usize) -> Result<Vec<u8>, String> {
                let mut st = self.0.borrow_mut();
                let decoded = Request::decode(request).map_err(|e| e.to_string())?;
                let reply = match decoded {
                    Request::ClassicGlBatch {
                        batch,
                        color,
                        depth,
                    } => {
                        st.batch_calls += 1;
                        if st.fail_on_call == Some(st.batch_calls) {
                            st.resident_depth = None;
                            Err(Failure {
                                fatal: true,
                                message: "WebGPU device lost mid-frame".into(),
                            })
                        } else {
                            let buf = batch.target_buffer.unwrap_or(ClassicGlColorBuffer::Back);
                            if batch.needs_color_upload {
                                let upload = color.expect("color upload required");
                                st.fb
                                    .raster_target(buf)
                                    .unwrap()
                                    .color
                                    .copy_from_slice(&upload);
                            }
                            if batch.needs_depth_upload {
                                if let Some(upload) = depth {
                                    st.fb
                                        .raster_target(buf)
                                        .unwrap()
                                        .depth
                                        .copy_from_slice(&upload);
                                } else {
                                    assert_eq!(
                                        st.resident_depth,
                                        Some((
                                            batch.fb_id,
                                            batch.depth_revision,
                                            batch.width,
                                            batch.height
                                        )),
                                        "worker must already hold resident depth when upload is omitted"
                                    );
                                    st.omitted_depth_uploads += 1;
                                }
                            }
                            replay_batch_on_cpu(&batch, &mut st.fb);
                            let readback_depth = batch.writes_depth && !batch.skip_depth_readback;
                            if batch.fb_id != 0 && (batch.writes_depth || batch.needs_depth_upload)
                            {
                                st.resident_depth = Some((
                                    batch.fb_id,
                                    batch.next_depth_revision,
                                    batch.width,
                                    batch.height,
                                ));
                            }
                            let resident_depth = st.resident_depth;
                            let target = st.fb.raster_target(buf).unwrap();
                            let out_color = batch.writes_color.then(|| target.color.to_vec());
                            let out_depth = readback_depth.then(|| target.depth.to_vec());
                            Ok(Response::ClassicGlBatch {
                                stats: ClassicGlGpuFlushStats {
                                    readback_depth,
                                    ..Default::default()
                                },
                                resident_depth,
                                color: out_color,
                                depth: out_depth,
                            })
                        }
                    }
                    Request::ClassicGlReadbackDepth {
                        fb_id,
                        depth_revision,
                        width,
                        height,
                    } => {
                        st.depth_readback_calls += 1;
                        let hit = st.resident_depth == Some((fb_id, depth_revision, width, height));
                        let out = hit.then(|| {
                            st.fb
                                .raster_target(ClassicGlColorBuffer::Back)
                                .unwrap()
                                .depth
                                .to_vec()
                        });
                        Ok(Response::ClassicGlDepth(out))
                    }
                    other => panic!("unexpected request: {other:?}"),
                };
                let bytes = encode_response(&reply);
                assert!(
                    bytes.len() <= capacity,
                    "reply {} bytes exceeded capacity {capacity}",
                    bytes.len()
                );
                Ok(bytes)
            }
        }

        let run_sequence = |proxy: Option<GpuProxy>| {
            let mut ctx = GlContext::new(true);
            let mut fb = ClassicGlFramebuffer::new(16, 16, true).unwrap();
            ctx.attach_drawable(16, 16);
            if let Some(proxy) = proxy {
                ctx.set_gpu_renderer(Box::new(proxy));
            }
            let submit_all =
                |ctx: &mut GlContext, fb: &mut ClassicGlFramebuffer, calls: Vec<GlCall>| {
                    for call in calls {
                        let mut opt = Some(&mut *fb);
                        ctx.submit(call, &mut opt);
                    }
                };

            // Frame 1: supported clear + depth-tested red triangle, followed by
            // an unsupported CPU-only GL_LINES draw, followed by a supported
            // alpha-blended blue quad that reads back the CPU-drawn line.
            submit_all(
                &mut ctx,
                &mut fb,
                vec![
                    GlCall::Viewport([0, 0, 16, 16]),
                    GlCall::MatrixMode(PROJECTION),
                    GlCall::LoadMatrix(Mat4::IDENTITY),
                    GlCall::MultMatrix(Mat4::ortho(0.0, 16.0, 0.0, 16.0, -1.0, 1.0)),
                    GlCall::MatrixMode(MODELVIEW),
                    GlCall::LoadMatrix(Mat4::IDENTITY),
                    GlCall::Enable(DEPTH_TEST, true),
                    GlCall::ClearColor([0.1, 0.2, 0.3, 1.0]),
                    GlCall::ClearDepth(1.0),
                    GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT),
                    // Supported filled triangle at z = 0.2 -> depth = 0.4.
                    GlCall::Color([1.0, 0.0, 0.0, 1.0]),
                    GlCall::Begin(TRIANGLES),
                    GlCall::Vertex([1.0, 1.0, 0.2, 1.0]),
                    GlCall::Vertex([15.0, 1.0, 0.2, 1.0]),
                    GlCall::Vertex([8.0, 15.0, 0.2, 1.0]),
                    GlCall::End,
                    // Unsupported CPU-only GL_LINES draw forces GPU flush first.
                    GlCall::Color([0.0, 1.0, 0.0, 1.0]),
                    GlCall::Begin(LINES),
                    GlCall::Vertex([0.0, 8.0, 0.5, 1.0]),
                    GlCall::Vertex([15.0, 8.0, 0.5, 1.0]),
                    GlCall::End,
                    // Supported blended quad over both GPU triangle and CPU line.
                    GlCall::Enable(BLEND, true),
                    GlCall::BlendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA),
                    GlCall::Color([0.0, 0.0, 1.0, 0.5]),
                    GlCall::Begin(QUADS),
                    GlCall::Vertex([4.0, 4.0, 0.6, 1.0]),
                    GlCall::Vertex([12.0, 4.0, 0.6, 1.0]),
                    GlCall::Vertex([12.0, 12.0, 0.6, 1.0]),
                    GlCall::Vertex([4.0, 12.0, 0.6, 1.0]),
                    GlCall::End,
                    GlCall::Enable(BLEND, false),
                ],
            );
            // Present path (aglSwapBuffers): defers depth readback on GPU worker.
            ctx.flush_gpu_into_for_swap(&mut fb);
            assert!(fb.swap());
            // Simulate a QuickDraw HUD overlay drawn directly on top of the
            // presented front buffer, verifying guest memory agrees after swap.
            for x in 0..4 {
                fb.set_pixel(ClassicGlColorBuffer::Front, x, 15, [255, 255, 0, 255]);
            }
            let front_after_overlay = fb
                .read_rgba(ClassicGlColorBuffer::Front, 0, 0, 16, 16)
                .unwrap();

            // Frame 2: draw a farther yellow quad WITHOUT clearing depth (must
            // reuse resident GPU depth so the closer depth=0.2 quad wins), swap
            // with deferred depth, then trigger an explicit depth readback via
            // `flush_gpu_into` (as `glReadPixels(GL_DEPTH_COMPONENT)` does).
            submit_all(
                &mut ctx,
                &mut fb,
                vec![
                    GlCall::Color([1.0, 1.0, 0.0, 1.0]),
                    GlCall::Begin(QUADS),
                    GlCall::Vertex([2.0, 2.0, -0.5, 1.0]),
                    GlCall::Vertex([14.0, 2.0, -0.5, 1.0]),
                    GlCall::Vertex([14.0, 14.0, -0.5, 1.0]),
                    GlCall::Vertex([2.0, 14.0, -0.5, 1.0]),
                    GlCall::End,
                ],
            );
            ctx.flush_gpu_into_for_swap(&mut fb);
            ctx.flush_gpu_into(&mut fb);
            let back_rgba = fb
                .read_rgba(ClassicGlColorBuffer::Back, 0, 0, 16, 16)
                .unwrap();
            let depth_vals: Vec<f32> = (0..16)
                .flat_map(|y| (0..16).map(move |x| (x, y)))
                .map(|(x, y)| fb.depth_at(x, y).unwrap())
                .collect();
            (front_after_overlay, back_rgba, depth_vals)
        };

        let (sw_front, sw_back, sw_depth) = run_sequence(None);

        // 1. Healthy WebGPU worker proxy path: exact parity + deferred depth reuse.
        let worker_state = Rc::new(RefCell::new(WorkerState {
            fb: ClassicGlFramebuffer::new(16, 16, true).unwrap(),
            resident_depth: None,
            batch_calls: 0,
            depth_readback_calls: 0,
            omitted_depth_uploads: 0,
            fail_on_call: None,
        }));
        let proxy = GpuProxy::new(
            Box::new(ClassicGlWireWorker(Rc::clone(&worker_state))),
            Dispatch::Adaptive,
        );
        let (gpu_front, gpu_back, gpu_depth) = run_sequence(Some(proxy.clone()));
        assert_eq!(
            gpu_front, sw_front,
            "front buffer + QuickDraw overlay mismatch"
        );
        assert_eq!(
            gpu_back, sw_back,
            "back buffer glReadPixels parity mismatch"
        );
        assert_eq!(gpu_depth, sw_depth, "depth readback parity mismatch");
        let st = worker_state.borrow();
        assert!(
            st.batch_calls >= 3,
            "expected multiple GPU batches, got {}",
            st.batch_calls
        );
        assert!(
            st.omitted_depth_uploads >= 1,
            "expected Frame 2 to reuse resident GPU depth without re-uploading"
        );
        assert!(
            st.depth_readback_calls >= 1,
            "expected deferred depth readback over wire on sync_depth_to_cpu"
        );
        assert_eq!(proxy.stats().classic_gl.failed, 0);
        assert!(proxy.stats().classic_gl.completed >= 3);

        // 2. Mid-frame fatal device loss: uncommitted batch replays on CPU with
        // exact parity and permanently disables further GPU requests.
        let failing_state = Rc::new(RefCell::new(WorkerState {
            fb: ClassicGlFramebuffer::new(16, 16, true).unwrap(),
            resident_depth: None,
            batch_calls: 0,
            depth_readback_calls: 0,
            omitted_depth_uploads: 0,
            fail_on_call: Some(2),
        }));
        let failing_proxy = GpuProxy::new(
            Box::new(ClassicGlWireWorker(Rc::clone(&failing_state))),
            Dispatch::Adaptive,
        );
        let (fb_front, fb_back, fb_depth) = run_sequence(Some(failing_proxy.clone()));
        assert_eq!(
            fb_front, sw_front,
            "fallback front + overlay parity mismatch"
        );
        assert_eq!(fb_back, sw_back, "fallback back buffer parity mismatch");
        assert_eq!(fb_depth, sw_depth, "fallback depth parity mismatch");
        assert!(!failing_proxy.is_available());
        assert_eq!(
            failing_proxy.stats().disabled.as_deref(),
            Some("WebGPU device lost mid-frame")
        );
    }
}
