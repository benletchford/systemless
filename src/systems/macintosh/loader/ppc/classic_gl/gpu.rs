//! Optional host GPU batching for Classic OpenGL 1.2 with synchronous readback
//! into [`ClassicGlFramebuffer`].
//!
//! Supported clears and filled polygon draws are accumulated per framebuffer
//! target and flushed to the host backend before any CPU-only draw, readback
//! (`glReadPixels`, `glCopyTex*`), buffer switch, or `aglSwapBuffers`/`glFinish`.
//! If the GPU backend fails or declines a batch, the uncommitted commands are
//! replayed through the software reference rasterizer so no draw is dropped or
//! duplicated.

use super::consts::*;
use super::pipeline::{self, ClipVertex};
use super::state::{ContextState, TexEnv, TEXTURE_UNITS};
use super::texture::{BaseFormat, TexImage, Texture};
use crate::systems::macintosh::loader::ppc::classic_gl_framebuffer::{
    ClassicGlClear, ClassicGlColorBuffer, ClassicGlFramebuffer,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// Packed clip-space vertex for GPU rasterization (80 bytes, 5 x `vec4<f32>`).
#[derive(Debug, Clone, Copy)]
pub struct ClassicGlGpuVertex {
    pub clip: [f32; 4],
    pub color: [f32; 4],
    pub tex0: [f32; 4],
    pub tex1: [f32; 4],
    /// `[specular.r, specular.g, specular.b, fog_distance]`.
    pub specular_fog: [f32; 4],
}

/// Cache key for a GPU texture image upload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClassicGlGpuTextureKey {
    pub texture_id: u64,
    pub image_revision: u64,
    pub base_level: u32,
    pub max_level: u32,
    pub mipmapped: bool,
}

/// Immutable texture mip-chain snapshot referenced by draws in a batch.
#[derive(Debug, Clone)]
pub struct ClassicGlGpuTextureSnapshot {
    pub key: ClassicGlGpuTextureKey,
    pub base_format: BaseFormat,
    pub levels: Vec<Arc<TexImage>>,
}

/// Sampler parameters for one texture unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClassicGlGpuSamplerState {
    pub min_filter: u32,
    pub mag_filter: u32,
    pub wrap_s: u32,
    pub wrap_t: u32,
    pub min_lod_bits: u32,
    pub max_lod_bits: u32,
}

/// Active texture unit state captured for one draw command.
#[derive(Debug, Clone, Copy)]
pub struct ClassicGlGpuUnitState {
    pub texture_index: usize,
    pub base_format: BaseFormat,
    pub sampler: ClassicGlGpuSamplerState,
    pub env: TexEnv,
}

/// Fixed-function raster state for one GPU triangle draw.
#[derive(Debug, Clone, Copy)]
pub struct ClassicGlGpuDrawState {
    pub viewport: [i32; 4],
    pub depth_range: [f32; 2],
    /// Clamped `[x, y, width, height]` in lower-left OpenGL coordinates when
    /// scissor test is enabled.
    pub scissor: Option<[u32; 4]>,
    pub color_mask: [bool; 4],
    pub depth_test: bool,
    pub depth_func: u32,
    pub depth_mask: bool,
    pub cull_face: bool,
    pub cull_face_mode: u32,
    pub front_face: u32,
    pub polygon_offset_fill: bool,
    pub polygon_offset: [f32; 2],
    pub blend: bool,
    pub blend_src: u32,
    pub blend_dst: u32,
    pub blend_color: [f32; 4],
    pub alpha_test: bool,
    pub alpha_func: u32,
    pub alpha_ref: f32,
    pub fog: bool,
    pub fog_mode: u32,
    pub fog_density: f32,
    pub fog_start: f32,
    pub fog_end: f32,
    pub fog_color: [f32; 4],
    pub separate_specular: bool,
    pub units: [Option<ClassicGlGpuUnitState>; TEXTURE_UNITS],
}

/// A color and/or depth clear command recorded in a GPU batch.
#[derive(Debug, Clone, Copy)]
pub struct ClassicGlGpuClearCmd {
    pub color: Option<[f32; 4]>,
    pub color_u8: Option<[u8; 4]>,
    pub color_mask: [bool; 4],
    pub depth: Option<f32>,
    pub depth_mask: bool,
    /// Clamped `[x, y, width, height]` in lower-left OpenGL coordinates when
    /// scissor test is enabled.
    pub scissor: Option<[u32; 4]>,
}

/// One ordered operation inside a [`ClassicGlGpuBatch`].
#[derive(Debug, Clone)]
pub enum ClassicGlGpuCommand {
    Clear(ClassicGlGpuClearCmd),
    Draw {
        state: ClassicGlGpuDrawState,
        first_vertex: u32,
        vertex_count: u32,
    },
}

/// Pending GPU work for a single color buffer of a [`ClassicGlFramebuffer`].
#[derive(Debug, Clone, Default)]
pub struct ClassicGlGpuBatch {
    pub target_buffer: Option<ClassicGlColorBuffer>,
    pub width: u32,
    pub height: u32,
    /// Framebuffer identity and plane revisions stamped at flush time so the
    /// GPU backend can skip re-uploading color/depth when its targets already
    /// hold the unmodified CPU planes.
    pub fb_id: u64,
    pub color_plane_id: u64,
    pub color_revision: u64,
    pub next_color_revision: u64,
    pub depth_revision: u64,
    pub next_depth_revision: u64,
    /// When true, the caller only needs color on CPU (e.g. `aglSwapBuffers`)
    /// and defers depth readback until a CPU consumer needs depth.
    pub skip_depth_readback: bool,
    /// Whether the GPU must upload existing CPU color pixels before executing
    /// this batch. False when the batch begins with a full-screen unmasked
    /// color clear.
    pub needs_color_upload: bool,
    /// Whether the GPU must upload existing CPU depth values before executing
    /// this batch. False when the batch begins with a full-screen unmasked
    /// depth clear or never touches depth.
    pub needs_depth_upload: bool,
    /// Whether any command in this batch may write color.
    pub writes_color: bool,
    /// Whether any command in this batch may write depth.
    pub writes_depth: bool,
    color_initialized: bool,
    depth_initialized: bool,
    pub commands: Vec<ClassicGlGpuCommand>,
    pub vertices: Vec<ClassicGlGpuVertex>,
    pub textures: Vec<ClassicGlGpuTextureSnapshot>,
    texture_map: HashMap<ClassicGlGpuTextureKey, usize>,
}

impl ClassicGlGpuBatch {
    /// Reconstruct a batch from serialized wire fields.
    ///
    /// Every field is listed explicitly so adding a new field to
    /// [`ClassicGlGpuBatch`] requires updating the browser wire codec too.
    #[allow(clippy::too_many_arguments)]
    pub fn from_wire_parts(
        target_buffer: Option<ClassicGlColorBuffer>,
        width: u32,
        height: u32,
        fb_id: u64,
        color_plane_id: u64,
        color_revision: u64,
        next_color_revision: u64,
        depth_revision: u64,
        next_depth_revision: u64,
        skip_depth_readback: bool,
        needs_color_upload: bool,
        needs_depth_upload: bool,
        writes_color: bool,
        writes_depth: bool,
        commands: Vec<ClassicGlGpuCommand>,
        vertices: Vec<ClassicGlGpuVertex>,
        textures: Vec<ClassicGlGpuTextureSnapshot>,
    ) -> Self {
        Self {
            target_buffer,
            width,
            height,
            fb_id,
            color_plane_id,
            color_revision,
            next_color_revision,
            depth_revision,
            next_depth_revision,
            skip_depth_readback,
            needs_color_upload,
            needs_depth_upload,
            writes_color,
            writes_depth,
            color_initialized: !commands.is_empty(),
            depth_initialized: !commands.is_empty(),
            commands,
            vertices,
            textures,
            texture_map: HashMap::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    pub fn starts_with_full_depth_clear(&self) -> bool {
        self.depth_initialized && !self.needs_depth_upload
    }

    pub(crate) fn clear_textures(&mut self) {
        self.textures.clear();
        self.texture_map.clear();
    }

    pub fn clear(&mut self) {
        self.target_buffer = None;
        self.width = 0;
        self.height = 0;
        self.fb_id = 0;
        self.color_plane_id = 0;
        self.color_revision = 0;
        self.next_color_revision = 0;
        self.depth_revision = 0;
        self.next_depth_revision = 0;
        self.skip_depth_readback = false;
        self.needs_color_upload = false;
        self.needs_depth_upload = false;
        self.writes_color = false;
        self.writes_depth = false;
        self.color_initialized = false;
        self.depth_initialized = false;
        self.commands.clear();
        self.vertices.clear();
        self.textures.clear();
        self.texture_map.clear();
    }

    pub fn matches_target(&self, buffer: ClassicGlColorBuffer, width: u32, height: u32) -> bool {
        self.target_buffer == Some(buffer) && self.width == width && self.height == height
    }

    fn begin_target(&mut self, buffer: ClassicGlColorBuffer, width: u32, height: u32) {
        if self.target_buffer.is_none() {
            self.target_buffer = Some(buffer);
            self.width = width;
            self.height = height;
        }
    }

    fn record_color_touch(&mut self, full_overwrite: bool, writes: bool) {
        if !self.color_initialized {
            self.needs_color_upload = !full_overwrite;
            self.color_initialized = true;
        }
        if writes {
            self.writes_color = true;
        }
    }

    fn record_depth_touch(&mut self, full_overwrite: bool, writes: bool) {
        if !self.depth_initialized {
            self.needs_depth_upload = !full_overwrite;
            self.depth_initialized = true;
        }
        if writes {
            self.writes_depth = true;
        }
    }

    fn intern_texture(&mut self, texture: &Texture, effective_min_filter: u32) -> usize {
        let mipmapped = !matches!(effective_min_filter, NEAREST | LINEAR);
        let key = ClassicGlGpuTextureKey {
            texture_id: texture.id,
            image_revision: texture.image_revision,
            base_level: texture.base_level,
            max_level: texture.max_level,
            mipmapped,
        };
        if let Some(&index) = self.texture_map.get(&key) {
            return index;
        }
        let levels = texture.gpu_mip_levels(effective_min_filter);
        let index = self.textures.len();
        self.textures.push(ClassicGlGpuTextureSnapshot {
            key,
            base_format: texture.base_format,
            levels,
        });
        self.texture_map.insert(key, index);
        index
    }

    /// Record a GPU clear command. Returns `false` if the clear is an empty
    /// no-op (e.g. clipped out by an empty scissor box).
    pub fn push_clear(
        &mut self,
        buffer: ClassicGlColorBuffer,
        width: u32,
        height: u32,
        cmd: ClassicGlGpuClearCmd,
    ) {
        let clear_color = cmd.color.is_some() && cmd.color_mask.iter().any(|&m| m);
        let clear_depth = cmd.depth.is_some() && cmd.depth_mask;
        if !clear_color && !clear_depth {
            return;
        }
        let is_full_rect = match cmd.scissor {
            None => true,
            Some([sx, sy, sw, sh]) => {
                if sw == 0 || sh == 0 {
                    return;
                }
                sx == 0 && sy == 0 && sw == width && sh == height
            }
        };
        self.begin_target(buffer, width, height);
        if clear_color {
            let full_overwrite = is_full_rect && cmd.color_mask == [true; 4];
            self.record_color_touch(full_overwrite, true);
        }
        if clear_depth {
            self.record_depth_touch(is_full_rect, true);
        }
        self.commands.push(ClassicGlGpuCommand::Clear(cmd));
    }
}

/// Timing and upload counters returned by [`ClassicGlGpuRenderer::execute_batch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClassicGlGpuFlushStats {
    pub encode_submit_ns: u64,
    pub readback_ns: u64,
    pub texture_uploads: u32,
    pub texture_upload_bytes: u64,
    pub seeded_color: bool,
    pub seeded_depth: bool,
    pub readback_depth: bool,
}

/// Optional synchronous host GPU backend for Classic OpenGL 1.2.
///
/// An error leaves `color` and `depth` untouched so the caller can replay the
/// uncommitted batch on the software reference rasterizer.
pub trait ClassicGlGpuRenderer {
    fn is_available(&self) -> bool {
        true
    }

    fn supports_deferred_depth_readback(&self) -> bool {
        false
    }

    fn has_resident_depth(
        &self,
        _fb_id: u64,
        _depth_revision: u64,
        _width: u32,
        _height: u32,
    ) -> bool {
        false
    }

    fn execute_batch(
        &mut self,
        batch: &ClassicGlGpuBatch,
        color: &mut [[u8; 4]],
        depth: &mut [f32],
    ) -> Result<ClassicGlGpuFlushStats, String>;

    fn readback_depth(
        &mut self,
        _fb_id: u64,
        _depth_revision: u64,
        _width: u32,
        _height: u32,
        _depth: &mut [f32],
    ) -> Result<bool, String> {
        Ok(false)
    }
}

/// Shared handle to an optional [`ClassicGlGpuRenderer`], preserving `Clone`
/// and `Debug` on `PpcAglState` and `GlContext`.
#[derive(Clone, Default)]
pub(crate) struct ClassicGlGpuSlot(Option<Rc<RefCell<Box<dyn ClassicGlGpuRenderer>>>>);

impl std::fmt::Debug for ClassicGlGpuSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClassicGlGpuSlot")
            .field("installed", &self.0.is_some())
            .finish()
    }
}

impl ClassicGlGpuSlot {
    pub(crate) fn new(renderer: Box<dyn ClassicGlGpuRenderer>) -> Self {
        Self(Some(Rc::new(RefCell::new(renderer))))
    }

    pub(crate) fn is_available(&self) -> bool {
        self.0.as_ref().is_some_and(|renderer| {
            renderer
                .try_borrow()
                .is_ok_and(|renderer| renderer.is_available())
        })
    }

    pub(crate) fn supports_deferred_depth_readback(&self) -> bool {
        self.0.as_ref().is_some_and(|renderer| {
            renderer
                .try_borrow()
                .is_ok_and(|renderer| renderer.supports_deferred_depth_readback())
        })
    }

    pub(crate) fn has_resident_depth(
        &self,
        fb_id: u64,
        depth_revision: u64,
        width: u32,
        height: u32,
    ) -> bool {
        self.0.as_ref().is_some_and(|renderer| {
            renderer
                .try_borrow()
                .is_ok_and(|renderer| renderer.has_resident_depth(fb_id, depth_revision, width, height))
        })
    }

    pub(crate) fn execute_batch(
        &self,
        batch: &ClassicGlGpuBatch,
        color: &mut [[u8; 4]],
        depth: &mut [f32],
    ) -> Result<ClassicGlGpuFlushStats, String> {
        self.0
            .as_ref()
            .ok_or_else(|| "Classic GL GPU backend missing".to_owned())?
            .try_borrow_mut()
            .map_err(|_| "Classic GL GPU backend is busy".to_owned())?
            .execute_batch(batch, color, depth)
    }

    pub(crate) fn readback_depth(
        &self,
        fb_id: u64,
        depth_revision: u64,
        width: u32,
        height: u32,
        depth: &mut [f32],
    ) -> Result<bool, String> {
        self.0
            .as_ref()
            .ok_or_else(|| "Classic GL GPU backend missing".to_owned())?
            .try_borrow_mut()
            .map_err(|_| "Classic GL GPU backend is busy".to_owned())?
            .readback_depth(fb_id, depth_revision, width, height, depth)
    }
}

/// Clamp an OpenGL lower-left scissor rect `[x, y, w, h]` to `[0..fb_w, 0..fb_h]`.
/// Returns `None` when the intersection is empty.
pub fn clamp_scissor(scissor: [i32; 4], fb_w: u32, fb_h: u32) -> Option<[u32; 4]> {
    let [sx, sy, sw, sh] = scissor;
    let x0 = i64::from(sx).clamp(0, i64::from(fb_w));
    let y0 = i64::from(sy).clamp(0, i64::from(fb_h));
    let x1 = (i64::from(sx) + i64::from(sw.max(0))).clamp(0, i64::from(fb_w));
    let y1 = (i64::from(sy) + i64::from(sh.max(0))).clamp(0, i64::from(fb_h));
    (x0 < x1 && y0 < y1).then_some([x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32])
}

/// Returns true when the current draw state and primitive mode can be
/// rasterized accurately by the wgpu render pipeline.
pub fn can_batch_draw(state: &ContextState, mode: u32, fb_w: u32, fb_h: u32) -> bool {
    if !matches!(
        mode,
        TRIANGLES | TRIANGLE_STRIP | TRIANGLE_FAN | QUADS | QUAD_STRIP | POLYGON
    ) {
        return false;
    }
    let raster = &state.raster;
    if raster.draw_buffer == NONE {
        return false;
    }
    if raster.enables.stencil_test || raster.enables.color_logic_op {
        return false;
    }
    if raster.polygon_mode != [FILL, FILL] {
        return false;
    }
    if raster.enables.lighting && raster.light_model_two_side {
        return false;
    }
    let [vx, vy, vw, vh] = raster.viewport;
    if vx < 0
        || vy < 0
        || vw <= 0
        || vh <= 0
        || i64::from(vx) + i64::from(vw) > i64::from(fb_w)
        || i64::from(vy) + i64::from(vh) > i64::from(fb_h)
    {
        return false;
    }
    let [near, far] = raster.depth_range;
    if !(near.is_finite() && far.is_finite() && 0.0 <= near && near <= far && far <= 1.0) {
        return false;
    }
    if raster.enables.polygon_offset_fill
        && !(raster.polygon_offset[0].is_finite() && raster.polygon_offset[1].is_finite())
    {
        return false;
    }
    if raster.enables.blend {
        if raster.blend_dst == SRC_ALPHA_SATURATE {
            return false;
        }
        let uses_const_color = matches!(
            raster.blend_src,
            CONSTANT_COLOR | ONE_MINUS_CONSTANT_COLOR
        ) || matches!(
            raster.blend_dst,
            CONSTANT_COLOR | ONE_MINUS_CONSTANT_COLOR
        );
        let uses_const_alpha = matches!(
            raster.blend_src,
            CONSTANT_ALPHA | ONE_MINUS_CONSTANT_ALPHA
        ) || matches!(
            raster.blend_dst,
            CONSTANT_ALPHA | ONE_MINUS_CONSTANT_ALPHA
        );
        if uses_const_color && uses_const_alpha {
            let c = raster.blend_color;
            if c[0] != c[3] || c[1] != c[3] || c[2] != c[3] {
                return false;
            }
        }
    }
    true
}

fn clip_user_planes(state: &ContextState, mut polygon: Vec<ClipVertex>) -> Vec<ClipVertex> {
    for (index, &enabled) in state.raster.enables.clip_planes.iter().enumerate() {
        if !enabled || polygon.is_empty() {
            continue;
        }
        let plane = state.raster.clip_planes[index];
        let dist = |v: &ClipVertex| {
            plane[0] * v.eye[0] + plane[1] * v.eye[1] + plane[2] * v.eye[2] + plane[3] * v.eye[3]
        };
        if polygon.iter().all(|v| dist(v) >= 0.0) {
            continue;
        }
        let mut output = Vec::with_capacity(polygon.len() + 2);
        for i in 0..polygon.len() {
            let current = &polygon[i];
            let next = &polygon[(i + 1) % polygon.len()];
            let dc = dist(current);
            let dn = dist(next);
            if dc >= 0.0 {
                output.push(*current);
            }
            if (dc >= 0.0) != (dn >= 0.0) {
                let t = dc / (dc - dn);
                output.push(current.lerp(next, t));
            }
        }
        polygon = output;
    }
    polygon
}

#[inline]
fn to_gpu_vertex(v: &ClipVertex, flat_source: Option<&ClipVertex>) -> ClassicGlGpuVertex {
    let color_src = flat_source.unwrap_or(v);
    ClassicGlGpuVertex {
        clip: v.clip,
        color: color_src.front,
        tex0: v.tex[0],
        tex1: v.tex[1],
        specular_fog: [
            color_src.front_specular[0],
            color_src.front_specular[1],
            color_src.front_specular[2],
            v.fog,
        ],
    }
}

/// Triangulate a supported primitive and append it to `batch`.
pub fn append_draw_to_batch(
    batch: &mut ClassicGlGpuBatch,
    state: &ContextState,
    buffer: ClassicGlColorBuffer,
    fb_w: u32,
    fb_h: u32,
    mode: u32,
    vertices: &[ClipVertex],
) {
    let raster = &state.raster;
    if raster.enables.cull_face && raster.cull_face_mode == FRONT_AND_BACK {
        return;
    }
    let writes_color = raster.color_mask.iter().any(|&m| m);
    let writes_depth = raster.enables.depth_test && raster.depth_mask;
    if !writes_color && !writes_depth {
        return;
    }
    let scissor = if raster.enables.scissor_test {
        let Some(clamped) = clamp_scissor(raster.scissor, fb_w, fb_h) else {
            return;
        };
        Some(clamped)
    } else {
        None
    };

    let first_vertex = batch.vertices.len() as u32;
    let flat = raster.shade_model == FLAT;
    let has_user_clip = raster.enables.clip_planes.iter().any(|&e| e);

    let mut emit_polygon = |points: &[ClipVertex], provoking_index: usize| {
        if points.len() < 3 {
            return;
        }
        let provoking = flat.then_some(points[provoking_index]);
        if has_user_clip {
            let clipped = clip_user_planes(state, points.to_vec());
            if clipped.len() < 3 {
                return;
            }
            for i in 1..clipped.len() - 1 {
                batch
                    .vertices
                    .push(to_gpu_vertex(&clipped[0], provoking.as_ref()));
                batch
                    .vertices
                    .push(to_gpu_vertex(&clipped[i], provoking.as_ref()));
                batch
                    .vertices
                    .push(to_gpu_vertex(&clipped[i + 1], provoking.as_ref()));
            }
        } else {
            for i in 1..points.len() - 1 {
                batch
                    .vertices
                    .push(to_gpu_vertex(&points[0], provoking.as_ref()));
                batch
                    .vertices
                    .push(to_gpu_vertex(&points[i], provoking.as_ref()));
                batch
                    .vertices
                    .push(to_gpu_vertex(&points[i + 1], provoking.as_ref()));
            }
        }
    };

    match mode {
        TRIANGLES => {
            if !flat && !has_user_clip {
                let count = (vertices.len() / 3) * 3;
                batch.vertices.reserve(count);
                for v in &vertices[..count] {
                    batch.vertices.push(to_gpu_vertex(v, None));
                }
            } else {
                for tri in vertices.chunks_exact(3) {
                    emit_polygon(tri, 2);
                }
            }
        }
        TRIANGLE_STRIP => {
            for i in 2..vertices.len() {
                let (a, b) = if i % 2 == 0 {
                    (i - 2, i - 1)
                } else {
                    (i - 1, i - 2)
                };
                emit_polygon(&[vertices[a], vertices[b], vertices[i]], 2);
            }
        }
        TRIANGLE_FAN => {
            for i in 2..vertices.len() {
                emit_polygon(&[vertices[0], vertices[i - 1], vertices[i]], 2);
            }
        }
        QUADS => {
            for quad in vertices.chunks_exact(4) {
                emit_polygon(quad, 3);
            }
        }
        QUAD_STRIP => {
            let mut i = 3;
            while i < vertices.len() {
                emit_polygon(
                    &[
                        vertices[i - 3],
                        vertices[i - 2],
                        vertices[i],
                        vertices[i - 1],
                    ],
                    2,
                );
                i += 2;
            }
        }
        POLYGON => {
            emit_polygon(vertices, 0);
        }
        _ => return,
    }

    let vertex_count = batch.vertices.len() as u32 - first_vertex;
    if vertex_count == 0 {
        return;
    }

    let mut units = [None; TEXTURE_UNITS];
    for (unit_idx, slot) in units.iter_mut().enumerate() {
        let unit = &raster.units[unit_idx];
        if !unit.enabled_2d {
            continue;
        }
        let texture = state.bound_texture(unit_idx);
        let Some(effective_min_filter) = texture.effective_min_filter() else {
            continue;
        };
        let texture_index = batch.intern_texture(texture, effective_min_filter);
        *slot = Some(ClassicGlGpuUnitState {
            texture_index,
            base_format: texture.base_format,
            sampler: ClassicGlGpuSamplerState {
                min_filter: effective_min_filter,
                mag_filter: texture.mag_filter,
                wrap_s: texture.wrap_s,
                wrap_t: texture.wrap_t,
                min_lod_bits: texture.min_lod.to_bits(),
                max_lod_bits: texture.max_lod.to_bits(),
            },
            env: unit.env,
        });
    }

    batch.begin_target(buffer, fb_w, fb_h);
    if writes_color {
        batch.record_color_touch(false, true);
    }
    if raster.enables.depth_test {
        batch.record_depth_touch(false, writes_depth);
    }

    let draw_state = ClassicGlGpuDrawState {
        viewport: raster.viewport,
        depth_range: raster.depth_range,
        scissor,
        color_mask: raster.color_mask,
        depth_test: raster.enables.depth_test,
        depth_func: raster.depth_func,
        depth_mask: raster.depth_mask,
        cull_face: raster.enables.cull_face,
        cull_face_mode: raster.cull_face_mode,
        front_face: raster.front_face,
        polygon_offset_fill: raster.enables.polygon_offset_fill,
        polygon_offset: raster.polygon_offset,
        blend: raster.enables.blend,
        blend_src: raster.blend_src,
        blend_dst: raster.blend_dst,
        blend_color: raster.blend_color,
        alpha_test: raster.enables.alpha_test,
        alpha_func: raster.alpha_func,
        alpha_ref: raster.alpha_ref,
        fog: raster.enables.fog,
        fog_mode: raster.fog_mode,
        fog_density: raster.fog_density,
        fog_start: raster.fog_start,
        fog_end: raster.fog_end,
        fog_color: raster.fog_color,
        separate_specular: raster.separate_specular && raster.enables.lighting,
        units,
    };

    batch.commands.push(ClassicGlGpuCommand::Draw {
        state: draw_state,
        first_vertex,
        vertex_count,
    });
}

/// Replay an uncommitted GPU batch on the CPU software reference rasterizer.
/// Used when the GPU backend fails or declines mid-frame so earlier draws are
/// neither dropped nor replayed.
pub fn replay_batch_on_cpu(batch: &ClassicGlGpuBatch, framebuffer: &mut ClassicGlFramebuffer) {
    replay_planes(batch, framebuffer, true);
}

pub(crate) fn replay_depth_on_cpu(batch: &ClassicGlGpuBatch, framebuffer: &mut ClassicGlFramebuffer) {
    replay_planes(batch, framebuffer, false);
}

fn replay_planes(batch: &ClassicGlGpuBatch, framebuffer: &mut ClassicGlFramebuffer, color: bool) {
    let Some(buffer) = batch.target_buffer else {
        return;
    };
    let mut cpu_state = ContextState::default();
    for command in &batch.commands {
        match command {
            ClassicGlGpuCommand::Clear(clear) => {
                framebuffer.clear(ClassicGlClear {
                    color: clear.color_u8.filter(|_| color).map(|rgba| (buffer, rgba)),
                    color_mask: clear.color_mask,
                    depth: clear.depth,
                    depth_mask: clear.depth_mask,
                    stencil: None,
                    stencil_mask: 0,
                    scissor: clear.scissor.map(|[x, y, w, h]| (x as i32, y as i32, w, h)),
                });
            }
            ClassicGlGpuCommand::Draw {
                state,
                first_vertex,
                vertex_count,
            } => {
                if !color && (!state.depth_test || !state.depth_mask) {
                    continue;
                }
                let raster = &mut cpu_state.raster;
                raster.viewport = state.viewport;
                raster.depth_range = state.depth_range;
                raster.enables.scissor_test = state.scissor.is_some();
                if let Some([sx, sy, sw, sh]) = state.scissor {
                    raster.scissor = [sx as i32, sy as i32, sw as i32, sh as i32];
                }
                raster.color_mask = if color { state.color_mask } else { [false; 4] };
                raster.enables.depth_test = state.depth_test;
                raster.depth_func = state.depth_func;
                raster.depth_mask = state.depth_mask;
                raster.enables.cull_face = state.cull_face;
                raster.cull_face_mode = state.cull_face_mode;
                raster.front_face = state.front_face;
                raster.enables.polygon_offset_fill = state.polygon_offset_fill;
                raster.polygon_offset = state.polygon_offset;
                raster.enables.blend = state.blend;
                raster.blend_src = state.blend_src;
                raster.blend_dst = state.blend_dst;
                raster.blend_color = state.blend_color;
                raster.enables.alpha_test = state.alpha_test;
                raster.alpha_func = state.alpha_func;
                raster.alpha_ref = state.alpha_ref;
                raster.enables.fog = state.fog;
                raster.fog_mode = state.fog_mode;
                raster.fog_density = state.fog_density;
                raster.fog_start = state.fog_start;
                raster.fog_end = state.fog_end;
                raster.fog_color = state.fog_color;
                raster.separate_specular = state.separate_specular;
                raster.enables.lighting = state.separate_specular;
                raster.shade_model = SMOOTH;
                raster.polygon_mode = [FILL, FILL];
                raster.enables.stencil_test = false;
                raster.enables.clip_planes = [false; 6];

                cpu_state.textures.clear();
                let need_textures = color || state.alpha_test;
                for (unit_idx, unit_state) in state.units.iter().enumerate() {
                    let unit = &mut cpu_state.raster.units[unit_idx];
                    if let Some(u) = unit_state.filter(|_| need_textures) {
                        let snap = &batch.textures[u.texture_index];
                        let name = (unit_idx + 1) as u32;
                        let mut tex = Texture {
                            id: snap.key.texture_id,
                            image_revision: snap.key.image_revision,
                            levels: snap.levels.iter().cloned().map(Some).collect(),
                            base_format: snap.base_format,
                            internal_format: snap.base_format.gl_enum(),
                            min_filter: u.sampler.min_filter,
                            mag_filter: u.sampler.mag_filter,
                            wrap_s: u.sampler.wrap_s,
                            wrap_t: u.sampler.wrap_t,
                            border_color: [0.0; 4],
                            priority: 1.0,
                            min_lod: f32::from_bits(u.sampler.min_lod_bits),
                            max_lod: f32::from_bits(u.sampler.max_lod_bits),
                            base_level: 0,
                            max_level: snap.levels.len().saturating_sub(1) as u32,
                        };
                        if tex.levels.is_empty() {
                            tex.max_level = 0;
                        }
                        cpu_state.textures.insert(name, tex);
                        unit.enabled_2d = true;
                        unit.binding_2d = name;
                        unit.env = u.env;
                    } else {
                        unit.enabled_2d = false;
                        unit.binding_2d = 0;
                    }
                }

                let start = *first_vertex as usize;
                let end = start + *vertex_count as usize;
                let clip_vertices: Vec<ClipVertex> = batch.vertices[start..end]
                    .iter()
                    .map(|v| {
                        let spec = [v.specular_fog[0], v.specular_fog[1], v.specular_fog[2]];
                        ClipVertex {
                            clip: v.clip,
                            eye: [0.0, 0.0, 0.0, 1.0],
                            front: v.color,
                            back: v.color,
                            front_specular: spec,
                            back_specular: spec,
                            tex: [v.tex0, v.tex1],
                            fog: v.specular_fog[3],
                            point_size: 1.0,
                            edge: true,
                        }
                    })
                    .collect();

                if let Some(mut target) = framebuffer.raster_target(buffer) {
                    pipeline::draw_primitives(&cpu_state, &mut target, TRIANGLES, &clip_vertices);
                }
            }
        }
    }
}
