//! Desktop Classic OpenGL 1.2 wgpu renderer with synchronous RGBA8/Depth32Float
//! readback into `ClassicGlFramebuffer`.

use systemless::gpu_compute::ClassicGlCompute;
use systemless::systems::macintosh::loader::ppc::{
    ClassicGlGpuBatch, ClassicGlGpuFlushStats, ClassicGlGpuRenderer,
};

pub(super) struct ClassicGlRenderer {
    state: Option<State>,
    initialization_error: Option<String>,
    last_fallback: Option<String>,
}

struct State {
    health: std::sync::Arc<super::renderer_recovery::Health>,
    core: ClassicGlCompute,
}

impl Drop for ClassicGlRenderer {
    fn drop(&mut self) {
        self.retire_failed_state();
    }
}

impl ClassicGlRenderer {
    pub fn new() -> Self {
        eprintln!("[GPU] Classic GL wgpu backend enabled");
        Self {
            state: None,
            initialization_error: None,
            last_fallback: None,
        }
    }

    fn retire_failed_state(&mut self) {
        if let Some(error) = self
            .state
            .as_ref()
            .and_then(|state| state.health.check().err())
        {
            self.initialization_error = Some(error.to_string());
            if let Some(state) = self.state.take() {
                super::renderer_recovery::retire_compute(state);
            }
        }
    }
}

impl State {
    fn new() -> Result<Self, String> {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
            .map_err(|e| e.to_string())?;
        super::renderer_recovery::report_adapter(&adapter.get_info());
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
            .map_err(|e| e.to_string())?;
        let health = super::renderer_recovery::Health::install(&device, None);
        let core = pollster::block_on(ClassicGlCompute::new(device, queue, health.clone()))?;
        Ok(Self { health, core })
    }

    fn execute_batch(
        &self,
        batch: &ClassicGlGpuBatch,
        color: &mut [[u8; 4]],
        depth: &mut [f32],
    ) -> Result<ClassicGlGpuFlushStats, String> {
        pollster::block_on(self.core.execute_batch(batch, color, depth))
    }

    fn readback_depth(
        &self,
        fb_id: u64,
        depth_revision: u64,
        width: u32,
        height: u32,
        depth: &mut [f32],
    ) -> Result<bool, String> {
        pollster::block_on(
            self.core
                .readback_depth(fb_id, depth_revision, width, height, depth),
        )
    }
}

impl ClassicGlGpuRenderer for ClassicGlRenderer {
    fn is_available(&self) -> bool {
        if self.initialization_error.is_some() {
            return false;
        }
        self.state
            .as_ref()
            .is_none_or(|state| state.health.check().is_ok())
    }

    fn supports_deferred_depth_readback(&self) -> bool {
        true
    }

    fn has_resident_depth(
        &self,
        fb_id: u64,
        depth_revision: u64,
        width: u32,
        height: u32,
    ) -> bool {
        self.state
            .as_ref()
            .is_some_and(|state| state.core.has_resident_depth(fb_id, depth_revision, width, height))
    }

    fn execute_batch(
        &mut self,
        batch: &ClassicGlGpuBatch,
        color: &mut [[u8; 4]],
        depth: &mut [f32],
    ) -> Result<ClassicGlGpuFlushStats, String> {
        self.retire_failed_state();
        if self.state.is_none() && self.initialization_error.is_none() {
            match State::new() {
                Ok(state) => self.state = Some(state),
                Err(error) => self.initialization_error = Some(error),
            }
        }
        let result = match self.state.as_ref() {
            Some(state) => state.execute_batch(batch, color, depth),
            None => Err(self.initialization_error.as_ref().unwrap().clone()),
        };
        self.retire_failed_state();
        if let Err(error) = &result {
            if self.last_fallback.as_ref() != Some(error) {
                eprintln!("[GPU] Classic GL software fallback: {error}");
                self.last_fallback = Some(error.clone());
            }
        } else {
            self.last_fallback = None;
        }
        result
    }

    fn readback_depth(
        &mut self,
        fb_id: u64,
        depth_revision: u64,
        width: u32,
        height: u32,
        depth: &mut [f32],
    ) -> Result<bool, String> {
        self.retire_failed_state();
        let Some(state) = self.state.as_ref() else {
            return Ok(false);
        };
        let result = state.readback_depth(fb_id, depth_revision, width, height, depth);
        self.retire_failed_state();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;
    use systemless::systems::macintosh::loader::ppc::classic_gl::consts::*;
    use systemless::systems::macintosh::loader::ppc::classic_gl::functions::{GlFunction, GlNamed};
    use systemless::systems::macintosh::loader::ppc::classic_gl::{self, GlCall, GlContext};
    use systemless::systems::macintosh::loader::ppc::{ClassicGlColorBuffer, ClassicGlFramebuffer};

    fn gpu_renderer_or_skip() -> Option<ClassicGlRenderer> {
        match State::new() {
            Ok(state) => Some(ClassicGlRenderer {
                state: Some(state),
                initialization_error: None,
                last_fallback: None,
            }),
            Err(error) => {
                assert!(
                    std::env::var_os("SYSTEMLESS_REQUIRE_GPU").is_none(),
                    "GPU required: {error}"
                );
                eprintln!("SKIP Classic GL GPU test: {error}");
                None
            }
        }
    }

    struct CountingRenderer {
        inner: ClassicGlRenderer,
        flushes: Rc<Cell<usize>>,
    }

    impl ClassicGlGpuRenderer for CountingRenderer {
        fn is_available(&self) -> bool {
            self.inner.is_available()
        }

        fn execute_batch(
            &mut self,
            batch: &ClassicGlGpuBatch,
            color: &mut [[u8; 4]],
            depth: &mut [f32],
        ) -> Result<ClassicGlGpuFlushStats, String> {
            self.flushes.set(self.flushes.get() + 1);
            self.inner.execute_batch(batch, color, depth)
        }
    }

    fn run_both(
        width: u32,
        height: u32,
        script: impl Fn(&mut GlContext, &mut ClassicGlFramebuffer),
    ) -> Option<(ClassicGlFramebuffer, ClassicGlFramebuffer, usize)> {
        let gpu = gpu_renderer_or_skip()?;
        let flushes = Rc::new(Cell::new(0));

        let mut cpu_ctx = GlContext::new(true);
        cpu_ctx.attach_drawable(width, height);
        let mut cpu_fb = ClassicGlFramebuffer::new(width, height, true).unwrap();
        script(&mut cpu_ctx, &mut cpu_fb);
        cpu_ctx.flush_gpu_into(&mut cpu_fb);

        let mut gpu_ctx = GlContext::new(true);
        gpu_ctx.attach_drawable(width, height);
        gpu_ctx.set_gpu_renderer(Box::new(CountingRenderer {
            inner: gpu,
            flushes: Rc::clone(&flushes),
        }));
        let mut gpu_fb = ClassicGlFramebuffer::new(width, height, true).unwrap();
        script(&mut gpu_ctx, &mut gpu_fb);
        gpu_ctx.flush_gpu_into(&mut gpu_fb);

        Some((cpu_fb, gpu_fb, flushes.get()))
    }

    fn draw_quad(
        ctx: &mut GlContext,
        fb: &mut ClassicGlFramebuffer,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        z: f32,
        color: [f32; 4],
    ) {
        let mut opt = Some(fb);
        ctx.submit(GlCall::Color(color), &mut opt);
        ctx.submit(GlCall::Begin(QUADS), &mut opt);
        ctx.submit(GlCall::Vertex([x0, y0, z, 1.0]), &mut opt);
        ctx.submit(GlCall::Vertex([x1, y0, z, 1.0]), &mut opt);
        ctx.submit(GlCall::Vertex([x1, y1, z, 1.0]), &mut opt);
        ctx.submit(GlCall::Vertex([x0, y1, z, 1.0]), &mut opt);
        ctx.submit(GlCall::End, &mut opt);
    }

    fn draw_tex_quad(
        ctx: &mut GlContext,
        fb: &mut ClassicGlFramebuffer,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        z: f32,
        color: [f32; 4],
        uv0: [f32; 4],
        uv1: [f32; 4],
    ) {
        let mut opt = Some(fb);
        ctx.submit(GlCall::Color(color), &mut opt);
        ctx.submit(GlCall::Begin(QUADS), &mut opt);
        ctx.submit(GlCall::TexCoord(0, [uv0[0], uv0[1], 0.0, 1.0]), &mut opt);
        ctx.submit(GlCall::TexCoord(1, [uv1[0], uv1[1], 0.0, 1.0]), &mut opt);
        ctx.submit(GlCall::Vertex([x0, y0, z, 1.0]), &mut opt);
        ctx.submit(GlCall::TexCoord(0, [uv0[2], uv0[1], 0.0, 1.0]), &mut opt);
        ctx.submit(GlCall::TexCoord(1, [uv1[2], uv1[1], 0.0, 1.0]), &mut opt);
        ctx.submit(GlCall::Vertex([x1, y0, z, 1.0]), &mut opt);
        ctx.submit(GlCall::TexCoord(0, [uv0[2], uv0[3], 0.0, 1.0]), &mut opt);
        ctx.submit(GlCall::TexCoord(1, [uv1[2], uv1[3], 0.0, 1.0]), &mut opt);
        ctx.submit(GlCall::Vertex([x1, y1, z, 1.0]), &mut opt);
        ctx.submit(GlCall::TexCoord(0, [uv0[0], uv0[3], 0.0, 1.0]), &mut opt);
        ctx.submit(GlCall::TexCoord(1, [uv1[0], uv1[3], 0.0, 1.0]), &mut opt);
        ctx.submit(GlCall::Vertex([x0, y1, z, 1.0]), &mut opt);
        ctx.submit(GlCall::End, &mut opt);
    }

    fn assert_fb_close(
        cpu: &ClassicGlFramebuffer,
        gpu: &ClassicGlFramebuffer,
        max_channel_diff: u8,
        max_depth_diff: f32,
    ) {
        assert_eq!(cpu.width(), gpu.width());
        assert_eq!(cpu.height(), gpu.height());
        for y in 0..cpu.height() {
            for x in 0..cpu.width() {
                let c = cpu.pixel(ClassicGlColorBuffer::Back, x, y).unwrap();
                let g = gpu.pixel(ClassicGlColorBuffer::Back, x, y).unwrap();
                for ch in 0..4 {
                    let diff = c[ch].abs_diff(g[ch]);
                    assert!(
                        diff <= max_channel_diff,
                        "color mismatch at ({x},{y}) ch {ch}: cpu={c:?} gpu={g:?}"
                    );
                }
                let cd = cpu.depth_at(x, y).unwrap();
                let gd = gpu.depth_at(x, y).unwrap();
                assert!(
                    (cd - gd).abs() <= max_depth_diff,
                    "depth mismatch at ({x},{y}): cpu={cd} gpu={gd}"
                );
            }
        }
    }

    #[test]
    fn depth_test_mask_clear_range_matches_software() {
        let Some((cpu_fb, gpu_fb, flushes)) = run_both(32, 32, |ctx, fb| {
            let mut opt = Some(fb);
            ctx.submit(GlCall::ClearColor([0.05, 0.05, 0.1, 1.0]), &mut opt);
            ctx.submit(GlCall::ClearDepth(0.8), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT), &mut opt);
            ctx.submit(GlCall::Enable(DEPTH_TEST, true), &mut opt);
            ctx.submit(GlCall::DepthFunc(LESS), &mut opt);
            ctx.submit(GlCall::DepthMask(true), &mut opt);
            let fb = opt.unwrap();

            // Red quad at NDC z = 0.0 -> window depth = 0.5 (passes < 0.8, writes 0.5).
            draw_quad(ctx, fb, -0.75, -0.75, 0.75, 0.75, 0.0, [1.0, 0.0, 0.0, 1.0]);
            // Green quad behind at NDC z = 0.4 -> window depth = 0.7 (rejected by 0.5).
            draw_quad(ctx, fb, -0.5, -0.5, 0.5, 0.5, 0.4, [0.0, 1.0, 0.0, 1.0]);
            // Blue quad in front at NDC z = -0.6 -> window depth = 0.2 with depth_mask=false.
            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::DepthMask(false), &mut opt);
            }
            draw_quad(ctx, fb, -0.5, -0.5, 0.5, 0.5, -0.6, [0.0, 0.0, 1.0, 1.0]);
            // Yellow quad at NDC z = -0.2 -> window depth = 0.4 (< 0.5 stored, proves blue didn't write depth!).
            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::DepthMask(true), &mut opt);
            }
            draw_quad(ctx, fb, -0.25, -0.25, 0.25, 0.25, -0.2, [1.0, 1.0, 0.0, 1.0]);
            // DepthRange(0.25, 0.75): NDC z = -1.0 maps to 0.25 (< 0.4), writes 0.25.
            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::DepthRange(0.25, 0.75), &mut opt);
            }
            draw_quad(ctx, fb, -0.1, -0.1, 0.1, 0.1, -1.0, [0.0, 1.0, 1.0, 1.0]);
        }) else {
            return;
        };
        assert_eq!(flushes, 1);
        assert_fb_close(&cpu_fb, &gpu_fb, 1, 1e-4);
        assert_eq!(gpu_fb.pixel(ClassicGlColorBuffer::Back, 16, 16), Some([0, 255, 255, 255]));
        assert!((gpu_fb.depth_at(16, 16).unwrap() - 0.25).abs() < 1e-4);
        assert!((gpu_fb.depth_at(0, 0).unwrap() - 0.8).abs() < 1e-4);
    }

    #[test]
    fn blending_modes_and_blend_color_match_software() {
        let Some((cpu_fb, gpu_fb, flushes)) = run_both(32, 32, |ctx, fb| {
            let mut opt = Some(fb);
            ctx.submit(GlCall::ClearColor([0.2, 0.4, 0.6, 1.0]), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT), &mut opt);
            ctx.submit(GlCall::Enable(BLEND, true), &mut opt);
            ctx.submit(GlCall::BlendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA), &mut opt);
            let fb = opt.unwrap();
            draw_quad(ctx, fb, -1.0, -1.0, 0.0, 0.0, 0.0, [1.0, 0.2, 0.0, 0.5]);

            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::BlendFunc(ONE, ONE), &mut opt);
            }
            draw_quad(ctx, fb, 0.0, -1.0, 1.0, 0.0, 0.0, [0.4, 0.3, 0.2, 0.5]);

            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::BlendColor([0.5, 0.25, 0.75, 0.4]), &mut opt);
                ctx.submit(
                    GlCall::BlendFunc(CONSTANT_COLOR, ONE_MINUS_CONSTANT_COLOR),
                    &mut opt,
                );
            }
            draw_quad(ctx, fb, -1.0, 0.0, 0.0, 1.0, 0.0, [1.0, 1.0, 1.0, 1.0]);

            {
                let mut opt = Some(&mut *fb);
                ctx.submit(
                    GlCall::BlendFunc(CONSTANT_ALPHA, ONE_MINUS_CONSTANT_ALPHA),
                    &mut opt,
                );
                ctx.submit(GlCall::ColorMask([true, false, true, true]), &mut opt);
            }
            draw_quad(ctx, fb, 0.0, 0.0, 1.0, 1.0, 0.0, [1.0, 0.0, 1.0, 1.0]);
        }) else {
            return;
        };
        assert_eq!(flushes, 1);
        assert_fb_close(&cpu_fb, &gpu_fb, 2, 1e-4);
    }

    #[test]
    fn scissor_clear_and_draw_match_software() {
        let Some((cpu_fb, gpu_fb, flushes)) = run_both(24, 16, |ctx, fb| {
            let mut opt = Some(fb);
            ctx.submit(GlCall::ClearColor([0.0, 0.0, 0.5, 1.0]), &mut opt);
            ctx.submit(GlCall::ClearDepth(0.9), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT), &mut opt);

            // Scissored clear (lower-left OpenGL coordinates).
            ctx.submit(GlCall::Enable(SCISSOR_TEST, true), &mut opt);
            ctx.submit(GlCall::Scissor([4, 3, 8, 6]), &mut opt);
            ctx.submit(GlCall::ClearColor([0.0, 0.8, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::ClearDepth(0.25), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT), &mut opt);

            // Scissored depth-tested draw overlapping half of the scissored clear.
            ctx.submit(GlCall::Enable(DEPTH_TEST, true), &mut opt);
            ctx.submit(GlCall::DepthFunc(LESS), &mut opt);
            ctx.submit(GlCall::Scissor([2, 2, 6, 4]), &mut opt);
            let fb = opt.unwrap();
            draw_quad(ctx, fb, -1.0, -1.0, 1.0, 1.0, 0.0, [1.0, 0.0, 0.0, 1.0]);

            // Negative scissor origin clamps to [0..4, 0..4].
            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::Enable(DEPTH_TEST, false), &mut opt);
                ctx.submit(GlCall::Scissor([-2, -2, 6, 6]), &mut opt);
            }
            draw_quad(ctx, fb, -1.0, -1.0, 1.0, 1.0, 0.0, [1.0, 1.0, 0.0, 1.0]);
        }) else {
            return;
        };
        assert_eq!(flushes, 1);
        assert_fb_close(&cpu_fb, &gpu_fb, 1, 1e-4);
        assert_eq!(gpu_fb.pixel(ClassicGlColorBuffer::Back, 1, 1), Some([255, 255, 0, 255]));
        assert_eq!(gpu_fb.pixel(ClassicGlColorBuffer::Back, 6, 4), Some([0, 204, 0, 255]));
        assert_eq!(gpu_fb.pixel(ClassicGlColorBuffer::Back, 20, 12), Some([0, 0, 128, 255]));
    }

    #[test]
    fn texture_sampling_multitexture_mipmaps_wrap_and_subimage_match_software() {
        let Some((cpu_fb, gpu_fb, flushes)) = run_both(32, 32, |ctx, fb| {
            let mut opt = Some(fb);
            ctx.submit(GlCall::ClearColor([0.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT), &mut opt);

            // Unit 0: 4x4 mipmapped texture (level 0 checkerboard, level 1 blue, level 2 yellow).
            ctx.submit(GlCall::ActiveTexture(0), &mut opt);
            ctx.submit(GlCall::BindTexture(TEXTURE_2D, 1), &mut opt);
            let mut lvl0 = Vec::with_capacity(16);
            for y in 0..4 {
                for x in 0..4 {
                    if (x + y) % 2 == 0 {
                        lvl0.push([1.0, 0.0, 0.0, 1.0]);
                    } else {
                        lvl0.push([0.0, 1.0, 0.0, 0.25]);
                    }
                }
            }
            ctx.submit(
                GlCall::TexImage2D {
                    level: 0,
                    internal: RGBA,
                    width: 4,
                    height: 4,
                    pixels: Some(Rc::new(lvl0)),
                },
                &mut opt,
            );
            ctx.submit(
                GlCall::TexImage2D {
                    level: 1,
                    internal: RGBA,
                    width: 2,
                    height: 2,
                    pixels: Some(Rc::new(vec![[0.0, 0.0, 1.0, 1.0]; 4])),
                },
                &mut opt,
            );
            ctx.submit(
                GlCall::TexImage2D {
                    level: 2,
                    internal: RGBA,
                    width: 1,
                    height: 1,
                    pixels: Some(Rc::new(vec![[1.0, 1.0, 0.0, 1.0]])),
                },
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [NEAREST_MIPMAP_NEAREST as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [NEAREST as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_WRAP_S, [REPEAT as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_WRAP_T, [REPEAT as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(GlCall::Enable(TEXTURE_2D, true), &mut opt);

            // Unit 1: 2x2 lightmap with CLAMP_TO_EDGE + MODULATE.
            ctx.submit(GlCall::ActiveTexture(1), &mut opt);
            ctx.submit(GlCall::BindTexture(TEXTURE_2D, 2), &mut opt);
            ctx.submit(
                GlCall::TexImage2D {
                    level: 0,
                    internal: RGB,
                    width: 2,
                    height: 2,
                    pixels: Some(Rc::new(vec![
                        [0.5, 0.5, 0.5, 1.0],
                        [1.0, 1.0, 1.0, 1.0],
                        [0.5, 0.5, 0.5, 1.0],
                        [1.0, 1.0, 1.0, 1.0],
                    ])),
                },
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [NEAREST as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [NEAREST as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_WRAP_S, [CLAMP_TO_EDGE as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_WRAP_T, [CLAMP_TO_EDGE as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(GlCall::Enable(TEXTURE_2D, true), &mut opt);
            let fb = opt.unwrap();

            // Quad 1 (bottom-left): multitextured REPEAT(0..2) x CLAMP_TO_EDGE(-0.5..1.5).
            draw_tex_quad(
                ctx,
                fb,
                -1.0,
                -1.0,
                0.0,
                0.0,
                0.0,
                [1.0, 1.0, 1.0, 1.0],
                [0.0, 0.0, 2.0, 2.0],
                [-0.5, 0.0, 1.5, 1.0],
            );

            // Update texture 2 in-place via glTexSubImage2D mid-frame (same batch!)
            // and switch unit 1 to ADD.
            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::ActiveTexture(1), &mut opt);
                ctx.submit(
                    GlCall::TexSubImage2D {
                        level: 0,
                        x: 0,
                        y: 0,
                        width: 2,
                        height: 2,
                        pixels: Rc::new(vec![[0.25, 0.25, 0.5, 1.0]; 4]),
                    },
                    &mut opt,
                );
                ctx.submit(
                    GlCall::TexEnv(TEXTURE_ENV, TEXTURE_ENV_MODE, [ADD as f32, 0.0, 0.0, 0.0]),
                    &mut opt,
                );
                ctx.submit(GlCall::Enable(ALPHA_TEST, true), &mut opt);
                ctx.submit(GlCall::AlphaFunc(GREATER, 0.5), &mut opt);
            }
            // Quad 2 (bottom-right): alpha test discards alpha=0.25 checkerboard cells!
            draw_tex_quad(
                ctx,
                fb,
                0.0,
                -1.0,
                1.0,
                0.0,
                0.0,
                [1.0, 1.0, 1.0, 1.0],
                [0.0, 0.0, 1.0, 1.0],
                [0.0, 0.0, 1.0, 1.0],
            );

            // Quad 3 (top-left): tiny 2x2-pixel quad minified from 4x4 texture -> selects mip level 1 (blue)!
            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::Enable(ALPHA_TEST, false), &mut opt);
                ctx.submit(GlCall::ActiveTexture(1), &mut opt);
                ctx.submit(GlCall::Enable(TEXTURE_2D, false), &mut opt);
            }
            draw_tex_quad(
                ctx,
                fb,
                -0.5,
                0.5,
                -0.375,
                0.625,
                0.0,
                [1.0, 1.0, 1.0, 1.0],
                [0.0, 0.0, 1.0, 1.0],
                [0.0, 0.0, 1.0, 1.0],
            );
        }) else {
            return;
        };
        assert_eq!(flushes, 1);
        assert_fb_close(&cpu_fb, &gpu_fb, 2, 1e-4);
        // Minified 2x2 quad at pixel (8..10, 24..26) sampled mip level 1 (pure blue)!
        assert_eq!(
            gpu_fb.pixel(ClassicGlColorBuffer::Back, 8, 24),
            Some([0, 0, 255, 255])
        );
    }

    #[test]
    fn readback_copytex_and_quickdraw_overlay_agree() {
        let Some(gpu) = gpu_renderer_or_skip() else {
            return;
        };
        use ppc::{PpcCpu, PpcMemory};
        use systemless::systems::macintosh::memory::GuestAddressSpace;

        let (width, height) = (16u32, 16u32);
        let mut ctx = GlContext::new(true);
        ctx.attach_drawable(width, height);
        ctx.set_gpu_renderer(Box::new(gpu));
        let mut fb = ClassicGlFramebuffer::new(width, height, true).unwrap();

        {
            let mut opt = Some(&mut fb);
            ctx.submit(GlCall::ClearColor([0.0, 0.0, 1.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT), &mut opt);
        }
        // Paint bottom-left half bright red on GPU (not flushed yet).
        draw_quad(&mut ctx, &mut fb, -1.0, -1.0, 0.0, 1.0, 0.0, [1.0, 0.0, 0.0, 1.0]);

        // CopyTexImage2D must flush GPU before reading back into texture 10!
        {
            let mut opt = Some(&mut fb);
            ctx.submit(GlCall::BindTexture(TEXTURE_2D, 10), &mut opt);
            ctx.submit(
                GlCall::CopyTexImage2D {
                    level: 0,
                    internal: RGBA,
                    x: 0,
                    y: 0,
                    width: 8,
                    height: 8,
                },
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [NEAREST as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [NEAREST as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(GlCall::Enable(TEXTURE_2D, true), &mut opt);
        }
        // Re-draw copied red texture into top-right quadrant.
        draw_tex_quad(
            &mut ctx,
            &mut fb,
            0.0,
            0.0,
            1.0,
            1.0,
            0.0,
            [1.0, 1.0, 1.0, 1.0],
            [0.0, 0.0, 1.0, 1.0],
            [0.0, 0.0, 1.0, 1.0],
        );

        // glReadPixels must flush GPU and return exact RGBA8 bytes.
        use systemless::systems::macintosh::loader::ppc::PpcFrontBuffer;
        let read_addr = 0x1000u32;
        let fb_addr = 0x4000u32;
        let mut mem = GuestAddressSpace::new();
        mem.add_region(read_addr, vec![0u8; 0x8000]);
        let mut cpu = PpcCpu::new();
        cpu.gpr[3] = 0; // x
        cpu.gpr[4] = 0; // y
        cpu.gpr[5] = width;
        cpu.gpr[6] = height;
        cpu.gpr[7] = RGBA;
        cpu.gpr[8] = UNSIGNED_BYTE;
        cpu.gpr[9] = read_addr;
        classic_gl::call(
            &mut ctx,
            Some(&mut fb),
            GlFunction::Named(GlNamed::ReadPixels),
            &cpu,
            &mut mem,
        );
        // Bottom-left (0,0) = red, bottom-right (12,0) = blue, top-right (12,12) = red (via CopyTexImage2D).
        let mut read_px = |x: u32, y: u32| -> [u8; 4] {
            let off = read_addr + (y * width + x) * 4;
            [
                mem.read_u8(off).unwrap(),
                mem.read_u8(off + 1).unwrap(),
                mem.read_u8(off + 2).unwrap(),
                mem.read_u8(off + 3).unwrap(),
            ]
        };
        assert_eq!(read_px(2, 2), [255, 0, 0, 255]);
        assert_eq!(read_px(12, 2), [0, 0, 255, 255]);
        assert_eq!(read_px(12, 12), [255, 0, 0, 255]);

        // Present into guest screen memory (32-bit xRGB8888, top-down) via
        // ClassicGlFramebuffer::present and composite a QuickDraw green
        // overlay rect over rows 0..4, cols 0..4.
        let row_bytes = width * 4;
        let front = PpcFrontBuffer {
            base_addr: fb_addr,
            row_bytes,
            width,
            height,
            depth: 32,
        };
        assert!(fb.present(ClassicGlColorBuffer::Back, &mut mem, front));
        assert!(fb.swap());
        // QuickDraw overlay: paint green [0, 0, 255, 0] in top-left 4x4 of guest RAM.
        for guest_y in 0..4 {
            for x in 0..4 {
                let addr = fb_addr + guest_y * row_bytes + x * 4;
                mem.write_bytes(addr, &[0, 0, 255, 0]).unwrap();
            }
        }
        // QuickDraw overlay pixel (2, 2 top-down) is green; untouched GL top-right
        // pixel (12, 2 top-down == GL (12, 13)) is red; untouched GL bottom-right
        // pixel (12, 13 top-down == GL (12, 2)) is blue.
        let mut screen_px = |gx: u32, gy: u32| -> [u8; 4] {
            let off = fb_addr + gy * row_bytes + gx * 4;
            [
                mem.read_u8(off).unwrap(),
                mem.read_u8(off + 1).unwrap(),
                mem.read_u8(off + 2).unwrap(),
                mem.read_u8(off + 3).unwrap(),
            ]
        };
        assert_eq!(screen_px(2, 2), [0, 0, 255, 0]);
        assert_eq!(screen_px(12, 2), [0, 255, 0, 0]);
        assert_eq!(screen_px(12, 13), [0, 0, 0, 255]);
    }

    #[test]
    fn mixed_supported_and_unsupported_draws_neither_drop_nor_replay() {
        let Some((cpu_fb, gpu_fb, flushes)) = run_both(32, 32, |ctx, fb| {
            let mut opt = Some(fb);
            ctx.submit(GlCall::ClearColor([0.1, 0.1, 0.2, 1.0]), &mut opt);
            ctx.submit(GlCall::ClearDepth(1.0), &mut opt);
            ctx.submit(GlCall::ClearStencil(0), &mut opt);
            ctx.submit(
                GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT | STENCIL_BUFFER_BIT),
                &mut opt,
            );
            ctx.submit(GlCall::Enable(DEPTH_TEST, true), &mut opt);
            ctx.submit(GlCall::DepthFunc(LESS), &mut opt);
            let fb = opt.unwrap();

            // 1. Supported GPU draw: red quad on left half at z = 0.2 (window depth 0.6).
            draw_quad(ctx, fb, -1.0, -1.0, 0.0, 1.0, 0.2, [1.0, 0.0, 0.0, 1.0]);

            // 2. Unsupported CPU fallback draw (GL_LINES): green horizontal line at z = -0.2 (window depth 0.4).
            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::Color([0.0, 1.0, 0.0, 1.0]), &mut opt);
                ctx.submit(GlCall::Begin(LINES), &mut opt);
                ctx.submit(GlCall::Vertex([-1.0, 0.0, -0.2, 1.0]), &mut opt);
                ctx.submit(GlCall::Vertex([1.0, 0.0, -0.2, 1.0]), &mut opt);
                ctx.submit(GlCall::End, &mut opt);
            }

            // 3. Supported GPU draw: semi-transparent blue full-screen quad at z = 0.0 (window depth 0.5).
            // Must upload CPU color + depth so it blends over red (depth 0.6) and stays BEHIND the green line (depth 0.4)!
            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::Enable(BLEND, true), &mut opt);
                ctx.submit(GlCall::BlendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA), &mut opt);
            }
            draw_quad(ctx, fb, -1.0, -1.0, 1.0, 1.0, 0.0, [0.0, 0.0, 1.0, 0.5]);

            // 4. Unsupported CPU fallback draw (GL_STENCIL_TEST): write stencil=1 in top-right, draw yellow where stencil==1.
            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::Enable(BLEND, false), &mut opt);
                ctx.submit(GlCall::Enable(DEPTH_TEST, false), &mut opt);
                ctx.submit(GlCall::Enable(STENCIL_TEST, true), &mut opt);
                ctx.submit(GlCall::StencilFunc(ALWAYS, 1, 0xFF), &mut opt);
                ctx.submit(GlCall::StencilOp(REPLACE, REPLACE, REPLACE), &mut opt);
            }
            draw_quad(ctx, fb, 0.25, 0.25, 0.75, 0.75, 0.0, [1.0, 1.0, 0.0, 1.0]);

            // 5. Supported GPU draw after stencil disabled: additive magenta in bottom-right corner.
            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::Enable(STENCIL_TEST, false), &mut opt);
                ctx.submit(GlCall::Enable(BLEND, true), &mut opt);
                ctx.submit(GlCall::BlendFunc(ONE, ONE), &mut opt);
            }
            draw_quad(ctx, fb, 0.5, -1.0, 1.0, -0.5, 0.0, [0.5, 0.0, 0.5, 1.0]);
        }) else {
            return;
        };
        // 3 distinct GPU batches flushed around the 2 unsupported CPU fallback draws.
        assert_eq!(flushes, 3);
        assert_fb_close(&cpu_fb, &gpu_fb, 2, 1e-4);
    }

    #[test]
    fn gpu_failed_device_retires_and_replays_batch_on_cpu() {
        let Some(mut renderer) = gpu_renderer_or_skip() else {
            return;
        };
        renderer
            .state
            .as_ref()
            .unwrap()
            .health
            .record(super::super::renderer_recovery::Failure::lost(
                "injected classic_gl loss",
            ));

        // Direct execute_batch fails and retires the failed device.
        let mut batch = ClassicGlGpuBatch::default();
        batch.push_clear(
            ClassicGlColorBuffer::Back,
            4,
            4,
            systemless::systems::macintosh::loader::ppc::ClassicGlGpuClearCmd {
                color: Some([1.0, 0.0, 0.0, 1.0]),
                color_u8: Some([255, 0, 0, 255]),
                color_mask: [true; 4],
                depth: Some(1.0),
                depth_mask: true,
                scissor: None,
            },
        );
        let mut color = vec![[0u8; 4]; 16];
        let mut depth = vec![1.0f32; 16];
        assert_eq!(
            renderer.execute_batch(&batch, &mut color, &mut depth).unwrap_err(),
            "injected classic_gl loss"
        );
        assert!(renderer.state.is_none());
        assert!(!renderer.is_available());
        // Failed execute_batch left buffers untouched.
        assert_eq!(color[0], [0, 0, 0, 0]);

        // Now verify mid-frame retirement through GlContext transparently replays on CPU.
        let Some(renderer2) = gpu_renderer_or_skip() else {
            return;
        };
        let health2 = renderer2.state.as_ref().unwrap().health.clone();
        let mut ctx = GlContext::new(true);
        ctx.attach_drawable(16, 16);
        ctx.set_gpu_renderer(Box::new(renderer2));
        let mut fb = ClassicGlFramebuffer::new(16, 16, true).unwrap();

        {
            let mut opt = Some(&mut fb);
            ctx.submit(GlCall::ClearColor([0.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT), &mut opt);
        }
        draw_quad(&mut ctx, &mut fb, -0.5, -0.5, 0.5, 0.5, 0.0, [0.0, 1.0, 0.0, 1.0]);
        // Simulate device loss after draws were batched, right before flush!
        health2.record(super::super::renderer_recovery::Failure::lost(
            "mid-frame loss",
        ));
        assert!(ctx.flush_gpu_into(&mut fb).is_none());
        // Transparent CPU replay must have rendered the green quad without dropping it!
        assert_eq!(
            fb.pixel(ClassicGlColorBuffer::Back, 8, 8),
            Some([0, 255, 0, 255])
        );
        assert_eq!(
            fb.pixel(ClassicGlColorBuffer::Back, 0, 0),
            Some([0, 0, 0, 255])
        );
    }

    #[test]
    fn culling_flat_shading_clip_plane_fog_and_combine_match_software() {
        let Some((cpu_fb, gpu_fb, flushes)) = run_both(32, 32, |ctx, fb| {
            let mut opt = Some(fb);
            ctx.submit(GlCall::ClearColor([0.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT), &mut opt);

            // 1. Face culling (CCW front, cull BACK): CW quad must be culled, CCW quad drawn.
            ctx.submit(GlCall::Enable(CULL_FACE, true), &mut opt);
            ctx.submit(GlCall::FrontFace(CCW), &mut opt);
            ctx.submit(GlCall::CullFace(BACK), &mut opt);
            // CW quad (culled)
            ctx.submit(GlCall::Color([1.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Begin(TRIANGLES), &mut opt);
            ctx.submit(GlCall::Vertex([-1.0, -1.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Vertex([-1.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Vertex([0.0, -1.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::End, &mut opt);
            // CCW triangle with FLAT shading (provoking vertex = last vertex = green).
            ctx.submit(GlCall::ShadeModel(FLAT), &mut opt);
            ctx.submit(GlCall::Begin(TRIANGLES), &mut opt);
            ctx.submit(GlCall::Color([1.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Vertex([-1.0, -1.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Color([0.0, 0.0, 1.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Vertex([0.0, -1.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Color([0.0, 1.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Vertex([-1.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::End, &mut opt);

            // 2. User clip plane x >= 0.25 clipping a yellow quad in right half.
            ctx.submit(GlCall::Enable(CULL_FACE, false), &mut opt);
            ctx.submit(GlCall::ShadeModel(SMOOTH), &mut opt);
            ctx.submit(GlCall::ClipPlane(CLIP_PLANE0, [1.0, 0.0, 0.0, -0.25]), &mut opt);
            ctx.submit(GlCall::Enable(CLIP_PLANE0, true), &mut opt);
            let fb = opt.unwrap();
            draw_quad(ctx, fb, 0.0, -1.0, 1.0, 0.0, 0.0, [1.0, 1.0, 0.0, 1.0]);

            // 3. ARB_texture_env_combine (ADD_SIGNED * 2.0) + LINEAR fog in top half.
            {
                let mut opt = Some(&mut *fb);
                ctx.submit(GlCall::Enable(CLIP_PLANE0, false), &mut opt);
                ctx.submit(GlCall::BindTexture(TEXTURE_2D, 3), &mut opt);
                ctx.submit(
                    GlCall::TexImage2D {
                        level: 0,
                        internal: RGBA,
                        width: 1,
                        height: 1,
                        pixels: Some(Rc::new(vec![[0.6, 0.5, 0.7, 1.0]])),
                    },
                    &mut opt,
                );
                ctx.submit(
                    GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [NEAREST as f32, 0.0, 0.0, 0.0]),
                    &mut opt,
                );
                ctx.submit(
                    GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [NEAREST as f32, 0.0, 0.0, 0.0]),
                    &mut opt,
                );
                ctx.submit(GlCall::Enable(TEXTURE_2D, true), &mut opt);
                ctx.submit(
                    GlCall::TexEnv(TEXTURE_ENV, TEXTURE_ENV_MODE, [COMBINE as f32, 0.0, 0.0, 0.0]),
                    &mut opt,
                );
                ctx.submit(
                    GlCall::TexEnv(TEXTURE_ENV, COMBINE_RGB, [ADD_SIGNED as f32, 0.0, 0.0, 0.0]),
                    &mut opt,
                );
                ctx.submit(
                    GlCall::TexEnv(TEXTURE_ENV, RGB_SCALE, [2.0, 0.0, 0.0, 0.0]),
                    &mut opt,
                );
                ctx.submit(GlCall::Enable(FOG, true), &mut opt);
                ctx.submit(GlCall::Fog(FOG_MODE, [LINEAR as f32, 0.0, 0.0, 0.0]), &mut opt);
                ctx.submit(GlCall::Fog(FOG_START, [0.0, 0.0, 0.0, 0.0]), &mut opt);
                ctx.submit(GlCall::Fog(FOG_END, [1.0, 0.0, 0.0, 0.0]), &mut opt);
                ctx.submit(GlCall::Fog(FOG_COLOR, [0.2, 0.4, 0.6, 1.0]), &mut opt);
            }
            draw_tex_quad(
                ctx,
                fb,
                -1.0,
                0.0,
                1.0,
                1.0,
                0.5,
                [0.6, 0.5, 0.4, 1.0],
                [0.0, 0.0, 1.0, 1.0],
                [0.0, 0.0, 1.0, 1.0],
            );
        }) else {
            return;
        };
        assert_eq!(flushes, 1);
        assert_fb_close(&cpu_fb, &gpu_fb, 2, 1e-4);
    }

    #[test]
    fn resident_depth_skips_redundant_upload_and_invalidates_on_cpu_write() {
        let Some(gpu) = gpu_renderer_or_skip() else {
            return;
        };
        let mut ctx = GlContext::new(true);
        ctx.attach_drawable(16, 16);
        ctx.set_gpu_renderer(Box::new(gpu));
        let mut fb = ClassicGlFramebuffer::new(16, 16, true).unwrap();

        // Batch 1: full clear + depth-tested draw -> writes depth, populates resident_depth.
        {
            let mut opt = Some(&mut fb);
            ctx.submit(GlCall::ClearColor([0.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::ClearDepth(0.8), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT), &mut opt);
            ctx.submit(GlCall::Enable(DEPTH_TEST, true), &mut opt);
        }
        draw_quad(&mut ctx, &mut fb, -1.0, -1.0, 1.0, 1.0, 0.0, [1.0, 0.0, 0.0, 1.0]);
        let stats1 = ctx.flush_gpu_into(&mut fb).unwrap();
        assert!(!stats1.seeded_depth);

        // Batch 2: depth-tested draw with NO depth clear -> GPU depth is still resident!
        draw_quad(&mut ctx, &mut fb, -0.5, -0.5, 0.5, 0.5, -0.2, [0.0, 1.0, 0.0, 1.0]);
        let stats2 = ctx.flush_gpu_into(&mut fb).unwrap();
        assert!(!stats2.seeded_depth, "resident GPU depth should skip re-upload");
        assert!((fb.depth_at(8, 8).unwrap() - 0.4).abs() < 1e-4);

        // Batch 3: CPU modifies depth directly (simulating CPU fallback draw) -> must re-seed!
        fb.clear(systemless::systems::macintosh::loader::ppc::ClassicGlClear {
            color: None,
            color_mask: [false; 4],
            depth: Some(0.1),
            depth_mask: true,
            stencil: None,
            stencil_mask: 0,
            scissor: None,
        });
        draw_quad(&mut ctx, &mut fb, -0.5, -0.5, 0.5, 0.5, -0.2, [0.0, 0.0, 1.0, 1.0]);
        let stats3 = ctx.flush_gpu_into(&mut fb).unwrap();
        assert!(stats3.seeded_depth, "CPU depth write must invalidate resident GPU depth");
        // Blue quad at depth 0.4 was rejected by CPU-cleared depth 0.1 -> pixel stays green!
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 8, 8), Some([0, 255, 0, 255]));
    }

    #[test]
    fn downsized_mipmapped_texture_and_nan_params_do_not_retire_gpu() {
        let Some(gpu) = gpu_renderer_or_skip() else {
            return;
        };
        let flushes = Rc::new(Cell::new(0));
        let mut ctx = GlContext::new(true);
        ctx.attach_drawable(16, 16);
        ctx.set_gpu_renderer(Box::new(CountingRenderer {
            inner: gpu,
            flushes: Rc::clone(&flushes),
        }));
        let mut fb = ClassicGlFramebuffer::new(16, 16, true).unwrap();

        // 1. Upload an 8x8 mipmapped texture (levels 0..=3) and draw it.
        {
            let mut opt = Some(&mut fb);
            ctx.submit(GlCall::ClearColor([0.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT), &mut opt);
            ctx.submit(GlCall::BindTexture(TEXTURE_2D, 1), &mut opt);
            for (level, dim) in [(0usize, 8u32), (1, 4), (2, 2), (3, 1)] {
                ctx.submit(
                    GlCall::TexImage2D {
                        level,
                        internal: RGBA,
                        width: dim,
                        height: dim,
                        pixels: Some(Rc::new(vec![[1.0, 0.0, 0.0, 1.0]; (dim * dim) as usize])),
                    },
                    &mut opt,
                );
            }
            ctx.submit(
                GlCall::TexParameter(
                    TEXTURE_2D,
                    TEXTURE_MIN_FILTER,
                    [LINEAR_MIPMAP_LINEAR as f32, 0.0, 0.0, 0.0],
                ),
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [NEAREST as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(GlCall::Enable(TEXTURE_2D, true), &mut opt);
        }
        draw_tex_quad(
            &mut ctx,
            &mut fb,
            -1.0,
            -1.0,
            1.0,
            1.0,
            0.0,
            [1.0; 4],
            [0.0, 0.0, 1.0, 1.0],
            [0.0, 0.0, 1.0, 1.0],
        );
        assert!(ctx.flush_gpu_into(&mut fb).is_some());
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 8, 8), Some([255, 0, 0, 255]));

        // 2. Shrink the SAME texture object to 4x4 (levels 0..=2), leaving stale level 3
        //    in Texture::levels, and also set NaN min/max LOD and NaN clear depth.
        {
            let mut opt = Some(&mut fb);
            for (level, dim) in [(0usize, 4u32), (1, 2), (2, 1)] {
                ctx.submit(
                    GlCall::TexImage2D {
                        level,
                        internal: RGBA,
                        width: dim,
                        height: dim,
                        pixels: Some(Rc::new(vec![[0.0, 1.0, 0.0, 1.0]; (dim * dim) as usize])),
                    },
                    &mut opt,
                );
            }
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_LOD, [f32::NAN, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAX_LOD, [f32::NAN, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(GlCall::ClearDepth(f32::NAN), &mut opt);
            ctx.submit(GlCall::Clear(DEPTH_BUFFER_BIT), &mut opt);
        }
        draw_tex_quad(
            &mut ctx,
            &mut fb,
            -1.0,
            -1.0,
            1.0,
            1.0,
            0.0,
            [1.0; 4],
            [0.0, 0.0, 1.0, 1.0],
            [0.0, 0.0, 1.0, 1.0],
        );
        // Must succeed on GPU without validation error or panic!
        assert!(
            ctx.flush_gpu_into(&mut fb).is_some(),
            "downsized mipmapped texture and NaN params must not retire GPU"
        );
        assert_eq!(flushes.get(), 2);
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 8, 8), Some([0, 255, 0, 255]));
    }

    #[test]
    fn resident_double_buffered_color_skips_seed_and_invalidates_on_cpu_write() {
        let Some(gpu) = gpu_renderer_or_skip() else {
            return;
        };
        let mut ctx = GlContext::new(true);
        ctx.attach_drawable(16, 16);
        ctx.set_gpu_renderer(Box::new(gpu));
        let mut fb = ClassicGlFramebuffer::new(16, 16, true).unwrap();

        // Warm both color planes (plane A on frame 1, plane B on frame 2 after swap).
        {
            let mut opt = Some(&mut fb);
            ctx.submit(GlCall::ClearColor([1.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT), &mut opt);
        }
        draw_quad(&mut ctx, &mut fb, -0.5, -0.5, 0.5, 0.5, 0.0, [0.0, 1.0, 0.0, 1.0]);
        let s1 = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert!(!s1.seeded_color);
        assert!(fb.swap());

        {
            let mut opt = Some(&mut fb);
            ctx.submit(GlCall::ClearColor([0.0, 0.0, 1.0, 1.0]), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT), &mut opt);
        }
        draw_quad(&mut ctx, &mut fb, -0.5, -0.5, 0.5, 0.5, 0.0, [1.0, 1.0, 0.0, 1.0]);
        let s2 = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert!(!s2.seeded_color);
        assert!(fb.swap());

        // Frame 3 renders onto plane A WITHOUT a color clear: GPU already holds plane A!
        draw_quad(&mut ctx, &mut fb, -0.25, -0.25, 0.25, 0.25, 0.0, [1.0, 1.0, 1.0, 1.0]);
        let s3 = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert!(
            !s3.seeded_color,
            "double-buffered ping-pong must reuse resident GPU color slot without re-uploading"
        );
        // Corner pixel (1, 1) untouched by frame 3 must still hold plane A's red background.
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 1, 1), Some([255, 0, 0, 255]));
        // Center pixel (8, 8) was overwritten white.
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 8, 8), Some([255, 255, 255, 255]));
        assert!(fb.swap());

        // Frame 4 renders onto plane B WITHOUT a color clear: GPU already holds plane B!
        draw_quad(&mut ctx, &mut fb, -0.25, -0.25, 0.25, 0.25, 0.0, [0.0, 1.0, 1.0, 1.0]);
        let s4 = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert!(!s4.seeded_color);
        // Corner pixel (1, 1) must still hold plane B's blue background.
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 1, 1), Some([0, 0, 255, 255]));
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 8, 8), Some([0, 255, 255, 255]));

        // CPU modification to Back invalidates plane B's resident color slot.
        assert!(fb.set_pixel(ClassicGlColorBuffer::Back, 1, 1, [42, 84, 126, 255]));
        draw_quad(&mut ctx, &mut fb, -0.25, -0.25, 0.25, 0.25, 0.0, [1.0, 0.0, 1.0, 1.0]);
        let s5 = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert!(s5.seeded_color, "CPU color write must re-seed GPU color target");
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 1, 1), Some([42, 84, 126, 255]));
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 8, 8), Some([255, 0, 255, 255]));
    }

    #[test]
    fn deferred_depth_readback_skips_swap_copy_and_syncs_on_cpu_flush() {
        let Some(gpu) = gpu_renderer_or_skip() else {
            return;
        };
        let mut ctx = GlContext::new(true);
        ctx.attach_drawable(16, 16);
        ctx.set_gpu_renderer(Box::new(gpu));
        let mut fb = ClassicGlFramebuffer::new(16, 16, true).unwrap();

        {
            let mut opt = Some(&mut fb);
            ctx.submit(GlCall::Enable(DEPTH_TEST, true), &mut opt);
            ctx.submit(GlCall::ClearColor([0.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::ClearDepth(1.0), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT), &mut opt);
        }
        // NDC z = -0.5 maps to window depth 0.25.
        draw_quad(&mut ctx, &mut fb, -0.5, -0.5, 0.5, 0.5, -0.5, [1.0, 0.0, 0.0, 1.0]);
        let stats = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert!(
            !stats.readback_depth,
            "swap flush should defer GPU-to-CPU depth readback"
        );
        // CPU depth has not been synced yet, so flushing for CPU sync must pull 0.25 from GPU.
        assert!(ctx.flush_gpu_into(&mut fb).is_none());
        let d = fb.depth_at(8, 8).unwrap();
        assert!((d - 0.25).abs() < 1e-3, "expected synced depth ~0.25, got {d}");
        let bg_d = fb.depth_at(1, 1).unwrap();
        assert!((bg_d - 1.0).abs() < 1e-3, "expected background depth ~1.0, got {bg_d}");
    }

    #[test]
    fn deferred_depth_spans_non_clear_swaps_on_real_wgpu() {
        let Some(gpu) = gpu_renderer_or_skip() else {
            return;
        };
        let mut ctx = GlContext::new(true);
        ctx.attach_drawable(16, 16);
        ctx.set_gpu_renderer(Box::new(gpu));
        let mut fb = ClassicGlFramebuffer::new(16, 16, true).unwrap();

        // Frame 0: full depth clear + quad at NDC z = 0.0 (window depth 0.5).
        {
            let mut opt = Some(&mut fb);
            ctx.submit(GlCall::Enable(DEPTH_TEST, true), &mut opt);
            ctx.submit(GlCall::ClearColor([0.0, 0.0, 0.0, 1.0]), &mut opt);
            ctx.submit(GlCall::ClearDepth(1.0), &mut opt);
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT), &mut opt);
        }
        draw_quad(&mut ctx, &mut fb, -1.0, -1.0, 1.0, 1.0, 0.0, [1.0, 0.0, 0.0, 1.0]);
        let s0 = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert!(!s0.readback_depth);
        assert!(fb.swap());

        // Frame 1: NO depth clear, draw closer quad (NDC z = -0.6 -> depth 0.2) in center.
        // GPU must keep resident depth (seed_depth == false) and still defer depth readback!
        draw_quad(&mut ctx, &mut fb, -0.5, -0.5, 0.5, 0.5, -0.6, [0.0, 1.0, 0.0, 1.0]);
        let s1 = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert!(!s1.seeded_depth, "resident GPU depth should not re-upload");
        assert!(!s1.readback_depth, "non-clear swap should defer depth readback under cap");
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 8, 8), Some([0, 255, 0, 255]));
        assert!(fb.swap());

        // Frame 2: NO depth clear, draw farther quad (NDC z = 0.4 -> depth 0.7) over whole screen.
        // Must be occluded everywhere by the resident GPU depth (0.2 in center, 0.5 in corners).
        draw_quad(&mut ctx, &mut fb, -1.0, -1.0, 1.0, 1.0, 0.4, [0.0, 0.0, 1.0, 1.0]);
        let s2 = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert!(!s2.seeded_depth);
        assert!(!s2.readback_depth);
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 8, 8), Some([255, 0, 0, 255]));

        // CPU sync pulls live resident depth directly from GPU: 0.2 in center, 0.5 in corner.
        assert!(ctx.flush_gpu_into(&mut fb).is_none());
        let center_d = fb.depth_at(8, 8).unwrap();
        let corner_d = fb.depth_at(1, 1).unwrap();
        assert!((center_d - 0.2).abs() < 1e-3, "expected ~0.2, got {center_d}");
        assert!((corner_d - 0.5).abs() < 1e-3, "expected ~0.5, got {corner_d}");
    }

    #[test]
    fn dynamic_texture_in_place_reuse_and_multi_revision_batch_isolation() {
        let Some(gpu) = gpu_renderer_or_skip() else {
            return;
        };
        let mut ctx = GlContext::new(true);
        ctx.attach_drawable(16, 16);
        ctx.set_gpu_renderer(Box::new(gpu));
        let mut fb = ClassicGlFramebuffer::new(16, 16, true).unwrap();

        let draw_tex_quad = |ctx: &mut GlContext, fb: &mut ClassicGlFramebuffer, x0: f32, x1: f32| {
            let mut opt = Some(fb);
            ctx.submit(GlCall::Begin(TRIANGLES), &mut opt);
            for (x, y, s, t) in [
                (x0, -1.0, 0.0, 0.0),
                (x1, -1.0, 1.0, 0.0),
                (x1, 1.0, 1.0, 1.0),
                (x0, -1.0, 0.0, 0.0),
                (x1, 1.0, 1.0, 1.0),
                (x0, 1.0, 0.0, 1.0),
            ] {
                ctx.submit(GlCall::Color([1.0, 1.0, 1.0, 1.0]), &mut opt);
                ctx.submit(GlCall::TexCoord(0, [s, t, 0.0, 1.0]), &mut opt);
                ctx.submit(GlCall::Vertex([x, y, 0.0, 1.0]), &mut opt);
            }
            ctx.submit(GlCall::End, &mut opt);
        };

        // Specify a 2x2 red texture (rev 1) and draw full screen.
        {
            let mut opt = Some(&mut fb);
            ctx.submit(GlCall::Enable(TEXTURE_2D, true), &mut opt);
            ctx.submit(GlCall::BindTexture(TEXTURE_2D, 1), &mut opt);
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [NEAREST as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(
                GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [NEAREST as f32, 0.0, 0.0, 0.0]),
                &mut opt,
            );
            ctx.submit(
                GlCall::TexImage2DU8 {
                    level: 0,
                    internal: RGB,
                    width: 2,
                    height: 2,
                    pixels: Some(std::rc::Rc::new(vec![[255, 0, 0, 255]; 4])),
                },
                &mut opt,
            );
            ctx.submit(GlCall::Clear(COLOR_BUFFER_BIT), &mut opt);
        }
        draw_tex_quad(&mut ctx, &mut fb, -1.0, 1.0);
        let s1 = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert_eq!(s1.texture_uploads, 1);
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 8, 8), Some([255, 0, 0, 255]));

        // Single-revision dynamic update (rev 2 = green): reuses wgpu::Texture in place!
        {
            let mut opt = Some(&mut fb);
            ctx.submit(
                GlCall::TexSubImage2DU8 {
                    level: 0,
                    x: 0,
                    y: 0,
                    width: 2,
                    height: 2,
                    pixels: std::rc::Rc::new(vec![[0, 255, 0, 10]; 4]),
                },
                &mut opt,
            );
        }
        draw_tex_quad(&mut ctx, &mut fb, -1.0, 1.0);
        let s2 = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert_eq!(s2.texture_uploads, 1);
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 8, 8), Some([0, 255, 0, 255]));

        // Multi-revision SAME-BATCH isolation: left half samples rev 2 (green),
        // then TexSubImage2D updates to rev 3 (blue), right half samples rev 3 (blue).
        draw_tex_quad(&mut ctx, &mut fb, -1.0, 0.0);
        {
            let mut opt = Some(&mut fb);
            ctx.submit(
                GlCall::TexSubImage2DU8 {
                    level: 0,
                    x: 0,
                    y: 0,
                    width: 2,
                    height: 2,
                    pixels: std::rc::Rc::new(vec![[0, 0, 255, 0]; 4]),
                },
                &mut opt,
            );
        }
        draw_tex_quad(&mut ctx, &mut fb, 0.0, 1.0);
        let _ = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert_eq!(
            fb.pixel(ClassicGlColorBuffer::Back, 3, 8),
            Some([0, 255, 0, 255]),
            "left half must sample earlier revision (green)"
        );
        assert_eq!(
            fb.pixel(ClassicGlColorBuffer::Back, 12, 8),
            Some([0, 0, 255, 255]),
            "right half must sample updated revision (blue)"
        );

        // Follow-up single-revision batch must sample rev 3 (blue) cleanly via slot reuse.
        draw_tex_quad(&mut ctx, &mut fb, -1.0, 1.0);
        let _ = ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 3, 8), Some([0, 0, 255, 255]));
        assert_eq!(fb.pixel(ClassicGlColorBuffer::Back, 12, 8), Some([0, 0, 255, 255]));
    }
}
