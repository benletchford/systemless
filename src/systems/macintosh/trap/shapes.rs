//! Shape computation and drawing helpers.

use super::types::{Rect, ShapeOp};
use crate::cpu::{CpuOps, Register};
use crate::memory::{MacMemoryBus, MemoryBus};
use crate::quickdraw::fonts::MONO_COVERAGE_THRESHOLD;
use crate::quickdraw::raster::spans;
use crate::quickdraw::raster::transfer::BitRowOp;
use crate::Result;

/// Linear-blend of fg → bg by `alpha` (0=bg, 255=fg). Channels are 16-bit
/// Mac RGB. Returned triple feeds `closest_clut_index` for antialiased
/// glyph edges onto 8bpp destinations.
///
/// `blend_rgb`, `lighten_stem_alpha`, and `fg_bg_low_contrast` serviced
/// the prior closest_clut_index blend path for partial glyph coverage;
/// that path was replaced by 4x4 Bayer dithering. Kept behind
/// `#[allow(dead_code)]` as primitives for a future smarter blend.
#[inline]
#[allow(dead_code)]
fn blend_rgb(fg: (u16, u16, u16), bg: (u16, u16, u16), alpha: u8) -> (u16, u16, u16) {
    let a = alpha as u32;
    let inv = 255 - a;
    let mix = |f: u16, b: u16| -> u16 {
        let v = (f as u32 * a + b as u32 * inv + 127) / 255;
        v.min(0xFFFF) as u16
    };
    (mix(fg.0, bg.0), mix(fg.1, bg.1), mix(fg.2, bg.2))
}

/// Stem-lightening curve for antialiased glyph edges. Maps the raw 8-bit
/// coverage value through `out = (in/255)^2 * 255` to fade partial-alpha
/// pixels more aggressively, perceptually thinning bold stems.
///
/// Only applied to the partial-coverage path (alpha 1..127) — fully-
/// covered pixels (alpha >= 128) take the boolean transfer-mode write
/// in draw_generic_shape, so srcOr/srcCopy/srcXor semantics are unchanged.
#[inline]
#[allow(dead_code)]
fn lighten_stem_alpha(alpha: u8) -> u8 {
    let a = alpha as u32;
    ((a * a + 127) / 255).min(255) as u8
}

/// Detect fg/bg colour pairs where CLUT-quantised antialiasing produces
/// visibly fuzzy text on the 8bpp framebuffer. Returns true when
/// antialiasing should be SKIPPED (use crisp 1-bit edges instead).
///
/// The only provably safe case for antialiasing on the standard Mac 8bpp
/// CLUT is grayscale blending — the CLUT has a dense gray ramp (entries
/// 245-254) that handles intermediate luminance values cleanly. For
/// chromatic colours, mid-hue blends land on whatever-the-nearest CLUT
/// entry happens to be, which can be visually wrong.
#[inline]
#[allow(dead_code)]
fn fg_bg_low_contrast(fg: (u16, u16, u16), bg: (u16, u16, u16)) -> bool {
    // A colour counts as "gray" when its R/G/B channels span less
    // than 12% of the 16-bit range — accommodates pure white/black
    // (span = 0) and light-tinted system grays like (EE, EE, EE).
    let is_gray = |c: (u16, u16, u16)| -> bool {
        let max = c.0.max(c.1).max(c.2);
        let min = c.0.min(c.1).min(c.2);
        (max - min) < 0x2000
    };
    // Both gray → antialias (CLUT gray ramp handles it cleanly).
    if is_gray(fg) && is_gray(bg) {
        return false;
    }
    // At least one colour is chromatic. Check whether they share the
    // same dominant channel — that's the "muddy mid-hue" failure mode
    // (EV HUD's light-green-on-dark-green; both have G dominant).
    let dominant = |c: (u16, u16, u16)| -> u8 {
        if c.0 >= c.1 && c.0 >= c.2 {
            0
        } else if c.1 >= c.2 {
            1
        } else {
            2
        }
    };
    dominant(fg) == dominant(bg)
}

#[cfg(test)]
fn gpu_rectangle_clip_rows(
    area: [i16; 4],
    vis: Option<&super::quickdraw::RegionMembershipCache>,
    clip: Option<&super::quickdraw::RegionMembershipCache>,
) -> Option<Vec<Vec<i32>>> {
    gpu_shape_clip_rows(area, [vis, clip, None])
}

fn gpu_shape_clip_rows(
    area: [i16; 4],
    regions: [Option<&super::quickdraw::RegionMembershipCache>; 3],
) -> Option<Vec<Vec<i32>>> {
    let [left, top, right, bottom] = area;
    let mut total = 0usize;
    (i32::from(top)..i32::from(bottom))
        .map(|y| {
            let mut row = vec![left, right];
            for cache in regions.into_iter().flatten() {
                let endpoints = cache
                    .rows
                    .get(usize::try_from(y - i32::from(cache.top)).ok()?)?;
                if endpoints.len() % 2 != 0 || endpoints.windows(2).any(|p| p[0] >= p[1]) {
                    return None;
                }
                row = crate::quickdraw::raster::region_rows::intersect_rows(&row, endpoints);
            }
            total = total.checked_add(row.len())?;
            if total > 1_048_576 {
                return None;
            }
            Some(row.into_iter().map(i32::from).collect())
        })
        .collect()
}

#[test]
fn gpu_rectangle_regions_intersect_and_decline_malformed_rows() {
    use super::quickdraw::RegionMembershipCache;
    let vis = RegionMembershipCache {
        top: -1,
        rows: vec![vec![-8, -2, 1, 9], vec![]],
    };
    let mut clip = RegionMembershipCache {
        top: -1,
        rows: vec![vec![-5, 4], vec![-10, 10]],
    };
    assert_eq!(
        gpu_rectangle_clip_rows([-6, -1, 6, 1], Some(&vis), Some(&clip)),
        Some(vec![vec![-5, -2, 1, 4], vec![]])
    );
    for malformed in [vec![-5], vec![4, -5], vec![-5, 2, 1, 4]] {
        clip.rows[0] = malformed;
        assert!(gpu_rectangle_clip_rows([-6, -1, 6, 1], Some(&vis), Some(&clip)).is_none());
    }
    assert!(gpu_rectangle_clip_rows([-6, -2, 6, 1], Some(&vis), None).is_none());
}

fn gpu_region_frame_rows(
    cache: &super::quickdraw::RegionMembershipCache,
    inset: &[Vec<i16>],
    pen_h: usize,
    pen_w: i16,
) -> Option<super::quickdraw::RegionMembershipCache> {
    use crate::quickdraw::raster::region_rows::{difference_rows, intersect_rows};
    if cache.rows.iter().map(Vec::len).sum::<usize>() > 1_048_576
        || cache
            .rows
            .iter()
            .any(|row| row.len() % 2 != 0 || row.windows(2).any(|p| p[0] >= p[1]))
    {
        return None;
    }
    let mut work = 0usize;
    let rows = cache
        .rows
        .iter()
        .enumerate()
        .map(|(y, outer)| {
            if pen_h == 0 && pen_w == 0 {
                return Some(vec![]);
            }
            let Some(first) = y.checked_sub(pen_h) else {
                return Some(outer.clone());
            };
            let Some(last) = y.checked_add(pen_h).filter(|last| *last < inset.len()) else {
                return Some(outer.clone());
            };
            let mut inner = inset[first].clone();
            for row in &inset[first + 1..=last] {
                work = work.checked_add(inner.len().saturating_add(row.len()))?;
                if work > 64_000_000 {
                    return None;
                }
                inner = intersect_rows(&inner, row);
                if inner.is_empty() {
                    break;
                }
            }
            Some(difference_rows(outer, &inner))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(super::quickdraw::RegionMembershipCache {
        top: cache.top,
        rows,
    })
}

#[test]
fn gpu_region_frames_match_rectangular_erosion_with_holes_and_zero_pens() {
    use super::quickdraw::RegionMembershipCache;
    let cache = RegionMembershipCache {
        top: -3,
        rows: vec![
            vec![-8, 12],
            vec![-8, 12],
            vec![-8, -1, 2, 12],
            vec![-8, -1, 2, 12],
            vec![],
            vec![-6, 9],
            vec![-6, 9],
        ],
    };
    let member = |y: i32, x: i16| {
        usize::try_from(y - i32::from(cache.top))
            .ok()
            .and_then(|i| cache.rows.get(i))
            .is_some_and(|row| row.chunks_exact(2).any(|p| x >= p[0] && x < p[1]))
    };
    for pen_h in 0..=4usize {
        for pen_w in 0..=4i16 {
            let inset = cache
                .rows
                .iter()
                .map(|row| super::TrapDispatcher::inset_region_row(row, pen_w))
                .collect::<Vec<_>>();
            let frame = gpu_region_frame_rows(&cache, &inset, pen_h, pen_w).unwrap();
            for y in -3..4 {
                for x in -10..15i16 {
                    let inside = (-(pen_h as i32)..=pen_h as i32)
                        .all(|dy| (-pen_w..=pen_w).all(|dx| member(y + dy, x + dx)));
                    let expected = member(y, x) && !inside;
                    let actual = frame.rows[(y + 3) as usize]
                        .chunks_exact(2)
                        .any(|p| x >= p[0] && x < p[1]);
                    assert_eq!(actual, expected, "pen={pen_h},{pen_w};point={x},{y}");
                }
            }
        }
    }
    let malformed = RegionMembershipCache {
        top: 0,
        rows: vec![vec![0, 4, 6]],
    };
    assert!(gpu_region_frame_rows(&malformed, &[vec![]], 1, 1).is_none());
}

fn gpu_curve_rows(
    top: i16,
    left: i16,
    outer: &[(i16, i16)],
    inner_top: i16,
    inner_left: i16,
    inner: &[(i16, i16)],
    frame: bool,
) -> super::quickdraw::RegionMembershipCache {
    let rows = outer
        .iter()
        .enumerate()
        .map(|(y, &(l, r))| {
            let row = if l < r {
                vec![left + l, left + r]
            } else {
                vec![]
            };
            if frame {
                if let Some(&(li, ri)) =
                    usize::try_from(i32::from(top) + y as i32 - i32::from(inner_top))
                        .ok()
                        .and_then(|i| inner.get(i))
                {
                    if li < ri {
                        return crate::quickdraw::raster::region_rows::difference_rows(
                            &row,
                            &[inner_left + li, inner_left + ri],
                        );
                    }
                }
            }
            row
        })
        .collect();
    super::quickdraw::RegionMembershipCache { top, rows }
}

fn pen_dimensions_valid((height, width): (i16, i16), rect: &Rect) -> bool {
    height >= 0
        && width >= 0
        && rect.top.checked_add(height).is_some()
        && rect.bottom.checked_sub(height).is_some()
        && rect.left.checked_add(width).is_some()
        && rect.right.checked_sub(width).is_some()
}

use std::sync::OnceLock;
static TRACE_MENU_REDRAWS: OnceLock<bool> = OnceLock::new();
static TRACE_DIALOG_DRAW: OnceLock<bool> = OnceLock::new();
static TRACE_DIALOG_TEXT: OnceLock<bool> = OnceLock::new();
static TRACE_LARGE_SHAPES: OnceLock<bool> = OnceLock::new();
static TRACE_ALL_SHAPES: OnceLock<bool> = OnceLock::new();

fn trace_menu_redraw_enabled() -> bool {
    *TRACE_MENU_REDRAWS.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_MENU_REDRAWS").is_some())
}

fn trace_dialog_draw_enabled() -> bool {
    *TRACE_DIALOG_DRAW.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_DIALOG_DRAW").is_some())
}

fn trace_dialog_text_enabled() -> bool {
    *TRACE_DIALOG_TEXT.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_DIALOG_TEXT").is_some())
}

fn trace_large_shapes_enabled() -> bool {
    *TRACE_LARGE_SHAPES.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_LARGE_SHAPES").is_some())
}

/// Log EVERY rect op (not just large ones). The large-shapes gate fires
/// only on width/height >= 200 or area >= 40k.
fn trace_all_shapes_enabled() -> bool {
    *TRACE_ALL_SHAPES.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_SHAPES_ALL").is_some())
}

fn shape_palette_index_for_rgb(rgb: [u16; 3], pixel_size: u16, clut: &[[u16; 3]; 256]) -> u8 {
    // Color QuickDraw maps RGB colors through the destination GDevice's
    // inverse table. The default 4-bit NewGWorld table uses ROM propagation
    // and tie-breaking, which can differ from a fresh Euclidean CLUT search.
    //
    // Inside Macintosh: Imaging With QuickDraw 1994, pp. 4-82 and 6-30
    if pixel_size == 4 && super::dispatch::TrapDispatcher::uses_standard_mac_4bpp_gworld_clut(clut)
    {
        return super::dispatch::TrapDispatcher::standard_mac_4bpp_gworld_color2index(
            rgb[0], rgb[1], rgb[2],
        );
    }
    super::pict::closest_clut_index(rgb[0], rgb[1], rgb[2], clut)
}

fn indexed_shape_color_index(
    port_pixel: u32,
    effective_rgb: (u16, u16, u16),
    pixel_size: u16,
    clut: &[[u16; 3]; 256],
    port_pixel_is_resolved: bool,
    generated_rgb: bool,
) -> u8 {
    if generated_rgb || !port_pixel_is_resolved {
        let (r, g, b) = effective_rgb;
        shape_palette_index_for_rgb([r, g, b], pixel_size, clut)
    } else {
        (port_pixel as u8) & ((1u16 << pixel_size) - 1) as u8
    }
}

/// The RGB of the ColorSpec whose `value` field is `wanted_value`, if the
/// table has one: the entry at that ordinal is tried first (index-addressed
/// tables), then the table is scanned (device tables carry client IDs in
/// `value`). The table is fetched into a stack buffer with one bulk read;
/// the scan used to issue a bus read per entry, and it runs for every shape.
#[allow(dead_code)]
fn ctab_rgb_for_value(bus: &MacMemoryBus, ctab_handle: u32, wanted_value: u8) -> Option<[u16; 3]> {
    let mut buf = [0u8; 256 * 8];
    let entries = ctab_entries_into(bus, ctab_handle, &mut buf)?;
    ctab_entries_rgb_for_value(entries, wanted_value)
}

/// The ColorSpec entries of a color table (8 bytes each: value, r, g, b),
/// read in one bulk transfer into a caller-supplied stack buffer.
fn ctab_entries_into<'a>(
    bus: &MacMemoryBus,
    ctab_handle: u32,
    buf: &'a mut [u8; 256 * 8],
) -> Option<&'a [u8]> {
    if ctab_handle == 0 {
        return None;
    }
    let ctab = bus.read_long(ctab_handle);
    if ctab == 0 {
        return None;
    }
    let byte_len = (usize::from(bus.read_word(ctab + 6).min(255)) + 1) * 8;
    bus.read_bytes_into(ctab + 8, &mut buf[..byte_len]);
    Some(&buf[..byte_len])
}

fn ctab_entries_rgb_for_value(entries: &[u8], wanted_value: u8) -> Option<[u16; 3]> {
    let rgb = |entry: &[u8]| {
        [
            u16::from_be_bytes([entry[2], entry[3]]),
            u16::from_be_bytes([entry[4], entry[5]]),
            u16::from_be_bytes([entry[6], entry[7]]),
        ]
    };
    let matches =
        |entry: &[u8]| u16::from_be_bytes([entry[0], entry[1]]) == u16::from(wanted_value);
    let ordinal = usize::from(wanted_value);
    if let Some(entry) = entries.chunks_exact(8).nth(ordinal) {
        if matches(entry) {
            return Some(rgb(entry));
        }
    }
    entries
        .chunks_exact(8)
        .find(|entry| matches(entry))
        .map(rgb)
}

fn ctab_uses_noncanonical_black(bus: &MacMemoryBus, ctab_handle: u32) -> bool {
    let mut buf = [0u8; 256 * 8];
    let Some(entries) = ctab_entries_into(bus, ctab_handle, &mut buf) else {
        return false;
    };
    ctab_entries_rgb_for_value(entries, 1) == Some([0, 0, 0])
        && ctab_entries_rgb_for_value(entries, 255) != Some([0, 0, 0])
}

fn trace_menu_probe_points() -> [(&'static str, i16, i16); 2] {
    [("orb", 337, 220), ("enter_ship", 307, 500)]
}

fn trace_menu_rect_intersects(top: i16, left: i16, bottom: i16, right: i16) -> bool {
    const MENU_TOP: i16 = 260;
    const MENU_LEFT: i16 = 120;
    const MENU_BOTTOM: i16 = 390;
    const MENU_RIGHT: i16 = 680;

    top < MENU_BOTTOM && bottom > MENU_TOP && left < MENU_RIGHT && right > MENU_LEFT
}

fn trace_menu_rect_contains_point(
    top: i16,
    left: i16,
    bottom: i16,
    right: i16,
    y: i16,
    x: i16,
) -> bool {
    y >= top && y < bottom && x >= left && x < right
}

fn trace_dialog_rect_intersects(top: i16, left: i16, bottom: i16, right: i16) -> bool {
    const PANE_TOP: i16 = 8;
    const PANE_LEFT: i16 = 353;
    const PANE_BOTTOM: i16 = 148;
    const PANE_RIGHT: i16 = 603;

    top < PANE_BOTTOM && bottom > PANE_TOP && left < PANE_RIGHT && right > PANE_LEFT
}

fn normalize_boolean_transfer_mode(mode: i16) -> i16 {
    match mode {
        0..=7 => mode,
        8..=15 => mode - 8,
        _ => 0,
    }
}

/// A solid all-black pattern sets every bit and a solid all-white pattern
/// clears every bit (`apply_boolean_transfer_1` in srcCopy: the result is
/// the source bit); anything else needs the per-pixel pattern lookup.
fn solid_bit_row_op(pattern: [u8; 8]) -> Option<BitRowOp> {
    if pattern == [0xFF; 8] {
        Some(BitRowOp::Set)
    } else if pattern == [0x00; 8] {
        Some(BitRowOp::Clear)
    } else {
        None
    }
}

fn invert_indexed_pixel(old: u8) -> u8 {
    255 - old
}

#[cfg(test)]
fn apply_boolean_transfer_1(old: bool, mode: i16, source_is_black: bool) -> bool {
    apply_colorized_transfer_1(old, mode, source_is_black, OneBitInks::BLACK_ON_WHITE)
}

/// The bits Color QuickDraw writes for the foreground and background when
/// a port draws into a one-bit destination (`ColorMap`, QDUtil.a). The
/// port's colours still apply there, so `ForeColor(whiteColor)` paints white
/// bits rather than black ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OneBitInks {
    foreground: bool,
    background: bool,
}

impl OneBitInks {
    const BLACK_ON_WHITE: Self = Self {
        foreground: true,
        background: false,
    };

    /// A basic GrafPort (`remapOld1bit`): starting from black on white, with
    /// `colrBit` zero the foreground is cleared when the classic fgColor's
    /// normal bit (bit 0) is clear and the background is set when bkColor's
    /// normal bit is set. Only whiteColor clears that bit, and it is the only
    /// classic value that resolves to RGB white. A negative `colrBit` keeps
    /// the defaults; positive values select the planar separation the ROM
    /// performs for colour printing, which this does not model. Inside
    /// Macintosh Volume I (1985), pp. I-158 and I-173.
    fn for_basic_port(colr_bit: i16, fg_color: (u16, u16, u16), bg_color: (u16, u16, u16)) -> Self {
        const WHITE: (u16, u16, u16) = (0xFFFF, 0xFFFF, 0xFFFF);
        if colr_bit != 0 {
            return Self::BLACK_ON_WHITE;
        }
        Self {
            foreground: fg_color != WHITE,
            background: bg_color != WHITE,
        }
    }

    /// A CGrafPort's fgColor and bkColor already hold pixels resolved for its
    /// one-bit table, so `ColorMap` (QDUtil.a, `DoOneBit`) inks with their low
    /// bits. When two different colours resolve to the same pixel it first
    /// replaces the foreground with the index of the inverted foreground
    /// colour, so the two stay distinguishable.
    fn for_color_port(
        fg_pixel: u8,
        bg_pixel: u8,
        fg_color: (u16, u16, u16),
        bg_color: (u16, u16, u16),
        clut: &[[u16; 3]; 256],
    ) -> Self {
        let mut fg_pixel = fg_pixel;
        if fg_pixel & 1 == bg_pixel & 1 && fg_color != bg_color {
            let (r, g, b) = fg_color;
            fg_pixel = shape_palette_index_for_rgb([!r, !g, !b], 1, clut);
        }
        Self {
            foreground: fg_pixel & 1 != 0,
            background: bg_pixel & 1 != 0,
        }
    }

    /// The bit a solid pattern leaves under `patCopy`: the foreground ink
    /// where the pattern is black, the background ink where it is white.
    fn solid_row_op(self, op: BitRowOp) -> BitRowOp {
        let ink = match op {
            BitRowOp::Set => self.foreground,
            BitRowOp::Clear => self.background,
            BitRowOp::Toggle => return op,
        };
        if ink {
            BitRowOp::Set
        } else {
            BitRowOp::Clear
        }
    }
}

/// `apply_boolean_transfer_1` with the port's colours applied the way
/// Color QuickDraw's 1-bit blitters use FCOLOR and BCOLOR: copy modes write
/// the foreground or background ink, or modes write the foreground where the
/// source is black, bic modes write the background there, and xor modes
/// ignore colour. With black-on-white inks this is the classic transfer.
fn apply_colorized_transfer_1(
    old: bool,
    mode: i16,
    source_is_black: bool,
    inks: OneBitInks,
) -> bool {
    let mode = normalize_boolean_transfer_mode(mode);
    let source_is_black = source_is_black ^ (mode & 4 != 0);
    match mode & 3 {
        0 => {
            if source_is_black {
                inks.foreground
            } else {
                inks.background
            }
        }
        1 => {
            if source_is_black {
                inks.foreground
            } else {
                old
            }
        }
        2 => old ^ source_is_black,
        _ => {
            if source_is_black {
                inks.background
            } else {
                old
            }
        }
    }
}

fn apply_boolean_transfer_8(
    old: u8,
    mode: i16,
    source_is_black: bool,
    fg_idx: u8,
    bg_idx: u8,
) -> u8 {
    let mode = normalize_boolean_transfer_mode(mode);
    let source_is_black = source_is_black ^ (mode & 4 != 0);
    match mode & 3 {
        0 => {
            if source_is_black {
                fg_idx
            } else {
                bg_idx
            }
        }
        1 => {
            if source_is_black {
                fg_idx
            } else {
                old
            }
        }
        2 => {
            if source_is_black {
                invert_indexed_pixel(old)
            } else {
                old
            }
        }
        3 => {
            if source_is_black {
                bg_idx
            } else {
                old
            }
        }
        _ => old,
    }
}

fn apply_boolean_transfer_32(
    old: u32,
    mode: i16,
    source_is_black: bool,
    fg_color: u32,
    bg_color: u32,
) -> u32 {
    let mode = normalize_boolean_transfer_mode(mode);
    let source_is_black = source_is_black ^ (mode & 4 != 0);
    match mode & 3 {
        0 => {
            if source_is_black {
                fg_color
            } else {
                bg_color
            }
        }
        1 => {
            if source_is_black {
                fg_color
            } else {
                old
            }
        }
        2 => {
            if source_is_black {
                !old & 0x00FF_FFFF
            } else {
                old
            }
        }
        3 => {
            if source_is_black {
                bg_color
            } else {
                old
            }
        }
        _ => old,
    }
}

impl super::TrapDispatcher {
    pub(crate) fn draw_rect<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        r: &Rect,
        op: ShapeOp,
    ) {
        {
            let width = i32::from(r.right) - i32::from(r.left);
            let height = i32::from(r.bottom) - i32::from(r.top);
            let area = width.saturating_mul(height);
            let large = width >= 200 || height >= 200 || area >= 40_000;
            let should_trace =
                trace_all_shapes_enabled() || (trace_large_shapes_enabled() && large);
            if should_trace {
                let op_name = match &op {
                    ShapeOp::Paint => "paint",
                    ShapeOp::Frame => "frame",
                    ShapeOp::Erase => "erase",
                    ShapeOp::Invert => "invert",
                    ShapeOp::Fill(_) => "fill",
                    ShapeOp::Glyph(_) => "glyph",
                };
                eprintln!(
                    "[SHAPE] rect op={} rect=({},{}..{},{}) area={} port=${:08X} tick={}",
                    op_name,
                    r.top,
                    r.left,
                    r.bottom,
                    r.right,
                    area,
                    *self.current_port,
                    self.current_tick(),
                );
            }
        }
        let (pen_h, pen_w) = self.pn_size;
        // A frame covers nothing inside the pen-inset rectangle: exactly the
        // pixels the closure below rejects, with the same wrapping arithmetic.
        let hollow = matches!(op, ShapeOp::Frame)
            .then(|| Rect {
                top: r.top.wrapping_add(pen_h),
                left: r.left.wrapping_add(pen_w),
                bottom: r.bottom.wrapping_sub(pen_h),
                right: r.right.wrapping_sub(pen_w),
            })
            .filter(|h| h.top < h.bottom && h.left < h.right);
        self.draw_hollow_shape_with_geometry(cpu, bus, r, op, true, None, None, hollow, |y, x| {
            if y < r.top || y >= r.bottom || x < r.left || x >= r.right {
                return 0;
            }
            let inside = if let ShapeOp::Frame = op {
                y < r.top + pen_h
                    || y >= r.bottom - pen_h
                    || x < r.left + pen_w
                    || x >= r.right - pen_w
            } else {
                true
            };
            if inside {
                255
            } else {
                0
            }
        });
    }

    /// Read polygon vertices from a guest PolyHandle.
    /// PolyRec layout: polySize(2) + polyBBox(8) + polyPoints(4*N)
    /// Inside Macintosh Volume I, I-189
    pub(super) fn read_poly_vertices(
        &self,
        bus: &MacMemoryBus,
        poly_handle: u32,
    ) -> Vec<(i16, i16)> {
        if poly_handle == 0 {
            return vec![];
        }
        let poly_ptr = bus.read_long(poly_handle);
        if poly_ptr == 0 {
            return vec![];
        }
        let size = bus.read_word(poly_ptr) as u32;
        let n_points = size.saturating_sub(10) / 4;
        let mut verts = Vec::with_capacity(n_points as usize);
        for i in 0..n_points {
            let base = poly_ptr + 10 + i * 4;
            let v = bus.read_word(base) as i16;
            let h = bus.read_word(base + 2) as i16;
            verts.push((v, h));
        }
        verts
    }

    /// Draw a filled polygon using scanline edge-intersection (even-odd rule).
    /// Inside Macintosh Volume I, I-190
    pub(super) fn draw_poly<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        poly_handle: u32,
        op: ShapeOp,
    ) {
        let verts = self.read_poly_vertices(bus, poly_handle);
        if verts.len() < 2 {
            return;
        }

        // Read bounding box from PolyRec via single deref of the PolyHandle.
        let poly_ptr = bus.read_long(poly_handle);
        let bbox = Rect {
            top: bus.read_word(poly_ptr + 2) as i16,
            left: bus.read_word(poly_ptr + 4) as i16,
            bottom: bus.read_word(poly_ptr + 6) as i16,
            right: bus.read_word(poly_ptr + 8) as i16,
        };

        if bbox.bottom <= bbox.top || bbox.right <= bbox.left {
            return;
        }

        // Build edge list from consecutive vertex pairs (including closing edge)
        let n = verts.len();
        let mut edges: Vec<(i16, i16, i16, i16)> = Vec::with_capacity(n);
        for i in 0..n {
            let (v0, h0) = verts[i];
            let (v1, h1) = verts[(i + 1) % n];
            if v0 != v1 {
                // Skip horizontal edges — they don't contribute intersections
                edges.push((v0, h0, v1, h1));
            }
        }

        // Precompute edge data for scanline intersection
        // Each edge: (y_min, y_max, x_at_ymin, dx_per_scanline as f32)
        struct Edge {
            y_min: i16,
            y_max: i16,
            x_at_ymin: f32,
            inv_slope: f32,
        }
        let edge_data: Vec<Edge> = edges
            .iter()
            .map(|&(v0, h0, v1, h1)| {
                let (y_min, y_max, x_start) = if v0 < v1 {
                    (v0, v1, h0 as f32)
                } else {
                    (v1, v0, h1 as f32)
                };
                let inv_slope = (h1 as f32 - h0 as f32) / (v1 as f32 - v0 as f32);
                Edge {
                    y_min,
                    y_max,
                    x_at_ymin: x_start,
                    inv_slope,
                }
            })
            .collect();

        // For each scanline, compute edge intersections and fill spans
        let polygon_edges = bus.quickdraw_gpu_renderer.is_some().then(|| {
            edge_data
                .iter()
                .map(|e| {
                    [
                        f32::from(e.y_min),
                        f32::from(e.y_max),
                        e.x_at_ymin,
                        e.inv_slope,
                    ]
                })
                .collect()
        });
        self.draw_generic_shape_with_geometry(
            cpu,
            bus,
            &bbox,
            op,
            false,
            None,
            polygon_edges,
            |y, x| {
                // Count edge crossings to the left of (or at) x using even-odd rule
                let mut crossings = 0u32;
                for edge in &edge_data {
                    if y < edge.y_min || y >= edge.y_max {
                        continue;
                    }
                    let x_intersect = edge.x_at_ymin + (y - edge.y_min) as f32 * edge.inv_slope;
                    if x_intersect <= x as f32 {
                        crossings += 1;
                    }
                }
                if crossings & 1 != 0 {
                    255
                } else {
                    0
                }
            },
        );
    }

    /// Draw an arc (wedge/pie slice) within the bounding rect.
    /// Mac arcs: 0° = 12 o'clock (north), positive = clockwise.
    /// Inside Macintosh Volume I, I-184
    pub(super) fn draw_arc<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        r: &Rect,
        start_angle: i16,
        arc_angle: i16,
        op: ShapeOp,
    ) {
        let width = r.right - r.left;
        let height = r.bottom - r.top;
        if width <= 0 || height <= 0 || arc_angle == 0 {
            return;
        }

        // Normalize angles to 0..360 range
        let mut a_start = start_angle as f64;
        let mut a_extent = arc_angle as f64;
        // Handle negative arc angles (counter-clockwise)
        if a_extent < 0.0 {
            a_start += a_extent;
            a_extent = -a_extent;
        }
        // Clamp extent to 360
        if a_extent > 360.0 {
            a_extent = 360.0;
        }
        // Normalize start into [0, 360)
        a_start = a_start.rem_euclid(360.0);
        let a_end = a_start + a_extent;

        // Convert Mac angle convention (0°=north, CW) to math convention
        // (0°=east, CCW) for atan2-based testing:
        // math_angle = 90 - mac_angle
        // We'll test each pixel by computing its Mac-convention angle from center.

        let cx = (r.left as f64 + r.right as f64) / 2.0;
        let cy = (r.top as f64 + r.bottom as f64) / 2.0;
        let rx = width as f64 / 2.0;
        let ry = height as f64 / 2.0;

        let (pen_h, pen_w) = self.pn_size;

        self.draw_generic_shape(cpu, bus, r, op, false, |y, x| {
            // Check if point is inside the oval
            let dx = (x as f64 - cx + 0.5) / rx;
            let dy = (y as f64 - cy + 0.5) / ry;
            let dist_sq = dx * dx + dy * dy;

            if matches!(op, ShapeOp::Frame) {
                // For frame, check if inside outer oval but outside inner oval
                let inner_rx = rx - pen_w as f64;
                let inner_ry = ry - pen_h as f64;
                if inner_rx <= 0.0 || inner_ry <= 0.0 {
                    if dist_sq > 1.0 {
                        return 0;
                    }
                } else {
                    let idx = (x as f64 - cx + 0.5) / inner_rx;
                    let idy = (y as f64 - cy + 0.5) / inner_ry;
                    let inner_dist = idx * idx + idy * idy;
                    if dist_sq > 1.0 || inner_dist <= 1.0 {
                        return 0;
                    }
                }
            } else if dist_sq > 1.0 {
                return 0;
            }

            // Compute Mac-convention angle: 0°=north, CW
            // atan2 gives angle from east, CCW. Convert:
            // mac_angle = 90 - math_angle = 90 - atan2(dy, dx) in degrees
            // But we need to account for the oval aspect ratio
            let angle = (-(y as f64 - cy + 0.5)).atan2(x as f64 - cx + 0.5);
            let mut mac_angle = 90.0 - angle.to_degrees();
            if mac_angle < 0.0 {
                mac_angle += 360.0;
            }

            // Check if angle is within the arc range
            if mac_angle >= a_start && mac_angle < a_end {
                return 255;
            }
            // Handle wraparound (e.g., arc from 350° to 370° = 350..360 + 0..10)
            if a_end > 360.0 && mac_angle + 360.0 < a_end {
                return 255;
            }
            0
        });
    }

    /// Draw a region using its scanline-encoded data.
    /// Region format (Inside Macintosh Volume I, I-141):
    ///   rgnSize(2) + rgnBBox(8) + [scanline data...]
    /// If rgnSize == 10: rectangular region (just bbox).
    /// If rgnSize > 10: scanline data follows as:
    ///   y(2) x1(2) x2(2) ... 0x7FFF(2)  (pairs toggle inside/outside)
    ///   ...
    ///   0x7FFF(2) (region terminator)
    pub(super) fn draw_rgn<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        rgn_handle: u32,
        op: ShapeOp,
    ) {
        if rgn_handle == 0 {
            return;
        }
        let rgn_ptr = bus.read_long(rgn_handle);
        if rgn_ptr == 0 {
            return;
        }
        let rgn_size = bus.read_word(rgn_ptr) as u32;
        let bbox = Rect {
            top: bus.read_word(rgn_ptr + 2) as i16,
            left: bus.read_word(rgn_ptr + 4) as i16,
            bottom: bus.read_word(rgn_ptr + 6) as i16,
            right: bus.read_word(rgn_ptr + 8) as i16,
        };

        if bbox.bottom <= bbox.top || bbox.right <= bbox.left {
            return;
        }

        if rgn_size <= 10 {
            // Rectangular region — draw as a rect.
            // FrameRgn draws the frame of the bbox; all other verbs fill the
            // interior exactly as the corresponding Rect verb would.
            if matches!(op, ShapeOp::Frame) {
                self.draw_rect(cpu, bus, &bbox, ShapeOp::Frame);
            } else {
                self.draw_rect(cpu, bus, &bbox, op);
            }
            return;
        }

        // Complex (non-rectangular) region: decode the differential scanline
        // data using the same region-membership cache that region_contains_point
        // uses.  The QuickDraw region format is differential: each y-entry
        // specifies a delta that XOR-merges into the running active-span set
        // and persists until the next y-entry changes it.  See IM:I I-142 and
        // build_region_membership_cache in quickdraw.rs for the full parser.
        let cache = Self::build_region_membership_cache(bus, rgn_handle, bbox.top, bbox.bottom);

        // Imaging With QuickDraw (1994), pp. 3-100--3-101 specifies FrameRgn
        // as CopyRgn + InsetRgn(pnSize) + DiffRgn: paint the original region
        // minus its inset, never the whole interior.  InsetRgn's horizontal
        // erosion shrinks every span; its vertical erosion intersects the
        // neighbouring rows.  Computing that membership here avoids temporary
        // guest handles while retaining the documented geometry.
        if matches!(op, ShapeOp::Frame) {
            let Some(cache) = cache else {
                return;
            };
            let pen_h = self.pn_size.0.max(0) as i32;
            let pen_w = self.pn_size.1.max(0);
            let inset_rows = cache
                .rows
                .iter()
                .map(|row| Self::inset_region_row(row, pen_w))
                .collect::<Vec<_>>();
            let top = i32::from(bbox.top);
            let bottom = i32::from(bbox.bottom);

            let shape_rows = bus
                .quickdraw_gpu_renderer
                .prefers_precomputed_raster()
                .then(|| gpu_region_frame_rows(&cache, &inset_rows, pen_h as usize, pen_w))
                .flatten();
            self.draw_generic_shape_with_geometry(
                cpu,
                bus,
                &bbox,
                op,
                false,
                shape_rows,
                None,
                |y, x| {
                    let row = i32::from(y) - top;
                    if row < 0
                        || row >= cache.rows.len() as i32
                        || !Self::endpoints_contain_point(&cache.rows[row as usize], x)
                    {
                        return 0;
                    }

                    // A zero-sized pen draws no frame, matching the rectangular
                    // shape paths. Otherwise this is membership in the region
                    // produced by InsetRgn(rgn, pnSize.h, pnSize.v).
                    if pen_h == 0 && pen_w == 0 {
                        return 0;
                    }
                    let first_source_y = i32::from(y) - pen_h;
                    let last_source_y = i32::from(y) + pen_h;
                    let inside_inset = first_source_y >= top
                        && last_source_y < bottom
                        && (first_source_y..=last_source_y).all(|source_y| {
                            Self::endpoints_contain_point(&inset_rows[(source_y - top) as usize], x)
                        });
                    if inside_inset {
                        0
                    } else {
                        255
                    }
                },
            );
            return;
        }

        let shape_rows = bus
            .quickdraw_gpu_renderer
            .prefers_precomputed_raster()
            .then(|| {
                cache
                    .as_ref()
                    .filter(|c| c.rows.iter().map(Vec::len).sum::<usize>() <= 1_048_576)
                    .map(|c| super::quickdraw::RegionMembershipCache {
                        top: c.top,
                        rows: c.rows.clone(),
                    })
            })
            .flatten();
        self.draw_generic_shape_with_geometry(
            cpu,
            bus,
            &bbox,
            op,
            false,
            shape_rows,
            None,
            |y, x| {
                if let Some(c) = &cache {
                    let row = (y - c.top) as usize;
                    if row < c.rows.len() && Self::endpoints_contain_point(&c.rows[row], x) {
                        return 255;
                    }
                    return 0;
                }
                // Cache build failed: fall back to filled bbox so the trap still
                // produces visible output rather than silently doing nothing.
                255
            },
        );
    }

    #[inline]
    pub(crate) fn compute_oval_spans(width: i16, height: i16) -> Vec<(i16, i16)> {
        spans::compute_oval_spans(width, height)
    }

    pub(super) fn draw_oval<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        r: &Rect,
        op: ShapeOp,
    ) {
        let (pen_h, pen_w) = self.pn_size;
        let width = r.right - r.left;
        let height = r.bottom - r.top;
        if width <= 0 || height <= 0 {
            return;
        }

        let spans = Self::compute_oval_spans(width, height);
        let r_inset = Rect {
            top: r.top + pen_h,
            left: r.left + pen_w,
            bottom: r.bottom - pen_h,
            right: r.right - pen_w,
        };
        let spans_inset =
            Self::compute_oval_spans(r_inset.right - r_inset.left, r_inset.bottom - r_inset.top);

        let shape_rows = bus.quickdraw_gpu_renderer.prefers_precomputed_raster().then(|| {
            gpu_curve_rows(
                r.top,
                r.left,
                &spans,
                r_inset.top,
                r_inset.left,
                &spans_inset,
                matches!(op, ShapeOp::Frame),
            )
        });
        self.draw_generic_shape_with_geometry(cpu, bus, r, op, false, shape_rows, None, |y, x| {
            let idx = (y - r.top) as usize;
            if idx >= spans.len() {
                return 0;
            }
            let (l_rel, r_rel) = spans[idx];
            let (l, r_edge) = (r.left + l_rel, r.left + r_rel);
            if x < l || x >= r_edge {
                return 0;
            }
            let inside = if let ShapeOp::Frame = op {
                let idx_in = (y - r_inset.top) as usize;
                if idx_in >= spans_inset.len() {
                    return 255;
                }
                let (li_rel, ri_rel) = spans_inset[idx_in];
                let (li, ri) = (r_inset.left + li_rel, r_inset.left + ri_rel);
                x < li || x >= ri
            } else {
                true
            };
            if inside {
                255
            } else {
                0
            }
        });
    }

    #[inline]
    pub(crate) fn compute_rrect_spans(r: &Rect, ow: i16, oh: i16) -> Vec<(i16, i16)> {
        spans::compute_rrect_spans(r, ow, oh)
    }

    pub(super) fn draw_round_rect<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        r: &Rect,
        ow: i16,
        oh: i16,
        op: ShapeOp,
    ) {
        let (pen_h, pen_w) = self.pn_size;

        if r.right <= r.left || r.bottom <= r.top {
            return;
        }

        let spans = Self::compute_rrect_spans(r, ow, oh);

        let r_inset = Rect {
            top: r.top + pen_h,
            left: r.left + pen_w,
            bottom: r.bottom - pen_h,
            right: r.right - pen_w,
        };
        let spans_inset = Self::compute_rrect_spans(&r_inset, ow - 2 * pen_w, oh - 2 * pen_h);

        let shape_rows = bus.quickdraw_gpu_renderer.prefers_precomputed_raster().then(|| {
            gpu_curve_rows(
                r.top,
                0,
                &spans,
                r_inset.top,
                0,
                &spans_inset,
                matches!(op, ShapeOp::Frame),
            )
        });
        self.draw_generic_shape_with_geometry(cpu, bus, r, op, false, shape_rows, None, |y, x| {
            let idx = (i32::from(y) - i32::from(r.top)) as usize;
            if idx >= spans.len() {
                return 0;
            }
            let (l, r_edge) = spans[idx];
            if x < l || x >= r_edge {
                return 0;
            }

            let inside = if let ShapeOp::Frame = op {
                let idx_in = (i32::from(y) - i32::from(r_inset.top)) as usize;
                if idx_in >= spans_inset.len() || y < r_inset.top || y >= r_inset.bottom {
                    return 255;
                }
                let (li, ri) = spans_inset[idx_in];
                x < li || x >= ri
            } else {
                true
            };
            if inside {
                255
            } else {
                0
            }
        });
    }

    /// QuickDraw-accurate line drawing.
    /// Based on original QuickDraw DrawLine.a source code.
    /// Uses fixed-point arithmetic matching FixRatio(dh,dv).
    /// Inside Macintosh Volume I, I-170 (LineTo)
    pub(super) fn draw_line<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        x1: i16,
        y1: i16,
        x2: i16,
        y2: i16,
    ) -> Result<()> {
        // Handle single point case
        if x1 == x2 && y1 == y2 {
            let r = Rect {
                top: y1,
                left: x1,
                bottom: y1 + self.pn_size.0,
                right: x1 + self.pn_size.1,
            };
            self.draw_rect(cpu, bus, &r, ShapeOp::Paint);
            return Ok(());
        }

        // The pen covers the union of its positions along a straight line.
        // Draw that coverage once, including in patXor mode: applying the
        // transfer mode separately at overlapping pen positions would invert
        // those pixels more than once. Inside Macintosh Volume I, I-149, I-157.
        if x1 == x2 {
            let (top, bottom) = if y1 <= y2 { (y1, y2) } else { (y2, y1) };
            let r = Rect {
                top,
                left: x1,
                bottom: bottom.saturating_add(self.pn_size.0),
                right: x1.saturating_add(self.pn_size.1),
            };
            self.draw_rect(cpu, bus, &r, ShapeOp::Paint);
            return Ok(());
        }

        if y1 == y2 {
            let (left, right) = if x1 <= x2 { (x1, x2) } else { (x2, x1) };
            let r = Rect {
                top: y1,
                left,
                bottom: y1.saturating_add(self.pn_size.0),
                right: right.saturating_add(self.pn_size.1),
            };
            self.draw_rect(cpu, bus, &r, ShapeOp::Paint);
            return Ok(());
        }

        // Dual-axis fixed-point DDA with slope/2 offset
        let (sx, sy, ex, ey) = if y1 <= y2 {
            (x1 as i32, y1 as i32, x2 as i32, y2 as i32)
        } else {
            (x2 as i32, y2 as i32, x1 as i32, y1 as i32)
        };

        let dh = (ex - sx).abs();
        let dv = ey - sy; // Always >= 0 after sort
        let x_dir: i32 = if ex > sx { 1 } else { -1 };

        if dv >= dh {
            // Primarily vertical - iterate over Y, step X with slope
            let slope: i32 = if dv != 0 {
                let num = ((ex - sx) as i64) << 16;
                let den = dv as i64;
                ((num + (den / 2)) / den) as i32
            } else {
                0
            };

            // Initialize with 0.5 fractional offset + slope/2 centering
            let mut x_fp: i32 = (sx << 16) | 0x8000;
            x_fp += slope >> 1;

            for y in sy..=ey {
                let x = x_fp >> 16;
                let r = Rect {
                    top: y as i16,
                    left: x as i16,
                    bottom: y as i16 + self.pn_size.0,
                    right: x as i16 + self.pn_size.1,
                };
                self.draw_rect(cpu, bus, &r, ShapeOp::Paint);
                x_fp += slope;
            }
        } else {
            // Primarily horizontal - iterate over X, step Y with slope
            let num = (dv as i64) << 16;
            let den = dh as i64;
            let slope: i32 = ((num + (den / 2)) / den) as i32;

            // Initialize with 0.5 fractional offset + slope/2 centering
            let mut y_fp: i32 = (sy << 16) | 0x8000;
            y_fp += slope >> 1;
            let mut x = sx;

            for _ in 0..=dh {
                let y = y_fp >> 16;
                let r = Rect {
                    top: y as i16,
                    left: x as i16,
                    bottom: y as i16 + self.pn_size.0,
                    right: x as i16 + self.pn_size.1,
                };
                self.draw_rect(cpu, bus, &r, ShapeOp::Paint);
                x += x_dir;
                y_fp += slope;
            }
        }

        Ok(())
    }

    /// The coverage of the `count` pixels from `start` of a glyph row whose
    /// coverage from `left` is `row`, into `out`.
    fn glyph_run_coverage(
        row: &[Option<u8>],
        left: i16,
        start: i16,
        count: usize,
        out: &mut [u8],
    ) {
        let first = (i32::from(start) - i32::from(left)) as usize;
        for (dst, alpha) in out[..count].iter_mut().zip(&row[first..first + count]) {
            *dst = alpha.unwrap_or(0);
        }
    }

    /// Draw a clipped, transfer-mode-aware shape. The `coverage_at`
    /// closure returns 0..=255 alpha for each (y, x) in the shape's
    /// bounding rect:
    ///   - 0 → pixel is outside the shape (skipped)
    ///   - 255 → pixel is fully inside (written through the normal
    ///     boolean transfer-mode path for Paint/Frame/Erase/Fill/Invert)
    ///   - 1..=254 → ONLY meaningful for ShapeOp::Glyph on 8bpp
    ///     destinations, where it blends foreground → background and
    ///     writes the nearest CLUT index; other ops and 1bpp paths
    ///     threshold at >=128.
    ///
    /// Non-text shape callers should return 0 or 255 — their geometry
    /// is binary by nature. Only the text-render path exercises the
    /// full 8-bit gradient produced by fontdue's hinted rasteriser.
    pub(super) fn draw_generic_shape<C: CpuOps, F>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        r: &Rect,
        op: ShapeOp,
        full_rect_coverage: bool,
        coverage_at: F,
    ) where
        F: Fn(i16, i16) -> u8,
    {
        self.draw_generic_shape_with_geometry(
            cpu,
            bus,
            r,
            op,
            full_rect_coverage,
            None,
            None,
            coverage_at,
        );
    }

    #[inline(always)]
    fn draw_generic_shape_with_geometry<C: CpuOps, F>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        r: &Rect,
        op: ShapeOp,
        full_rect_coverage: bool,
        shape_rows: Option<super::quickdraw::RegionMembershipCache>,
        polygon_edges: Option<Vec<[f32; 4]>>,
        coverage_at: F,
    ) where
        F: Fn(i16, i16) -> u8,
    {
        self.draw_hollow_shape_with_geometry(
            cpu,
            bus,
            r,
            op,
            full_rect_coverage,
            shape_rows,
            polygon_edges,
            None,
            coverage_at,
        );
    }

    /// `draw_generic_shape_with_geometry` for a shape known to cover nothing
    /// inside `hollow`: on the rows it spans, the per-pixel scan skips that
    /// rectangle's columns before any clip or coverage test.
    fn draw_hollow_shape_with_geometry<C: CpuOps, F>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        r: &Rect,
        op: ShapeOp,
        full_rect_coverage: bool,
        shape_rows: Option<super::quickdraw::RegionMembershipCache>,
        polygon_edges: Option<Vec<[f32; 4]>>,
        hollow: Option<Rect>,
        coverage_at: F,
    ) where
        F: Fn(i16, i16) -> u8,
    {
        self.draw_generic_shape_pixels(cpu, bus, r, op, full_rect_coverage, shape_rows, polygon_edges, hollow, coverage_at);
        if let Some(mut p) = bus.presentation.as_mut() {
            p.dimming_text = None;
        }
    }

    fn draw_generic_shape_pixels<C: CpuOps, F>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        r: &Rect,
        op: ShapeOp,
        full_rect_coverage: bool,
        shape_rows: Option<super::quickdraw::RegionMembershipCache>,
        polygon_edges: Option<Vec<[f32; 4]>>,
        hollow: Option<Rect>,
        coverage_at: F,
    ) where
        F: Fn(i16, i16) -> u8,
    {
        // HidePen decrements pn_vis below 0 to suppress ALL QuickDraw
        // drawing through StdRect / StdOval / StdRRect / StdLine /
        // StdText (frame/paint/erase/invert/fill + glyph) until the
        // matching ShowPen restores it. Inside Macintosh Volume I,
        // I-169 (HidePen).
        if self.pn_vis < 0
            && matches!(
                op,
                ShapeOp::Paint
                    | ShapeOp::Frame
                    | ShapeOp::Invert
                    | ShapeOp::Erase
                    | ShapeOp::Fill(_)
                    | ShapeOp::Glyph(_)
            )
        {
            return;
        }
        let a5 = cpu.read_reg(Register::A5);
        let global_ptr = bus.read_long(a5);
        // A code resource called from a PowerPC process has no QuickDraw A5 world.
        let port = match bus.read_long(global_ptr) {
            0 => *self.current_port,
            port => port,
        };

        if trace_dialog_text_enabled()
            && matches!(op, ShapeOp::Glyph(_))
            && port != *self.current_port
        {
            eprintln!(
                "[DIALOG-TEXT] Glyph port mismatch a5_port=${:08X} current_port=${:08X} rect=({},{}..{},{} )",
                port,
                *self.current_port,
                r.top,
                r.left,
                r.bottom,
                r.right,
            );
        }

        // Detect if this is a CGrafPort (portVersion at offset 6 has high bits set)
        let port_version = bus.read_word(port.wrapping_add(6));
        let is_color = (port_version & 0xC000) != 0;

        let (
            pix_base,
            pix_row_bytes,
            pixel_size,
            bounds_top,
            bounds_left,
            bounds_bottom,
            bounds_right,
        ) = if is_color {
            // In a CGrafPort, portPixMap is a handle at offset 2
            let pix_map_handle = bus.read_long(port.wrapping_add(2));
            if pix_map_handle == 0 {
                return;
            }
            let pix_map_ptr = bus.read_long(pix_map_handle);
            if pix_map_ptr == 0 {
                return;
            }

            let base = Self::offscreen_pixmap_base_ptr(bus, pix_map_ptr);
            let row_bytes = (bus.read_word(pix_map_ptr.wrapping_add(4)) & 0x3FFF) as u32;
            let top = bus.read_word(pix_map_ptr.wrapping_add(6)) as i16;
            let left = bus.read_word(pix_map_ptr.wrapping_add(8)) as i16;
            let bottom = bus.read_word(pix_map_ptr.wrapping_add(10)) as i16;
            let right = bus.read_word(pix_map_ptr.wrapping_add(12)) as i16;
            let size = bus.read_word(pix_map_ptr.wrapping_add(32));

            (base, row_bytes, size, top, left, bottom, right)
        } else {
            let base = bus.read_long(port.wrapping_add(2));
            let row_bytes = (bus.read_word(port.wrapping_add(6)) & 0x3FFF) as u32;
            let top = bus.read_word(port.wrapping_add(8)) as i16;
            let left = bus.read_word(port.wrapping_add(10)) as i16;
            let bottom = bus.read_word(port.wrapping_add(12)) as i16;
            let right = bus.read_word(port.wrapping_add(14)) as i16;
            // Generic safety net: a basic GrafPort (port_version & 0xC000
            // == 0) is implicitly 1bpp by Mac OS convention. But if `base`
            // happens to point at an indexed color screen, per-bit set/clear
            // into screen bytes corrupts packed pixels. Inside Macintosh V-122:
            // on a color screen, all GrafPorts displayed at the screen
            // base must use the screen's depth.
            let (screen_base_addr, screen_rb, _, _, screen_ps) = self.screen_mode;
            if matches!(screen_ps, 2 | 4 | 8) && base == screen_base_addr && row_bytes == screen_rb
            {
                (base, row_bytes, screen_ps, top, left, bottom, right)
            } else {
                (base, row_bytes, 1u16, top, left, bottom, right)
            }
        };

        if matches!(op, ShapeOp::Fill(pattern) if pattern == [0xFF; 8])
            && self.fg_color == (0, 0, 0)
            && pix_base == self.screen_mode.0
            && pix_row_bytes == self.screen_mode.1
            && pixel_size == self.screen_mode.4
            && r.top <= 0
            && r.left <= 0
            && r.bottom >= self.screen_mode.3 as i16
            && r.right >= self.screen_mode.2 as i16
            && self.system_task_has_periodic_work(bus)
        {
            self.screen_takeover_active = true;
        }

        // A MakeRGBPat-generated PixPat carries its requested color in
        // the installed pnPixPat/bkPixPat handle. Use that color for
        // color-port pen/background operations while retaining pat1Data
        // as the documented monochrome fallback on 1bpp destinations.
        let generated_pen_rgb = if is_color && matches!(op, ShapeOp::Paint | ShapeOp::Frame) {
            self.makergbpat_colors
                .get(&bus.read_long(port.wrapping_add(58)))
                .copied()
        } else {
            None
        };
        let generated_back_rgb = if is_color && matches!(op, ShapeOp::Erase) {
            self.makergbpat_colors
                .get(&bus.read_long(port.wrapping_add(32)))
                .copied()
        } else {
            None
        };
        // FillC* calls with a MakeRGBPat pattern likewise fill with the
        // pattern's requested color, not the port's resolved fgColor pixel.
        let generated_fill_rgb = if is_color && matches!(op, ShapeOp::Fill(_)) {
            self.generated_fill_rgb
        } else {
            None
        };
        let effective_pn_pat = if generated_pen_rgb.is_some() {
            [0xFF; 8]
        } else {
            self.pn_pat
        };
        let effective_bk_pat = if generated_back_rgb.is_some() {
            [0xFF; 8]
        } else {
            self.bk_pat
        };
        let effective_fg_color = generated_pen_rgb
            .or(generated_back_rgb)
            .or(generated_fill_rgb)
            .unwrap_or(self.fg_color);
        let effective_bg_color = generated_pen_rgb
            .or(generated_back_rgb)
            .or(generated_fill_rgb)
            .unwrap_or(self.bg_color);

        if trace_menu_redraw_enabled()
            && trace_menu_rect_intersects(r.top, r.left, r.bottom, r.right)
        {
            eprintln!(
                "[MENU-REDRAW] Shape {:?} port=${:08X} base=${:08X} rect=({},{}..{},{} )",
                op, port, pix_base, r.top, r.left, r.bottom, r.right,
            );
        }
        if trace_dialog_draw_enabled()
            && !matches!(op, ShapeOp::Glyph(_))
            && trace_dialog_rect_intersects(r.top, r.left, r.bottom, r.right)
        {
            eprintln!(
                "[DIALOG-DRAW] Shape {:?} port=${:08X} rect=({},{}..{},{} )",
                op, port, r.top, r.left, r.bottom, r.right,
            );
        }

        // Read visRgn bounds for clipping (GrafPort offset 24 = visRgn handle)
        let vis_rgn_handle = bus.read_long(port.wrapping_add(24));
        let (mut clip_top, mut clip_left, mut clip_bottom, mut clip_right) = if vis_rgn_handle != 0
        {
            let vis_rgn_ptr = bus.read_long(vis_rgn_handle);
            if vis_rgn_ptr != 0 {
                let vt = bus.read_word(vis_rgn_ptr + 2) as i16;
                let vl = bus.read_word(vis_rgn_ptr + 4) as i16;
                let vb = bus.read_word(vis_rgn_ptr + 6) as i16;
                let vr = bus.read_word(vis_rgn_ptr + 8) as i16;
                (
                    vt.max(bounds_top),
                    vl.max(bounds_left),
                    vb.min(bounds_bottom),
                    vr.min(bounds_right),
                )
            } else {
                (bounds_top, bounds_left, bounds_bottom, bounds_right)
            }
        } else {
            (bounds_top, bounds_left, bounds_bottom, bounds_right)
        };

        // Also intersect with clipRgn (GrafPort offset 28 = clipRgn handle).
        // Real QuickDraw clips to the intersection of portBits.bounds, visRgn, and clipRgn.
        let clip_rgn_handle = bus.read_long(port.wrapping_add(28));
        if clip_rgn_handle != 0 {
            let clip_rgn_ptr = bus.read_long(clip_rgn_handle);
            if clip_rgn_ptr != 0 {
                let ct = bus.read_word(clip_rgn_ptr + 2) as i16;
                let cl = bus.read_word(clip_rgn_ptr + 4) as i16;
                let cb = bus.read_word(clip_rgn_ptr + 6) as i16;
                let cr = bus.read_word(clip_rgn_ptr + 8) as i16;
                clip_top = clip_top.max(ct);
                clip_left = clip_left.max(cl);
                clip_bottom = clip_bottom.min(cb);
                clip_right = clip_right.min(cr);
            }
        }

        let touch_top = r.top.max(clip_top);
        let touch_left = r.left.max(clip_left);
        let touch_bottom = r.bottom.min(clip_bottom);
        let touch_right = r.right.min(clip_right);
        let touched_screen =
            pix_base == self.screen_mode.0 && touch_top < touch_bottom && touch_left < touch_right;
        if touched_screen {
            self.ensure_dialog_background_saved_for_screen_port(bus, port);

            // A large FrameRect is explicit guest-drawn presentation
            // geometry. Remember the outermost such frame so the frontend can
            // correlate it with a retained app-managed CPort instead of
            // assuming that buffer is centered. FrameRect draws its outline
            // "just inside" the supplied rectangle (Inside Macintosh:
            // Imaging With QuickDraw, 1994, p. 3-59), so the rectangle itself
            // is the visible extent; do not expand it by the pen dimensions.
            if matches!(op, ShapeOp::Frame) {
                let width = r.right.saturating_sub(r.left);
                let height = r.bottom.saturating_sub(r.top);
                let (_, _, screen_width, screen_height, _) = self.screen_mode;
                if width >= (screen_width as i16 / 2).max(1)
                    && height >= (screen_height as i16 / 2).max(1)
                    && width < screen_width as i16
                    && height < screen_height as i16
                {
                    let candidate = super::dispatch::ScreenCopyBitsRect {
                        src_top: r.top,
                        src_left: r.left,
                        src_bottom: r.bottom,
                        src_right: r.right,
                        dst_top: r.top,
                        dst_left: r.left,
                        dst_bottom: r.bottom,
                        dst_right: r.right,
                    };
                    let candidate_area = i64::from(width) * i64::from(height);
                    let current_area = if self.last_screen_frame_rect_tick == self.current_tick() {
                        self.last_screen_frame_rect
                            .map(|current| {
                                i64::from(current.dst_right.saturating_sub(current.dst_left))
                                    * i64::from(current.dst_bottom.saturating_sub(current.dst_top))
                            })
                            .unwrap_or(0)
                    } else {
                        0
                    };
                    if self.last_screen_frame_rect_tick != self.current_tick()
                        || candidate_area > current_area
                    {
                        self.last_screen_frame_rect = Some(candidate);
                        self.last_screen_frame_rect_tick = self.current_tick();
                    }
                }
            }
        }

        let vis_region_complex =
            vis_rgn_handle != 0 && Self::region_is_complex(bus, vis_rgn_handle);
        let clip_region_complex =
            clip_rgn_handle != 0 && Self::region_is_complex(bus, clip_rgn_handle);
        let vis_region_cache = if vis_region_complex {
            Self::build_region_membership_cache(bus, vis_rgn_handle, touch_top, touch_bottom)
        } else {
            None
        };
        let clip_region_cache = if clip_region_complex {
            Self::build_region_membership_cache(bus, clip_rgn_handle, touch_top, touch_bottom)
        } else {
            None
        };
        let has_complex_port_clip = vis_region_complex || clip_region_complex;

        // For 8bpp, map fg/bg colors to the destination bitmap's effective CLUT.
        // QuickDraw's Color Manager maintains an inverse color table (ITable)
        // for mapping RGB colors to pixel indices. The ITable is derived
        // from the Color Manager's palette, NOT the live hardware CLUT.
        // Low-level video driver SetEntries (cscSetEntries) updates only
        // the hardware CLUT for palette animation/fading. The Color Manager
        // palette (and thus the ITable) is only updated by high-level
        // SetEntries ($AA3F) and ActivatePalette.
        // Imaging With QuickDraw 1994, p. 4-82
        // Designing Cards and Drivers 3rd Ed. 1992, p. 245-248
        let installed_raw_pixpat = if pixel_size == 8 && is_color {
            let handle = match op {
                ShapeOp::Paint | ShapeOp::Frame => bus.read_long(port.wrapping_add(58)),
                ShapeOp::Erase => bus.read_long(port.wrapping_add(32)),
                _ => 0,
            };
            self.decode_raw_pixpat(bus, handle)
        } else {
            None
        };
        let fg_idx;
        let bg_idx;
        let mut indexed_clut = None;
        let mut one_bit_inks = OneBitInks::BLACK_ON_WHITE;
        if matches!(pixel_size, 2 | 4 | 8) || (pixel_size == 1 && is_color) {
            let resolved_color_fields = self
                .resolved_port_color_fields
                .get(&port)
                .copied()
                .unwrap_or(0);
            let fg_resolved = is_color && (resolved_color_fields & 0x01) != 0;
            let bg_resolved = is_color && (resolved_color_fields & 0x02) != 0;
            let fg_generated = generated_pen_rgb.is_some() || generated_fill_rgb.is_some();
            let bg_generated = generated_back_rgb.is_some() || generated_fill_rgb.is_some();
            let needs_clut = pixel_size == 1
                || installed_raw_pixpat.is_some()
                || fg_generated
                || !fg_resolved
                || bg_generated
                || !bg_resolved;
            if !needs_clut {
                // Both fgColor and bkColor are already resolved destination
                // pixel indices and no PixPat or 1bpp ink derivation needs the
                // ColorTable. Read the port fields directly without decoding a
                // 256-entry CLUT on every glyph or shape.
                let mask = ((1u16 << pixel_size) - 1) as u8;
                fg_idx = (bus.read_long(port + 80) as u8) & mask;
                bg_idx = (bus.read_long(port + 84) as u8) & mask;
            } else {
                let is_screen_port = pix_base == self.screen_mode.0
                    && pix_row_bytes == self.screen_mode.1
                    && pixel_size == self.screen_mode.4;
                // Screen palette matching is already resolved by the Color Manager.
                // Inspect guest ColorTables only for offscreen ports.
                let port_clut = if is_screen_port {
                    self.screen_port_matching_clut()
                } else {
                    let current_ctab_handle = if port == *self.current_port {
                        self.current_gdevice_ctab_handle(bus)
                    } else {
                        0
                    };
                    if current_ctab_handle != 0
                        && ctab_uses_noncanonical_black(bus, current_ctab_handle)
                    {
                        self.read_ctab_handle_clut(bus, current_ctab_handle)
                    } else {
                        let port_ctab_handle = if is_color {
                            let pix_map_handle = bus.read_long(port.wrapping_add(2));
                            if pix_map_handle != 0 {
                                let pix_map_ptr = bus.read_long(pix_map_handle);
                                if pix_map_ptr != 0 {
                                    bus.read_long(pix_map_ptr.wrapping_add(42))
                                } else {
                                    0
                                }
                            } else {
                                0
                            }
                        } else {
                            0
                        };
                        self.read_port_clut(bus, port_ctab_handle)
                    }
                };
                indexed_clut = Some(port_clut);
                // A CGrafPort stores the already-resolved destination pixel in
                // fgColor/bkColor. Applications may edit those fields directly,
                // while rgbFgColor/rgbBkColor retain the logical colors. Re-running
                // the RGB inverse lookup here loses that distinction, especially
                // while an indexed palette is being animated. Generated RGB pixel
                // patterns are the exception because their color does not come
                // from the port fields.
                // Inside Macintosh Volume V, pp. V-48 and V-163
                fg_idx = indexed_shape_color_index(
                    bus.read_long(port + 80),
                    effective_fg_color,
                    pixel_size,
                    &port_clut,
                    fg_resolved,
                    fg_generated,
                );
                bg_idx = indexed_shape_color_index(
                    bus.read_long(port + 84),
                    effective_bg_color,
                    pixel_size,
                    &port_clut,
                    bg_resolved,
                    bg_generated,
                );
                if pixel_size == 1 {
                    one_bit_inks = OneBitInks::for_color_port(
                        fg_idx,
                        bg_idx,
                        effective_fg_color,
                        effective_bg_color,
                        &port_clut,
                    );
                }
            }
        } else {
            fg_idx = 255;
            bg_idx = 0;
            if pixel_size == 1 {
                one_bit_inks = OneBitInks::for_basic_port(
                    bus.read_word(port.wrapping_add(88)) as i16,
                    self.fg_color,
                    self.bg_color,
                );
            }
        }

        // A disabled pane is dimmed by painting it with a gray pattern in
        // patBic, which clears the destination wherever the pattern has a
        // bit (Inside Macintosh Volume I, I-157). The guest pixels follow
        // that exactly. Presented text keeps its outline instead and is
        // drawn at the strength the pattern leaves, so a stroke or a dot
        // narrower than the pattern's cells does not vanish.
        if pixel_size == 8
            && pix_base == self.screen_mode.0
            && matches!(op, ShapeOp::Paint)
            && normalize_boolean_transfer_mode(self.pn_mode) == 3
            && installed_raw_pixpat.is_none()
            && generated_pen_rgb.is_none()
        {
            // The pattern is aligned to the port's local coordinates, and
            // screen pixel (x, y) is local (x + left, y + top) of the port's
            // bounds; record which screen pixels of each 8x8 tile it clears.
            let mut cleared = 0u64;
            for row in 0..8i16 {
                for col in 0..8i16 {
                    // Wrapping keeps the low three bits, all the alignment
                    // needs, for bounds near the ends of the i16 range.
                    let pattern_row =
                        effective_pn_pat[row.wrapping_add(bounds_top).rem_euclid(8) as usize];
                    if pattern_row & (1 << (7 - col.wrapping_add(bounds_left).rem_euclid(8))) != 0 {
                        cleared |= 1 << (row * 8 + col);
                    }
                }
            }
            if (1..64).contains(&cleared.count_ones()) {
                if let Some(mut p) = bus.presentation.as_mut() {
                    p.dimming_text = Some(crate::memory::presentation::DimmingPaint {
                        background: bg_idx,
                        cleared,
                    });
                }
            }
        }

        if (bus.quickdraw_gpu_renderer.prefers_precomputed_raster() || polygon_edges.is_some())
            && (full_rect_coverage || shape_rows.is_some() || polygon_edges.is_some())
            && (!vis_region_complex || vis_region_cache.is_some())
            && (!clip_region_complex || clip_region_cache.is_some())
            && installed_raw_pixpat.is_none()
            && !matches!(op, ShapeOp::Glyph(_))
            && !(pixel_size == 8 && matches!(op, ShapeOp::Invert) && bus.presentation.is_some())
        {
            let top = r.top.max(clip_top);
            let left = r.left.max(clip_left);
            let bottom = r.bottom.min(clip_bottom);
            let right = r.right.min(clip_right);
            let frame = matches!(op, ShapeOp::Frame);
            let frame_valid = !frame || pen_dimensions_valid(self.pn_size, r);
            if top < bottom
                && left < right
                && frame_valid
                && matches!(pixel_size, 1 | 2 | 4 | 8 | 16 | 32)
            {
                let (pattern, mode) = match op {
                    ShapeOp::Paint | ShapeOp::Frame => (effective_pn_pat, self.pn_mode),
                    ShapeOp::Erase => (effective_bk_pat, 0),
                    ShapeOp::Fill(pattern) => (pattern, 0),
                    ShapeOp::Invert => ([0xff; 8], 2),
                    ShapeOp::Glyph(_) => unreachable!(),
                };
                let mask = match pixel_size {
                    32 => 0x00ff_ffff,
                    16 => 0x7fff,
                    depth => (1u32 << depth) - 1,
                };
                let pack = |(r, g, b): (u16, u16, u16)| {
                    if pixel_size == 16 {
                        (u32::from(r >> 11) << 10) | (u32::from(g >> 11) << 5) | u32::from(b >> 11)
                    } else {
                        (u32::from(r >> 8) << 16) | (u32::from(g >> 8) << 8) | u32::from(b >> 8)
                    }
                };
                let mut transfer = [[0; 2]; 2];
                for (bit, entry) in transfer.iter_mut().enumerate() {
                    let map = |old: u32| {
                        if matches!(op, ShapeOp::Invert) {
                            return (!old) & mask;
                        }
                        match pixel_size {
                            1 => u32::from(apply_colorized_transfer_1(
                                old != 0,
                                mode,
                                bit != 0,
                                one_bit_inks,
                            )),
                            2 | 4 | 8 => {
                                u32::from(apply_boolean_transfer_8(
                                    old as u8,
                                    mode,
                                    bit != 0,
                                    fg_idx,
                                    bg_idx,
                                )) & mask
                            }
                            _ => {
                                apply_boolean_transfer_32(
                                    old,
                                    mode,
                                    bit != 0,
                                    pack(effective_fg_color),
                                    pack(effective_bg_color),
                                ) & mask
                            }
                        }
                    };
                    let zero = map(0);
                    *entry = [zero ^ map(mask), zero];
                }
                let gpu_clip = if has_complex_port_clip || shape_rows.is_some() {
                    gpu_shape_clip_rows(
                        [left, top, right, bottom],
                        [
                            vis_region_cache.as_ref(),
                            clip_region_cache.as_ref(),
                            shape_rows.as_ref(),
                        ],
                    )
                    .map(Some)
                } else {
                    Some(None)
                };
                if let Some(clip_rows) = gpu_clip {
                    let command = crate::quickdraw::gpu::QuickDrawGpuCommand {
                        mask: None,
                        clip_rows,
                        polygon_edges: polygon_edges.clone(),
                        area: [
                            i32::from(left),
                            i32::from(top),
                            i32::from(right),
                            i32::from(bottom),
                        ],
                        rect: [
                            i32::from(r.left),
                            i32::from(r.top),
                            i32::from(r.right),
                            i32::from(r.bottom),
                        ],
                        border: (frame && shape_rows.is_none() && polygon_edges.is_none())
                            .then_some([i32::from(self.pn_size.1), i32::from(self.pn_size.0)]),
                        pattern,
                        transfer,
                    };
                    let target = crate::quickdraw::gpu::RasterTarget {
                        base: pix_base,
                        row_bytes: pix_row_bytes,
                        depth: pixel_size,
                        origin: [i32::from(bounds_left), i32::from(bounds_top)],
                    };
                    if crate::quickdraw::gpu::try_rectangle(bus, target, command) {
                        if touched_screen {
                            let rect = (
                                touch_top.saturating_sub(bounds_top),
                                touch_left.saturating_sub(bounds_left),
                                touch_bottom.saturating_sub(bounds_top),
                                touch_right.saturating_sub(bounds_left),
                            );
                            self.refresh_dialog_saved_pixels_after_screen_draw(bus, port, rect);
                            self.refresh_visible_dialog_snapshot_region_for_port(bus, port, rect);
                        }
                        return;
                    }
                }
            }
        }

        // Whole-row 8-bpp rectangular paths (solid and monochrome-patterned
        // Paint/Erase, solid Fill, and Invert). Monochrome draws route through
        // the shared raster core; raw PixPats keep the per-row CLUT lookup
        // until pixel-pattern decoding moves into the shared core. Patterns
        // remain aligned to port coordinates. Inside Macintosh Volume I, I-149
        // and I-157; Imaging With QuickDraw (1994), p. 4-82.
        if pixel_size == 8 && full_rect_coverage && !has_complex_port_clip {
            use crate::quickdraw::raster::paint::{
                paint_rect, ClipRows, Depth, DrawOutcome, Ink, Surface, TransferMode,
            };
            let top = r.top.max(clip_top);
            let left = r.left.max(clip_left);
            let bottom = r.bottom.min(clip_bottom);
            let right = r.right.min(clip_right);
            let bounds = Rect {
                top: bounds_top,
                left: bounds_left,
                bottom: bounds_bottom,
                right: bounds_right,
            };
            let clip_rect = Rect {
                top: clip_top,
                left: clip_left,
                bottom: clip_bottom,
                right: clip_right,
            };
            if installed_raw_pixpat.is_none() {
                let mono_ink = match op {
                    ShapeOp::Paint => Some(Ink {
                        fg: u32::from(fg_idx),
                        bg: u32::from(bg_idx),
                        pattern: effective_pn_pat,
                        mode: TransferMode::from_quickdraw_mode(self.pn_mode),
                        pat_origin: (0, 0),
                    }),
                    ShapeOp::Erase => Some(Ink {
                        fg: u32::from(fg_idx),
                        bg: u32::from(bg_idx),
                        pattern: effective_bk_pat,
                        mode: TransferMode::PatCopy,
                        pat_origin: (0, 0),
                    }),
                    ShapeOp::Fill(pattern) if pattern == [0xFF; 8] || pattern == [0x00; 8] => {
                        Some(Ink {
                            fg: u32::from(fg_idx),
                            bg: u32::from(bg_idx),
                            pattern,
                            mode: TransferMode::PatCopy,
                            pat_origin: (0, 0),
                        })
                    }
                    _ => None,
                };
                let invert_rows = matches!(op, ShapeOp::Invert);
                if (mono_ink.is_some() || invert_rows) && top < bottom && left < right {
                    let dx = (left - bounds_left) as u32;
                    let width = (right - left) as u32;
                    if dx < pix_row_bytes && width <= pix_row_bytes.saturating_sub(dx) {
                        if let Some(ink) = mono_ink {
                            let surface = Surface {
                                base: pix_base,
                                row_bytes: pix_row_bytes,
                                depth: Depth::D8,
                                bounds,
                            };
                            let clip = ClipRows::rectangular(clip_rect);
                            let outcome = paint_rect(
                                bus,
                                &surface,
                                &clip,
                                &ink,
                                *r,
                                &mut self.raster_scratch,
                            );
                            debug_assert!(matches!(outcome, DrawOutcome::Drawn { .. }));
                        } else {
                            for y in top..bottom {
                                let dy = (y - bounds_top) as u32;
                                let addr = pix_base + dy * pix_row_bytes + dx;
                                for offset in 0..width {
                                    bus.invert_screen_byte(addr + offset);
                                }
                            }
                        }
                        let screen_rect = (
                            top.saturating_sub(bounds_top),
                            left.saturating_sub(bounds_left),
                            bottom.saturating_sub(bounds_top),
                            right.saturating_sub(bounds_left),
                        );
                        self.refresh_dialog_saved_pixels_after_screen_draw(bus, port, screen_rect);
                        self.refresh_visible_dialog_snapshot_region_for_port(
                            bus,
                            port,
                            screen_rect,
                        );
                        return;
                    }
                }
            } else if matches!(op, ShapeOp::Paint | ShapeOp::Erase) && top < bottom && left < right
            {
                let dx = (left - bounds_left) as u32;
                let width = (right - left) as u32;
                if dx < pix_row_bytes && width <= pix_row_bytes.saturating_sub(dx) {
                    if let (Some(pixpat), Some(dst_clut)) =
                        (installed_raw_pixpat.as_ref(), indexed_clut.as_ref())
                    {
                        let mut raw_indices = [None; 256];
                        for y in top..bottom {
                            let dy = (y - bounds_top) as u32;
                            let addr = pix_base + dy * pix_row_bytes + dx;
                            let mut row = bus.read_bytes(addr, width as usize);
                            let mut has_source = false;
                            for (offset, pixel) in row.iter_mut().enumerate() {
                                let x = (i32::from(left) + offset as i32) as i16;
                                if let Some(source_index) =
                                    Self::raw_pixpat_index_at(bus, pixpat, y, x)
                                {
                                    let destination_index = raw_indices[usize::from(source_index)]
                                        .get_or_insert_with(|| {
                                            shape_palette_index_for_rgb(
                                                pixpat.clut[usize::from(source_index)],
                                                pixel_size,
                                                dst_clut,
                                            )
                                        });
                                    *pixel = *destination_index;
                                    has_source = true;
                                }
                            }
                            if has_source {
                                bus.write_bytes(addr, &row);
                            }
                        }
                    }
                    let screen_rect = (
                        top.saturating_sub(bounds_top),
                        left.saturating_sub(bounds_left),
                        bottom.saturating_sub(bounds_top),
                        right.saturating_sub(bounds_left),
                    );
                    self.refresh_dialog_saved_pixels_after_screen_draw(bus, port, screen_rect);
                    self.refresh_visible_dialog_snapshot_region_for_port(bus, port, screen_rect);
                    return;
                }
            }
        }

        // Whole-row 1bpp paths. On a monochrome port the per-pixel arm
        // below reads and writes a byte per PIXEL; the ops that reduce to
        // "set", "clear" or "toggle" every bit of the clipped rect --
        // Erase with a solid pattern, srcCopy Paint/Fill with a solid
        // pattern, and Invert (mode 2 with a black source, i.e. `!old`) --
        // route through the shared 1-bpp row kernel.
        if pixel_size == 1 && full_rect_coverage && !has_complex_port_clip {
            let bit_op = match op {
                ShapeOp::Invert => Some(BitRowOp::Toggle),
                ShapeOp::Erase => solid_bit_row_op(self.bk_pat),
                ShapeOp::Fill(pattern) => solid_bit_row_op(pattern),
                ShapeOp::Paint if normalize_boolean_transfer_mode(self.pn_mode) == 0 => {
                    solid_bit_row_op(self.pn_pat)
                }
                _ => None,
            }
            .map(|bit_op| one_bit_inks.solid_row_op(bit_op));
            if let Some(bit_op) = bit_op {
                let top = r.top.max(clip_top);
                let left = r.left.max(clip_left);
                let bottom = r.bottom.min(clip_bottom);
                let right = r.right.min(clip_right);
                if top < bottom && left < right {
                    use crate::quickdraw::raster::paint::{
                        paint_solid_1bpp_rect, ClipRows, Depth, DrawOutcome, Surface,
                    };
                    let surface = Surface {
                        base: pix_base,
                        row_bytes: pix_row_bytes,
                        depth: Depth::D1,
                        bounds: Rect {
                            top: bounds_top,
                            left: bounds_left,
                            bottom: bounds_bottom,
                            right: bounds_right,
                        },
                    };
                    let clip = ClipRows::rectangular(Rect {
                        top: clip_top,
                        left: clip_left,
                        bottom: clip_bottom,
                        right: clip_right,
                    });
                    let outcome = paint_solid_1bpp_rect(
                        bus,
                        &surface,
                        &clip,
                        *r,
                        bit_op,
                        &mut self.raster_scratch,
                    );
                    debug_assert!(matches!(outcome, DrawOutcome::Drawn { .. }));
                    let screen_rect = (
                        top.saturating_sub(bounds_top),
                        left.saturating_sub(bounds_left),
                        bottom.saturating_sub(bounds_top),
                        right.saturating_sub(bounds_left),
                    );
                    self.refresh_dialog_saved_pixels_after_screen_draw(bus, port, screen_rect);
                    self.refresh_visible_dialog_snapshot_region_for_port(bus, port, screen_rect);
                }
                return;
            }
        }

        // Inside Macintosh I, "The GrafPort" (QuickDraw): portBits.bounds
        // establishes local coordinates; visRgn and clipRgn limit drawing.
        // Feed only already-clipped cells to the presentation plane, one run
        // of consecutive pixels per call rather than one call per pixel. Each
        // row's runs go before the row's pixels are drawn, so every glyph
        // pixel still sees its background as it was before the text.
        let glyph_lanes = u32::from(pixel_size / 8);
        let glyph_detail = matches!(pixel_size, 8 | 16 | 32)
            && matches!(op, ShapeOp::Glyph(0 | 1))
            && bus.presentation.is_some();
        let glyph_foreground = {
            let (r, g, b) = effective_fg_color;
            match pixel_size {
                8 => u32::from(fg_idx),
                16 => (u32::from(r >> 11) << 10) | (u32::from(g >> 11) << 5) | u32::from(b >> 11),
                _ => (u32::from(r >> 8) << 16) | (u32::from(g >> 8) << 8) | u32::from(b >> 8),
            }
        };
        if bus.quickdraw_gpu_renderer.prefers_precomputed_raster()
            && matches!(pixel_size, 1 | 2 | 4 | 8 | 16 | 32)
            && (matches!(op, ShapeOp::Glyph(_))
                || (!full_rect_coverage && shape_rows.is_none() && polygon_edges.is_none()))
            && installed_raw_pixpat.is_none()
            && !(pixel_size == 8 && matches!(op, ShapeOp::Invert) && bus.presentation.is_some())
        {
            {
                let (pattern, mode) = match op {
                    ShapeOp::Glyph(mode) => ([255; 8], mode),
                    ShapeOp::Paint | ShapeOp::Frame => (
                        if pixel_size == 1 {
                            self.pn_pat
                        } else {
                            effective_pn_pat
                        },
                        self.pn_mode,
                    ),
                    ShapeOp::Erase => (
                        if pixel_size == 1 {
                            self.bk_pat
                        } else {
                            effective_bk_pat
                        },
                        0,
                    ),
                    ShapeOp::Fill(pattern) => (pattern, 0),
                    ShapeOp::Invert => ([255; 8], 2),
                };
                let (top, left, bottom, right) = (
                    r.top.max(clip_top),
                    r.left.max(clip_left),
                    r.bottom.min(clip_bottom),
                    r.right.min(clip_right),
                );
                let width = (i32::from(right) - i32::from(left)).max(0) as usize;
                let height = (i32::from(bottom) - i32::from(top)).max(0) as usize;
                if width > 0 && height > 0 && width.saturating_mul(height) <= 4_194_304 {
                    let mut cells = Vec::with_capacity(width * height);
                    for y in top..bottom {
                        for x in left..right {
                            let inside = (!vis_region_complex
                                || Self::region_contains_point_cached(
                                    bus,
                                    vis_rgn_handle,
                                    vis_region_cache.as_ref(),
                                    y,
                                    x,
                                ))
                                && (!clip_region_complex
                                    || Self::region_contains_point_cached(
                                        bus,
                                        clip_rgn_handle,
                                        clip_region_cache.as_ref(),
                                        y,
                                        x,
                                    ));
                            cells.push(inside.then(|| coverage_at(y, x)));
                        }
                    }
                    let mask = match pixel_size {
                        32 => 0x00ff_ffff,
                        16 => 0x7fff,
                        d => (1u32 << d) - 1,
                    };
                    let pack = |(r, g, b): (u16, u16, u16)| {
                        if pixel_size == 16 {
                            (u32::from(r >> 11) << 10)
                                | (u32::from(g >> 11) << 5)
                                | u32::from(b >> 11)
                        } else {
                            (u32::from(r >> 8) << 16) | (u32::from(g >> 8) << 8) | u32::from(b >> 8)
                        }
                    };
                    let mut transfer = [[0; 2]; 2];
                    for (bit, entry) in transfer.iter_mut().enumerate() {
                        let map = |old: u32| {
                            if matches!(op, ShapeOp::Invert) {
                                return !old & mask;
                            }
                            match pixel_size {
                                1 if matches!(op, ShapeOp::Glyph(0 | 1))
                                    && effective_fg_color == (65535, 65535, 65535) =>
                                {
                                    0
                                }
                                1 => u32::from(apply_colorized_transfer_1(
                                    old != 0,
                                    mode,
                                    bit != 0,
                                    one_bit_inks,
                                )),
                                2 | 4 | 8 => {
                                    u32::from(apply_boolean_transfer_8(
                                        old as u8,
                                        mode,
                                        bit != 0,
                                        fg_idx,
                                        bg_idx,
                                    )) & mask
                                }
                                _ => {
                                    apply_boolean_transfer_32(
                                        old,
                                        mode,
                                        bit != 0,
                                        pack(effective_fg_color),
                                        pack(effective_bg_color),
                                    ) & mask
                                }
                            }
                        };
                        let zero = map(0);
                        *entry = [zero ^ map(mask), zero];
                    }
                    let command = crate::quickdraw::gpu::QuickDrawGpuCommand {
                        mask: Some(crate::quickdraw::gpu::QuickDrawGpuMask {
                            origin: [i32::from(left), i32::from(top)],
                            size: [width as u32, height as u32],
                            coverage: cells.iter().map(|c| c.unwrap_or(0)).collect(),
                            threshold: MONO_COVERAGE_THRESHOLD,
                            repeat_transfer: false,
                        }),
                        clip_rows: None,
                        polygon_edges: None,
                        area: [
                            i32::from(left),
                            i32::from(top),
                            i32::from(right),
                            i32::from(bottom),
                        ],
                        rect: [
                            i32::from(left),
                            i32::from(top),
                            i32::from(right),
                            i32::from(bottom),
                        ],
                        border: None,
                        pattern,
                        transfer,
                    };
                    let target = crate::quickdraw::gpu::RasterTarget {
                        base: pix_base,
                        row_bytes: pix_row_bytes,
                        depth: pixel_size,
                        origin: [i32::from(bounds_left), i32::from(bounds_top)],
                    };
                    let prepared = crate::quickdraw::gpu::try_rectangle_with_prepare(
                        bus,
                        target,
                        command,
                        |bus| {
                            if !glyph_detail {
                                return;
                            }
                            for (row, cells) in cells.chunks(width).enumerate() {
                                let y = i32::from(top) + row as i32;
                                let mut x = 0;
                                while x < width {
                                    if cells[x].is_none() {
                                        x += 1;
                                        continue;
                                    }
                                    let first = x;
                                    while x < width && cells[x].is_some() {
                                        x += 1;
                                    }
                                    let coverage: Vec<u8> =
                                        cells[first..x].iter().map(|c| c.unwrap()).collect();
                                    let start = i32::from(left) + first as i32;
                                    let address = pix_base
                                        + (y - i32::from(bounds_top)) as u32 * pix_row_bytes
                                        + (start - i32::from(bounds_left)) as u32 * glyph_lanes;
                                    bus.outline_glyph_span(
                                        address,
                                        (start as i16, y as i16),
                                        x - first,
                                        glyph_lanes as usize,
                                        glyph_foreground,
                                        &coverage,
                                    );
                                }
                            }
                        },
                    );
                    if prepared {
                        if touched_screen {
                            let rect = (
                                touch_top.saturating_sub(bounds_top),
                                touch_left.saturating_sub(bounds_left),
                                touch_bottom.saturating_sub(bounds_top),
                                touch_right.saturating_sub(bounds_left),
                            );
                            self.refresh_dialog_saved_pixels_after_screen_draw(bus, port, rect);
                            self.refresh_visible_dialog_snapshot_region_for_port(bus, port, rect);
                        }
                        return;
                    }
                }
            }
        }
        // Color QuickDraw matches pixel-pattern colors against the destination
        // device's inverse table (Imaging With QuickDraw 1994, pp. 4-82,
        // 4-103). Cache only source indices actually drawn: the match remains
        // fixed for this draw, while tiny rectangles avoid 256 unused lookups.
        let mut raw_pixpat_destination_indices = [None; 256];
        // A glyph row's coverage, taken once for the presentation's runs and
        // the row's stores: `None` for a pixel the clip excludes. Use stack
        // storage for typical glyph widths (<= 64 px) to avoid per-character
        // heap allocations.
        const STACK_GLYPH_WIDTH: usize = 64;
        let shape_width = (i32::from(r.right) - i32::from(r.left)).max(0) as usize;
        let mut row_cov_stack = [None; STACK_GLYPH_WIDTH];
        let mut row_cov_heap = if glyph_detail && shape_width > STACK_GLYPH_WIDTH {
            vec![None; shape_width]
        } else {
            Vec::new()
        };
        let row_coverage: &mut [Option<u8>] = if !glyph_detail {
            &mut []
        } else if shape_width <= STACK_GLYPH_WIDTH {
            &mut row_cov_stack[..shape_width]
        } else {
            &mut row_cov_heap[..shape_width]
        };
        let mut run_cov_stack = [0u8; STACK_GLYPH_WIDTH];
        let mut run_cov_heap = if glyph_detail && shape_width > STACK_GLYPH_WIDTH {
            vec![0u8; shape_width]
        } else {
            Vec::new()
        };
        let run_coverage: &mut [u8] = if !glyph_detail {
            &mut []
        } else if shape_width <= STACK_GLYPH_WIDTH {
            &mut run_cov_stack[..shape_width]
        } else {
            &mut run_cov_heap[..shape_width]
        };
        // Pre-resolve 8bpp glyph transfer semantics once outside the row loop
        // (source_is_black is always `true` for ShapeOp::Glyph).
        let glyph_8bpp_transfer: Option<(Option<u8>, bool)> =
            if glyph_detail && pixel_size == 8 && installed_raw_pixpat.is_none() {
                match op {
                    ShapeOp::Glyph(mode) => {
                        let norm = normalize_boolean_transfer_mode(mode);
                        let src_black = (norm & 4) == 0;
                        let transfer = match norm & 3 {
                            0 => (Some(if src_black { fg_idx } else { bg_idx }), false),
                            1 => (src_black.then_some(fg_idx), false),
                            2 => (None, src_black),
                            3 => (src_black.then_some(bg_idx), false),
                            _ => (None, false),
                        };
                        Some(transfer)
                    }
                    _ => None,
                }
            } else {
                None
            };
        let simple_8bpp_glyph_run: Option<(i16, usize)> = if glyph_8bpp_transfer.is_some()
            && !vis_region_complex
            && !clip_region_complex
        {
            let run_left = i32::from(r.left).max(i32::from(clip_left)).max(i32::from(bounds_left));
            let row_end = i64::from(bounds_left) + i64::from(pix_row_bytes);
            let run_right = i64::from(r.right)
                .min(i64::from(clip_right))
                .min(row_end)
                .min(i64::from(i16::MAX) + 1) as i32;
            if run_left < run_right {
                Some((run_left as i16, (run_right - run_left) as usize))
            } else {
                Some((r.left, 0))
            }
        } else {
            None
        };
        for y in r.top..r.bottom {
            if y < clip_top || y >= clip_bottom {
                continue;
            }
            let dy = (y - bounds_top) as u32;
            if let (Some((constant_write, invert_write)), Some((run_left, count))) =
                (glyph_8bpp_transfer, simple_8bpp_glyph_run)
            {
                if count == 0 {
                    continue;
                }
                for i in 0..count {
                    run_coverage[i] = coverage_at(y, run_left.wrapping_add(i as i16));
                }
                let dx = (run_left - bounds_left) as u32;
                let row_addr = pix_base + dy * pix_row_bytes + dx;
                if bus.try_outline_glyph_span_and_write_8bpp(
                    row_addr,
                    (run_left, y),
                    glyph_foreground as u8,
                    &run_coverage[..count],
                    MONO_COVERAGE_THRESHOLD,
                    constant_write,
                    invert_write,
                ) {
                    continue;
                }
                // Fallback (on-screen, observed, or non-identity route): feed
                // `outline_glyph_span` and let the pixel loop below run.
                bus.outline_glyph_span(
                    row_addr,
                    (run_left, y),
                    count,
                    1,
                    glyph_foreground,
                    &run_coverage[..count],
                );
                row_coverage.fill(None);
                let base = (i32::from(run_left) - i32::from(r.left)) as usize;
                for i in 0..count {
                    row_coverage[base + i] = Some(run_coverage[i]);
                }
            } else if glyph_detail {
                let mut row_needs_pixel_loop = glyph_8bpp_transfer.is_none();
                let mut flush_glyph_run = |bus: &mut MacMemoryBus,
                                           row_coverage: &mut [Option<u8>],
                                           run_coverage: &mut [u8],
                                           start: i16,
                                           count: usize| {
                    Self::glyph_run_coverage(row_coverage, r.left, start, count, run_coverage);
                    let dx = (start - bounds_left) as u32;
                    let row_addr = pix_base + dy * pix_row_bytes + dx * glyph_lanes;
                    if let Some((constant_write, invert_write)) = glyph_8bpp_transfer {
                        if bus.try_outline_glyph_span_and_write_8bpp(
                            row_addr,
                            (start, y),
                            glyph_foreground as u8,
                            &run_coverage[..count],
                            MONO_COVERAGE_THRESHOLD,
                            constant_write,
                            invert_write,
                        ) {
                            let base = (i32::from(start) - i32::from(r.left)) as usize;
                            row_coverage[base..base + count].fill(None);
                            return;
                        }
                        row_needs_pixel_loop = true;
                    }
                    bus.outline_glyph_span(
                        row_addr,
                        (start, y),
                        count,
                        glyph_lanes as usize,
                        glyph_foreground,
                        &run_coverage[..count],
                    );
                };
                let mut run: Option<(i16, usize)> = None;
                for x in r.left..r.right {
                    let clipped_in = x >= clip_left
                        && x < clip_right
                        && (!vis_region_complex
                            || Self::region_contains_point_cached(
                                bus,
                                vis_rgn_handle,
                                vis_region_cache.as_ref(),
                                y,
                                x,
                            ))
                        && (!clip_region_complex
                            || Self::region_contains_point_cached(
                                bus,
                                clip_rgn_handle,
                                clip_region_cache.as_ref(),
                                y,
                                x,
                            ));
                    row_coverage[(i32::from(x) - i32::from(r.left)) as usize] =
                        clipped_in.then(|| coverage_at(y, x));
                    let inside = clipped_in
                        && (((x - bounds_left) as u32) + 1) * glyph_lanes <= pix_row_bytes;
                    run = match (inside, run) {
                        (true, Some((start, count))) => Some((start, count + 1)),
                        (true, None) => Some((x, 1)),
                        (false, Some((start, count))) => {
                            flush_glyph_run(bus, row_coverage, run_coverage, start, count);
                            None
                        }
                        (false, None) => None,
                    };
                }
                if let Some((start, count)) = run {
                    flush_glyph_run(bus, row_coverage, run_coverage, start, count);
                }
                if !row_needs_pixel_loop {
                    continue;
                }
            }
            // `hollow` has no coverage, so its columns are skipped before any
            // clip or coverage test on the rows it spans.
            let (skip_left, skip_right) = match hollow {
                Some(h) if !glyph_detail && y >= h.top && y < h.bottom => (h.left, h.right),
                _ => (r.right, r.right),
            };
            for x in r.left..r.right {
                if x >= skip_left && x < skip_right {
                    continue;
                }
                let alpha = if glyph_detail {
                    // The clip and coverage as the runs above took them.
                    let Some(alpha) = row_coverage[(i32::from(x) - i32::from(r.left)) as usize]
                    else {
                        continue;
                    };
                    alpha
                } else {
                    if x < clip_left || x >= clip_right {
                        continue;
                    }
                    if vis_region_complex
                        && !Self::region_contains_point_cached(
                            bus,
                            vis_rgn_handle,
                            vis_region_cache.as_ref(),
                            y,
                            x,
                        )
                    {
                        continue;
                    }
                    if clip_region_complex
                        && !Self::region_contains_point_cached(
                            bus,
                            clip_rgn_handle,
                            clip_region_cache.as_ref(),
                            y,
                            x,
                        )
                    {
                        continue;
                    }
                    coverage_at(y, x)
                };
                if alpha == 0 {
                    continue;
                }
                // 1bpp and 32bpp targets can't represent partial coverage,
                // so reduce antialiased edges back to a binary decision at
                // the 50% threshold. Only 8bpp runs the full alpha path.
                if pixel_size != 8 && alpha < MONO_COVERAGE_THRESHOLD {
                    continue;
                }
                let dx = (x - bounds_left) as u32;

                if pixel_size == 8 {
                    let byte_offset = dy * pix_row_bytes + dx;
                    if dx >= pix_row_bytes {
                        continue;
                    }
                    let addr = pix_base + byte_offset;
                    if let (Some(pixpat), Some(dst_clut)) =
                        (installed_raw_pixpat.as_ref(), indexed_clut.as_ref())
                    {
                        if let Some(source_index) = Self::raw_pixpat_index_at(bus, pixpat, y, x) {
                            let destination_index = raw_pixpat_destination_indices
                                [usize::from(source_index)]
                            .get_or_insert_with(|| {
                                shape_palette_index_for_rgb(
                                    pixpat.clut[usize::from(source_index)],
                                    pixel_size,
                                    dst_clut,
                                )
                            });
                            bus.write_byte(addr, *destination_index);
                        }
                        continue;
                    }
                    match op {
                        ShapeOp::Paint | ShapeOp::Frame => {
                            let source_is_black = effective_pn_pat[y.rem_euclid(8) as usize]
                                & (1 << (7 - x.rem_euclid(8)))
                                != 0;
                            let old = bus.read_byte(addr);
                            let new = apply_boolean_transfer_8(
                                old,
                                self.pn_mode,
                                source_is_black,
                                fg_idx,
                                bg_idx,
                            );
                            bus.write_byte(addr, new);
                        }
                        ShapeOp::Erase => {
                            let source_is_black = effective_bk_pat[y.rem_euclid(8) as usize]
                                & (1 << (7 - x.rem_euclid(8)))
                                != 0;
                            let old = bus.read_byte(addr);
                            let new =
                                apply_boolean_transfer_8(old, 0, source_is_black, fg_idx, bg_idx);
                            bus.write_byte(addr, new);
                        }
                        ShapeOp::Fill(ref p) => {
                            let source_is_black =
                                p[y.rem_euclid(8) as usize] & (1 << (7 - x.rem_euclid(8))) != 0;
                            let old = bus.read_byte(addr);
                            let new =
                                apply_boolean_transfer_8(old, 0, source_is_black, fg_idx, bg_idx);
                            bus.write_byte(addr, new);
                        }
                        ShapeOp::Glyph(mode) => {
                            // systemless bitmap glyphs emit exclusively
                            // {0, 255} coverage (binary mask from the
                            // const decoder). Any non-zero alpha is a fully-set
                            // pixel; route through the normal boolean
                            // transfer mode to keep srcCopy / srcOr /
                            // srcXor / srcBic semantics.
                            if alpha < MONO_COVERAGE_THRESHOLD {
                                continue;
                            }
                            let old = bus.read_byte(addr);
                            let new = apply_boolean_transfer_8(old, mode, true, fg_idx, bg_idx);
                            bus.write_byte(addr, new);
                        }
                        ShapeOp::Invert => bus.invert_screen_byte(addr),
                    }
                } else if matches!(pixel_size, 2 | 4) {
                    let bits = u32::from(pixel_size);
                    let pixels_per_byte = 8 / bits;
                    let byte_col = dx / pixels_per_byte;
                    if byte_col >= pix_row_bytes {
                        continue;
                    }
                    let shift = 8 - bits - (dx % pixels_per_byte) * bits;
                    let index_mask = ((1u16 << pixel_size) - 1) as u8;
                    let addr = pix_base + dy * pix_row_bytes + byte_col;
                    let byte = bus.read_byte(addr);
                    let old = (byte >> shift) & index_mask;
                    let new = match op {
                        ShapeOp::Paint | ShapeOp::Frame => {
                            let source_is_black = effective_pn_pat[y.rem_euclid(8) as usize]
                                & (1 << (7 - x.rem_euclid(8)))
                                != 0;
                            apply_boolean_transfer_8(
                                old,
                                self.pn_mode,
                                source_is_black,
                                fg_idx,
                                bg_idx,
                            )
                        }
                        ShapeOp::Erase => {
                            let source_is_black = effective_bk_pat[y.rem_euclid(8) as usize]
                                & (1 << (7 - x.rem_euclid(8)))
                                != 0;
                            apply_boolean_transfer_8(old, 0, source_is_black, fg_idx, bg_idx)
                        }
                        ShapeOp::Fill(ref p) => {
                            let source_is_black =
                                p[y.rem_euclid(8) as usize] & (1 << (7 - x.rem_euclid(8))) != 0;
                            apply_boolean_transfer_8(old, 0, source_is_black, fg_idx, bg_idx)
                        }
                        ShapeOp::Glyph(mode) => {
                            apply_boolean_transfer_8(old, mode, true, fg_idx, bg_idx)
                        }
                        ShapeOp::Invert => !old,
                    } & index_mask;
                    let field_mask = index_mask << shift;
                    bus.write_byte(addr, (byte & !field_mask) | (new << shift));
                } else if matches!(pixel_size, 16 | 32) {
                    let lanes = u32::from(pixel_size / 8);
                    let byte_offset = dy * pix_row_bytes + dx * lanes;
                    if byte_offset + lanes > (dy + 1) * pix_row_bytes {
                        continue;
                    }
                    let addr = pix_base + byte_offset;
                    let old = if pixel_size == 16 {
                        u32::from(bus.read_word(addr)) & 0x7fff
                    } else {
                        bus.read_long(addr) & 0x00ff_ffff
                    };
                    let (fg_r, fg_g, fg_b) = effective_fg_color;
                    let pack = |r: u16, g: u16, b: u16| {
                        if pixel_size == 16 {
                            (u32::from(r >> 11) << 10)
                                | (u32::from(g >> 11) << 5)
                                | u32::from(b >> 11)
                        } else {
                            (u32::from(r >> 8) << 16) | (u32::from(g >> 8) << 8) | u32::from(b >> 8)
                        }
                    };
                    let fg_color = pack(fg_r, fg_g, fg_b);
                    let (bg_r, bg_g, bg_b) = effective_bg_color;
                    let bg_color = pack(bg_r, bg_g, bg_b);
                    let color = match op {
                        ShapeOp::Paint | ShapeOp::Frame => {
                            let source_is_black = effective_pn_pat[y.rem_euclid(8) as usize]
                                & (1 << (7 - x.rem_euclid(8)))
                                != 0;
                            apply_boolean_transfer_32(
                                old,
                                self.pn_mode,
                                source_is_black,
                                fg_color,
                                bg_color,
                            )
                        }
                        ShapeOp::Erase => {
                            let source_is_black = effective_bk_pat[y.rem_euclid(8) as usize]
                                & (1 << (7 - x.rem_euclid(8)))
                                != 0;
                            apply_boolean_transfer_32(old, 0, source_is_black, fg_color, bg_color)
                        }
                        ShapeOp::Fill(ref p) => {
                            let source_is_black =
                                p[y.rem_euclid(8) as usize] & (1 << (7 - x.rem_euclid(8))) != 0;
                            apply_boolean_transfer_32(old, 0, source_is_black, fg_color, bg_color)
                        }
                        ShapeOp::Glyph(mode) => {
                            apply_boolean_transfer_32(old, mode, true, fg_color, bg_color)
                        }
                        ShapeOp::Invert => !old & 0x00FF_FFFF,
                    };
                    if pixel_size == 16 {
                        bus.write_word(addr, (color & 0x7fff) as u16);
                    } else {
                        bus.write_long(addr, color);
                    }
                } else if pixel_size == 1 {
                    let byte_offset = dy * pix_row_bytes + (dx / 8);
                    if (dx / 8) >= pix_row_bytes {
                        continue;
                    }

                    let bit = 7 - (dx % 8);
                    let addr = pix_base + byte_offset;
                    let b = bus.read_byte(addr);
                    let old = b & (1 << bit) != 0;
                    let (mode, source_is_black) = match op {
                        ShapeOp::Paint | ShapeOp::Frame => (
                            self.pn_mode,
                            self.pn_pat[y.rem_euclid(8) as usize] & (1 << (7 - x.rem_euclid(8)))
                                != 0,
                        ),
                        ShapeOp::Erase => (
                            0,
                            self.bk_pat[y.rem_euclid(8) as usize] & (1 << (7 - x.rem_euclid(8)))
                                != 0,
                        ),
                        ShapeOp::Fill(ref p) => (
                            0,
                            p[y.rem_euclid(8) as usize] & (1 << (7 - x.rem_euclid(8))) != 0,
                        ),
                        ShapeOp::Glyph(mode) => (mode, true),
                        ShapeOp::Invert => (2, true),
                    };
                    // A basic GrafPort can still select white ink on a color
                    // Macintosh. In srcCopy/srcOr text modes, covered glyph
                    // pixels use that foreground even when the destination
                    // BitMap itself is only one bit deep. Otherwise white
                    // text disappears on black offscreen buffers.
                    // Inside Macintosh I, I-173 (ForeColor); Imaging With
                    // QuickDraw 1994, p. 3-123 (ForeColor).
                    let val = if matches!(op, ShapeOp::Glyph(0 | 1))
                        && effective_fg_color == (0xFFFF, 0xFFFF, 0xFFFF)
                    {
                        false
                    } else {
                        apply_colorized_transfer_1(old, mode, source_is_black, one_bit_inks)
                    };

                    if val {
                        bus.write_byte(addr, b | (1 << bit));
                    } else {
                        bus.write_byte(addr, b & !(1 << bit));
                    }
                }
            }
        }
        if touched_screen {
            let screen_rect = (
                touch_top.saturating_sub(bounds_top),
                touch_left.saturating_sub(bounds_left),
                touch_bottom.saturating_sub(bounds_top),
                touch_right.saturating_sub(bounds_left),
            );
            self.refresh_dialog_saved_pixels_after_screen_draw(bus, port, screen_rect);
            self.refresh_visible_dialog_snapshot_region_for_port(bus, port, screen_rect);
        }

        if trace_menu_redraw_enabled() {
            for (label, probe_y, probe_x) in trace_menu_probe_points() {
                if trace_menu_rect_contains_point(
                    r.top, r.left, r.bottom, r.right, probe_y, probe_x,
                ) && pixel_size == 8
                {
                    let row = (probe_y - bounds_top) as u32;
                    let col = (probe_x - bounds_left) as u32;
                    let pixel = bus.read_byte(pix_base + row * pix_row_bytes + col);
                    eprintln!("[MENU-REDRAW] Shape probe={} pixel={}", label, pixel);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        apply_boolean_transfer_1, apply_boolean_transfer_8, apply_colorized_transfer_1, blend_rgb,
        ctab_rgb_for_value, ctab_uses_noncanonical_black, fg_bg_low_contrast,
        indexed_shape_color_index, lighten_stem_alpha, normalize_boolean_transfer_mode,
        shape_palette_index_for_rgb, OneBitInks,
    };
    use crate::memory::{MacMemoryBus, MemoryBus};

    #[test]
    fn frame_rect_skips_its_interior_yet_writes_what_a_full_scan_writes() {
        use crate::trap::test_helpers::{on_8bpp_68k_port, setup_with_port, IndexedPortFixture};
        use crate::trap::types::{Rect, ShapeOp};
        const STOP: i16 = 0x7FFF;
        // The frame closure, scanned over the whole rectangle with no hollow.
        fn full_scan<C: crate::cpu::CpuOps>(
            d: &mut crate::trap::TrapDispatcher,
            cpu: &mut C,
            bus: &mut MacMemoryBus,
            r: Rect,
        ) {
            let (pen_h, pen_w) = d.pn_size;
            d.draw_generic_shape(cpu, bus, &r, ShapeOp::Frame, true, |y, x| {
                let inside = y >= r.top
                    && y < r.bottom
                    && x >= r.left
                    && x < r.right
                    && (y < r.top + pen_h
                        || y >= r.bottom - pen_h
                        || x < r.left + pen_w
                        || x >= r.right - pen_w);
                if inside {
                    255
                } else {
                    0
                }
            });
        }
        let pixels: Vec<u8> = (0..50 * 12).map(|i| (i * 37 + 11) as u8).collect();
        // visRgn notched at row 2, clipRgn with a hole at rows 1..4.
        let fixture = IndexedPortFixture {
            bounds: (-3, -5, 9, 19),
            row_bytes: 50,
            pixels: &pixels,
            fg_index: 103,
            bg_index: 42,
            vis: (
                (-1, -3, 7, 16),
                &[
                    -1, -3, 16, STOP, 2, 10, 12, STOP, 3, 10, 12, STOP, 7, -3, 16, STOP, STOP,
                ],
            ),
            clip: (
                (-2, -4, 8, 17),
                &[
                    -2, -4, 17, STOP, 1, 3, 8, STOP, 4, 3, 8, STOP, 8, -4, 17, STOP, STOP,
                ],
            ),
        };
        let rects = [
            (-3, -5, 9, 19),
            (-2, -4, 8, 17),
            (0, 1, 5, 12),
            (1, 2, 2, 3),
        ];
        let pens = [(1, 1), (2, 3), (0, 0), (-1, -2), (7, 9), (1, 30)];
        for (top, left, bottom, right) in rects {
            let r = Rect {
                top,
                left,
                bottom,
                right,
            };
            for pen in pens {
                let skipped = on_8bpp_68k_port(&fixture, |d, cpu, bus| {
                    d.pn_size = pen;
                    d.draw_rect(cpu, bus, &r, ShapeOp::Frame);
                });
                let scanned = on_8bpp_68k_port(&fixture, |d, cpu, bus| {
                    d.pn_size = pen;
                    full_scan(d, cpu, bus, r);
                });
                assert_eq!(skipped, scanned, "8-bpp rect {r:?} pen {pen:?}");
                if pen == (1, 1) && (top, left, bottom, right) == (0, 1, 5, 12) {
                    assert_ne!(skipped, pixels, "8-bpp rect {r:?} draws a frame");
                }
            }
        }
        // The 1-bpp screen port takes the same per-pixel scan.
        for pen in pens {
            let r = Rect {
                top: 10,
                left: 13,
                bottom: 40,
                right: 61,
            };
            let mut screens = Vec::new();
            for full in [false, true] {
                let (mut d, mut cpu, mut bus) = setup_with_port();
                let base = bus.read_long(0x0824);
                bus.write_bytes(base, &vec![0x5A; 64 * 342]);
                d.pn_size = pen;
                if full {
                    full_scan(&mut d, &mut cpu, &mut bus, r);
                } else {
                    d.draw_rect(&mut cpu, &mut bus, &r, ShapeOp::Frame);
                }
                screens.push(bus.read_bytes(base, 64 * 342));
            }
            assert_eq!(screens[0], screens[1], "1-bpp pen {pen:?}");
        }
    }

    #[test]
    fn frame_rect_tests_coverage_only_on_its_border() {
        use crate::trap::test_helpers::setup_with_port;
        use crate::trap::types::{Rect, ShapeOp};
        // A 200x100 frame with a 1-pixel pen on the 512x342 1-bpp screen.
        let r = Rect {
            top: 20,
            left: 30,
            bottom: 120,
            right: 230,
        };
        let hollow = Rect {
            top: 21,
            left: 31,
            bottom: 119,
            right: 229,
        };
        let mut counts = Vec::new();
        for hollow in [None, Some(hollow)] {
            let (mut d, mut cpu, mut bus) = setup_with_port();
            let tested = std::cell::Cell::new(0u32);
            d.draw_hollow_shape_with_geometry(
                &mut cpu,
                &mut bus,
                &r,
                ShapeOp::Frame,
                true,
                None,
                None,
                hollow,
                |y, x| {
                    tested.set(tested.get() + 1);
                    let edge = y == r.top || y == r.bottom - 1 || x == r.left || x == r.right - 1;
                    if edge {
                        255
                    } else {
                        0
                    }
                },
            );
            counts.push(tested.get());
        }
        assert_eq!(counts, [200 * 100, 2 * 200 + 2 * 98]);
    }

    /// `cargo test --release --lib frame_rect_scan_time -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn frame_rect_scan_time() {
        use crate::trap::test_helpers::setup_with_port;
        use crate::trap::types::{Rect, ShapeOp};
        let r = Rect {
            top: 0,
            left: 0,
            bottom: 342,
            right: 512,
        };
        for (name, hollow) in [
            ("full scan", None),
            (
                "hollow",
                Some(Rect {
                    top: 1,
                    left: 1,
                    bottom: 341,
                    right: 511,
                }),
            ),
        ] {
            let (mut d, mut cpu, mut bus) = setup_with_port();
            let start = std::time::Instant::now();
            for _ in 0..200 {
                d.draw_hollow_shape_with_geometry(
                    &mut cpu,
                    &mut bus,
                    &r,
                    ShapeOp::Frame,
                    true,
                    None,
                    None,
                    hollow,
                    |y, x| {
                        let edge =
                            y == r.top || y == r.bottom - 1 || x == r.left || x == r.right - 1;
                        if edge {
                            255
                        } else {
                            0
                        }
                    },
                );
            }
            println!(
                "512x342 FrameRect, {name}: {:?} per draw",
                start.elapsed() / 200
            );
        }
    }

    #[test]
    fn drawing_without_an_a5_port_uses_the_current_port() {
        use crate::cpu::{CpuOps, Register};
        let (mut d, mut cpu, mut bus) = crate::trap::test_helpers::setup_with_port();
        let globals = bus.read_long(cpu.read_reg(Register::A5));
        let port = bus.read_long(globals);
        d.set_current_port_state(&mut bus, &mut cpu, port, None);
        bus.write_long(globals, 0);
        let base = bus.read_long(port + 2);
        let row = (bus.read_word(port + 6) & 0x3FFF) as u32;
        let rect = super::super::types::Rect {
            top: 10,
            left: 16,
            bottom: 11,
            right: 24,
        };
        bus.write_byte(base + 10 * row + 2, 0);
        d.draw_rect(
            &mut cpu,
            &mut bus,
            &rect,
            super::super::types::ShapeOp::Fill([0xFF; 8]),
        );
        assert_eq!(bus.read_byte(base + 10 * row + 2), 0xFF);
    }

    /// Write a ColorTable at `ctab` (handle at `handle`) with the given
    /// (value, rgb) ColorSpecs; `device` sets ctFlags' device bit.
    fn write_ctab(
        bus: &mut MacMemoryBus,
        handle: u32,
        ctab: u32,
        device: bool,
        specs: &[(u16, [u16; 3])],
    ) {
        bus.write_long(handle, ctab);
        bus.write_long(ctab, 0x1234_5678); // ctSeed
        bus.write_word(ctab + 4, if device { 0x8000 } else { 0 });
        bus.write_word(ctab + 6, (specs.len() - 1) as u16);
        for (i, (value, rgb)) in specs.iter().enumerate() {
            let entry = ctab + 8 + i as u32 * 8;
            bus.write_word(entry, *value);
            bus.write_word(entry + 2, rgb[0]);
            bus.write_word(entry + 4, rgb[1]);
            bus.write_word(entry + 6, rgb[2]);
        }
    }

    #[test]
    fn ctab_lookups_find_values_by_ordinal_and_by_scan_and_detect_noncanonical_black() {
        let mut bus = MacMemoryBus::new(64 * 1024);
        // Index-addressed table: value == position, black at 255 (canonical).
        let specs: Vec<(u16, [u16; 3])> = (0..=255u16)
            .map(|v| {
                (
                    v,
                    if v == 255 {
                        [0, 0, 0]
                    } else {
                        [v * 100, 0x1000, 0x2000]
                    },
                )
            })
            .collect();
        write_ctab(&mut bus, 0x1000, 0x2000, false, &specs);
        assert_eq!(
            ctab_rgb_for_value(&bus, 0x1000, 7),
            Some([700, 0x1000, 0x2000])
        );
        assert_eq!(ctab_rgb_for_value(&bus, 0x1000, 255), Some([0, 0, 0]));
        assert!(!ctab_uses_noncanonical_black(&bus, 0x1000));

        // Device table with client IDs in `value` (out of order): the ordinal
        // shortcut misses and the scan must find them; black lives at value 1.
        let specs = [
            (5u16, [0x0100u16, 0x0200, 0x0300]),
            (1, [0, 0, 0]),
            (255, [0xFFFF, 0xFFFF, 0xFFFF]),
            (2, [0x0400, 0x0500, 0x0600]),
        ];
        write_ctab(&mut bus, 0x3000, 0x4000, true, &specs);
        assert_eq!(
            ctab_rgb_for_value(&bus, 0x3000, 2),
            Some([0x0400, 0x0500, 0x0600])
        );
        assert_eq!(ctab_rgb_for_value(&bus, 0x3000, 1), Some([0, 0, 0]));
        assert_eq!(
            ctab_rgb_for_value(&bus, 0x3000, 255),
            Some([0xFFFF, 0xFFFF, 0xFFFF])
        );
        assert_eq!(ctab_rgb_for_value(&bus, 0x3000, 9), None);
        assert!(ctab_uses_noncanonical_black(&bus, 0x3000));

        // Null handle / null table pointer.
        assert_eq!(ctab_rgb_for_value(&bus, 0, 1), None);
        bus.write_long(0x5000, 0);
        assert_eq!(ctab_rgb_for_value(&bus, 0x5000, 1), None);
        assert!(!ctab_uses_noncanonical_black(&bus, 0x5000));
    }

    #[test]
    fn standard_4bit_gworld_shape_colors_use_the_rom_inverse_table() {
        let clut = crate::trap::TrapDispatcher::standard_mac_4bpp_gworld_clut();

        assert_eq!(
            shape_palette_index_for_rgb([0x6666, 0xFFFF, 0xFFFF], 4, &clut),
            0
        );
        assert_eq!(
            crate::trap::pict::closest_clut_index(0x6666, 0xFFFF, 0xFFFF, &clut),
            12
        );
    }

    #[test]
    fn non_4bit_shape_colors_keep_clut_nearest_matching() {
        let clut = crate::trap::TrapDispatcher::standard_mac_4bpp_gworld_clut();

        assert_eq!(
            shape_palette_index_for_rgb([0x6666, 0xFFFF, 0xFFFF], 8, &clut),
            12
        );
    }

    #[test]
    fn indexed_cgrafport_shapes_honor_the_resolved_port_pixel() {
        let mut clut = [[0, 0, 0]; 256];
        clut[95] = [0x0000, 0x7B60, 0x0000];
        clut[181] = [0xAB90, 0x7C50, 0x9570];

        assert_eq!(
            indexed_shape_color_index(95, (0xF2D7, 0x0856, 0x84EC), 8, &clut, true, false,),
            95
        );
        assert_eq!(
            indexed_shape_color_index(95, (0xF2D7, 0x0856, 0x84EC), 8, &clut, true, true,),
            181
        );
    }

    #[test]
    fn basic_grafport_on_indexed_screen_maps_rgb_to_clut() {
        let mut clut = [[0, 0, 0]; 256];
        clut[0] = [0xFFFF, 0xFFFF, 0xFFFF]; // white at index 0
        clut[30] = [0xFFFF, 0x0000, 0xFFFF]; // magenta at index 30 (not white)

        // In a basic GrafPort, port+84 contains the classic QuickDraw color
        // constant (e.g. whiteColor = 30), NOT an indexed pixel value.
        // It must map the port's logical RGB (white) to index 0 using the CLUT,
        // rather than treating 30 as an already-resolved pixel index.
        assert_eq!(
            indexed_shape_color_index(30, (0xFFFF, 0xFFFF, 0xFFFF), 8, &clut, false, false),
            0
        );
    }

    #[test]
    fn normalize_boolean_transfer_mode_accepts_pen_and_text_modes() {
        assert_eq!(normalize_boolean_transfer_mode(0), 0);
        assert_eq!(normalize_boolean_transfer_mode(3), 3);
        assert_eq!(normalize_boolean_transfer_mode(8), 0);
        assert_eq!(normalize_boolean_transfer_mode(11), 3);
        assert_eq!(normalize_boolean_transfer_mode(15), 7);
    }

    #[test]
    fn inverted_pattern_modes_invert_source_before_boolean_operation() {
        for mode in 0..4 {
            for old in [false, true] {
                for source in [false, true] {
                    assert_eq!(
                        apply_boolean_transfer_1(old, mode + 12, source),
                        apply_boolean_transfer_1(old, mode + 8, !source)
                    );
                    assert_eq!(
                        apply_boolean_transfer_8(u8::from(old) * 77, mode + 12, source, 255, 0),
                        apply_boolean_transfer_8(u8::from(old) * 77, mode + 8, !source, 255, 0)
                    );
                }
            }
        }
    }

    #[test]
    fn apply_boolean_transfer_8_pat_bic_uses_background_and_preserves_white_source() {
        assert_eq!(apply_boolean_transfer_8(77, 11, true, 255, 0), 0);
        assert_eq!(apply_boolean_transfer_8(77, 11, false, 255, 0), 77);
    }

    #[test]
    fn colorized_one_bit_transfer_writes_the_inks_each_mode_selects() {
        let white_on_black = OneBitInks {
            foreground: false,
            background: true,
        };
        for old in [false, true] {
            // Copy: foreground where the source is black, background elsewhere.
            assert!(!apply_colorized_transfer_1(old, 8, true, white_on_black));
            assert!(apply_colorized_transfer_1(old, 8, false, white_on_black));
            // Or: foreground where the source is black, destination elsewhere.
            assert!(!apply_colorized_transfer_1(old, 9, true, white_on_black));
            assert_eq!(
                apply_colorized_transfer_1(old, 9, false, white_on_black),
                old
            );
            // Xor ignores colour.
            assert_eq!(
                apply_colorized_transfer_1(old, 10, true, white_on_black),
                !old
            );
            // Bic: background where the source is black, destination elsewhere.
            assert!(apply_colorized_transfer_1(old, 11, true, white_on_black));
            assert_eq!(
                apply_colorized_transfer_1(old, 11, false, white_on_black),
                old
            );
        }
    }

    #[test]
    fn one_bit_inks_separate_colours_that_resolve_to_the_same_pixel() {
        let mut clut = [[0u16; 3]; 256];
        clut[0] = [0xFFFF, 0xFFFF, 0xFFFF];
        // Dark grey and black both resolve to black (pixel 1); QDUtil.a
        // ColorMap then inks with the pixel of the inverted foreground.
        let inks = OneBitInks::for_color_port(1, 1, (0x2000, 0x2000, 0x2000), (0, 0, 0), &clut);
        assert_eq!(
            inks,
            OneBitInks {
                foreground: false,
                background: true
            }
        );
        // Identical colours keep their shared pixel.
        let inks = OneBitInks::for_color_port(1, 1, (0, 0, 0), (0, 0, 0), &clut);
        assert!(inks.foreground && inks.background);
    }

    #[test]
    fn apply_boolean_transfer_1_src_xor_inverts_only_black_source_pixels() {
        assert!(!apply_boolean_transfer_1(true, 2, true));
        assert!(apply_boolean_transfer_1(true, 2, false));
    }

    // Lock the anti-aliased glyph blend contract. Partial glyph coverage
    // blends fg → bg linearly in 16-bit Mac RGB space; the ShapeOp::Glyph
    // pixel-write then calls closest_clut_index on the result.

    #[test]
    fn blend_rgb_returns_fg_at_full_alpha() {
        let fg = (0xFFFFu16, 0x8000u16, 0x0000u16);
        let bg = (0x0000u16, 0x0000u16, 0xFFFFu16);
        assert_eq!(blend_rgb(fg, bg, 255), fg);
    }

    #[test]
    fn blend_rgb_returns_bg_at_zero_alpha() {
        let fg = (0xFFFFu16, 0x8000u16, 0x0000u16);
        let bg = (0x0000u16, 0x0000u16, 0xFFFFu16);
        assert_eq!(blend_rgb(fg, bg, 0), bg);
    }

    #[test]
    fn blend_rgb_mid_alpha_lerps_each_channel() {
        // alpha=128 is just over 50% (128/255 ≈ 0.502); each channel
        // should land within a few rounding units of the midpoint.
        let fg = (0xFFFFu16, 0xFFFFu16, 0xFFFFu16);
        let bg = (0x0000u16, 0x0000u16, 0x0000u16);
        let mid = blend_rgb(fg, bg, 128);
        // expected = round(0xFFFF * 128 / 255) ≈ 0x8080
        for channel in [mid.0, mid.1, mid.2] {
            assert!(
                (0x7F00..=0x8100).contains(&channel),
                "mid-alpha channel {channel:#06X} should be ~0x8080"
            );
        }
    }

    // Lock the stem-lightening curve. A straight pass-through (or any
    // other curve shape) would silently re-thicken antialiased edges.

    #[test]
    fn lighten_stem_alpha_endpoints_passthrough() {
        // Fully-on and fully-off pixels must not be modified —
        // the curve only fades the edges, not the stem cores.
        assert_eq!(lighten_stem_alpha(0), 0);
        assert_eq!(lighten_stem_alpha(255), 255);
    }

    #[test]
    fn lighten_stem_alpha_quadratic_shape() {
        // Curve is `out = in² / 255` with rounding. Worked examples:
        // in=64 → 16, in=128 → 64, in=192 → 144.
        assert_eq!(lighten_stem_alpha(64), 16);
        assert_eq!(lighten_stem_alpha(128), 64);
        assert_eq!(lighten_stem_alpha(192), 145);
    }

    // Lock the low-contrast detection contract.

    #[test]
    fn fg_bg_low_contrast_white_on_black_is_high_contrast() {
        // Body text case: white text on black background. MUST stay
        // antialiased.
        assert!(!fg_bg_low_contrast(
            (0xFFFF, 0xFFFF, 0xFFFF),
            (0x0000, 0x0000, 0x0000)
        ));
        assert!(!fg_bg_low_contrast(
            (0x0000, 0x0000, 0x0000),
            (0xFFFF, 0xFFFF, 0xFFFF)
        ));
    }

    #[test]
    fn fg_bg_low_contrast_light_green_on_dark_green_is_low_contrast() {
        // Light green text on dark green panel. MUST be detected as
        // low-contrast so antialiasing is skipped.
        assert!(fg_bg_low_contrast(
            (0x0000, 0xFFFF, 0x0000),
            (0x0000, 0x4000, 0x0000)
        ));
        // Brighter HUD text on darker panel — still same dominant
        // green channel, must trigger the skip.
        assert!(fg_bg_low_contrast(
            (0x4000, 0xFFFF, 0x4000),
            (0x0000, 0x6000, 0x0000)
        ));
    }

    #[test]
    fn fg_bg_low_contrast_two_grays_is_high_contrast() {
        // Gray-on-gray (e.g. dark gray text on lighter gray dialog
        // background) — CLUT gray ramp handles intermediate luminance
        // values cleanly, so antialiasing IS safe here. Must NOT
        // trigger the skip path.
        assert!(!fg_bg_low_contrast(
            (0x4000, 0x4000, 0x4000),
            (0x6000, 0x6000, 0x6000)
        ));
    }

    #[test]
    fn fg_bg_low_contrast_blue_on_yellow_is_high_contrast() {
        // Different-dominant-channel + high luminance separation:
        // should KEEP antialiasing (the canonical case it benefits).
        assert!(!fg_bg_low_contrast(
            (0x0000, 0x0000, 0xFFFF),
            (0xFFFF, 0xFFFF, 0x0000)
        ));
    }

    #[test]
    fn lighten_stem_alpha_monotone() {
        // Higher input must produce higher-or-equal output — the
        // curve must preserve relative coverage ordering so glyph
        // edges still grade smoothly from off to on.
        let mut prev = 0u8;
        for a in 0..=255u8 {
            let out = lighten_stem_alpha(a);
            assert!(
                out >= prev,
                "lighten_stem_alpha non-monotone at a={a}: prev={prev} out={out}"
            );
            prev = out;
        }
    }

    #[test]
    fn blend_rgb_per_channel_independence() {
        // A blend step on one channel must not leak into the others.
        // Uses asymmetric fg/bg where each channel has a different
        // gradient so a rogue "blend all channels together" bug
        // would produce visibly wrong results.
        let fg = (0xFFFFu16, 0x0000u16, 0x8000u16);
        let bg = (0x0000u16, 0xFFFFu16, 0x4000u16);
        let blended = blend_rgb(fg, bg, 64); // ~25% fg
                                             // R: 25% of FFFF ≈ 0x4000
                                             // G: 75% of FFFF ≈ 0xC000
                                             // B: 25% of 8000 + 75% of 4000 = 0x2000 + 0x3000 = 0x5000
        assert!((0x3F00..=0x4100).contains(&blended.0));
        assert!((0xBF00..=0xC100).contains(&blended.1));
        assert!((0x4F00..=0x5100).contains(&blended.2));
    }

    #[test]
    fn resolved_8bpp_glyph_skips_clut_reads_and_handles_wide_runs() {
        use crate::trap::test_helpers::{on_8bpp_68k_port, IndexedPortFixture};
        use crate::trap::types::{Rect, ShapeOp};

        let width = 80usize;
        let height = 8usize;
        let initial = vec![0x11u8; width * height];
        let fixture = IndexedPortFixture {
            bounds: (0, 0, height as i16, width as i16),
            row_bytes: width as u16,
            pixels: &initial,
            fg_index: 0xC3,
            bg_index: 0x24,
            vis: ((0, 0, height as i16, width as i16), &[]),
            clip: ((0, 0, height as i16, width as i16), &[]),
        };
        let pixels = on_8bpp_68k_port(&fixture, |disp, cpu, bus| {
            let port = *disp.current_port;
            let pm_handle = bus.read_long(port + 2);
            let pm_ptr = bus.read_long(pm_handle);
            let ctab_handle = bus.alloc(4);
            let ctab_ptr = bus.alloc(8 + 256 * 8);
            bus.write_long(ctab_handle, ctab_ptr);
            bus.write_word(ctab_ptr + 6, 255);
            bus.write_long(pm_ptr + 42, ctab_handle);
            disp.resolved_port_color_fields.insert(port, 0x03);
            let screen = bus.alloc(16 * 16);
            bus.enable_outline_presentation((screen, 16, 16, 16, 8), [[0; 3]; 256], 2);

            // Watch the ColorTable bytes: a resolved-color glyph must not decode
            // the ColorTable at all.
            bus.arm_access_watch(ctab_ptr, ctab_ptr + 8 + 256 * 8);
            for r in [
                Rect {
                    top: 1,
                    left: 2,
                    bottom: 4,
                    right: 14,
                },
                Rect {
                    top: 4,
                    left: 0,
                    bottom: 7,
                    right: 76,
                },
            ] {
                disp.draw_generic_shape(cpu, bus, &r, ShapeOp::Glyph(1), true, |y, x| {
                    if (x + y) % 2 == 0 { 255 } else { 0 }
                });
            }
            // Also verify inverted and wideOpen-span guest rects do not
            // overflow `i16` width arithmetic.
            for r in [
                Rect {
                    top: 0,
                    left: 100,
                    bottom: 2,
                    right: -32700,
                },
                Rect {
                    top: 0,
                    left: -32767,
                    bottom: 1,
                    right: 32767,
                },
            ] {
                disp.draw_generic_shape(cpu, bus, &r, ShapeOp::Glyph(1), true, |_, _| 0);
            }
            let hits = bus.take_access_watch().expect("armed watch");
            assert!(
                hits.is_empty(),
                "resolved-color glyph should not read ColorTable bytes: {hits:?}"
            );
        });

        // Verify pixels written on both the narrow (stack) and wide (heap) rects.
        for &(top, left, bottom, right) in &[(1, 2, 4, 14), (4, 0, 7, 76)] {
            for y in top..bottom {
                for x in left..right {
                    let want = if (x + y) % 2 == 0 { 0xC3 } else { 0x11 };
                    assert_eq!(
                        pixels[y * width + x],
                        want,
                        "pixel ({x}, {y}) mismatch"
                    );
                }
            }
        }
    }

    #[test]
    fn unresolved_8bpp_screen_shape_skips_guest_clut_and_gdevice_reads() {
        use crate::trap::test_helpers::{on_8bpp_68k_port, IndexedPortFixture};
        use crate::trap::types::{Rect, ShapeOp};

        let width = 16usize;
        let height = 8usize;
        let initial = vec![0x00u8; width * height];
        let fixture = IndexedPortFixture {
            bounds: (0, 0, height as i16, width as i16),
            row_bytes: width as u16,
            pixels: &initial,
            fg_index: 0x00,
            bg_index: 0x00,
            vis: ((0, 0, height as i16, width as i16), &[]),
            clip: ((0, 0, height as i16, width as i16), &[]),
        };
        let pixels = on_8bpp_68k_port(&fixture, |disp, cpu, bus| {
            let port = *disp.current_port;
            let pm_handle = bus.read_long(port + 2);
            let pm_ptr = bus.read_long(pm_handle);
            let pix_base = bus.read_long(pm_ptr);
            // Make the current port a screen-backed 8bpp port with a distinct
            // Color Manager screen palette entry for pure red at index 0x5A.
            disp.screen_mode = (pix_base, width as u32, width as u16, height as u16, 8);
            disp.device_clut.replace([[0x0000, 0x0000, 0x0000]; 256]);
            disp.device_clut.set_entry(0x5A, [0xFFFF, 0x0000, 0x0000]);
            // Unresolved port foreground RGB (pure red), so `needs_clut` is true.
            disp.fg_color = (0xFFFF, 0x0000, 0x0000);
            disp.resolved_port_color_fields.remove(&port);

            // Allocate a guest ColorTable and GDevice contiguously and attach
            // them to both the port's PixMap and `current_gdevice`. A screen
            // port must go straight to `screen_port_matching_clut()` without
            // reading any of these guest structures.
            let watch_start = bus.alloc(4);
            let ctab_ptr = bus.alloc(8 + 256 * 8);
            bus.write_long(watch_start, ctab_ptr);
            bus.write_word(ctab_ptr + 6, 255);
            bus.write_long(pm_ptr + 42, watch_start);

            let gdev_handle = bus.alloc(4);
            let gdev_ptr = bus.alloc(64);
            bus.write_long(gdev_handle, gdev_ptr);
            bus.write_long(gdev_ptr + 22, pm_handle);
            let watch_end = gdev_ptr + 64;
            disp.current_gdevice.with_mut(|g| *g = gdev_handle);

            bus.arm_access_watch(watch_start, watch_end);
            let r = Rect {
                top: 1,
                left: 2,
                bottom: 5,
                right: 10,
            };
            disp.draw_generic_shape(
                cpu,
                bus,
                &r,
                ShapeOp::Glyph(1),
                true,
                |_, _| 255,
            );
            let hits = bus.take_access_watch().expect("armed watch");
            assert!(
                hits.is_empty(),
                "unresolved screen-port shape must not read guest GDevice/ColorTable bytes: {hits:?}"
            );
        });

        for y in 1..5 {
            for x in 2..10 {
                assert_eq!(
                    pixels[y * width + x],
                    0x5A,
                    "screen-port pixel ({x}, {y}) should match screen_port_matching_clut()"
                );
            }
        }
    }

    #[test]
    fn offscreen_8bpp_glyph_fused_path_matches_observed_fallback_across_modes() {
        use crate::memory::presentation::OutlineGlyph;
        use crate::trap::test_helpers::{on_8bpp_68k_port, IndexedPortFixture};
        use crate::trap::types::{Rect, ShapeOp};

        let width = 16usize;
        let height = 8usize;
        let initial: Vec<u8> = (0..width * height).map(|i| ((i * 7 + 3) & 0xFF) as u8).collect();
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        let fixture = IndexedPortFixture {
            bounds: (0, 0, height as i16, width as i16),
            row_bytes: width as u16,
            pixels: &initial,
            fg_index: 0xC3,
            bg_index: 0x22,
            vis: ((0, 0, height as i16, width as i16), &[]),
            clip: ((1, 2, 6, 13), &[]),
        };
        let glyph = OutlineGlyph {
            pixels: (0..24 * 12)
                .map(|i| match i % 5 {
                    0 => 0,
                    1 | 2 => 255,
                    3 => 140,
                    _ => 45,
                })
                .collect::<Vec<_>>()
                .into(),
            width: 24,
            height: 12,
            left: 0,
            top: 0,
        };
        let r = Rect {
            top: 1,
            left: 1,
            bottom: 6,
            right: 14,
        };

        for mode in 0..=7i16 {
            let mut fast_cells = Vec::new();
            let mut slow_cells = Vec::new();
            let mut probe_hits = 0usize;

            let fast_pixels = on_8bpp_68k_port(&fixture, |disp, cpu, bus| {
                let port = *disp.current_port;
                let pm_ptr = bus.read_long(bus.read_long(port + 2));
                let pix_base = bus.read_long(pm_ptr);
                // Place screen far away from the offscreen port PixMap.
                bus.enable_outline_presentation((0x0008_0000, 64, 64, 8, 8), palette, 4);
                bus.presentation.begin_presentation_text_run(true);
                bus.presentation.set_test_outline_glyph(Some((glyph.clone(), 2, 1)));
                disp.draw_generic_shape(cpu, bus, &r, ShapeOp::Glyph(mode), true, |y, x| {
                    if (x + y) % 3 == 0 {
                        255
                    } else if (x + y) % 3 == 1 {
                        64
                    } else {
                        0
                    }
                });
                bus.presentation.set_test_outline_glyph(None);
                bus.presentation.end_presentation_text_run();
                for off in 0..(width * height) as u32 {
                    fast_cells.push(bus.test_detail_signature(pix_base + off));
                }
            });

            let slow_pixels = on_8bpp_68k_port(&fixture, |disp, cpu, bus| {
                let port = *disp.current_port;
                let pm_ptr = bus.read_long(bus.read_long(port + 2));
                let pix_base = bus.read_long(pm_ptr);
                bus.enable_outline_presentation((0x0008_0000, 64, 64, 8, 8), palette, 4);
                // Arming an access watch forces the unfused outline_glyph_span +
                // scalar read_byte/write_byte fallback path.
                bus.arm_access_watch(pix_base, pix_base + (width * height) as u32);
                bus.presentation.begin_presentation_text_run(true);
                bus.presentation.set_test_outline_glyph(Some((glyph.clone(), 2, 1)));
                disp.draw_generic_shape(cpu, bus, &r, ShapeOp::Glyph(mode), true, |y, x| {
                    if (x + y) % 3 == 0 {
                        255
                    } else if (x + y) % 3 == 1 {
                        64
                    } else {
                        0
                    }
                });
                bus.presentation.set_test_outline_glyph(None);
                bus.presentation.end_presentation_text_run();
                probe_hits = bus.take_access_watch().expect("armed watch").len();
                for off in 0..(width * height) as u32 {
                    slow_cells.push(bus.test_detail_signature(pix_base + off));
                }
            });

            assert_eq!(fast_pixels, slow_pixels, "RAM mismatch for mode {mode}");
            assert_eq!(fast_cells, slow_cells, "detail cell mismatch for mode {mode}");
            assert!(probe_hits > 0, "fallback must still trigger access watch for mode {mode}");
        }
    }
}
