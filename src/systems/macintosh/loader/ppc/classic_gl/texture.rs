//! Texture objects, guest pixel unpacking and texel sampling.
//! OpenGL 1.2.1 specification, sections 3.6 (pixel rectangles) and 3.8
//! (texturing).

use super::consts::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

static NEXT_TEXTURE_ID: AtomicU64 = AtomicU64::new(1);

pub const MAX_TEXTURE_DIMENSION: u32 = 2048;
pub const MAX_LEVELS: usize = 12;

pub(super) const U8_TO_F32: [f32; 256] = {
    let mut lut = [0.0; 256];
    let mut i = 0;
    while i < 256 {
        lut[i] = i as f32 / 255.0;
        i += 1;
    }
    lut
};

/// Base internal format, which selects the texture environment equations
/// (OpenGL 1.2.1, table 3.15 and table 3.22).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseFormat {
    Alpha,
    Luminance,
    LuminanceAlpha,
    Intensity,
    Rgb,
    Rgba,
}

impl BaseFormat {
    pub fn from_internal(internal: u32) -> Option<Self> {
        Some(match internal {
            1 | LUMINANCE | LUMINANCE4 | LUMINANCE8 | 0x8041 | 0x8042 => Self::Luminance,
            2 | LUMINANCE_ALPHA | LUMINANCE4_ALPHA4 | 0x8044 | LUMINANCE8_ALPHA8 | 0x8046
            | 0x8047 | 0x8048 => Self::LuminanceAlpha,
            ALPHA | ALPHA4 | ALPHA8 | 0x803D | 0x803E => Self::Alpha,
            INTENSITY | INTENSITY4 | INTENSITY8 | 0x804C | 0x804D => Self::Intensity,
            3 | RGB | BGR | R3_G3_B2 | RGB4 | RGB5 | RGB8 | 0x8052 | 0x8053 | 0x8054 => Self::Rgb,
            4 | RGBA | BGRA | RGBA2 | RGBA4 | RGB5_A1 | RGBA8 | 0x8059 | 0x805A | 0x805B => {
                Self::Rgba
            }
            _ => return None,
        })
    }

    pub fn gl_enum(self) -> u32 {
        match self {
            Self::Alpha => ALPHA,
            Self::Luminance => LUMINANCE,
            Self::LuminanceAlpha => LUMINANCE_ALPHA,
            Self::Intensity => INTENSITY,
            Self::Rgb => RGB,
            Self::Rgba => RGBA,
        }
    }

    /// Convert unpacked RGBA (after pixel transfer) to the stored texel.
    fn store(self, rgba: [f32; 4]) -> [f32; 4] {
        match self {
            Self::Alpha => [0.0, 0.0, 0.0, rgba[3]],
            Self::Luminance => [rgba[0], rgba[0], rgba[0], 1.0],
            Self::LuminanceAlpha => [rgba[0], rgba[0], rgba[0], rgba[3]],
            Self::Intensity => [rgba[0], rgba[0], rgba[0], rgba[0]],
            Self::Rgb => [rgba[0], rgba[1], rgba[2], 1.0],
            Self::Rgba => rgba,
        }
    }

    #[inline(always)]
    fn store_u8(self, rgba: [u8; 4]) -> [u8; 4] {
        match self {
            Self::Alpha => [0, 0, 0, rgba[3]],
            Self::Luminance => [rgba[0], rgba[0], rgba[0], 255],
            Self::LuminanceAlpha => [rgba[0], rgba[0], rgba[0], rgba[3]],
            Self::Intensity => [rgba[0], rgba[0], rgba[0], rgba[0]],
            Self::Rgb => [rgba[0], rgba[1], rgba[2], 255],
            Self::Rgba => rgba,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TexImage {
    pub width: u32,
    pub height: u32,
    pub texels: Vec<[u8; 4]>,
}

#[derive(Debug, Clone)]
pub struct Texture {
    /// Monotonic identity for host GPU texture caches across name reuse.
    pub id: u64,
    /// Monotonic revision bumped whenever texel data changes.
    pub image_revision: u64,
    pub levels: Vec<Option<Arc<TexImage>>>,
    pub base_format: BaseFormat,
    pub internal_format: u32,
    pub min_filter: u32,
    pub mag_filter: u32,
    pub wrap_s: u32,
    pub wrap_t: u32,
    pub border_color: [f32; 4],
    pub priority: f32,
    pub min_lod: f32,
    pub max_lod: f32,
    pub base_level: u32,
    pub max_level: u32,
}

impl Default for Texture {
    fn default() -> Self {
        Self {
            id: NEXT_TEXTURE_ID.fetch_add(1, Ordering::Relaxed),
            image_revision: 0,
            levels: Vec::new(),
            base_format: BaseFormat::Rgba,
            internal_format: 1,
            min_filter: NEAREST_MIPMAP_LINEAR,
            mag_filter: LINEAR,
            wrap_s: REPEAT,
            wrap_t: REPEAT,
            border_color: [0.0; 4],
            priority: 1.0,
            min_lod: -1000.0,
            max_lod: 1000.0,
            base_level: 0,
            max_level: 1000,
        }
    }
}

/// Client pixel storage modes for one direction (pack or unpack).
#[derive(Debug, Clone, Copy)]
pub struct PixelStore {
    pub swap_bytes: bool,
    pub lsb_first: bool,
    pub row_length: i32,
    pub skip_rows: i32,
    pub skip_pixels: i32,
    pub alignment: i32,
}

impl Default for PixelStore {
    fn default() -> Self {
        Self {
            swap_bytes: false,
            lsb_first: false,
            row_length: 0,
            skip_rows: 0,
            skip_pixels: 0,
            alignment: 4,
        }
    }
}

/// Pixel transfer scale and bias for RGBA (OpenGL 1.2.1, section 3.6.3).
#[derive(Debug, Clone, Copy)]
pub struct PixelTransfer {
    pub scale: [f32; 4],
    pub bias: [f32; 4],
    pub depth_scale: f32,
    pub depth_bias: f32,
}

impl Default for PixelTransfer {
    fn default() -> Self {
        Self {
            scale: [1.0; 4],
            bias: [0.0; 4],
            depth_scale: 1.0,
            depth_bias: 0.0,
        }
    }
}

impl PixelTransfer {
    pub fn is_identity(&self) -> bool {
        self.scale == [1.0; 4] && self.bias == [0.0; 4]
    }
}

/// The layout of a client pixel rectangle described by `format` and `kind`.
#[derive(Debug, Clone, Copy)]
pub struct PixelLayout {
    pub components: usize,
    /// Bytes per element, or per pixel for packed types.
    pub element_bytes: usize,
    pub packed: bool,
}

impl PixelLayout {
    pub fn new(format: u32, kind: u32) -> Option<Self> {
        let components = match format {
            RED | GREEN | BLUE | ALPHA | LUMINANCE | INTENSITY | DEPTH_COMPONENT
            | STENCIL_INDEX | COLOR_INDEX => 1,
            LUMINANCE_ALPHA => 2,
            RGB | BGR => 3,
            RGBA | BGRA => 4,
            _ => return None,
        };
        let (element_bytes, packed, packed_components) = match kind {
            UNSIGNED_BYTE | BYTE => (1, false, 0),
            UNSIGNED_SHORT | SHORT => (2, false, 0),
            UNSIGNED_INT | INT | FLOAT => (4, false, 0),
            UNSIGNED_BYTE_3_3_2 | UNSIGNED_BYTE_2_3_3_REV => (1, true, 3),
            UNSIGNED_SHORT_5_6_5 | UNSIGNED_SHORT_5_6_5_REV => (2, true, 3),
            UNSIGNED_SHORT_4_4_4_4
            | UNSIGNED_SHORT_4_4_4_4_REV
            | UNSIGNED_SHORT_5_5_5_1
            | UNSIGNED_SHORT_1_5_5_5_REV => (2, true, 4),
            UNSIGNED_INT_8_8_8_8
            | UNSIGNED_INT_8_8_8_8_REV
            | UNSIGNED_INT_10_10_10_2
            | UNSIGNED_INT_2_10_10_10_REV => (4, true, 4),
            _ => return None,
        };
        if packed && packed_components != components {
            return None;
        }
        Some(Self {
            components,
            element_bytes,
            packed,
        })
    }

    pub fn group_bytes(&self) -> usize {
        if self.packed {
            self.element_bytes
        } else {
            self.components * self.element_bytes
        }
    }

    /// Byte offset of the first pixel and the stride between rows.
    pub fn row_geometry(&self, width: usize, store: &PixelStore) -> (usize, usize) {
        let group = self.group_bytes();
        let pixels_per_row = if store.row_length > 0 {
            store.row_length as usize
        } else {
            width
        };
        let alignment = store.alignment.max(1) as usize;
        let raw = pixels_per_row * group;
        let row_bytes = if self.element_bytes >= alignment || self.packed && group >= alignment {
            raw
        } else {
            raw.div_ceil(alignment) * alignment
        };
        let offset =
            store.skip_rows.max(0) as usize * row_bytes + store.skip_pixels.max(0) as usize * group;
        (offset, row_bytes)
    }

    /// Total bytes spanned by a `width` x `height` rectangle.
    pub fn span_bytes(&self, width: usize, height: usize, store: &PixelStore) -> usize {
        if width == 0 || height == 0 {
            return 0;
        }
        let (offset, row_bytes) = self.row_geometry(width, store);
        offset + (height - 1) * row_bytes + width * self.group_bytes()
    }
}

fn read_element(bytes: &[u8], kind: u32, swap: bool) -> u32 {
    match bytes.len() {
        1 => u32::from(bytes[0]),
        2 => {
            let value = u16::from_be_bytes([bytes[0], bytes[1]]);
            u32::from(if swap { value.swap_bytes() } else { value })
        }
        _ => {
            let value = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            let _ = kind;
            if swap {
                value.swap_bytes()
            } else {
                value
            }
        }
    }
}

fn normalize_component(raw: u32, kind: u32) -> f32 {
    match kind {
        UNSIGNED_BYTE => raw as f32 / 255.0,
        BYTE => ((raw as u8 as i8) as f32 * 2.0 + 1.0) / 255.0,
        UNSIGNED_SHORT => raw as f32 / 65535.0,
        SHORT => ((raw as u16 as i16) as f32 * 2.0 + 1.0) / 65535.0,
        UNSIGNED_INT => (f64::from(raw) / 4_294_967_295.0) as f32,
        INT => ((f64::from(raw as i32) * 2.0 + 1.0) / 4_294_967_295.0) as f32,
        FLOAT => f32::from_bits(raw),
        _ => 0.0,
    }
}

/// Unpack packed pixels to components in the format's component order.
fn unpack_packed(raw: u32, kind: u32) -> [f32; 4] {
    let field = |shift: u32, bits: u32| {
        ((raw >> shift) & ((1 << bits) - 1)) as f32 / ((1u32 << bits) - 1) as f32
    };
    match kind {
        UNSIGNED_BYTE_3_3_2 => [field(5, 3), field(2, 3), field(0, 2), 0.0],
        UNSIGNED_BYTE_2_3_3_REV => [field(0, 3), field(3, 3), field(6, 2), 0.0],
        UNSIGNED_SHORT_5_6_5 => [field(11, 5), field(5, 6), field(0, 5), 0.0],
        UNSIGNED_SHORT_5_6_5_REV => [field(0, 5), field(5, 6), field(11, 5), 0.0],
        UNSIGNED_SHORT_4_4_4_4 => [field(12, 4), field(8, 4), field(4, 4), field(0, 4)],
        UNSIGNED_SHORT_4_4_4_4_REV => [field(0, 4), field(4, 4), field(8, 4), field(12, 4)],
        UNSIGNED_SHORT_5_5_5_1 => [field(11, 5), field(6, 5), field(1, 5), field(0, 1)],
        UNSIGNED_SHORT_1_5_5_5_REV => [field(0, 5), field(5, 5), field(10, 5), field(15, 1)],
        UNSIGNED_INT_8_8_8_8 => [field(24, 8), field(16, 8), field(8, 8), field(0, 8)],
        UNSIGNED_INT_8_8_8_8_REV => [field(0, 8), field(8, 8), field(16, 8), field(24, 8)],
        UNSIGNED_INT_10_10_10_2 => [field(22, 10), field(12, 10), field(2, 10), field(0, 2)],
        UNSIGNED_INT_2_10_10_10_REV => [field(0, 10), field(10, 10), field(20, 10), field(30, 2)],
        _ => [0.0; 4],
    }
}

/// Map unpacked components to RGBA according to the client `format`.
fn components_to_rgba(format: u32, c: [f32; 4]) -> [f32; 4] {
    match format {
        RED => [c[0], 0.0, 0.0, 1.0],
        GREEN => [0.0, c[0], 0.0, 1.0],
        BLUE => [0.0, 0.0, c[0], 1.0],
        ALPHA => [0.0, 0.0, 0.0, c[0]],
        LUMINANCE => [c[0], c[0], c[0], 1.0],
        INTENSITY => [c[0], c[0], c[0], c[0]],
        LUMINANCE_ALPHA => [c[0], c[0], c[0], c[1]],
        RGB => [c[0], c[1], c[2], 1.0],
        BGR => [c[2], c[1], c[0], 1.0],
        RGBA => c,
        BGRA => [c[2], c[1], c[0], c[3]],
        _ => [0.0, 0.0, 0.0, 1.0],
    }
}

/// Decode a client pixel rectangle into RGBA floats in row order (the first
/// row is the bottom row of the image, as OpenGL addresses it).
pub fn unpack_rgba(
    bytes: &[u8],
    width: usize,
    height: usize,
    format: u32,
    kind: u32,
    store: &PixelStore,
    transfer: &PixelTransfer,
) -> Option<Vec<[f32; 4]>> {
    let layout = PixelLayout::new(format, kind)?;
    let (offset, row_bytes) = layout.row_geometry(width, store);
    let group = layout.group_bytes();
    let mut out = Vec::with_capacity(width * height);
    for row in 0..height {
        let row_start = offset + row * row_bytes;
        for column in 0..width {
            let start = row_start + column * group;
            let pixel = bytes.get(start..start + group)?;
            let components = if layout.packed {
                unpack_packed(read_element(pixel, kind, store.swap_bytes), kind)
            } else {
                let mut c = [0.0; 4];
                for (index, value) in c.iter_mut().enumerate().take(layout.components) {
                    let element =
                        &pixel[index * layout.element_bytes..(index + 1) * layout.element_bytes];
                    *value =
                        normalize_component(read_element(element, kind, store.swap_bytes), kind);
                }
                c
            };
            let mut rgba = components_to_rgba(format, components);
            if !transfer.is_identity() {
                for index in 0..4 {
                    rgba[index] = rgba[index] * transfer.scale[index] + transfer.bias[index];
                }
            }
            for value in &mut rgba {
                *value = value.clamp(0.0, 1.0);
            }
            out.push(rgba);
        }
    }
    Some(out)
}

#[inline]
pub fn to_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Decode a client pixel rectangle directly into RGBA `u8` texels in OpenGL's
/// bottom-up row order. Matches `unpack_rgba` followed by `to_u8` bit-for-bit,
/// avoiding the `u8 -> f32 -> u8` round-trip for ordinary `GL_UNSIGNED_BYTE`
/// uploads with identity pixel transfer.
pub fn unpack_rgba_u8(
    bytes: &[u8],
    width: usize,
    height: usize,
    format: u32,
    kind: u32,
    store: &PixelStore,
    transfer: &PixelTransfer,
) -> Option<Vec<[u8; 4]>> {
    let layout = PixelLayout::new(format, kind)?;
    if width == 0 || height == 0 {
        return Some(Vec::new());
    }
    if kind == UNSIGNED_BYTE && !store.swap_bytes && transfer.is_identity() {
        let span = layout.span_bytes(width, height, store);
        if bytes.len() < span {
            return None;
        }
        let (offset, row_bytes) = layout.row_geometry(width, store);
        let group = layout.group_bytes();
        let mut out = Vec::with_capacity(width * height);
        for row in 0..height {
            let row_slice = &bytes[offset + row * row_bytes..offset + row * row_bytes + width * group];
            match format {
                RGBA => {
                    for p in row_slice.chunks_exact(4) {
                        out.push([p[0], p[1], p[2], p[3]]);
                    }
                }
                RGB => {
                    for p in row_slice.chunks_exact(3) {
                        out.push([p[0], p[1], p[2], 255]);
                    }
                }
                BGRA => {
                    for p in row_slice.chunks_exact(4) {
                        out.push([p[2], p[1], p[0], p[3]]);
                    }
                }
                BGR => {
                    for p in row_slice.chunks_exact(3) {
                        out.push([p[2], p[1], p[0], 255]);
                    }
                }
                LUMINANCE => {
                    for &l in row_slice {
                        out.push([l, l, l, 255]);
                    }
                }
                LUMINANCE_ALPHA => {
                    for p in row_slice.chunks_exact(2) {
                        out.push([p[0], p[0], p[0], p[1]]);
                    }
                }
                ALPHA => {
                    for &a in row_slice {
                        out.push([0, 0, 0, a]);
                    }
                }
                INTENSITY => {
                    for &i in row_slice {
                        out.push([i, i, i, i]);
                    }
                }
                RED => {
                    for &r in row_slice {
                        out.push([r, 0, 0, 255]);
                    }
                }
                GREEN => {
                    for &g in row_slice {
                        out.push([0, g, 0, 255]);
                    }
                }
                BLUE => {
                    for &b in row_slice {
                        out.push([0, 0, b, 255]);
                    }
                }
                _ => {
                    out.resize(out.len() + width, [0, 0, 0, 255]);
                }
            }
        }
        return Some(out);
    }
    let rgba = unpack_rgba(bytes, width, height, format, kind, store, transfer)?;
    Some(
        rgba.into_iter()
            .map(|p| [to_u8(p[0]), to_u8(p[1]), to_u8(p[2]), to_u8(p[3])])
            .collect(),
    )
}

#[inline(always)]
fn wrap_coord(coordinate: i32, size: i32, pow2: bool, repeat: bool) -> usize {
    if repeat {
        if pow2 {
            (coordinate & (size - 1)) as usize
        } else {
            coordinate.rem_euclid(size) as usize
        }
    } else {
        coordinate.clamp(0, size - 1) as usize
    }
}

#[derive(Clone, Copy)]
pub(super) struct TexSampler<'a> {
    pub(super) texels: &'a [[u8; 4]],
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) stride: usize,
    pub(super) width_f: f32,
    pub(super) height_f: f32,
    pub(super) w_pow2: bool,
    pub(super) h_pow2: bool,
    pub(super) repeat_s: bool,
    pub(super) repeat_t: bool,
    pub(super) linear: bool,
}

/// 2-lane 64-bit SWAR bilinear filter with 10-bit fractional weights (`0..=1024`),
/// returning `[R, G, B, A]` in 8.8 fixed-point (`0..=65280`) to avoid double
/// rounding before color modulation or blending.
#[inline(always)]
fn bilinear_q8_swar(
    ta: [u8; 4],
    tb: [u8; 4],
    tc: [u8; 4],
    td: [u8; 4],
    fx10: u32,
    fy10: u32,
) -> [u32; 4] {
    let inv_fx = 1024 - fx10;
    let inv_fy = 1024 - fy10;
    let w00 = u64::from(inv_fx * inv_fy);
    let w10 = u64::from(fx10 * inv_fy);
    let w01 = u64::from(inv_fx * fy10);
    let w11 = u64::from(fx10 * fy10);
    #[inline(always)]
    fn unpack(px: [u8; 4]) -> (u64, u64) {
        let u = u64::from(u32::from_le_bytes(px));
        let rb = (u & 0x0000_00FF) | ((u & 0x00FF_0000) << 16);
        let ga = ((u >> 8) & 0x0000_00FF) | ((u & 0xFF00_0000) << 8);
        (rb, ga)
    }
    let (rb_a, ga_a) = unpack(ta);
    let (rb_b, ga_b) = unpack(tb);
    let (rb_c, ga_c) = unpack(tc);
    let (rb_d, ga_d) = unpack(td);
    let rb = rb_a * w00 + rb_b * w10 + rb_c * w01 + rb_d * w11 + 0x0000_0800_0000_0800;
    let ga = ga_a * w00 + ga_b * w10 + ga_c * w01 + ga_d * w11 + 0x0000_0800_0000_0800;
    [
        ((rb >> 12) & 0xFFFF) as u32,
        ((ga >> 12) & 0xFFFF) as u32,
        ((rb >> 44) & 0xFFFF) as u32,
        ((ga >> 44) & 0xFFFF) as u32,
    ]
}

#[inline(always)]
fn bilinear_255(
    ta: [u8; 4],
    tb: [u8; 4],
    tc: [u8; 4],
    td: [u8; 4],
    fx: f32,
    fy: f32,
) -> [f32; 4] {
    let inv_fx = 1.0 - fx;
    let inv_fy = 1.0 - fy;
    let w00 = inv_fx * inv_fy;
    let w10 = fx * inv_fy;
    let w01 = inv_fx * fy;
    let w11 = fx * fy;
    [
        f32::from(ta[0]) * w00
            + f32::from(tb[0]) * w10
            + f32::from(tc[0]) * w01
            + f32::from(td[0]) * w11,
        f32::from(ta[1]) * w00
            + f32::from(tb[1]) * w10
            + f32::from(tc[1]) * w01
            + f32::from(td[1]) * w11,
        f32::from(ta[2]) * w00
            + f32::from(tb[2]) * w10
            + f32::from(tc[2]) * w01
            + f32::from(td[2]) * w11,
        f32::from(ta[3]) * w00
            + f32::from(tb[3]) * w10
            + f32::from(tc[3]) * w01
            + f32::from(td[3]) * w11,
    ]
}

#[derive(Clone, Copy)]
pub(super) struct LinearRowPair<'a> {
    pub(super) row0: &'a [[u8; 4]],
    pub(super) row1: &'a [[u8; 4]],
    pub(super) fy10: u32,
}

impl<'a> LinearRowPair<'a> {
    /// Fixed-point 32.24 bilinear sample along a constant-v scanline returning
    /// `[R, G, B, A]` in 8.8 fixed-point (`0..=65280`).
    #[inline(always)]
    pub(super) fn sample_u_fp_q8<const CLAMP: bool>(&self, u_fp: i64) -> [u32; 4] {
        let len = self.row0.len();
        if len == 0 || self.row1.len() != len {
            return [0; 4];
        }
        let x0i = u_fp >> 24;
        let (x0, x1) = if CLAMP {
            let max_x = (len - 1) as i64;
            (
                (x0i.clamp(0, max_x) as usize).min(len - 1),
                ((x0i + 1).clamp(0, max_x) as usize).min(len - 1),
            )
        } else {
            let mask = len - 1;
            ((x0i as usize) & mask, ((x0i + 1) as usize) & mask)
        };
        let fx10 = (((u_fp & 0x00FF_FFFF) + 0x2000) >> 14) as u32;
        bilinear_q8_swar(
            self.row0[x0],
            self.row0[x1],
            self.row1[x0],
            self.row1[x1],
            fx10,
            self.fy10,
        )
    }

    /// Interior-only fixed-point 32.24 sample for callers that have already
    /// handled `u_fp < 0` and `u_fp >= (len - 1) << 24` on textures with `len >= 2`.
    #[inline(always)]
    pub(super) fn sample_u_fp_interior_q8(&self, u_fp: i64) -> [u32; 4] {
        let len = self.row0.len();
        if len < 2 || self.row1.len() != len {
            return [0; 4];
        }
        let x0 = ((u_fp >> 24) as usize).min(len - 2);
        let fx10 = (((u_fp & 0x00FF_FFFF) + 0x2000) >> 14) as u32;
        bilinear_q8_swar(
            self.row0[x0],
            self.row0[x0 + 1],
            self.row1[x0],
            self.row1[x0 + 1],
            fx10,
            self.fy10,
        )
    }

    /// Fixed-point 32.24 bilinear sample along a constant-v scanline returning `[u8; 4]`.
    #[inline(always)]
    pub(super) fn sample_u_fp_u8<const CLAMP: bool>(&self, u_fp: i64) -> [u8; 4] {
        let q8 = self.sample_u_fp_q8::<CLAMP>(u_fp);
        [
            ((q8[0] + 128) >> 8) as u8,
            ((q8[1] + 128) >> 8) as u8,
            ((q8[2] + 128) >> 8) as u8,
            ((q8[3] + 128) >> 8) as u8,
        ]
    }
}

impl<'a> TexSampler<'a> {
    #[inline]
    fn from_level(texture: &'a Texture, level: usize, linear: bool) -> Option<Self> {
        let image = texture.levels.get(level)?.as_ref()?;
        if image.width == 0 || image.height == 0 {
            return None;
        }
        let w = image.width as i32;
        let h = image.height as i32;
        Some(Self {
            texels: &image.texels,
            width: w,
            height: h,
            stride: image.width as usize,
            width_f: image.width as f32,
            height_f: image.height as f32,
            w_pow2: w & (w - 1) == 0,
            h_pow2: h & (h - 1) == 0,
            repeat_s: texture.wrap_s == REPEAT,
            repeat_t: texture.wrap_t == REPEAT,
            linear,
        })
    }

    #[inline(always)]
    pub(super) fn is_pow2_repeat_linear(&self) -> bool {
        self.linear && self.repeat_s && self.repeat_t && self.w_pow2 && self.h_pow2
    }

    #[inline(always)]
    pub(super) fn is_clamp_linear(&self) -> bool {
        self.linear && !self.repeat_s && !self.repeat_t
    }

    #[inline(always)]
    pub(super) fn row_pair<const CLAMP: bool>(&self, v_in: f32) -> LinearRowPair<'a> {
        let v = if CLAMP {
            v_in.clamp(0.0, self.height_f) - 0.5
        } else {
            v_in
        };
        let y0f = v.floor();
        let fy = v - y0f;
        let y0i = y0f as i32;
        let (y0, y1) = if CLAMP {
            let max_y = self.height - 1;
            (
                y0i.clamp(0, max_y) as usize,
                y0i.wrapping_add(1).clamp(0, max_y) as usize,
            )
        } else {
            let h_mask = self.height - 1;
            (
                (y0i & h_mask) as usize,
                (y0i.wrapping_add(1) & h_mask) as usize,
            )
        };
        let off0 = y0 * self.stride;
        let off1 = y1 * self.stride;
        LinearRowPair {
            row0: &self.texels[off0..off0 + self.stride],
            row1: &self.texels[off1..off1 + self.stride],
            fy10: ((fy * 1024.0 + 0.5) as u32).min(1024),
        }
    }

    /// Bilinear sample returning `[R, G, B, A]` in 8.8 fixed-point (`0..=65280`)
    /// via 2-lane 64-bit SWAR integer math with 10-bit weights.
    #[inline(always)]
    pub(super) fn sample_linear_uv_q8<const CLAMP: bool>(&self, u_in: f32, v_in: f32) -> [u32; 4] {
        let (u, v) = if CLAMP {
            (
                u_in.clamp(0.0, self.width_f) - 0.5,
                v_in.clamp(0.0, self.height_f) - 0.5,
            )
        } else {
            (u_in, v_in)
        };
        let x0f = u.floor();
        let y0f = v.floor();
        let fx10 = (((u - x0f) * 1024.0 + 0.5) as u32).min(1024);
        let fy10 = (((v - y0f) * 1024.0 + 0.5) as u32).min(1024);
        let x0i = x0f as i32;
        let y0i = y0f as i32;
        let (x0, x1, y0, y1) = if CLAMP {
            let max_x = self.width - 1;
            let max_y = self.height - 1;
            (
                x0i.clamp(0, max_x) as usize,
                x0i.wrapping_add(1).clamp(0, max_x) as usize,
                y0i.clamp(0, max_y) as usize,
                y0i.wrapping_add(1).clamp(0, max_y) as usize,
            )
        } else {
            let w_mask = self.width - 1;
            let h_mask = self.height - 1;
            (
                (x0i & w_mask) as usize,
                (x0i.wrapping_add(1) & w_mask) as usize,
                (y0i & h_mask) as usize,
                (y0i.wrapping_add(1) & h_mask) as usize,
            )
        };
        let row0 = y0 * self.stride;
        let row1 = y1 * self.stride;
        bilinear_q8_swar(
            self.texels[row0 + x0],
            self.texels[row0 + x1],
            self.texels[row1 + x0],
            self.texels[row1 + x1],
            fx10,
            fy10,
        )
    }

    /// Bilinear sample returning channels in `0.0..=255.0`.
    /// For `CLAMP = false` (pow2 repeat), `u_in = s * width - 0.5`, `v_in = t * height - 0.5`.
    /// For `CLAMP = true` (clamp), `u_in = s * width`, `v_in = t * height`.
    #[inline(always)]
    pub(super) fn sample_linear_uv_255<const CLAMP: bool>(&self, u_in: f32, v_in: f32) -> [f32; 4] {
        let (u, v) = if CLAMP {
            (
                u_in.clamp(0.0, self.width_f) - 0.5,
                v_in.clamp(0.0, self.height_f) - 0.5,
            )
        } else {
            (u_in, v_in)
        };
        let x0f = u.floor();
        let y0f = v.floor();
        let fx = u - x0f;
        let fy = v - y0f;
        let x0i = x0f as i32;
        let y0i = y0f as i32;
        let (x0, x1, y0, y1) = if CLAMP {
            let max_x = self.width - 1;
            let max_y = self.height - 1;
            (
                x0i.clamp(0, max_x) as usize,
                x0i.wrapping_add(1).clamp(0, max_x) as usize,
                y0i.clamp(0, max_y) as usize,
                y0i.wrapping_add(1).clamp(0, max_y) as usize,
            )
        } else {
            let w_mask = self.width - 1;
            let h_mask = self.height - 1;
            (
                (x0i & w_mask) as usize,
                (x0i.wrapping_add(1) & w_mask) as usize,
                (y0i & h_mask) as usize,
                (y0i.wrapping_add(1) & h_mask) as usize,
            )
        };
        let row0 = y0 * self.stride;
        let row1 = y1 * self.stride;
        bilinear_255(
            self.texels[row0 + x0],
            self.texels[row0 + x1],
            self.texels[row1 + x0],
            self.texels[row1 + x1],
            fx,
            fy,
        )
    }

    #[inline(always)]
    pub(super) fn sample_pow2_repeat_linear(&self, s: f32, t: f32) -> [f32; 4] {
        const INV_255: f32 = 1.0 / 255.0;
        let c = self.sample_linear_uv_255::<false>(s * self.width_f - 0.5, t * self.height_f - 0.5);
        [c[0] * INV_255, c[1] * INV_255, c[2] * INV_255, c[3] * INV_255]
    }

    #[inline(always)]
    pub(super) fn sample_clamp_linear(&self, s: f32, t: f32) -> [f32; 4] {
        const INV_255: f32 = 1.0 / 255.0;
        let c = self.sample_linear_uv_255::<true>(s * self.width_f, t * self.height_f);
        [c[0] * INV_255, c[1] * INV_255, c[2] * INV_255, c[3] * INV_255]
    }

    #[cold]
    #[inline(never)]
    fn sample_general(&self, s: f32, t: f32) -> [f32; 4] {
        const INV_255: f32 = 1.0 / 255.0;
        let s_clamped = if self.repeat_s { s } else { s.clamp(0.0, 1.0) };
        let t_clamped = if self.repeat_t { t } else { t.clamp(0.0, 1.0) };
        let u = s_clamped * self.width_f;
        let v = t_clamped * self.height_f;
        if !self.linear {
            let x = wrap_coord(u.floor() as i32, self.width, self.w_pow2, self.repeat_s);
            let y = wrap_coord(v.floor() as i32, self.height, self.h_pow2, self.repeat_t);
            let texel = self.texels[y * self.stride + x];
            return [
                U8_TO_F32[texel[0] as usize],
                U8_TO_F32[texel[1] as usize],
                U8_TO_F32[texel[2] as usize],
                U8_TO_F32[texel[3] as usize],
            ];
        }
        let u = u - 0.5;
        let v = v - 0.5;
        let x0f = u.floor();
        let y0f = v.floor();
        let fx = u - x0f;
        let fy = v - y0f;
        let x0i = x0f as i32;
        let y0i = y0f as i32;
        let x0 = wrap_coord(x0i, self.width, self.w_pow2, self.repeat_s);
        let x1 = wrap_coord(x0i.wrapping_add(1), self.width, self.w_pow2, self.repeat_s);
        let y0 = wrap_coord(y0i, self.height, self.h_pow2, self.repeat_t);
        let y1 = wrap_coord(y0i.wrapping_add(1), self.height, self.h_pow2, self.repeat_t);
        let row0 = y0 * self.stride;
        let row1 = y1 * self.stride;
        let c = bilinear_255(
            self.texels[row0 + x0],
            self.texels[row0 + x1],
            self.texels[row1 + x0],
            self.texels[row1 + x1],
            fx,
            fy,
        );
        [c[0] * INV_255, c[1] * INV_255, c[2] * INV_255, c[3] * INV_255]
    }

    #[inline(always)]
    pub(super) fn sample(&self, s: f32, t: f32) -> [f32; 4] {
        if self.is_pow2_repeat_linear() {
            self.sample_pow2_repeat_linear(s, t)
        } else if self.is_clamp_linear() {
            self.sample_clamp_linear(s, t)
        } else {
            self.sample_general(s, t)
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum ResolvedMip<'a> {
    Missing,
    Single(TexSampler<'a>),
    Trilinear(TexSampler<'a>, TexSampler<'a>, f32),
}

impl<'a> ResolvedMip<'a> {
    #[inline(always)]
    pub(super) fn sample(&self, s: f32, t: f32) -> [f32; 4] {
        match self {
            Self::Missing => [0.0, 0.0, 0.0, 1.0],
            Self::Single(sampler) => sampler.sample(s, t),
            Self::Trilinear(s0, s1, f) => {
                let a = s0.sample(s, t);
                let b = s1.sample(s, t);
                [
                    a[0] + (b[0] - a[0]) * *f,
                    a[1] + (b[1] - a[1]) * *f,
                    a[2] + (b[2] - a[2]) * *f,
                    a[3] + (b[3] - a[3]) * *f,
                ]
            }
        }
    }
}

impl Texture {
    pub fn specify_level_u8(
        &mut self,
        level: usize,
        internal_format: u32,
        base: BaseFormat,
        width: u32,
        height: u32,
        rgba: Option<&[[u8; 4]]>,
    ) {
        if self.levels.len() <= level {
            self.levels.resize(level + 1, None);
        }
        if level == 0 || self.levels.iter().all(Option::is_none) {
            self.base_format = base;
            self.internal_format = internal_format;
        }
        let count = width as usize * height as usize;
        let texels = match rgba {
            Some(pixels) => match base {
                BaseFormat::Rgba => pixels.to_vec(),
                BaseFormat::Rgb => pixels.iter().map(|&[r, g, b, _]| [r, g, b, 255]).collect(),
                _ => pixels.iter().map(|&p| base.store_u8(p)).collect(),
            },
            None => vec![[0, 0, 0, 0]; count],
        };
        self.levels[level] = Some(Arc::new(TexImage {
            width,
            height,
            texels,
        }));
        self.image_revision = self.image_revision.wrapping_add(1);
    }

    pub fn update_level_u8(
        &mut self,
        level: usize,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        rgba: &[[u8; 4]],
    ) -> bool {
        let base = self.base_format;
        let Some(Some(image)) = self.levels.get_mut(level) else {
            return false;
        };
        if x + width > image.width || y + height > image.height {
            return false;
        }
        let image = Arc::make_mut(image);
        let dst_stride = image.width as usize;
        let src_stride = width as usize;
        let x = x as usize;
        let y = y as usize;
        let h = height as usize;
        let full_width = x == 0 && src_stride == dst_stride;
        if full_width {
            let src = &rgba[..h * src_stride];
            let dst = &mut image.texels[y * dst_stride..(y + h) * dst_stride];
            match base {
                BaseFormat::Rgba => dst.copy_from_slice(src),
                BaseFormat::Rgb => {
                    for (d, &[r, g, b, _]) in dst.iter_mut().zip(src) {
                        *d = [r, g, b, 255];
                    }
                }
                _ => {
                    for (d, &s) in dst.iter_mut().zip(src) {
                        *d = base.store_u8(s);
                    }
                }
            }
        } else {
            for row in 0..h {
                let src = &rgba[row * src_stride..(row + 1) * src_stride];
                let dst = &mut image.texels
                    [(y + row) * dst_stride + x..(y + row) * dst_stride + x + src_stride];
                match base {
                    BaseFormat::Rgba => dst.copy_from_slice(src),
                    BaseFormat::Rgb => {
                        for (d, &[r, g, b, _]) in dst.iter_mut().zip(src) {
                            *d = [r, g, b, 255];
                        }
                    }
                    _ => {
                        for (d, &s) in dst.iter_mut().zip(src) {
                            *d = base.store_u8(s);
                        }
                    }
                }
            }
        }
        self.image_revision = self.image_revision.wrapping_add(1);
        true
    }
    pub fn specify_level(
        &mut self,
        level: usize,
        internal_format: u32,
        base: BaseFormat,
        width: u32,
        height: u32,
        rgba: Option<Vec<[f32; 4]>>,
    ) {
        if self.levels.len() <= level {
            self.levels.resize(level + 1, None);
        }
        if level == 0 || self.levels.iter().all(Option::is_none) {
            self.base_format = base;
            self.internal_format = internal_format;
        }
        let count = width as usize * height as usize;
        let texels = match rgba {
            Some(pixels) => pixels
                .into_iter()
                .map(|p| {
                    let stored = base.store(p);
                    [
                        to_u8(stored[0]),
                        to_u8(stored[1]),
                        to_u8(stored[2]),
                        to_u8(stored[3]),
                    ]
                })
                .collect(),
            None => vec![[0, 0, 0, 0]; count],
        };
        self.levels[level] = Some(Arc::new(TexImage {
            width,
            height,
            texels,
        }));
        self.image_revision = self.image_revision.wrapping_add(1);
    }

    pub fn update_level(
        &mut self,
        level: usize,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        rgba: &[[f32; 4]],
    ) -> bool {
        let base = self.base_format;
        let Some(Some(image_arc)) = self.levels.get_mut(level) else {
            return false;
        };
        if x + width > image_arc.width || y + height > image_arc.height {
            return false;
        }
        let image = Arc::make_mut(image_arc);
        for row in 0..height {
            for column in 0..width {
                let stored = base.store(rgba[(row * width + column) as usize]);
                image.texels[((y + row) * image.width + x + column) as usize] = [
                    to_u8(stored[0]),
                    to_u8(stored[1]),
                    to_u8(stored[2]),
                    to_u8(stored[3]),
                ];
            }
        }
        self.image_revision = self.image_revision.wrapping_add(1);
        true
    }

    fn uses_mipmaps(&self) -> bool {
        matches!(
            self.min_filter,
            NEAREST_MIPMAP_NEAREST
                | LINEAR_MIPMAP_NEAREST
                | NEAREST_MIPMAP_LINEAR
                | LINEAR_MIPMAP_LINEAR
        )
    }

    /// Texture completeness (OpenGL 1.2.1, section 3.8.9).
    pub fn is_complete(&self) -> bool {
        let base = self.base_level as usize;
        let Some(Some(image)) = self.levels.get(base) else {
            return false;
        };
        if image.width == 0 || image.height == 0 {
            return false;
        }
        if !self.uses_mipmaps() {
            return true;
        }
        let (mut w, mut h) = (image.width, image.height);
        let mut level = base;
        while (w > 1 || h > 1) && level < self.max_level as usize {
            w = (w / 2).max(1);
            h = (h / 2).max(1);
            level += 1;
            match self.levels.get(level) {
                Some(Some(next)) if next.width == w && next.height == h => {}
                _ => return false,
            }
        }
        true
    }

    /// The minification filter used for sampling, or `None` when the texture
    /// has no base image. A texture whose mipmap chain is incomplete samples
    /// its base level with the non-mipmapped form of its filter rather than
    /// disabling texturing as OpenGL 1.2.1 section 3.8.9 requires: Mac OS 9
    /// titles set filters on the default texture object and upload only
    /// level 0 to their own objects, which rendered on the classic Mac
    /// OpenGL renderers.
    pub fn effective_min_filter(&self) -> Option<u32> {
        let Some(Some(image)) = self.levels.get(self.base_level as usize) else {
            return None;
        };
        if image.width == 0 || image.height == 0 {
            return None;
        }
        if self.is_complete() {
            return Some(self.min_filter);
        }
        Some(match self.min_filter {
            LINEAR_MIPMAP_NEAREST | LINEAR_MIPMAP_LINEAR => LINEAR,
            _ => NEAREST,
        })
    }

    pub fn base_size(&self) -> (u32, u32) {
        match self.levels.get(self.base_level as usize) {
            Some(Some(image)) => (image.width, image.height),
            _ => (0, 0),
        }
    }

    /// Mip levels to upload for a GPU texture matching `effective_min_filter`.
    /// Non-mipmapped filters (including incomplete mipmap fallback) upload only
    /// the base level. For mipmapped textures, walk the exact halving chain
    /// matching `is_complete()` so stale higher levels left after downsizing a
    /// texture object are never included.
    pub fn gpu_mip_levels(&self, effective_min_filter: u32) -> Vec<Arc<TexImage>> {
        let base = self.base_level as usize;
        let Some(Some(base_img)) = self.levels.get(base) else {
            return Vec::new();
        };
        if base_img.width == 0 || base_img.height == 0 {
            return Vec::new();
        }
        if matches!(effective_min_filter, NEAREST | LINEAR) {
            return vec![Arc::clone(base_img)];
        }
        let mut out = vec![Arc::clone(base_img)];
        let (mut w, mut h) = (base_img.width, base_img.height);
        let mut level = base;
        while (w > 1 || h > 1) && level < self.max_level as usize {
            w = (w / 2).max(1);
            h = (h / 2).max(1);
            level += 1;
            match self.levels.get(level) {
                Some(Some(img)) if img.width == w && img.height == h => {
                    out.push(Arc::clone(img));
                }
                _ => break,
            }
        }
        out
    }

    pub(super) fn last_level(&self) -> usize {
        let mut level = self.base_level as usize;
        while level + 1 < self.levels.len()
            && level + 1 <= self.max_level as usize
            && matches!(self.levels.get(level + 1), Some(Some(_)))
        {
            level += 1;
        }
        level
    }

    /// Sample at (s, t) with level-of-detail `lambda` (log2 of the texel
    /// footprint at the base level).
    #[inline]
    pub fn sample(&self, s: f32, t: f32, lambda: f32, min_filter: u32) -> [f32; 4] {
        self.sample_with_last_level(s, t, lambda, min_filter, self.last_level())
    }

    #[inline]
    pub(super) fn resolve_mip(
        &self,
        lambda: f32,
        min_filter: u32,
        last: usize,
    ) -> ResolvedMip<'_> {
        let lambda = lambda.clamp(self.min_lod, self.max_lod);
        let magnify_threshold = if self.mag_filter == LINEAR
            && matches!(min_filter, NEAREST_MIPMAP_NEAREST | NEAREST_MIPMAP_LINEAR)
        {
            0.5
        } else {
            0.0
        };
        let base = self.base_level as usize;
        if lambda <= magnify_threshold {
            return TexSampler::from_level(self, base, self.mag_filter == LINEAR)
                .map_or(ResolvedMip::Missing, ResolvedMip::Single);
        }
        match min_filter {
            NEAREST => TexSampler::from_level(self, base, false)
                .map_or(ResolvedMip::Missing, ResolvedMip::Single),
            LINEAR => TexSampler::from_level(self, base, true)
                .map_or(ResolvedMip::Missing, ResolvedMip::Single),
            NEAREST_MIPMAP_NEAREST | LINEAR_MIPMAP_NEAREST => {
                let level = if lambda <= 0.5 {
                    base
                } else {
                    (base + (lambda + 0.5).ceil() as usize - 1).min(last)
                };
                TexSampler::from_level(self, level, min_filter == LINEAR_MIPMAP_NEAREST)
                    .map_or(ResolvedMip::Missing, ResolvedMip::Single)
            }
            _ => {
                let linear = min_filter == LINEAR_MIPMAP_LINEAR;
                let floor = lambda.floor();
                let level0 = (base + floor as usize).min(last);
                let level1 = (level0 + 1).min(last);
                let Some(s0) = TexSampler::from_level(self, level0, linear) else {
                    return ResolvedMip::Missing;
                };
                if level0 == level1 {
                    return ResolvedMip::Single(s0);
                }
                let Some(s1) = TexSampler::from_level(self, level1, linear) else {
                    return ResolvedMip::Missing;
                };
                ResolvedMip::Trilinear(s0, s1, lambda - floor)
            }
        }
    }

    #[inline]
    pub(super) fn sample_with_last_level(
        &self,
        s: f32,
        t: f32,
        lambda: f32,
        min_filter: u32,
        last: usize,
    ) -> [f32; 4] {
        self.resolve_mip(lambda, min_filter, last).sample(s, t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpacks_aligned_rgb_rows_bottom_up() {
        // 1x2 RGB image with 4-byte row alignment: rows are 3 bytes + 1 pad.
        let bytes = [255, 0, 0, 0, 0, 255, 0, 0];
        let pixels = unpack_rgba(
            &bytes,
            1,
            2,
            RGB,
            UNSIGNED_BYTE,
            &PixelStore::default(),
            &PixelTransfer::default(),
        )
        .unwrap();
        assert_eq!(pixels, vec![[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]]);
    }

    #[test]
    fn unpacks_big_endian_packed_argb1555() {
        // APPLE_packed_pixels BGRA + 1_5_5_5_REV: bit 15 alpha, red 10-14.
        let bytes = 0xFC00u16.to_be_bytes();
        let pixels = unpack_rgba(
            &bytes,
            1,
            1,
            BGRA,
            UNSIGNED_SHORT_1_5_5_5_REV,
            &PixelStore::default(),
            &PixelTransfer::default(),
        )
        .unwrap();
        assert_eq!(pixels, vec![[1.0, 0.0, 0.0, 1.0]]);
    }

    #[test]
    fn luminance_alpha_textures_store_luminance_in_rgb() {
        let mut texture = Texture::default();
        texture.min_filter = NEAREST;
        texture.specify_level(
            0,
            LUMINANCE_ALPHA,
            BaseFormat::LuminanceAlpha,
            1,
            1,
            Some(vec![[0.5, 0.0, 0.0, 0.25]]),
        );
        assert!(texture.is_complete());
        let texel = texture.sample(0.5, 0.5, 0.0, texture.min_filter);
        assert!((texel[1] - 0.5).abs() < 0.01 && (texel[3] - 0.25).abs() < 0.01);
    }

    #[test]
    fn mipmapped_texture_requires_every_level() {
        let mut texture = Texture::default();
        assert_eq!(texture.effective_min_filter(), None);
        texture.specify_level(0, RGBA, BaseFormat::Rgba, 2, 2, None);
        assert!(!texture.is_complete());
        // The incomplete chain falls back to sampling the base level.
        assert_eq!(texture.effective_min_filter(), Some(NEAREST));
        texture.min_filter = LINEAR_MIPMAP_LINEAR;
        assert_eq!(texture.effective_min_filter(), Some(LINEAR));
        texture.specify_level(1, RGBA, BaseFormat::Rgba, 1, 1, None);
        assert!(texture.is_complete());
        assert_eq!(texture.effective_min_filter(), Some(LINEAR_MIPMAP_LINEAR));
    }

    #[test]
    fn unpack_rgba_u8_matches_unpack_rgba_to_u8_across_formats() {
        let formats = [
            RGBA,
            RGB,
            BGRA,
            BGR,
            LUMINANCE,
            LUMINANCE_ALPHA,
            ALPHA,
            INTENSITY,
            RED,
            GREEN,
            BLUE,
        ];
        let bytes: Vec<u8> = (0..128).map(|i| (i * 19 + 7) as u8).collect();
        let store = PixelStore {
            swap_bytes: false,
            lsb_first: false,
            row_length: 4,
            skip_rows: 1,
            skip_pixels: 1,
            alignment: 4,
        };
        let identity = PixelTransfer::default();
        for &format in &formats {
            let expected: Vec<[u8; 4]> = unpack_rgba(&bytes, 2, 2, format, UNSIGNED_BYTE, &store, &identity)
                .unwrap()
                .into_iter()
                .map(|p| [to_u8(p[0]), to_u8(p[1]), to_u8(p[2]), to_u8(p[3])])
                .collect();
            let actual = unpack_rgba_u8(&bytes, 2, 2, format, UNSIGNED_BYTE, &store, &identity).unwrap();
            assert_eq!(actual, expected, "format=0x{format:04X}");
        }
        // Fallback path with non-identity pixel transfer must also match.
        let scaled = PixelTransfer {
            scale: [0.5, 1.0, 0.25, 1.0],
            bias: [0.1, 0.0, 0.2, 0.0],
            ..PixelTransfer::default()
        };
        let expected: Vec<[u8; 4]> = unpack_rgba(&bytes, 2, 2, RGBA, UNSIGNED_BYTE, &store, &scaled)
            .unwrap()
            .into_iter()
            .map(|p| [to_u8(p[0]), to_u8(p[1]), to_u8(p[2]), to_u8(p[3])])
            .collect();
        let actual = unpack_rgba_u8(&bytes, 2, 2, RGBA, UNSIGNED_BYTE, &store, &scaled).unwrap();
        assert_eq!(actual, expected);
        // Zero-width with non-zero height and non-zero unpack offsets must return empty without panicking.
        assert_eq!(
            unpack_rgba_u8(&[], 0, 2, RGBA, UNSIGNED_BYTE, &store, &identity),
            Some(Vec::new())
        );
        assert_eq!(
            unpack_rgba_u8(&[], 2, 0, RGBA, UNSIGNED_BYTE, &store, &identity),
            Some(Vec::new())
        );
    }

    #[test]
    fn u8_level_specify_and_subimage_update_match_f32_path() {
        let mut tex_f32 = Texture::default();
        let mut tex_u8 = Texture::default();
        let raw = vec![
            [10u8, 20, 30, 40],
            [50, 60, 70, 80],
            [90, 100, 110, 120],
            [130, 140, 150, 160],
        ];
        let as_f32: Vec<[f32; 4]> = raw
            .iter()
            .map(|p| p.map(|c| f32::from(c) / 255.0))
            .collect();
        tex_f32.specify_level(0, RGB, BaseFormat::Rgb, 2, 2, Some(as_f32));
        tex_u8.specify_level_u8(0, RGB, BaseFormat::Rgb, 2, 2, Some(&raw));
        assert_eq!(tex_u8.image_revision, tex_f32.image_revision);
        assert_eq!(
            tex_u8.levels[0].as_ref().unwrap().texels,
            tex_f32.levels[0].as_ref().unwrap().texels
        );
        let queued = Arc::clone(tex_u8.levels[0].as_ref().unwrap());
        let sub_u8 = [[200u8, 210, 220, 10]];
        let sub_f32 = [sub_u8[0].map(|c| f32::from(c) / 255.0)];
        assert!(tex_f32.update_level(0, 1, 1, 1, 1, &sub_f32));
        assert!(tex_u8.update_level_u8(0, 1, 1, 1, 1, &sub_u8));
        assert_eq!(queued.texels[3], [130, 140, 150, 255]);
        assert_eq!(tex_u8.image_revision, tex_f32.image_revision);
        assert!(!tex_u8.update_level_u8(0, 2, 1, 1, 1, &sub_u8));
        assert_eq!(tex_u8.image_revision, tex_f32.image_revision);
        assert_eq!(
            tex_u8.levels[0].as_ref().unwrap().texels,
            tex_f32.levels[0].as_ref().unwrap().texels
        );
    }
}
