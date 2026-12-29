//! Rasterization and per-fragment operations (OpenGL 1.2.1 specification,
//! sections 3.3-3.10 and chapter 4).

use super::consts::*;
use super::state::{ContextState, TexEnv, TEXTURE_UNITS};
use super::texture::{BaseFormat, LinearRowPair, ResolvedMip, TexSampler, Texture, U8_TO_F32};

/// Window-space vertex. `x`/`y` use OpenGL's lower-left origin.
#[derive(Debug, Clone, Copy)]
pub struct WindowVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub inv_w: f32,
    pub color: [f32; 4],
    pub specular: [f32; 3],
    pub tex: [[f32; 4]; TEXTURE_UNITS],
    pub fog: f32,
    pub point_size: f32,
    pub edge: bool,
}

/// The buffers fragments are written to.
pub struct RasterTarget<'a> {
    pub width: usize,
    pub height: usize,
    pub color: &'a mut [[u8; 4]],
    pub depth: &'a mut [f32],
    pub stencil: &'a mut [u8],
}

#[derive(Clone, Copy)]
struct ActiveUnit<'a> {
    texture: &'a Texture,
    min_filter: u32,
    last_level: usize,
    fixed_mip: Option<ResolvedMip<'a>>,
    env: TexEnv,
    width: f32,
    height: f32,
    /// Whether sampling depends on the level of detail. Without mipmaps and
    /// with the same nearest/linear choice for minification and
    /// magnification, every lambda samples the base level identically.
    needs_lod: bool,
}

struct ActiveUnits<'a> {
    entries: [Option<(usize, ActiveUnit<'a>)>; TEXTURE_UNITS],
    len: usize,
}

impl<'a> ActiveUnits<'a> {
    #[inline(always)]
    fn iter(&self) -> impl Iterator<Item = (usize, &ActiveUnit<'a>)> {
        self.entries[..self.len]
            .iter()
            .filter_map(|entry| entry.as_ref().map(|(u, a)| (*u, a)))
    }
}

fn active_units(state: &ContextState) -> ActiveUnits<'_> {
    let mut entries = [None; TEXTURE_UNITS];
    let mut len = 0;
    for unit in 0..TEXTURE_UNITS {
        if !state.raster.units[unit].enabled_2d {
            continue;
        }
        let texture = state.bound_texture(unit);
        let Some(min_filter) = texture.effective_min_filter() else {
            if super::gl_trace_enabled() {
                eprintln!(
                    "[GL] unit {unit} texture {} has no base image; texturing disabled",
                    state.raster.units[unit].binding_2d
                );
            }
            continue;
        };
        let (width, height) = texture.base_size();
        let last_level = texture.last_level();
        let needs_lod = !matches!(min_filter, NEAREST | LINEAR)
            || (min_filter == LINEAR) != (texture.mag_filter == LINEAR);
        let fixed_mip = (!needs_lod).then(|| texture.resolve_mip(0.0, min_filter, last_level));
        entries[len] = Some((
            unit,
            ActiveUnit {
                texture,
                min_filter,
                last_level,
                fixed_mip,
                env: state.raster.units[unit].env,
                width: width as f32,
                height: height as f32,
                needs_lod,
            },
        ));
        len += 1;
    }
    ActiveUnits { entries, len }
}

/// Polygon offset (OpenGL 1.2.1, section 3.5.5) for a 24-bit depth buffer.
pub fn polygon_offset(state: &ContextState, vertices: &[WindowVertex], enabled: bool) -> f32 {
    if !enabled || vertices.len() < 3 {
        return 0.0;
    }
    let [factor, units] = state.raster.polygon_offset;
    let (a, b, c) = (&vertices[0], &vertices[1], &vertices[2]);
    let det = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
    let slope = if det == 0.0 {
        0.0
    } else {
        let dzdx = ((b.z - a.z) * (c.y - a.y) - (c.z - a.z) * (b.y - a.y)) / det;
        let dzdy = ((c.z - a.z) * (b.x - a.x) - (b.z - a.z) * (c.x - a.x)) / det;
        dzdx.abs().max(dzdy.abs())
    };
    factor * slope + units * (1.0 / 16_777_216.0)
}

#[inline(always)]
fn compare(func: u32, incoming: f32, stored: f32) -> bool {
    match func {
        NEVER => false,
        LESS => incoming < stored,
        EQUAL => incoming == stored,
        LEQUAL => incoming <= stored,
        GREATER => incoming > stored,
        NOTEQUAL => incoming != stored,
        GEQUAL => incoming >= stored,
        _ => true,
    }
}

#[inline(always)]
fn stencil_op(op: u32, value: u8, reference: u8) -> u8 {
    match op {
        ZERO => 0,
        REPLACE => reference,
        INCR => value.saturating_add(1),
        DECR => value.saturating_sub(1),
        INVERT => !value,
        _ => value,
    }
}

#[inline(always)]
fn blend_factor(factor: u32, src: [f32; 4], dst: [f32; 4], constant: [f32; 4]) -> [f32; 4] {
    match factor {
        ZERO => [0.0; 4],
        ONE => [1.0; 4],
        SRC_COLOR => src,
        ONE_MINUS_SRC_COLOR => [1.0 - src[0], 1.0 - src[1], 1.0 - src[2], 1.0 - src[3]],
        DST_COLOR => dst,
        ONE_MINUS_DST_COLOR => [1.0 - dst[0], 1.0 - dst[1], 1.0 - dst[2], 1.0 - dst[3]],
        SRC_ALPHA => [src[3]; 4],
        ONE_MINUS_SRC_ALPHA => [1.0 - src[3]; 4],
        DST_ALPHA => [dst[3]; 4],
        ONE_MINUS_DST_ALPHA => [1.0 - dst[3]; 4],
        SRC_ALPHA_SATURATE => {
            let f = src[3].min(1.0 - dst[3]);
            [f, f, f, 1.0]
        }
        CONSTANT_COLOR => constant,
        ONE_MINUS_CONSTANT_COLOR => [
            1.0 - constant[0],
            1.0 - constant[1],
            1.0 - constant[2],
            1.0 - constant[3],
        ],
        CONSTANT_ALPHA => [constant[3]; 4],
        ONE_MINUS_CONSTANT_ALPHA => [1.0 - constant[3]; 4],
        _ => [1.0; 4],
    }
}

#[inline(always)]
fn combine_operand(operand: u32, value: [f32; 4], rgb: bool) -> [f32; 3] {
    match operand {
        ONE_MINUS_SRC_COLOR if rgb => [1.0 - value[0], 1.0 - value[1], 1.0 - value[2]],
        SRC_ALPHA => [value[3]; 3],
        ONE_MINUS_SRC_ALPHA => [1.0 - value[3]; 3],
        _ if rgb => [value[0], value[1], value[2]],
        _ => [value[3]; 3],
    }
}

#[inline(always)]
fn combine_function(function: u32, a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| match function {
        REPLACE => a[i],
        ADD => a[i] + b[i],
        ADD_SIGNED => a[i] + b[i] - 0.5,
        INTERPOLATE => a[i] * c[i] + b[i] * (1.0 - c[i]),
        SUBTRACT => a[i] - b[i],
        _ => a[i] * b[i],
    })
}

/// Texture environment (OpenGL 1.2.1 table 3.22, ARB_texture_env_add and
/// ARB_texture_env_combine).
#[inline(always)]
fn apply_env(
    env: &TexEnv,
    base: BaseFormat,
    previous: [f32; 4],
    texel: [f32; 4],
    primary: [f32; 4],
) -> [f32; 4] {
    let [cf0, cf1, cf2, af] = previous;
    let cf = [cf0, cf1, cf2];
    let ct = [texel[0], texel[1], texel[2]];
    let at = texel[3];
    let cc = [env.color[0], env.color[1], env.color[2]];
    let ac = env.color[3];
    let (out_rgb, out_a) = match env.mode {
        REPLACE => match base {
            BaseFormat::Alpha => (cf, at),
            BaseFormat::Luminance | BaseFormat::Rgb => (ct, af),
            _ => (ct, at),
        },
        DECAL => match base {
            BaseFormat::Rgb => (ct, af),
            BaseFormat::Rgba => {
                let inv = 1.0 - at;
                (
                    [
                        cf[0] * inv + ct[0] * at,
                        cf[1] * inv + ct[1] * at,
                        cf[2] * inv + ct[2] * at,
                    ],
                    af,
                )
            }
            _ => (cf, af),
        },
        BLEND => {
            let blend_rgb = [
                cf[0] * (1.0 - ct[0]) + cc[0] * ct[0],
                cf[1] * (1.0 - ct[1]) + cc[1] * ct[1],
                cf[2] * (1.0 - ct[2]) + cc[2] * ct[2],
            ];
            match base {
                BaseFormat::Alpha => (cf, af * at),
                BaseFormat::Intensity => (blend_rgb, af * (1.0 - at) + ac * at),
                BaseFormat::Luminance | BaseFormat::Rgb => (blend_rgb, af),
                _ => (blend_rgb, af * at),
            }
        }
        ADD => {
            let add_rgb = [cf[0] + ct[0], cf[1] + ct[1], cf[2] + ct[2]];
            match base {
                BaseFormat::Alpha => (cf, af * at),
                BaseFormat::Intensity => (add_rgb, af + at),
                BaseFormat::Luminance | BaseFormat::Rgb => (add_rgb, af),
                _ => (add_rgb, af * at),
            }
        }
        COMBINE => {
            let source = |selector: u32| match selector {
                TEXTURE => texel,
                CONSTANT => env.color,
                PRIMARY_COLOR => primary,
                _ => previous,
            };
            let rgb_args: [[f32; 3]; 3] = std::array::from_fn(|n| {
                combine_operand(env.operand_rgb[n], source(env.source_rgb[n]), true)
            });
            let alpha_args: [[f32; 3]; 3] = std::array::from_fn(|n| {
                combine_operand(env.operand_alpha[n], source(env.source_alpha[n]), false)
            });
            let out_rgb = combine_function(env.combine_rgb, rgb_args[0], rgb_args[1], rgb_args[2]);
            let out_alpha = combine_function(
                env.combine_alpha,
                alpha_args[0],
                alpha_args[1],
                alpha_args[2],
            );
            (
                [
                    out_rgb[0] * env.rgb_scale,
                    out_rgb[1] * env.rgb_scale,
                    out_rgb[2] * env.rgb_scale,
                ],
                out_alpha[0] * env.alpha_scale,
            )
        }
        _ => {
            // MODULATE
            let mod_rgb = [cf[0] * ct[0], cf[1] * ct[1], cf[2] * ct[2]];
            match base {
                BaseFormat::Alpha => (cf, af * at),
                BaseFormat::Luminance | BaseFormat::Rgb => (mod_rgb, af),
                _ => (mod_rgb, af * at),
            }
        }
    };
    [
        out_rgb[0].clamp(0.0, 1.0),
        out_rgb[1].clamp(0.0, 1.0),
        out_rgb[2].clamp(0.0, 1.0),
        out_a.clamp(0.0, 1.0),
    ]
}

/// Inputs to the fragment pipeline after interpolation.
struct Fragment {
    x: usize,
    y: usize,
    z: f32,
    color: [f32; 4],
    specular: [f32; 3],
    texcoords: [[f32; 2]; TEXTURE_UNITS],
    lambda: [f32; TEXTURE_UNITS],
    fog: f32,
}

fn fog_factor(state: &ContextState, distance: f32) -> f32 {
    let raster = &state.raster;
    let f = match raster.fog_mode {
        LINEAR => {
            let range = raster.fog_end - raster.fog_start;
            if range == 0.0 {
                1.0
            } else {
                (raster.fog_end - distance) / range
            }
        }
        EXP2 => {
            let d = raster.fog_density * distance;
            (-(d * d)).exp()
        }
        _ => (-(raster.fog_density * distance)).exp(),
    };
    f.clamp(0.0, 1.0)
}

fn process_fragment(
    state: &ContextState,
    target: &mut RasterTarget,
    units: &ActiveUnits<'_>,
    fragment: Fragment,
) {
    process_fragment_inner::<true, false>(state, target, units, fragment);
}

#[inline(always)]
fn process_fragment_inner<const CHECK_BOUNDS_AND_SCISSOR: bool, const EARLY_DEPTH_PASSED: bool>(
    state: &ContextState,
    target: &mut RasterTarget,
    units: &ActiveUnits<'_>,
    fragment: Fragment,
) {
    let raster = &state.raster;
    if CHECK_BOUNDS_AND_SCISSOR {
        if fragment.x >= target.width || fragment.y >= target.height {
            return;
        }
        if raster.enables.scissor_test {
            let [sx, sy, sw, sh] = raster.scissor;
            let (x, y) = (fragment.x as i32, fragment.y as i32);
            if x < sx || y < sy || x >= sx + sw || y >= sy + sh {
                return;
            }
        }
    }
    let primary = fragment.color;
    let mut color = primary;
    for (unit, active) in units.iter() {
        let [s, t] = fragment.texcoords[unit];
        let texel = match active.fixed_mip {
            Some(mip) => mip.sample(s, t),
            None => active.texture.sample_with_last_level(
                s,
                t,
                fragment.lambda[unit],
                active.min_filter,
                active.last_level,
            ),
        };
        color = apply_env(
            &active.env,
            active.texture.base_format,
            color,
            texel,
            primary,
        );
    }
    if raster.separate_specular && raster.enables.lighting {
        for c in 0..3 {
            color[c] = (color[c] + fragment.specular[c]).min(1.0);
        }
    }
    if raster.enables.fog {
        let f = fog_factor(state, fragment.fog);
        let inv = 1.0 - f;
        for c in 0..3 {
            color[c] = f * color[c] + inv * raster.fog_color[c];
        }
    }
    if raster.enables.alpha_test && !compare(raster.alpha_func, color[3], raster.alpha_ref) {
        return;
    }
    let index = fragment.y * target.width + fragment.x;
    if !EARLY_DEPTH_PASSED {
        if raster.enables.stencil_test {
            let reference =
                (raster.stencil_ref.clamp(0, 255) as u32 & raster.stencil_value_mask) as u8;
            let stored = target.stencil[index];
            let masked = (u32::from(stored) & raster.stencil_value_mask) as u8;
            let write_mask = raster.stencil_write_mask as u8;
            let update = |op: u32, stencil: &mut u8| {
                let next = stencil_op(op, *stencil, raster.stencil_ref.clamp(0, 255) as u8);
                *stencil = (*stencil & !write_mask) | (next & write_mask);
            };
            if !compare(raster.stencil_func, f32::from(reference), f32::from(masked)) {
                update(raster.stencil_fail, &mut target.stencil[index]);
                return;
            }
            let depth_pass = !raster.enables.depth_test
                || compare(raster.depth_func, fragment.z, target.depth[index]);
            let op = if depth_pass {
                raster.stencil_zpass
            } else {
                raster.stencil_zfail
            };
            update(op, &mut target.stencil[index]);
            if !depth_pass {
                return;
            }
        } else if raster.enables.depth_test
            && !compare(raster.depth_func, fragment.z, target.depth[index])
        {
            return;
        }
    }
    if raster.enables.depth_test && raster.depth_mask {
        target.depth[index] = fragment.z;
    }
    if raster.enables.blend {
        let destination = target.color[index];
        let dst = [
            U8_TO_F32[destination[0] as usize],
            U8_TO_F32[destination[1] as usize],
            U8_TO_F32[destination[2] as usize],
            U8_TO_F32[destination[3] as usize],
        ];
        match (raster.blend_src, raster.blend_dst) {
            (SRC_ALPHA, ONE_MINUS_SRC_ALPHA) => {
                let sa = color[3];
                let da = 1.0 - sa;
                for c in 0..4 {
                    color[c] = (color[c] * sa + dst[c] * da).clamp(0.0, 1.0);
                }
            }
            (ONE, ONE) => {
                for c in 0..4 {
                    color[c] = (color[c] + dst[c]).clamp(0.0, 1.0);
                }
            }
            (DST_COLOR, ZERO) | (ZERO, SRC_COLOR) => {
                for c in 0..4 {
                    color[c] = (color[c] * dst[c]).clamp(0.0, 1.0);
                }
            }
            (src_f, dst_f) => {
                let sf = blend_factor(src_f, color, dst, raster.blend_color);
                let df = blend_factor(dst_f, color, dst, raster.blend_color);
                for c in 0..4 {
                    color[c] = (color[c] * sf[c] + dst[c] * df[c]).clamp(0.0, 1.0);
                }
            }
        }
    }
    let pixel = &mut target.color[index];
    if raster.color_mask == [true; 4] {
        *pixel = [
            (color[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
            (color[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
            (color[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
            (color[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
        ];
    } else {
        for c in 0..4 {
            if raster.color_mask[c] {
                pixel[c] = (color[c].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
    }
}

#[inline]
fn edge(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
    (bx - ax) * (py - ay) - (by - ay) * (px - ax)
}

/// Fill convention for counter-clockwise triangles in OpenGL's y-up window
/// space: a pixel centre exactly on an edge belongs to the triangle only for
/// edges heading down (left edges) or horizontally left (top edges), so
/// triangles sharing an edge never both write its pixels (OpenGL 1.2.1,
/// section 3.5.1).
#[inline]
fn owns_edge(ax: f32, ay: f32, bx: f32, by: f32) -> bool {
    by < ay || (by == ay && bx < ax)
}

fn bounds(
    state: &ContextState,
    target: &RasterTarget,
    min_x: f32,
    max_x: f32,
    min_y: f32,
    max_y: f32,
) -> Option<(usize, usize, usize, usize)> {
    let mut x0 = min_x.floor().max(0.0) as i64;
    let mut y0 = min_y.floor().max(0.0) as i64;
    let mut x1 = (max_x.ceil() as i64).min(target.width as i64 - 1);
    let mut y1 = (max_y.ceil() as i64).min(target.height as i64 - 1);
    if state.raster.enables.scissor_test {
        let [sx, sy, sw, sh] = state.raster.scissor;
        x0 = x0.max(i64::from(sx));
        y0 = y0.max(i64::from(sy));
        x1 = x1.min(i64::from(sx) + i64::from(sw) - 1);
        y1 = y1.min(i64::from(sy) + i64::from(sh) - 1);
    }
    (x0 <= x1 && y0 <= y1).then_some((x0 as usize, y0 as usize, x1 as usize, y1 as usize))
}

#[inline(always)]
fn interp3(l: [f32; 3], v: [f32; 3]) -> f32 {
    l[0] * v[0] + l[1] * v[1] + l[2] * v[2]
}

#[inline(always)]
fn eval_depth(l: [f32; 3], z_v: [f32; 3], depth_offset: f32) -> f32 {
    (interp3(l, z_v) + depth_offset).clamp(0.0, 1.0)
}

#[inline(always)]
fn covers(e: f32, owned: bool) -> bool {
    e > 0.0 || (e == 0.0 && owned)
}

#[inline(always)]
fn clip_span(
    base: f32,
    slope_x: f32,
    vx: f32,
    row_x0: &mut usize,
    row_x1: &mut usize,
) -> bool {
    if slope_x > 0.0 {
        let min_px = vx - base / slope_x;
        if min_px.is_finite() {
            let min_x = ((min_px - 0.5).floor() as i64).saturating_sub(1);
            if min_x > *row_x1 as i64 {
                return false;
            }
            if min_x > *row_x0 as i64 {
                *row_x0 = min_x as usize;
            }
        }
    } else if slope_x < 0.0 {
        let max_px = vx - base / slope_x;
        if max_px.is_finite() {
            let max_x = ((max_px - 0.5).ceil() as i64).saturating_add(1);
            if max_x < *row_x0 as i64 {
                return false;
            }
            if max_x < *row_x1 as i64 {
                *row_x1 = max_x as usize;
            }
        }
    } else if base < 0.0 {
        return false;
    }
    *row_x0 <= *row_x1
}

/// Precomputed triangle edge equations and screen bounding box for exact
/// scanline span trimming. Because each edge function `e_y - dy * (px - vx)`
/// is monotonic in `x`, trimming `row_x0` and `row_x1` to the first and last
/// covered pixels guarantees every pixel in `row_x0..=row_x1` is covered.
struct TriangleEdges {
    dx: [f32; 3],
    dy: [f32; 3],
    vx: [f32; 3],
    vy: [f32; 3],
    a_step: [f32; 3],
    own: [bool; 3],
    inv_area: f32,
    x0: usize,
    x1: usize,
}

impl TriangleEdges {
    #[inline(always)]
    fn trim_row(&self, y: usize) -> Option<(usize, usize, [f32; 3])> {
        let py = y as f32 + 0.5;
        let e0_y = self.dx[0] * (py - self.vy[0]);
        let e1_y = self.dx[1] * (py - self.vy[1]);
        let e2_y = self.dx[2] * (py - self.vy[2]);
        let mut row_x0 = self.x0;
        let mut row_x1 = self.x1;
        if !clip_span(e0_y, self.a_step[0], self.vx[0], &mut row_x0, &mut row_x1)
            || !clip_span(e1_y, self.a_step[1], self.vx[1], &mut row_x0, &mut row_x1)
            || !clip_span(e2_y, self.a_step[2], self.vx[2], &mut row_x0, &mut row_x1)
        {
            return None;
        }
        let mut e0_start;
        let mut e1_start;
        let mut e2_start;
        loop {
            if row_x0 > row_x1 {
                return None;
            }
            let px = row_x0 as f32 + 0.5;
            e0_start = e0_y - self.dy[0] * (px - self.vx[0]);
            e1_start = e1_y - self.dy[1] * (px - self.vx[1]);
            e2_start = e2_y - self.dy[2] * (px - self.vx[2]);
            if covers(e0_start, self.own[0])
                && covers(e1_start, self.own[1])
                && covers(e2_start, self.own[2])
            {
                break;
            }
            row_x0 += 1;
        }
        while row_x1 > row_x0 {
            let px = row_x1 as f32 + 0.5;
            let e0 = e0_y - self.dy[0] * (px - self.vx[0]);
            let e1 = e1_y - self.dy[1] * (px - self.vx[1]);
            let e2 = e2_y - self.dy[2] * (px - self.vx[2]);
            if covers(e0, self.own[0]) && covers(e1, self.own[1]) && covers(e2, self.own[2]) {
                break;
            }
            row_x1 -= 1;
        }
        let l0 = [
            e0_start * self.inv_area,
            e1_start * self.inv_area,
            e2_start * self.inv_area,
        ];
        Some((row_x0, row_x1, l0))
    }
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn affine_row_opaque_white_rgb_lequal<const CLAMP: bool>(
    color_row: &mut [[u8; 4]],
    depth_row: &mut [f32],
    row_pair: &LinearRowPair<'_>,
    mut u_fp: i64,
    du_fp: i64,
    mut l: [f32; 3],
    dl_dx: [f32; 3],
    z_v: [f32; 3],
    depth_offset: f32,
) {
    for (pixel, depth) in color_row.iter_mut().zip(depth_row.iter_mut()) {
        let z = eval_depth(l, z_v, depth_offset);
        if z <= *depth {
            *depth = z;
            let t = row_pair.sample_u_fp_u8::<CLAMP>(u_fp);
            *pixel = [t[0], t[1], t[2], 255];
        }
        u_fp += du_fp;
        l[0] += dl_dx[0];
        l[1] += dl_dx[1];
        l[2] += dl_dx[2];
    }
}

#[inline(never)]
fn affine_row_opaque_rgb_modulate<const CLAMP: bool>(
    color_row: &mut [[u8; 4]],
    row_pair: &LinearRowPair<'_>,
    mut u_fp: i64,
    du_fp: i64,
    c_q15: [u32; 3],
) {
    let len = row_pair.row0.len();
    if len == 0 || row_pair.row1.len() != len || color_row.is_empty() {
        return;
    }
    let flat_white = c_q15 == [32768, 32768, 32768];
    let [cr, cg, cb] = c_q15;

    // For clamped monotonic scanlines on textures with width >= 2, handle any
    // out-of-range left/right border pixels once and run a clamp-free,
    // bounds-check-free interior loop over the middle span.
    if CLAMP && du_fp > 0 && len >= 2 {
        let max_interior_fp = ((len - 1) as i64) << 24;
        let n = color_row.len();
        let mut start = 0usize;
        if u_fp < 0 {
            let left = row_pair.sample_u_fp_q8::<true>(-1 << 24);
            let left_px = if flat_white {
                [
                    ((left[0] + 128) >> 8) as u8,
                    ((left[1] + 128) >> 8) as u8,
                    ((left[2] + 128) >> 8) as u8,
                    255,
                ]
            } else {
                [
                    ((left[0] * cr + (1 << 22)) >> 23) as u8,
                    ((left[1] * cg + (1 << 22)) >> 23) as u8,
                    ((left[2] * cb + (1 << 22)) >> 23) as u8,
                    255,
                ]
            };
            while start < n && u_fp < 0 {
                color_row[start] = left_px;
                u_fp += du_fp;
                start += 1;
            }
        }
        let mut end = n;
        if start < end {
            let mut u_last = u_fp.saturating_add(du_fp.saturating_mul((end - start - 1) as i64));
            if u_last >= max_interior_fp {
                let right = row_pair.sample_u_fp_q8::<true>(max_interior_fp);
                let right_px = if flat_white {
                    [
                        ((right[0] + 128) >> 8) as u8,
                        ((right[1] + 128) >> 8) as u8,
                        ((right[2] + 128) >> 8) as u8,
                        255,
                    ]
                } else {
                    [
                        ((right[0] * cr + (1 << 22)) >> 23) as u8,
                        ((right[1] * cg + (1 << 22)) >> 23) as u8,
                        ((right[2] * cb + (1 << 22)) >> 23) as u8,
                        255,
                    ]
                };
                while end > start && u_last >= max_interior_fp {
                    end -= 1;
                    color_row[end] = right_px;
                    u_last = u_fp.saturating_add(du_fp.saturating_mul((end - start).saturating_sub(1) as i64));
                }
            }
        }
        if start < end {
            let mid = &mut color_row[start..end];
            if flat_white {
                for pixel in mid.iter_mut() {
                    let t = row_pair.sample_u_fp_interior_q8(u_fp);
                    *pixel = [
                        ((t[0] + 128) >> 8) as u8,
                        ((t[1] + 128) >> 8) as u8,
                        ((t[2] + 128) >> 8) as u8,
                        255,
                    ];
                    u_fp += du_fp;
                }
            } else {
                for pixel in mid.iter_mut() {
                    let t = row_pair.sample_u_fp_interior_q8(u_fp);
                    *pixel = [
                        ((t[0] * cr + (1 << 22)) >> 23) as u8,
                        ((t[1] * cg + (1 << 22)) >> 23) as u8,
                        ((t[2] * cb + (1 << 22)) >> 23) as u8,
                        255,
                    ];
                    u_fp += du_fp;
                }
            }
        }
        return;
    }

    if flat_white {
        for pixel in color_row.iter_mut() {
            let t = row_pair.sample_u_fp_u8::<CLAMP>(u_fp);
            *pixel = [t[0], t[1], t[2], 255];
            u_fp += du_fp;
        }
    } else {
        for pixel in color_row.iter_mut() {
            let t = row_pair.sample_u_fp_q8::<CLAMP>(u_fp);
            *pixel = [
                ((t[0] * cr + (1 << 22)) >> 23) as u8,
                ((t[1] * cg + (1 << 22)) >> 23) as u8,
                ((t[2] * cb + (1 << 22)) >> 23) as u8,
                255,
            ];
            u_fp += du_fp;
        }
    }
}

#[inline(never)]
fn affine_row_blend_const_alpha_rgb<const CLAMP: bool>(
    color_row: &mut [[u8; 4]],
    row_pair: &LinearRowPair<'_>,
    mut u_fp: i64,
    du_fp: i64,
    src_q15: [u32; 3],
    src_a_q23: u32,
    da_q15: u32,
) {
    let [sr, sg, sb] = src_q15;
    for pixel in color_row.iter_mut() {
        let t = row_pair.sample_u_fp_q8::<CLAMP>(u_fp);
        let dst = *pixel;
        *pixel = [
            ((t[0] * sr + (u32::from(dst[0]) << 8) * da_q15 + (1 << 22)) >> 23).min(255) as u8,
            ((t[1] * sg + (u32::from(dst[1]) << 8) * da_q15 + (1 << 22)) >> 23).min(255) as u8,
            ((t[2] * sb + (u32::from(dst[2]) << 8) * da_q15 + (1 << 22)) >> 23).min(255) as u8,
            ((src_a_q23 + (u32::from(dst[3]) << 8) * da_q15 + (1 << 22)) >> 23).min(255) as u8,
        ];
        u_fp += du_fp;
    }
}

#[inline(never)]
fn affine_row_blend_alpha_rgba<const CLAMP: bool>(
    color_row: &mut [[u8; 4]],
    row_pair: &LinearRowPair<'_>,
    mut u_fp: i64,
    du_fp: i64,
    c_q15: [u32; 4],
    c_a_q23_div_255: u32,
) {
    let [cr, cg, cb, ca] = c_q15;
    for pixel in color_row.iter_mut() {
        let t = row_pair.sample_u_fp_q8::<CLAMP>(u_fp);
        if t[3] != 0 {
            let sa_q15 = ((t[3] * c_a_q23_div_255 + 32768) >> 16).min(32768);
            if sa_q15 != 0 {
                let da_q15 = 32768 - sa_q15;
                let sr_q8 = (t[0] * cr + 16384) >> 15;
                let sg_q8 = (t[1] * cg + 16384) >> 15;
                let sb_q8 = (t[2] * cb + 16384) >> 15;
                let sa_q8 = (t[3] * ca + 16384) >> 15;
                let dst = *pixel;
                *pixel = [
                    ((sr_q8 * sa_q15 + (u32::from(dst[0]) << 8) * da_q15 + (1 << 22)) >> 23) as u8,
                    ((sg_q8 * sa_q15 + (u32::from(dst[1]) << 8) * da_q15 + (1 << 22)) >> 23) as u8,
                    ((sb_q8 * sa_q15 + (u32::from(dst[2]) << 8) * da_q15 + (1 << 22)) >> 23) as u8,
                    ((sa_q8 * sa_q15 + (u32::from(dst[3]) << 8) * da_q15 + (1 << 22)) >> 23) as u8,
                ];
            }
        }
        u_fp += du_fp;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_triangle_affine_tex1<const CLAMP: bool>(
    state: &ContextState,
    target: &mut RasterTarget,
    edges: &TriangleEdges,
    y0: usize,
    y1: usize,
    dl_dx: [f32; 3],
    a: &WindowVertex,
    b: &WindowVertex,
    c: &WindowVertex,
    z_v: [f32; 3],
    depth_offset: f32,
    unit0: usize,
    active0: &ActiveUnit<'_>,
    sampler: &TexSampler<'_>,
    flat_color: bool,
) {
    const FP_SCALE: f64 = 16_777_216.0;
    let raster = &state.raster;
    let s_v = [a.tex[unit0][0], b.tex[unit0][0], c.tex[unit0][0]];
    let t_v = [a.tex[unit0][1], b.tex[unit0][1], c.tex[unit0][1]];
    let bias = if CLAMP { 0.0 } else { -0.5 };
    let u_v = [
        s_v[0] * sampler.width_f + bias,
        s_v[1] * sampler.width_f + bias,
        s_v[2] * sampler.width_f + bias,
    ];
    let v_v = [
        t_v[0] * sampler.height_f + bias,
        t_v[1] * sampler.height_f + bias,
        t_v[2] * sampler.height_f + bias,
    ];
    let du_dx = interp3(dl_dx, u_v);
    let dv_dx = interp3(dl_dx, v_v);
    let modulate = active0.env.mode == MODULATE;
    let rgb_only = active0.texture.base_format == BaseFormat::Rgb;
    let depth_test = raster.enables.depth_test;
    let depth_mask = raster.depth_mask;
    let depth_func = raster.depth_func;
    let blend = raster.enables.blend;
    let blend_src = raster.blend_src;
    let blend_dst = raster.blend_dst;
    let blend_color = raster.blend_color;
    let c_unit = flat_color && a.color.iter().all(|&v| (0.0..=1.0).contains(&v));
    let flat_white = flat_color && a.color == [1.0, 1.0, 1.0, 1.0];
    let const_v = dv_dx == 0.0;
    let fp_du_ok = du_dx.is_finite()
        && du_dx.abs() < 1.0e8
        && u_v.iter().all(|&u| u.is_finite() && u.abs() < 1.0e8);
    let du_fp = (f64::from(du_dx) * FP_SCALE).round() as i64;

    // Specialized 1A: opaque flat-white (or REPLACE on flat-white) RGB with
    // constant-v scanlines and LEQUAL depth write (fullscreen 2D quads).
    if const_v
        && fp_du_ok
        && !blend
        && rgb_only
        && flat_white
        && depth_test
        && depth_func == LEQUAL
        && depth_mask
    {
        for y in y0..=y1 {
            let Some((row_x0, row_x1, l0)) = edges.trim_row(y) else {
                continue;
            };
            let row_offset = y * target.width;
            let color_row = &mut target.color[row_offset + row_x0..=row_offset + row_x1];
            let depth_row = &mut target.depth[row_offset + row_x0..=row_offset + row_x1];
            let u0 = interp3(l0, u_v) - if CLAMP { 0.5 } else { 0.0 };
            let v = interp3(l0, v_v);
            let row_pair = sampler.row_pair::<CLAMP>(v);
            let u_fp = (f64::from(u0) * FP_SCALE).round() as i64;
            affine_row_opaque_white_rgb_lequal::<CLAMP>(
                color_row,
                depth_row,
                &row_pair,
                u_fp,
                du_fp,
                l0,
                dl_dx,
                z_v,
                depth_offset,
            );
        }
        return;
    }

    // Specialized 1B: no-depth SRC_ALPHA/ONE_MINUS_SRC_ALPHA flat-color
    // modulated constant-v quads (2D UI overlays, menus, fonts).
    if const_v
        && fp_du_ok
        && !depth_test
        && blend
        && blend_src == SRC_ALPHA
        && blend_dst == ONE_MINUS_SRC_ALPHA
        && c_unit
        && modulate
    {
        let c_const = a.color;
        if rgb_only {
            let sa = c_const[3];
            if sa == 0.0 {
                return;
            }
            if sa == 1.0 {
                let c_q15 = [
                    (c_const[0] * 32768.0 + 0.5) as u32,
                    (c_const[1] * 32768.0 + 0.5) as u32,
                    (c_const[2] * 32768.0 + 0.5) as u32,
                ];
                for y in y0..=y1 {
                    let Some((row_x0, row_x1, l0)) = edges.trim_row(y) else {
                        continue;
                    };
                    let row_offset = y * target.width;
                    let color_row = &mut target.color[row_offset + row_x0..=row_offset + row_x1];
                    let u0 = interp3(l0, u_v) - if CLAMP { 0.5 } else { 0.0 };
                    let v = interp3(l0, v_v);
                    let row_pair = sampler.row_pair::<CLAMP>(v);
                    let u_fp = (f64::from(u0) * FP_SCALE).round() as i64;
                    affine_row_opaque_rgb_modulate::<CLAMP>(color_row, &row_pair, u_fp, du_fp, c_q15);
                }
            } else {
                let da_q15 = ((1.0 - sa) * 32768.0 + 0.5) as u32;
                let src_q15 = [
                    (c_const[0] * sa * 32768.0 + 0.5) as u32,
                    (c_const[1] * sa * 32768.0 + 0.5) as u32,
                    (c_const[2] * sa * 32768.0 + 0.5) as u32,
                ];
                let src_a_q23 = (f64::from(sa) * f64::from(sa) * 255.0 * 256.0 * 32768.0 + 0.5) as u32;
                for y in y0..=y1 {
                    let Some((row_x0, row_x1, l0)) = edges.trim_row(y) else {
                        continue;
                    };
                    let row_offset = y * target.width;
                    let color_row = &mut target.color[row_offset + row_x0..=row_offset + row_x1];
                    let u0 = interp3(l0, u_v) - if CLAMP { 0.5 } else { 0.0 };
                    let v = interp3(l0, v_v);
                    let row_pair = sampler.row_pair::<CLAMP>(v);
                    let u_fp = (f64::from(u0) * FP_SCALE).round() as i64;
                    affine_row_blend_const_alpha_rgb::<CLAMP>(
                        color_row, &row_pair, u_fp, du_fp, src_q15, src_a_q23, da_q15,
                    );
                }
            }
            return;
        } else {
            if c_const[3] == 0.0 {
                return;
            }
            let c_q15 = [
                (c_const[0] * 32768.0 + 0.5) as u32,
                (c_const[1] * 32768.0 + 0.5) as u32,
                (c_const[2] * 32768.0 + 0.5) as u32,
                (c_const[3] * 32768.0 + 0.5) as u32,
            ];
            let c_a_q23_div_255 = (f64::from(c_const[3]) * (32768.0 * 256.0 / 255.0) + 0.5) as u32;
            for y in y0..=y1 {
                let Some((row_x0, row_x1, l0)) = edges.trim_row(y) else {
                    continue;
                };
                let row_offset = y * target.width;
                let color_row = &mut target.color[row_offset + row_x0..=row_offset + row_x1];
                let u0 = interp3(l0, u_v) - if CLAMP { 0.5 } else { 0.0 };
                let v = interp3(l0, v_v);
                let row_pair = sampler.row_pair::<CLAMP>(v);
                let u_fp = (f64::from(u0) * FP_SCALE).round() as i64;
                affine_row_blend_alpha_rgba::<CLAMP>(
                    color_row,
                    &row_pair,
                    u_fp,
                    du_fp,
                    c_q15,
                    c_a_q23_div_255,
                );
            }
            return;
        }
    }

    // General affine single-texture path (still trimmed spans + 0..255 sampling).
    const INV_255: f32 = 1.0 / 255.0;
    let col_v: [[f32; 3]; 4] = std::array::from_fn(|k| [a.color[k], b.color[k], c.color[k]]);
    let dc_dx = [
        interp3(dl_dx, col_v[0]),
        interp3(dl_dx, col_v[1]),
        interp3(dl_dx, col_v[2]),
        interp3(dl_dx, col_v[3]),
    ];
    for y in y0..=y1 {
        let Some((row_x0, row_x1, l0)) = edges.trim_row(y) else {
            continue;
        };
        let row_offset = y * target.width;
        let color_row = &mut target.color[row_offset + row_x0..=row_offset + row_x1];
        let depth_row = &mut target.depth[row_offset + row_x0..=row_offset + row_x1];
        let mut u = interp3(l0, u_v);
        let mut v = interp3(l0, v_v);
        let mut l = l0;
        let mut c_cur = if flat_color {
            a.color
        } else {
            [
                interp3(l0, col_v[0]),
                interp3(l0, col_v[1]),
                interp3(l0, col_v[2]),
                interp3(l0, col_v[3]),
            ]
        };
        for (pixel, depth) in color_row.iter_mut().zip(depth_row.iter_mut()) {
            let depth_pass = if depth_test {
                let z = eval_depth(l, z_v, depth_offset);
                if compare(depth_func, z, *depth) {
                    if depth_mask {
                        *depth = z;
                    }
                    true
                } else {
                    false
                }
            } else {
                true
            };
            if depth_pass {
                let t255 = sampler.sample_linear_uv_255::<CLAMP>(u, v);
                let texel = [
                    t255[0] * INV_255,
                    t255[1] * INV_255,
                    t255[2] * INV_255,
                    t255[3] * INV_255,
                ];
                let mut color = if !modulate {
                    if rgb_only {
                        [texel[0], texel[1], texel[2], c_cur[3].clamp(0.0, 1.0)]
                    } else {
                        texel
                    }
                } else if flat_white {
                    if rgb_only {
                        [texel[0], texel[1], texel[2], 1.0]
                    } else {
                        texel
                    }
                } else {
                    let a_out = if rgb_only {
                        c_cur[3]
                    } else {
                        c_cur[3] * texel[3]
                    };
                    [
                        (c_cur[0] * texel[0]).clamp(0.0, 1.0),
                        (c_cur[1] * texel[1]).clamp(0.0, 1.0),
                        (c_cur[2] * texel[2]).clamp(0.0, 1.0),
                        a_out.clamp(0.0, 1.0),
                    ]
                };
                if blend {
                    let destination = *pixel;
                    let dst = [
                        U8_TO_F32[destination[0] as usize],
                        U8_TO_F32[destination[1] as usize],
                        U8_TO_F32[destination[2] as usize],
                        U8_TO_F32[destination[3] as usize],
                    ];
                    match (blend_src, blend_dst) {
                        (SRC_ALPHA, ONE_MINUS_SRC_ALPHA) => {
                            let sa = color[3];
                            let da = 1.0 - sa;
                            for k in 0..4 {
                                color[k] = (color[k] * sa + dst[k] * da).clamp(0.0, 1.0);
                            }
                        }
                        (ONE, ONE) => {
                            for k in 0..4 {
                                color[k] = (color[k] + dst[k]).clamp(0.0, 1.0);
                            }
                        }
                        (DST_COLOR, ZERO) | (ZERO, SRC_COLOR) => {
                            for k in 0..4 {
                                color[k] = (color[k] * dst[k]).clamp(0.0, 1.0);
                            }
                        }
                        (sf_e, df_e) => {
                            let sf = blend_factor(sf_e, color, dst, blend_color);
                            let df = blend_factor(df_e, color, dst, blend_color);
                            for k in 0..4 {
                                color[k] = (color[k] * sf[k] + dst[k] * df[k]).clamp(0.0, 1.0);
                            }
                        }
                    }
                }
                *pixel = [
                    (color[0] * 255.0 + 0.5) as u8,
                    (color[1] * 255.0 + 0.5) as u8,
                    (color[2] * 255.0 + 0.5) as u8,
                    (color[3] * 255.0 + 0.5) as u8,
                ];
            }
            u += du_dx;
            v += dv_dx;
            l[0] += dl_dx[0];
            l[1] += dl_dx[1];
            l[2] += dl_dx[2];
            if !flat_color {
                for k in 0..4 {
                    c_cur[k] += dc_dx[k];
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_triangle_persp_1tex_lequal<
    const CLAMP: bool,
    const WRITE_DEPTH: bool,
    const BLEND_ONE_ONE: bool,
    const RGB_ONLY: bool,
>(
    target: &mut RasterTarget,
    edges: &TriangleEdges,
    y0: usize,
    y1: usize,
    dl_dx: [f32; 3],
    z_v: [f32; 3],
    inv_w_v: [f32; 3],
    s_w: [f32; 3],
    t_w: [f32; 3],
    depth_offset: f32,
    c_const: [f32; 4],
    sampler: &TexSampler<'_>,
) {
    let uw_v = [
        s_w[0] * sampler.width_f,
        s_w[1] * sampler.width_f,
        s_w[2] * sampler.width_f,
    ];
    let vw_v = [
        t_w[0] * sampler.height_f,
        t_w[1] * sampler.height_f,
        t_w[2] * sampler.height_f,
    ];
    let dw_dx = interp3(dl_dx, inv_w_v);
    let duw_dx = interp3(dl_dx, uw_v);
    let dvw_dx = interp3(dl_dx, vw_v);
    let cr = (c_const[0] * 32768.0 + 0.5) as u32;
    let cg = (c_const[1] * 32768.0 + 0.5) as u32;
    let cb = (c_const[2] * 32768.0 + 0.5) as u32;
    let ca = (c_const[3] * 32768.0 + 0.5) as u32;
    let a_const_q8 = (c_const[3] * 255.0 * 256.0 + 0.5) as u32;
    for y in y0..=y1 {
        let Some((row_x0, row_x1, l0)) = edges.trim_row(y) else {
            continue;
        };
        let row_offset = y * target.width;
        let color_row = &mut target.color[row_offset + row_x0..=row_offset + row_x1];
        let depth_row = &mut target.depth[row_offset + row_x0..=row_offset + row_x1];
        let mut l = l0;
        let mut w = interp3(l0, inv_w_v);
        let mut uw = interp3(l0, uw_v);
        let mut vw = interp3(l0, vw_v);
        for (pixel, depth) in color_row.iter_mut().zip(depth_row.iter_mut()) {
            let z = eval_depth(l, z_v, depth_offset);
            if z <= *depth {
                if WRITE_DEPTH {
                    *depth = z;
                }
                let rcp_w = 1.0 / w;
                let u_in = if CLAMP {
                    uw * rcp_w
                } else {
                    uw * rcp_w - 0.5
                };
                let v_in = if CLAMP {
                    vw * rcp_w
                } else {
                    vw * rcp_w - 0.5
                };
                let t = sampler.sample_linear_uv_q8::<CLAMP>(u_in, v_in);
                let r_q8 = (t[0] * cr + 16384) >> 15;
                let g_q8 = (t[1] * cg + 16384) >> 15;
                let b_q8 = (t[2] * cb + 16384) >> 15;
                let a_q8 = if RGB_ONLY {
                    a_const_q8
                } else {
                    (t[3] * ca + 16384) >> 15
                };
                if BLEND_ONE_ONE {
                    let dst = *pixel;
                    *pixel = [
                        ((r_q8 + (u32::from(dst[0]) << 8) + 128) >> 8).min(255) as u8,
                        ((g_q8 + (u32::from(dst[1]) << 8) + 128) >> 8).min(255) as u8,
                        ((b_q8 + (u32::from(dst[2]) << 8) + 128) >> 8).min(255) as u8,
                        ((a_q8 + (u32::from(dst[3]) << 8) + 128) >> 8).min(255) as u8,
                    ];
                } else {
                    *pixel = [
                        ((r_q8 + 128) >> 8) as u8,
                        ((g_q8 + 128) >> 8) as u8,
                        ((b_q8 + 128) >> 8) as u8,
                        ((a_q8 + 128) >> 8) as u8,
                    ];
                }
            }
            l[0] += dl_dx[0];
            l[1] += dl_dx[1];
            l[2] += dl_dx[2];
            w += dw_dx;
            uw += duw_dx;
            vw += dvw_dx;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_triangle_persp_2tex_add_lequal<const WRITE_DEPTH: bool>(
    target: &mut RasterTarget,
    edges: &TriangleEdges,
    y0: usize,
    y1: usize,
    dl_dx: [f32; 3],
    z_v: [f32; 3],
    inv_w_v: [f32; 3],
    s0_w: [f32; 3],
    t0_w: [f32; 3],
    s1_w: [f32; 3],
    t1_w: [f32; 3],
    depth_offset: f32,
    c_const: [f32; 4],
    sampler0: &TexSampler<'_>,
    sampler1: &TexSampler<'_>,
    u0_rgb_only: bool,
    u1_rgb_only: bool,
) {
    let uw0_v = [
        s0_w[0] * sampler0.width_f,
        s0_w[1] * sampler0.width_f,
        s0_w[2] * sampler0.width_f,
    ];
    let vw0_v = [
        t0_w[0] * sampler0.height_f,
        t0_w[1] * sampler0.height_f,
        t0_w[2] * sampler0.height_f,
    ];
    let uw1_v = [
        s1_w[0] * sampler1.width_f,
        s1_w[1] * sampler1.width_f,
        s1_w[2] * sampler1.width_f,
    ];
    let vw1_v = [
        t1_w[0] * sampler1.height_f,
        t1_w[1] * sampler1.height_f,
        t1_w[2] * sampler1.height_f,
    ];
    let dw_dx = interp3(dl_dx, inv_w_v);
    let duw0_dx = interp3(dl_dx, uw0_v);
    let dvw0_dx = interp3(dl_dx, vw0_v);
    let duw1_dx = interp3(dl_dx, uw1_v);
    let dvw1_dx = interp3(dl_dx, vw1_v);
    let cr = (c_const[0] * 32768.0 + 0.5) as u32;
    let cg = (c_const[1] * 32768.0 + 0.5) as u32;
    let cb = (c_const[2] * 32768.0 + 0.5) as u32;
    let ca = (c_const[3] * 32768.0 + 0.5) as u32;
    let a_const_q8 = (c_const[3] * 255.0 * 256.0 + 0.5) as u32;
    for y in y0..=y1 {
        let Some((row_x0, row_x1, l0)) = edges.trim_row(y) else {
            continue;
        };
        let row_offset = y * target.width;
        let color_row = &mut target.color[row_offset + row_x0..=row_offset + row_x1];
        let depth_row = &mut target.depth[row_offset + row_x0..=row_offset + row_x1];
        let mut l = l0;
        let mut w = interp3(l0, inv_w_v);
        let mut uw0 = interp3(l0, uw0_v);
        let mut vw0 = interp3(l0, vw0_v);
        let mut uw1 = interp3(l0, uw1_v);
        let mut vw1 = interp3(l0, vw1_v);
        for (pixel, depth) in color_row.iter_mut().zip(depth_row.iter_mut()) {
            let z = eval_depth(l, z_v, depth_offset);
            if z <= *depth {
                if WRITE_DEPTH {
                    *depth = z;
                }
                let rcp_w = 1.0 / w;
                let t0 = sampler0.sample_linear_uv_q8::<false>(uw0 * rcp_w - 0.5, vw0 * rcp_w - 0.5);
                let t1 = sampler1.sample_linear_uv_q8::<false>(uw1 * rcp_w - 0.5, vw1 * rcp_w - 0.5);
                let r_q8 = ((t0[0] * cr + 16384) >> 15) + t1[0];
                let g_q8 = ((t0[1] * cg + 16384) >> 15) + t1[1];
                let b_q8 = ((t0[2] * cb + 16384) >> 15) + t1[2];
                let a0_q8 = if u0_rgb_only {
                    a_const_q8
                } else {
                    (t0[3] * ca + 16384) >> 15
                };
                let a_q8 = if u1_rgb_only {
                    a0_q8
                } else {
                    ((u64::from(a0_q8) * u64::from(t1[3]) * 257 + (1 << 23)) >> 24) as u32
                };
                let dst = *pixel;
                *pixel = [
                    ((r_q8 + (u32::from(dst[0]) << 8) + 128) >> 8).min(255) as u8,
                    ((g_q8 + (u32::from(dst[1]) << 8) + 128) >> 8).min(255) as u8,
                    ((b_q8 + (u32::from(dst[2]) << 8) + 128) >> 8).min(255) as u8,
                    ((a_q8 + (u32::from(dst[3]) << 8) + 128) >> 8).min(255) as u8,
                ];
            }
            l[0] += dl_dx[0];
            l[1] += dl_dx[1];
            l[2] += dl_dx[2];
            w += dw_dx;
            uw0 += duw0_dx;
            vw0 += dvw0_dx;
            uw1 += duw1_dx;
            vw1 += dvw1_dx;
        }
    }
}

pub fn draw_triangle(
    state: &ContextState,
    target: &mut RasterTarget,
    v0: &WindowVertex,
    v1: &WindowVertex,
    v2: &WindowVertex,
    depth_offset: f32,
) {
    // Orient counter-clockwise so inside points have positive edge values.
    let area = edge(v0.x, v0.y, v1.x, v1.y, v2.x, v2.y);
    if area == 0.0 || !area.is_finite() {
        return;
    }
    let (a, b, c) = if area > 0.0 {
        (v0, v1, v2)
    } else {
        (v0, v2, v1)
    };
    let area = area.abs();
    let Some((x0, y0, x1, y1)) = bounds(
        state,
        target,
        a.x.min(b.x).min(c.x),
        a.x.max(b.x).max(c.x),
        a.y.min(b.y).min(c.y),
        a.y.max(b.y).max(c.y),
    ) else {
        return;
    };
    let mut units = active_units(state);
    let own0 = owns_edge(b.x, b.y, c.x, c.y);
    let own1 = owns_edge(c.x, c.y, a.x, a.y);
    let own2 = owns_edge(a.x, a.y, b.x, b.y);
    let early_depth = state.raster.enables.depth_test && !state.raster.enables.stencil_test;
    let inv_area = 1.0 / area;

    // Edge coefficients for `edge(p0, p1, px, py) = dx * (py - p0.y) - dy * (px - p0.x)`.
    let (dx0, dy0) = (c.x - b.x, c.y - b.y);
    let (dx1, dy1) = (a.x - c.x, a.y - c.y);
    let (dx2, dy2) = (b.x - a.x, b.y - a.y);
    let (a0, a1, a2) = (-dy0, -dy1, -dy2);
    let dl_dx = [a0 * inv_area, a1 * inv_area, a2 * inv_area];
    let dl_dy = [dx0 * inv_area, dx1 * inv_area, dx2 * inv_area];
    let edges = TriangleEdges {
        dx: [dx0, dx1, dx2],
        dy: [dy0, dy1, dy2],
        vx: [b.x, c.x, a.x],
        vy: [b.y, c.y, a.y],
        a_step: [a0, a1, a2],
        own: [own0, own1, own2],
        inv_area,
        x0,
        x1,
    };

    let affine = a.inv_w == b.inv_w && b.inv_w == c.inv_w && a.inv_w != 0.0;
    let flat_color = a.color == b.color && b.color == c.color;
    let weight = [a.inv_w, b.inv_w, c.inv_w];

    // Precompute perspective-weighted vertex attributes once per triangle.
    let col_w: [[f32; 3]; 4] = std::array::from_fn(|k| {
        [
            a.color[k] * weight[0],
            b.color[k] * weight[1],
            c.color[k] * weight[2],
        ]
    });
    let needs_specular = state.raster.separate_specular && state.raster.enables.lighting;
    let spec_w: [[f32; 3]; 3] = if needs_specular {
        std::array::from_fn(|k| {
            [
                a.specular[k] * weight[0],
                b.specular[k] * weight[1],
                c.specular[k] * weight[2],
            ]
        })
    } else {
        [[0.0; 3]; 3]
    };
    let needs_fog = state.raster.enables.fog;
    let fog_w = if needs_fog {
        [a.fog * weight[0], b.fog * weight[1], c.fog * weight[2]]
    } else {
        [0.0; 3]
    };

    #[derive(Clone, Copy)]
    struct TexUnitPrep {
        unit: usize,
        s_w: [f32; 3],
        t_w: [f32; 3],
        q_w: [f32; 3],
        has_q: bool,
        needs_per_pixel_lod: bool,
        width: f32,
        height: f32,
        dsw_dx: f32,
        dsw_dy: f32,
        dtw_dx: f32,
        dtw_dy: f32,
        dqw_dx: f32,
        dqw_dy: f32,
    }
    let mut tex_prep = [TexUnitPrep {
        unit: 0,
        s_w: [0.0; 3],
        t_w: [0.0; 3],
        q_w: [0.0; 3],
        has_q: false,
        needs_per_pixel_lod: false,
        width: 0.0,
        height: 0.0,
        dsw_dx: 0.0,
        dsw_dy: 0.0,
        dtw_dx: 0.0,
        dtw_dy: 0.0,
        dqw_dx: 0.0,
        dqw_dy: 0.0,
    }; TEXTURE_UNITS];
    let mut tex_count = 0usize;
    let mut any_per_pixel_lod = false;
    for entry in &mut units.entries[..units.len] {
        let Some((unit, active)) = entry.as_mut() else {
            continue;
        };
        let unit = *unit;
        let s_w = [
            a.tex[unit][0] * weight[0],
            b.tex[unit][0] * weight[1],
            c.tex[unit][0] * weight[2],
        ];
        let t_w = [
            a.tex[unit][1] * weight[0],
            b.tex[unit][1] * weight[1],
            c.tex[unit][1] * weight[2],
        ];
        let has_q = a.tex[unit][3] != 1.0 || b.tex[unit][3] != 1.0 || c.tex[unit][3] != 1.0;
        let q_w = if has_q {
            [
                a.tex[unit][3] * weight[0],
                b.tex[unit][3] * weight[1],
                c.tex[unit][3] * weight[2],
            ]
        } else {
            [0.0; 3]
        };
        let mut needs_per_pixel_lod = false;
        let (dsw_dx, dsw_dy, dtw_dx, dtw_dy, dqw_dx, dqw_dy) = if active.needs_lod {
            let dsw_dx = dl_dx[0] * s_w[0] + dl_dx[1] * s_w[1] + dl_dx[2] * s_w[2];
            let dsw_dy = dl_dy[0] * s_w[0] + dl_dy[1] * s_w[1] + dl_dy[2] * s_w[2];
            let dtw_dx = dl_dx[0] * t_w[0] + dl_dx[1] * t_w[1] + dl_dx[2] * t_w[2];
            let dtw_dy = dl_dy[0] * t_w[0] + dl_dy[1] * t_w[1] + dl_dy[2] * t_w[2];
            if affine && !has_q {
                // Constant w and q=1: texture coordinate Jacobian is constant
                // across the entire triangle, so resolve lambda and mip levels once.
                let inv_const_w = 1.0 / a.inv_w;
                let dudx = dsw_dx * inv_const_w * active.width;
                let dvdx = dtw_dx * inv_const_w * active.height;
                let dudy = dsw_dy * inv_const_w * active.width;
                let dvdy = dtw_dy * inv_const_w * active.height;
                let rho_sq = (dudx * dudx + dvdx * dvdx).max(dudy * dudy + dvdy * dvdy);
                let const_lambda = if rho_sq > 0.0 {
                    0.5 * rho_sq.log2()
                } else {
                    0.0
                };
                active.fixed_mip = Some(active.texture.resolve_mip(
                    const_lambda,
                    active.min_filter,
                    active.last_level,
                ));
                (0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
            } else {
                needs_per_pixel_lod = true;
                any_per_pixel_lod = true;
                (
                    dsw_dx,
                    dsw_dy,
                    dtw_dx,
                    dtw_dy,
                    if has_q {
                        dl_dx[0] * q_w[0] + dl_dx[1] * q_w[1] + dl_dx[2] * q_w[2]
                    } else {
                        0.0
                    },
                    if has_q {
                        dl_dy[0] * q_w[0] + dl_dy[1] * q_w[1] + dl_dy[2] * q_w[2]
                    } else {
                        0.0
                    },
                )
            }
        } else {
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        };
        tex_prep[tex_count] = TexUnitPrep {
            unit,
            s_w,
            t_w,
            q_w,
            has_q,
            needs_per_pixel_lod,
            width: active.width,
            height: active.height,
            dsw_dx,
            dsw_dy,
            dtw_dx,
            dtw_dy,
            dqw_dx,
            dqw_dy,
        };
        tex_count += 1;
    }
    let dw_dx = if any_per_pixel_lod && !affine {
        dl_dx[0] * a.inv_w + dl_dx[1] * b.inv_w + dl_dx[2] * c.inv_w
    } else {
        0.0
    };
    let dw_dy = if any_per_pixel_lod && !affine {
        dl_dy[0] * a.inv_w + dl_dy[1] * b.inv_w + dl_dy[2] * c.inv_w
    } else {
        0.0
    };

    let z_v = [a.z, b.z, c.z];
    let inv_w_v = [a.inv_w, b.inv_w, c.inv_w];

    // Fast paths for triangles with no stencil, fog, separate specular, or
    // alpha test and an unmasked RGBA write mask.
    let simple_fragment_pipeline = !state.raster.enables.stencil_test
        && !needs_fog
        && !needs_specular
        && !state.raster.enables.alpha_test
        && state.raster.color_mask == [true; 4];

    if simple_fragment_pipeline && affine && tex_count == 1 && !tex_prep[0].has_q {
        if let Some((_, active0)) = units.entries[0] {
            if let Some(ResolvedMip::Single(sampler)) = active0.fixed_mip {
                if matches!(active0.env.mode, MODULATE | REPLACE)
                    && matches!(active0.texture.base_format, BaseFormat::Rgba | BaseFormat::Rgb)
                {
                    if sampler.is_pow2_repeat_linear() {
                        draw_triangle_affine_tex1::<false>(
                            state,
                            target,
                            &edges,
                            y0,
                            y1,
                            dl_dx,
                            a,
                            b,
                            c,
                            z_v,
                            depth_offset,
                            tex_prep[0].unit,
                            &active0,
                            &sampler,
                            flat_color,
                        );
                        return;
                    }
                    if sampler.is_clamp_linear() {
                        draw_triangle_affine_tex1::<true>(
                            state,
                            target,
                            &edges,
                            y0,
                            y1,
                            dl_dx,
                            a,
                            b,
                            c,
                            z_v,
                            depth_offset,
                            tex_prep[0].unit,
                            &active0,
                            &sampler,
                            flat_color,
                        );
                        return;
                    }
                }
            }
        }
    }

    // Fast path for perspective 1-texture and 2-texture triangles with fixed
    // mipmaps (no per-pixel LOD), flat unit-range color, LEQUAL depth test,
    // and either opaque or additive (ONE, ONE) blending.
    if simple_fragment_pipeline
        && !affine
        && !any_per_pixel_lod
        && flat_color
        && a.color.iter().all(|&v| (0.0..=1.0).contains(&v))
        && state.raster.enables.depth_test
        && state.raster.depth_func == LEQUAL
    {
        let raster = &state.raster;
        let is_opaque = !raster.enables.blend;
        let is_add_blend =
            raster.enables.blend && raster.blend_src == ONE && raster.blend_dst == ONE;
        if tex_count == 1 && !tex_prep[0].has_q && (is_opaque || is_add_blend) {
            if let Some((_, active0)) = units.entries[0] {
                if let Some(ResolvedMip::Single(sampler0)) = active0.fixed_mip {
                    if active0.env.mode == MODULATE
                        && matches!(active0.texture.base_format, BaseFormat::Rgba | BaseFormat::Rgb)
                    {
                        let rgb0 = active0.texture.base_format == BaseFormat::Rgb;
                        if sampler0.is_pow2_repeat_linear() {
                            match (raster.depth_mask, is_add_blend, rgb0) {
                                (false, true, false) => draw_triangle_persp_1tex_lequal::<false, false, true, false>(
                                    target, &edges, y0, y1, dl_dx, z_v, inv_w_v, tex_prep[0].s_w, tex_prep[0].t_w, depth_offset, a.color, &sampler0,
                                ),
                                (false, true, true) => draw_triangle_persp_1tex_lequal::<false, false, true, true>(
                                    target, &edges, y0, y1, dl_dx, z_v, inv_w_v, tex_prep[0].s_w, tex_prep[0].t_w, depth_offset, a.color, &sampler0,
                                ),
                                (true, false, true) => draw_triangle_persp_1tex_lequal::<false, true, false, true>(
                                    target, &edges, y0, y1, dl_dx, z_v, inv_w_v, tex_prep[0].s_w, tex_prep[0].t_w, depth_offset, a.color, &sampler0,
                                ),
                                (true, false, false) => draw_triangle_persp_1tex_lequal::<false, true, false, false>(
                                    target, &edges, y0, y1, dl_dx, z_v, inv_w_v, tex_prep[0].s_w, tex_prep[0].t_w, depth_offset, a.color, &sampler0,
                                ),
                                (true, true, false) => draw_triangle_persp_1tex_lequal::<false, true, true, false>(
                                    target, &edges, y0, y1, dl_dx, z_v, inv_w_v, tex_prep[0].s_w, tex_prep[0].t_w, depth_offset, a.color, &sampler0,
                                ),
                                (true, true, true) => draw_triangle_persp_1tex_lequal::<false, true, true, true>(
                                    target, &edges, y0, y1, dl_dx, z_v, inv_w_v, tex_prep[0].s_w, tex_prep[0].t_w, depth_offset, a.color, &sampler0,
                                ),
                                (false, false, false) => draw_triangle_persp_1tex_lequal::<false, false, false, false>(
                                    target, &edges, y0, y1, dl_dx, z_v, inv_w_v, tex_prep[0].s_w, tex_prep[0].t_w, depth_offset, a.color, &sampler0,
                                ),
                                (false, false, true) => draw_triangle_persp_1tex_lequal::<false, false, false, true>(
                                    target, &edges, y0, y1, dl_dx, z_v, inv_w_v, tex_prep[0].s_w, tex_prep[0].t_w, depth_offset, a.color, &sampler0,
                                ),
                            }
                            return;
                        }
                    }
                }
            }
        } else if tex_count == 2 && !tex_prep[0].has_q && !tex_prep[1].has_q && is_add_blend {
            if let (Some((_, active0)), Some((_, active1))) = (units.entries[0], units.entries[1]) {
                if let (
                    Some(ResolvedMip::Single(sampler0)),
                    Some(ResolvedMip::Single(sampler1)),
                ) = (active0.fixed_mip, active1.fixed_mip)
                {
                    if sampler0.is_pow2_repeat_linear()
                        && sampler1.is_pow2_repeat_linear()
                        && active0.env.mode == MODULATE
                        && active1.env.mode == ADD
                        && matches!(active0.texture.base_format, BaseFormat::Rgba | BaseFormat::Rgb)
                        && matches!(active1.texture.base_format, BaseFormat::Rgba | BaseFormat::Rgb)
                    {
                        let u0_rgb = active0.texture.base_format == BaseFormat::Rgb;
                        let u1_rgb = active1.texture.base_format == BaseFormat::Rgb;
                        if raster.depth_mask {
                            draw_triangle_persp_2tex_add_lequal::<true>(
                                target,
                                &edges,
                                y0,
                                y1,
                                dl_dx,
                                z_v,
                                inv_w_v,
                                tex_prep[0].s_w,
                                tex_prep[0].t_w,
                                tex_prep[1].s_w,
                                tex_prep[1].t_w,
                                depth_offset,
                                a.color,
                                &sampler0,
                                &sampler1,
                                u0_rgb,
                                u1_rgb,
                            );
                        } else {
                            draw_triangle_persp_2tex_add_lequal::<false>(
                                target,
                                &edges,
                                y0,
                                y1,
                                dl_dx,
                                z_v,
                                inv_w_v,
                                tex_prep[0].s_w,
                                tex_prep[0].t_w,
                                tex_prep[1].s_w,
                                tex_prep[1].t_w,
                                depth_offset,
                                a.color,
                                &sampler0,
                                &sampler1,
                                u0_rgb,
                                u1_rgb,
                            );
                        }
                        return;
                    }
                }
            }
        }
    }

    for y in y0..=y1 {
        let Some((row_x0, row_x1, mut l)) = edges.trim_row(y) else {
            continue;
        };
        let row_offset = y * target.width;
        for x in row_x0..=row_x1 {
            let z = eval_depth(l, z_v, depth_offset);
            // Early depth rejection: without stencil, a fragment that fails
            // the depth test is discarded with no side effects, so skip its
            // colour, texture, and fog work.
            if early_depth && !compare(state.raster.depth_func, z, target.depth[row_offset + x]) {
                l[0] += dl_dx[0];
                l[1] += dl_dx[1];
                l[2] += dl_dx[2];
                continue;
            }
            let w = interp3(l, inv_w_v);
            let rcp_w = 1.0 / w;
            let color = [
                interp3(l, col_w[0]) * rcp_w,
                interp3(l, col_w[1]) * rcp_w,
                interp3(l, col_w[2]) * rcp_w,
                interp3(l, col_w[3]) * rcp_w,
            ];
            let specular = if needs_specular {
                [
                    interp3(l, spec_w[0]) * rcp_w,
                    interp3(l, spec_w[1]) * rcp_w,
                    interp3(l, spec_w[2]) * rcp_w,
                ]
            } else {
                [0.0; 3]
            };
            let mut texcoords = [[0.0; 2]; TEXTURE_UNITS];
            let mut lambda = [0.0; TEXTURE_UNITS];
            let (rcp_w_dx, rcp_w_dy) = if any_per_pixel_lod {
                (1.0 / (w + dw_dx), 1.0 / (w + dw_dy))
            } else {
                (0.0, 0.0)
            };
            for tp in &tex_prep[..tex_count] {
                let sw = interp3(l, tp.s_w);
                let tw = interp3(l, tp.t_w);
                let st = if tp.has_q {
                    let q = interp3(l, tp.q_w) * rcp_w;
                    let s = sw * rcp_w;
                    let t = tw * rcp_w;
                    if q != 0.0 && q != 1.0 {
                        [s / q, t / q]
                    } else {
                        [s, t]
                    }
                } else {
                    [sw * rcp_w, tw * rcp_w]
                };
                texcoords[tp.unit] = st;
                if !tp.needs_per_pixel_lod {
                    continue;
                }
                let (dx_st, dy_st) = if tp.has_q {
                    let q_dx = (interp3(l, tp.q_w) + tp.dqw_dx) * rcp_w_dx;
                    let s_dx = (sw + tp.dsw_dx) * rcp_w_dx;
                    let t_dx = (tw + tp.dtw_dx) * rcp_w_dx;
                    let dx_st = if q_dx != 0.0 && q_dx != 1.0 {
                        [s_dx / q_dx, t_dx / q_dx]
                    } else {
                        [s_dx, t_dx]
                    };
                    let q_dy = (interp3(l, tp.q_w) + tp.dqw_dy) * rcp_w_dy;
                    let s_dy = (sw + tp.dsw_dy) * rcp_w_dy;
                    let t_dy = (tw + tp.dtw_dy) * rcp_w_dy;
                    let dy_st = if q_dy != 0.0 && q_dy != 1.0 {
                        [s_dy / q_dy, t_dy / q_dy]
                    } else {
                        [s_dy, t_dy]
                    };
                    (dx_st, dy_st)
                } else {
                    (
                        [(sw + tp.dsw_dx) * rcp_w_dx, (tw + tp.dtw_dx) * rcp_w_dx],
                        [(sw + tp.dsw_dy) * rcp_w_dy, (tw + tp.dtw_dy) * rcp_w_dy],
                    )
                };
                let dudx = (dx_st[0] - st[0]) * tp.width;
                let dvdx = (dx_st[1] - st[1]) * tp.height;
                let dudy = (dy_st[0] - st[0]) * tp.width;
                let dvdy = (dy_st[1] - st[1]) * tp.height;
                let rho_sq = (dudx * dudx + dvdx * dvdx).max(dudy * dudy + dvdy * dvdy);
                lambda[tp.unit] = if rho_sq > 0.0 {
                    0.5 * rho_sq.log2()
                } else {
                    0.0
                };
            }
            let fog = if needs_fog {
                interp3(l, fog_w) * rcp_w
            } else {
                0.0
            };
            let fragment = Fragment {
                x,
                y,
                z,
                color,
                specular,
                texcoords,
                lambda,
                fog,
            };
            if early_depth {
                process_fragment_inner::<false, true>(state, target, &units, fragment);
            } else {
                process_fragment_inner::<false, false>(state, target, &units, fragment);
            }
            l[0] += dl_dx[0];
            l[1] += dl_dx[1];
            l[2] += dl_dx[2];
        }
    }
}

/// Draw a line segment; returns the updated stipple counter.
pub fn draw_line(
    state: &ContextState,
    target: &mut RasterTarget,
    a: &WindowVertex,
    b: &WindowVertex,
    offset: bool,
    mut stipple_counter: u32,
) -> u32 {
    let units = active_units(state);
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as u32;
    let width = state.raster.line_width.round().max(1.0) as i32;
    let x_major = dx.abs() >= dy.abs();
    let depth_offset = if offset {
        state.raster.polygon_offset[1] / 16_777_216.0
    } else {
        0.0
    };
    let (factor, pattern) = state.raster.line_stipple;
    for step in 0..steps {
        let t = (step as f32 + 0.5) / steps as f32;
        if state.raster.enables.line_stipple {
            let bit = (stipple_counter / factor.max(1) as u32) % 16;
            stipple_counter = stipple_counter.wrapping_add(1);
            if pattern & (1 << bit) == 0 {
                continue;
            }
        }
        let inv_w = a.inv_w + (b.inv_w - a.inv_w) * t;
        let perspective =
            |fa: f32, fb: f32| ((fa * a.inv_w) + (fb * b.inv_w - fa * a.inv_w) * t) / inv_w;
        let color = std::array::from_fn(|k| perspective(a.color[k], b.color[k]));
        let specular = std::array::from_fn(|k| perspective(a.specular[k], b.specular[k]));
        let mut texcoords = [[0.0; 2]; TEXTURE_UNITS];
        for (unit, _) in units.iter() {
            texcoords[unit] = [
                perspective(a.tex[unit][0], b.tex[unit][0]),
                perspective(a.tex[unit][1], b.tex[unit][1]),
            ];
        }
        let x = a.x + dx * t;
        let y = a.y + dy * t;
        let z = (a.z + (b.z - a.z) * t + depth_offset).clamp(0.0, 1.0);
        let fog = perspective(a.fog, b.fog);
        for k in -(width - 1) / 2..=width / 2 {
            let (px, py) = if x_major {
                (x, y + k as f32)
            } else {
                (x + k as f32, y)
            };
            if px < 0.0 || py < 0.0 {
                continue;
            }
            process_fragment(
                state,
                target,
                &units,
                Fragment {
                    x: px as usize,
                    y: py as usize,
                    z,
                    color,
                    specular,
                    texcoords,
                    lambda: [0.0; TEXTURE_UNITS],
                    fog,
                },
            );
        }
    }
    stipple_counter
}

pub fn draw_point(state: &ContextState, target: &mut RasterTarget, v: &WindowVertex, offset: bool) {
    let units = active_units(state);
    let size = v.point_size.round().max(1.0) as i32;
    let depth_offset = if offset {
        state.raster.polygon_offset[1] / 16_777_216.0
    } else {
        0.0
    };
    let x0 = (v.x - size as f32 / 2.0 + 0.5).floor() as i32;
    let y0 = (v.y - size as f32 / 2.0 + 0.5).floor() as i32;
    let mut texcoords = [[0.0; 2]; TEXTURE_UNITS];
    for (unit, _) in units.iter() {
        texcoords[unit] = [v.tex[unit][0], v.tex[unit][1]];
    }
    for y in y0..y0 + size {
        for x in x0..x0 + size {
            if x < 0 || y < 0 {
                continue;
            }
            process_fragment(
                state,
                target,
                &units,
                Fragment {
                    x: x as usize,
                    y: y as usize,
                    z: (v.z + depth_offset).clamp(0.0, 1.0),
                    color: v.color,
                    specular: v.specular,
                    texcoords,
                    lambda: [0.0; TEXTURE_UNITS],
                    fog: v.fog,
                },
            );
        }
    }
}

/// Bitmap fragments use the latched raster attributes and ordinary fragment tests.
pub(super) fn draw_bitmap(
    state: &ContextState,
    target: &mut RasterTarget,
    bitmap: &super::bitmap::Bitmap,
) {
    let position = &state.raster.position;
    let x0 = (position.window[0] - bitmap.origin[0]).floor() as i64;
    let y0 = (position.window[1] - bitmap.origin[1]).floor() as i64;
    let units = active_units(state);
    for row in 0..bitmap.height {
        let y = y0.saturating_add(row as i64);
        if y < 0 || y >= target.height as i64 {
            continue;
        }
        for col in 0..bitmap.width {
            let x = x0.saturating_add(col as i64);
            if x < 0 || x >= target.width as i64 || bitmap.pixels[row * bitmap.width + col] == 0 {
                continue;
            }
            process_fragment(
                state,
                target,
                &units,
                Fragment {
                    x: x as usize,
                    y: y as usize,
                    z: position.window[2],
                    color: position.color,
                    specular: [0.0; 3],
                    texcoords: position.tex.map(|t| [t[0] / t[3], t[1] / t[3]]),
                    lambda: [0.0; TEXTURE_UNITS],
                    fog: position.distance,
                },
            );
        }
    }
}
