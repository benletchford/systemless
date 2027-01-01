//! PICT v1/v2 picture parser and renderer.
//!
//! Handles DrawPicture by parsing the PICT opcode stream and rendering
//! bitmap data to the framebuffer. Supports PackBitsRect (0x0098) and
//! DirectBitsRect (0x009A) for game artwork.

use crate::loader::ppc::quickdraw::PpcTextExtra;
use crate::memory::{MacMemoryBus, MemoryBus};
use crate::quickdraw::raster::region_rows::merge_endpoints as merge_region_endpoints;

pub(crate) fn recording_push_word(commands: &mut Vec<u8>, value: u16) {
    commands.extend_from_slice(&value.to_be_bytes());
}

pub(crate) fn recording_push_rect(commands: &mut Vec<u8>, opcode: u16, rect: (i16, i16, i16, i16)) {
    recording_push_word(commands, opcode);
    for value in [rect.0, rect.1, rect.2, rect.3] {
        recording_push_word(commands, value as u16);
    }
}

/// Line opcode $0020: pnLoc then newPt, both (v, h).
pub(crate) fn recording_push_line(commands: &mut Vec<u8>, from: (i16, i16), to: (i16, i16)) {
    recording_push_word(commands, 0x0020);
    for value in [from.0, from.1, to.0, to.1] {
        recording_push_word(commands, value as u16);
    }
}

/// Append the transfer from a single-opcode bitmap picture (ten-byte header,
/// one-byte v1 `PackBitsRect` opcode, its data, then the v1 end opcode) to a
/// version 2 command stream. Version 2 opcodes are words and their data is
/// padded to a word boundary. Returns the number of bytes appended.
pub(crate) fn recording_push_bitmap_snapshot(commands: &mut Vec<u8>, snapshot: &[u8]) -> usize {
    let Some(body) = snapshot.get(11..snapshot.len().saturating_sub(1)) else {
        return 0;
    };
    if snapshot.get(10) != Some(&0x98) || snapshot.last() != Some(&0xFF) || body.is_empty() {
        return 0;
    }
    let start = commands.len();
    recording_push_word(commands, 0x0098);
    commands.extend_from_slice(body);
    if body.len() % 2 != 0 {
        commands.push(0);
    }
    commands.len() - start
}

pub(crate) fn recording_push_round_rect(
    commands: &mut Vec<u8>,
    opcode: u16,
    rect: (i16, i16, i16, i16),
    oval_width: i16,
    oval_height: i16,
) {
    recording_push_word(commands, 0x000B); // OvSize
    recording_push_word(commands, oval_height as u16);
    recording_push_word(commands, oval_width as u16);
    recording_push_rect(commands, opcode, rect);
}

pub(crate) fn recording_push_long_text(
    commands: &mut Vec<u8>,
    pen_v: i16,
    pen_h: i16,
    text: &[u8],
) {
    let text = &text[..text.len().min(u8::MAX as usize)];
    recording_push_word(commands, 0x0028); // LongText
    recording_push_word(commands, pen_v as u16);
    recording_push_word(commands, pen_h as u16);
    commands.push(text.len() as u8);
    commands.extend_from_slice(text);
    if !(1 + text.len()).is_multiple_of(2) {
        commands.push(0);
    }
}

/// TxRatio opcode $0010: numer then denom, each a Point with v in the high word.
pub(crate) fn recording_push_text_ratio(commands: &mut Vec<u8>, numer: u32, denom: u32) {
    recording_push_word(commands, 0x0010);
    commands.extend_from_slice(&numer.to_be_bytes());
    commands.extend_from_slice(&denom.to_be_bytes());
}

/// SpExtra opcode $0006: the Fixed pixels added to each space.
pub(crate) fn recording_push_space_extra(commands: &mut Vec<u8>, space_extra: i32) {
    recording_push_word(commands, 0x0006);
    commands.extend_from_slice(&space_extra.to_be_bytes());
}

/// ChExtra opcode $0016: a color port's chExtra, for nonspace characters.
pub(crate) fn recording_push_char_extra(commands: &mut Vec<u8>, char_extra: i16) {
    recording_push_word(commands, 0x0016);
    recording_push_word(commands, char_extra as u16);
}

pub(crate) fn finish_recording(frame: (i16, i16, i16, i16), commands: Vec<u8>) -> Vec<u8> {
    let mut picture = Vec::with_capacity(16 + commands.len());
    recording_push_word(&mut picture, 0); // patched after encoding
    for value in [frame.0, frame.1, frame.2, frame.3] {
        recording_push_word(&mut picture, value as u16);
    }
    picture.extend_from_slice(&[0x11, 0x02, 0xFF, 0x00]);
    picture.extend_from_slice(&commands);
    recording_push_word(&mut picture, 0x00FF); // EndOfPicture
    let picture_size = u16::try_from(picture.len()).unwrap_or(0);
    picture[0..2].copy_from_slice(&picture_size.to_be_bytes());
    picture
}

pub(crate) type DstClipRect = (i32, i32, i32, i32); // top, left, bottom, right in dst pixels

#[derive(Clone, Debug)]
pub(crate) struct DstClipRegion {
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
    rows: Option<Vec<Vec<i32>>>,
}

impl DstClipRegion {
    pub(crate) fn rectangular(top: i32, left: i32, bottom: i32, right: i32) -> Self {
        Self {
            top,
            left,
            bottom,
            right,
            rows: None,
        }
    }

    pub(crate) fn complex(
        top: i32,
        left: i32,
        bottom: i32,
        right: i32,
        rows: Vec<Vec<i32>>,
    ) -> Self {
        Self {
            top,
            left,
            bottom,
            right,
            rows: Some(rows),
        }
    }

    fn contains(&self, y: i32, x: i32) -> bool {
        if y < self.top || y >= self.bottom || x < self.left || x >= self.right {
            return false;
        }
        let Some(rows) = self.rows.as_ref() else {
            return true;
        };
        let row_index = (y - self.top) as usize;
        let Some(row) = rows.get(row_index) else {
            return false;
        };
        let mut in_region = false;
        for &edge in row {
            if edge > x {
                break;
            }
            in_region = !in_region;
        }
        in_region
    }
}

#[derive(Clone, Debug)]
pub(crate) struct DstClip {
    rect: DstClipRect,
    regions: Vec<DstClipRegion>,
}

impl DstClip {
    pub(crate) fn new(rect: DstClipRect, regions: Vec<DstClipRegion>) -> Self {
        Self { rect, regions }
    }

    pub(crate) fn intersect_rect(&mut self, rect: DstClipRect) {
        self.rect = (
            self.rect.0.max(rect.0),
            self.rect.1.max(rect.1),
            self.rect.2.min(rect.2),
            self.rect.3.min(rect.3),
        );
    }

    pub(crate) fn rect(&self) -> DstClipRect {
        self.rect
    }

    pub(crate) fn contains(&self, x: i32, y: i32) -> bool {
        let (top, left, bottom, right) = self.rect;
        if y < top || y >= bottom || x < left || x >= right {
            return false;
        }
        self.regions.iter().all(|region| region.contains(y, x))
    }
}

use std::sync::{Mutex, OnceLock};
static TRACE_PICT: OnceLock<bool> = OnceLock::new();
static TRACE_PICT_PALETTE: OnceLock<bool> = OnceLock::new();
static TRACE_PICT_SAMPLES: OnceLock<bool> = OnceLock::new();
static CLUT_MATCH_ITABLE: OnceLock<bool> = OnceLock::new();
static CLUT_MATCH_LEGACY_GRAY: OnceLock<bool> = OnceLock::new();
static PICT_IDENTITY_REMAP: OnceLock<bool> = OnceLock::new();
static SRC_TO_DST_TABLE_CACHE: OnceLock<Mutex<Vec<SrcToDstTableCacheEntry>>> = OnceLock::new();
static STANDARD_MAC_8BPP_CLUT: OnceLock<[[u16; 3]; 256]> = OnceLock::new();

const SRC_TO_DST_TABLE_CACHE_LIMIT: usize = 16;

#[derive(Clone)]
struct SrcToDstTableCacheEntry {
    src_clut: Vec<[u16; 3]>,
    dst_clut: [[u16; 3]; 256],
    table: [u8; 256],
}

fn trace_pict_enabled() -> bool {
    *TRACE_PICT.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_PICT").is_some())
}

fn trace_pict_palette_enabled() -> bool {
    *TRACE_PICT_PALETTE.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_PICT_PALETTE").is_some())
}

fn trace_pict_samples_enabled() -> bool {
    *TRACE_PICT_SAMPLES.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_PICT_SAMPLES").is_some())
}

fn clut_match_itable_enabled() -> bool {
    *CLUT_MATCH_ITABLE.get_or_init(|| std::env::var_os("SYSTEMLESS_CLUT_MATCH_ITABLE").is_some())
}

fn clut_match_legacy_gray_enabled() -> bool {
    *CLUT_MATCH_LEGACY_GRAY
        .get_or_init(|| std::env::var_os("SYSTEMLESS_CLUT_MATCH_LEGACY_GRAY").is_some())
}

fn pict_identity_remap_enabled() -> bool {
    *PICT_IDENTITY_REMAP
        .get_or_init(|| std::env::var_os("SYSTEMLESS_PICT_IDENTITY_REMAP").is_some())
}

fn align_pict_pos(pos: u32) -> u32 {
    if pos.is_multiple_of(2) {
        pos
    } else {
        pos + 1
    }
}

fn checked_skip_pict_data(pos: u32, length_field_size: u32, data_len: u32) -> Option<u32> {
    let next = pos.checked_add(length_field_size)?.checked_add(data_len)?;
    next.checked_add(next & 1)
}

fn skip_reserved_v1_opcode(bus: &MacMemoryBus, opcode: u16, pos: u32) -> Option<u32> {
    match opcode {
        0x35..=0x37 | 0x45..=0x47 | 0x55..=0x57 => Some(pos + 8),
        0x3D..=0x3F | 0x4D..=0x4F | 0x5D..=0x5F | 0x7D..=0x7F | 0x8D..=0x8F => Some(pos),
        0x65..=0x67 => Some(pos + 12),
        0x6D..=0x6F => Some(pos + 4),
        0x75..=0x77 | 0x85..=0x87 => Some(pos + u32::from(bus.read_word(pos))),
        _ => None,
    }
}

const REGION_HEADER_SIZE: u32 = 10;
const REGION_STOP: i16 = i16::MAX;

#[derive(Clone)]
struct PictureRegion {
    top: i16,
    left: i16,
    bottom: i16,
    right: i16,
    rows: Vec<Vec<i16>>,
}

impl PictureRegion {
    fn rebase(&mut self, dh: i16, dv: i16) {
        self.top = self.top.wrapping_add(dv);
        self.bottom = self.bottom.wrapping_add(dv);
        self.left = self.left.wrapping_add(dh);
        self.right = self.right.wrapping_add(dh);
        for row in &mut self.rows {
            for edge in row {
                *edge = edge.wrapping_add(dh);
            }
        }
    }

    fn contains(&self, y: i32, x: i32) -> bool {
        if y < i32::from(self.top)
            || y >= i32::from(self.bottom)
            || x < i32::from(self.left)
            || x >= i32::from(self.right)
        {
            return false;
        }

        if self.rows.is_empty() {
            return true;
        }

        let row_index = (y - i32::from(self.top)) as usize;
        let Some(row) = self.rows.get(row_index) else {
            return false;
        };

        let mut in_region = false;
        for &edge in row {
            if i32::from(edge) > x {
                break;
            }
            in_region = !in_region;
        }
        in_region
    }
}

fn intersect_picture_regions(first: &PictureRegion, second: &PictureRegion) -> PictureRegion {
    let top = first.top.max(second.top);
    let left = first.left.max(second.left);
    let bottom = first.bottom.min(second.bottom);
    let right = first.right.min(second.right);
    let mut region = PictureRegion {
        top,
        left,
        bottom,
        right,
        rows: Vec::new(),
    };
    if top >= bottom || left >= right || (first.rows.is_empty() && second.rows.is_empty()) {
        return region;
    }
    for y in i32::from(top)..i32::from(bottom) {
        let mut spans = vec![(i32::from(left), i32::from(right))];
        intersect_spans_with_picture_region_row(&mut spans, first, y, 0);
        intersect_spans_with_picture_region_row(&mut spans, second, y, 0);
        region.rows.push(
            spans
                .into_iter()
                .flat_map(|(left, right)| [left as i16, right as i16])
                .collect(),
        );
    }
    region
}

fn inset_region_row_spans(row: &[i16], pen_w: i16) -> Vec<(i32, i32)> {
    let mut spans = Vec::new();
    let inset = i32::from(pen_w);
    for pair in row.chunks_exact(2) {
        let start = i32::from(pair[0]) + inset;
        let end = i32::from(pair[1]) - inset;
        if start < end {
            spans.push((start, end));
        }
    }
    spans
}

fn intersect_span_lists(first: &[(i32, i32)], second: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let mut result = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < first.len() && j < second.len() {
        let start = first[i].0.max(second[j].0);
        let end = first[i].1.min(second[j].1);
        if start < end {
            result.push((start, end));
        }
        if first[i].1 < second[j].1 {
            i += 1;
        } else {
            j += 1;
        }
    }
    result
}

fn subtract_span_lists(base: &[(i32, i32)], cut: &[(i32, i32)]) -> Vec<i16> {
    let mut result = Vec::new();
    let mut j = 0;
    for &(mut start, end) in base {
        while j < cut.len() && cut[j].1 <= start {
            j += 1;
        }
        let mut k = j;
        while k < cut.len() && cut[k].0 < end {
            if cut[k].0 > start {
                result.push(start as i16);
                result.push(cut[k].0 as i16);
            }
            start = start.max(cut[k].1);
            if start >= end {
                break;
            }
            k += 1;
        }
        if start < end {
            result.push(start as i16);
            result.push(end as i16);
        }
    }
    result
}

fn frame_picture_region(region: &PictureRegion, pen_size: (i16, i16)) -> Option<PictureRegion> {
    let pen_h = pen_size.0.max(0);
    let pen_w = pen_size.1.max(0);
    if pen_h == 0 && pen_w == 0 {
        return None;
    }

    let height = region.rows.len();
    let inset_rows: Vec<Vec<(i32, i32)>> = region
        .rows
        .iter()
        .map(|row| inset_region_row_spans(row, pen_w))
        .collect();
    let pen_h_usize = pen_h as usize;
    let mut frame_rows = Vec::with_capacity(height);

    for y in 0..height {
        let base_spans: Vec<(i32, i32)> = region.rows[y]
            .chunks_exact(2)
            .filter_map(|pair| {
                let start = i32::from(pair[0]);
                let end = i32::from(pair[1]);
                (start < end).then_some((start, end))
            })
            .collect();
        if base_spans.is_empty() {
            frame_rows.push(Vec::new());
            continue;
        }

        let inset_spans = if y < pen_h_usize || y + pen_h_usize >= height {
            Vec::new()
        } else {
            let mut acc = inset_rows[y - pen_h_usize].clone();
            for row in &inset_rows[(y - pen_h_usize + 1)..=(y + pen_h_usize)] {
                if acc.is_empty() {
                    break;
                }
                acc = intersect_span_lists(&acc, row);
            }
            acc
        };

        frame_rows.push(subtract_span_lists(&base_spans, &inset_spans));
    }

    Some(PictureRegion {
        top: region.top,
        left: region.left,
        bottom: region.bottom,
        right: region.right,
        rows: frame_rows,
    })
}

fn parse_picture_region(bus: &MacMemoryBus, region_ptr: u32) -> Option<PictureRegion> {
    let region_size = u32::from(bus.read_word(region_ptr));
    if region_size < REGION_HEADER_SIZE {
        return None;
    }

    let top = bus.read_word(region_ptr + 2) as i16;
    let left = bus.read_word(region_ptr + 4) as i16;
    let bottom = bus.read_word(region_ptr + 6) as i16;
    let right = bus.read_word(region_ptr + 8) as i16;
    if bottom <= top || right <= left {
        return None;
    }

    if region_size == REGION_HEADER_SIZE {
        return Some(PictureRegion {
            top,
            left,
            bottom,
            right,
            rows: Vec::new(),
        });
    }

    let region_end = region_ptr + region_size;
    let mut cursor = region_ptr + REGION_HEADER_SIZE;
    if cursor + 2 > region_end {
        return None;
    }

    let mut next_change_y = bus.read_word(cursor) as i16;
    cursor += 2;
    let mut active = Vec::new();
    let mut rows = Vec::with_capacity((bottom - top) as usize);

    for y in top..bottom {
        while next_change_y != REGION_STOP && next_change_y <= y {
            let mut delta = Vec::new();
            loop {
                if cursor + 2 > region_end {
                    return None;
                }
                let value = bus.read_word(cursor) as i16;
                cursor += 2;
                if value == REGION_STOP {
                    break;
                }
                delta.push(value);
            }
            active = merge_region_endpoints(&active, &delta);
            if cursor + 2 > region_end {
                return None;
            }
            next_change_y = bus.read_word(cursor) as i16;
            cursor += 2;
        }
        rows.push(active.clone());
    }

    Some(PictureRegion {
        top,
        left,
        bottom,
        right,
        rows,
    })
}

fn is_raw_quilt_frame(bus: &MacMemoryBus, pic_ptr: u32) -> bool {
    let pic_size = bus.read_word(pic_ptr) as usize;
    if pic_size < 24 {
        return false;
    }
    for offset in 10..24u32 {
        if bus.read_byte(pic_ptr + offset) != 0 {
            return false;
        }
    }
    let frame_top = bus.read_word(pic_ptr + 2) as i16;
    let frame_left = bus.read_word(pic_ptr + 4) as i16;
    let frame_bottom = bus.read_word(pic_ptr + 6) as i16;
    let frame_right = bus.read_word(pic_ptr + 8) as i16;
    let src_width = i32::from(frame_right) - i32::from(frame_left);
    let src_height = i32::from(frame_bottom) - i32::from(frame_top);
    if src_width <= 0 || src_height <= 0 {
        return false;
    }
    let alloc_size = bus.get_alloc_size(pic_ptr).unwrap_or(0) as usize;
    let raw_len = alloc_size.max(pic_size).saturating_sub(24);
    raw_len > 0 && raw_len % (src_height as usize) == 0
}

fn draw_raw_quilt_frame(
    bus: &mut MacMemoryBus,
    pic_ptr: u32,
    dst_top: i16,
    dst_left: i16,
    dst_bottom: i16,
    dst_right: i16,
    screen_mode: (u32, u32, u16, u16, u16), // (base, row_bytes, width, height, pixel_size)
    dst_clip: Option<&DstClip>,
) -> bool {
    let (dst_base, dst_row_bytes, dst_w, dst_h, dst_bpp) = screen_mode;
    if dst_bpp != 8 {
        return false;
    }
    let frame_top = bus.read_word(pic_ptr + 2) as i16;
    let frame_left = bus.read_word(pic_ptr + 4) as i16;
    let frame_bottom = bus.read_word(pic_ptr + 6) as i16;
    let frame_right = bus.read_word(pic_ptr + 8) as i16;

    let src_width = i32::from(frame_right) - i32::from(frame_left);
    let src_height = i32::from(frame_bottom) - i32::from(frame_top);
    if src_width <= 0 || src_height <= 0 {
        return false;
    }

    let alloc_size = bus.get_alloc_size(pic_ptr).unwrap_or(0) as usize;
    let pic_size = bus.read_word(pic_ptr) as usize;
    let raw_len = alloc_size.max(pic_size).saturating_sub(24);
    if raw_len == 0 || raw_len % (src_height as usize) != 0 {
        return false;
    }
    let src_row_bytes = (raw_len / (src_height as usize)) as u32;

    let dst_width = i32::from(dst_right) - i32::from(dst_left);
    let dst_height = i32::from(dst_bottom) - i32::from(dst_top);
    if dst_width <= 0 || dst_height <= 0 {
        return false;
    }

    let clip_top = 0i32.max(i32::from(dst_top)).min(i32::from(dst_h));
    let clip_bottom = 0i32.max(i32::from(dst_bottom)).min(i32::from(dst_h));
    let clip_left = 0i32.max(i32::from(dst_left)).min(i32::from(dst_w));
    let clip_right = 0i32.max(i32::from(dst_right)).min(i32::from(dst_w));
    if clip_bottom <= clip_top || clip_right <= clip_left {
        return true;
    }

    for y in clip_top..clip_bottom {
        let src_y =
            ((y - i32::from(dst_top)) * src_height / dst_height).clamp(0, src_height - 1) as u32;
        for x in clip_left..clip_right {
            if !dst_clip_contains(dst_clip, x, y) {
                continue;
            }
            let src_x =
                ((x - i32::from(dst_left)) * src_width / dst_width).clamp(0, src_width - 1) as u32;
            let pixel = bus.read_byte(pic_ptr + 24 + src_y * src_row_bytes + src_x);
            bus.write_byte(dst_base + (y as u32) * dst_row_bytes + (x as u32), pixel);
        }
    }
    true
}

mod matte;

/// The frame-to-destination transform `draw_picture` applies to picture
/// coordinates: `dst = (pic - frame) * scale + dst_origin`.
struct PictureMapping {
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    dst_top: i16,
    dst_left: i16,
}

impl PictureMapping {
    fn to_destination(&self, pic_y: i32, pic_x: i32) -> (i32, i32) {
        (
            ((pic_y - i32::from(self.frame_top)) as f64 * self.scale_y) as i32
                + i32::from(self.dst_top),
            ((pic_x - i32::from(self.frame_left)) as f64 * self.scale_x) as i32
                + i32::from(self.dst_left),
        )
    }

    fn to_picture(&self, y: i32, x: i32) -> (i32, i32) {
        (
            (f64::from(y - i32::from(self.dst_top)) / self.scale_y).floor() as i32
                + i32::from(self.frame_top),
            (f64::from(x - i32::from(self.dst_left)) / self.scale_x).floor() as i32
                + i32::from(self.frame_left),
        )
    }
}

/// Parse and render a PICT from guest memory.
/// `pic_ptr` points to the Picture record (picSize + picFrame + opcodes).
/// `dst_rect` is the destination rectangle from DrawPicture parameters.
/// Returns true if rendering was attempted.
pub fn draw_picture(
    bus: &mut MacMemoryBus,
    pic_ptr: u32,
    dst_top: i16,
    dst_left: i16,
    dst_bottom: i16,
    dst_right: i16,
    screen_mode: (u32, u32, u16, u16, u16), // (base, row_bytes, width, height, pixel_size)
    device_clut: &[[u16; 3]; 256],
    device_ct_seed: u32,
    dst_clip: Option<&DstClip>,
) -> (bool, Option<Vec<[u16; 3]>>) {
    if pic_ptr == 0 {
        return (false, None);
    }
    // A 16-bit destination has no CLUT: `write_pixel` resolves the indices
    // this renderer tracks (FgColor/BkColor, monochrome bits, shapes)
    // through the standard 8-bit table. Resolve colors to indices in that
    // same table, or a live application CLUT whose black sits elsewhere
    // turns a 1-bit mask's black into a non-zero direct pixel.
    let device_clut = if screen_mode.4 == 16 {
        STANDARD_MAC_8BPP_CLUT
            .get_or_init(crate::trap::dispatch::TrapDispatcher::standard_mac_8bpp_clut)
    } else {
        device_clut
    };

    if is_raw_quilt_frame(bus, pic_ptr) {
        let ok = draw_raw_quilt_frame(
            bus,
            pic_ptr,
            dst_top,
            dst_left,
            dst_bottom,
            dst_right,
            screen_mode,
            dst_clip,
        );
        return (ok, None);
    }

    // Read Picture header
    let _pic_size = bus.read_word(pic_ptr) as u32;
    let mut frame_top = bus.read_word(pic_ptr + 2) as i16;
    let mut frame_left = bus.read_word(pic_ptr + 4) as i16;
    let frame_bottom = bus.read_word(pic_ptr + 6) as i16;
    let frame_right = bus.read_word(pic_ptr + 8) as i16;

    if trace_pict_enabled() {
        eprintln!(
            "[PICT] draw_picture picPtr=${:08X} picFrame=({},{}..{},{}) dst=({},{}..{},{}) dstBase=${:08X}",
            pic_ptr, frame_top, frame_left, frame_bottom, frame_right,
            dst_top, dst_left, dst_bottom, dst_right, screen_mode.0,
        );
    }

    let frame_w = (frame_right - frame_left) as f64;
    let frame_h = (frame_bottom - frame_top) as f64;
    let dst_w = (dst_right - dst_left) as f64;
    let dst_h = (dst_bottom - dst_top) as f64;

    if frame_w <= 0.0 || frame_h <= 0.0 {
        return (false, None);
    }

    let mut scale_x = dst_w / frame_w;
    let mut scale_y = dst_h / frame_h;

    // Start parsing opcodes after the 10-byte header
    let mut pos = pic_ptr + 10;
    let mut opcount = 0;
    let mut last_clut: Option<Vec<[u16; 3]>> = None;
    // Prefer a non-canonical-looking CTab (the "scene palette") over
    // canonical-looking ones. A multi-PICT scene with a custom-palette PICT
    // plus several canonical-palette decorative PICTs would otherwise lose
    // the scene palette since `last_clut` returns the canonical one
    // last-drawn.
    let mut preferred_clut: Option<Vec<[u16; 3]>> = None;
    let mut clip_region: Option<PictureRegion> = None;
    // Most recently seen shape rect for $38-$3C / $48-$4C / $58-$5C
    // (frame/paint/erase/invert/fillSameRect — 0-byte opcodes that reuse
    // the last rect). Imaging With QuickDraw 1994, Appendix A, A-7.
    let mut last_shape_rect: Option<(i16, i16, i16, i16)> = None;
    let mut last_shape_region: Option<PictureRegion> = None;
    // Text state tracked through the picture — TxFont (0x03), TxSize
    // (0x0D), and the most recently recorded text origin used by LongText /
    // DHText / DVText / DHDVText. The relative text opcodes store unsigned
    // byte coordinate deltas from that origin; rendered glyph advance must
    // not change the compressed-coordinate base. Inside Macintosh: Imaging With
    // QuickDraw 1994, Appendix A, pp. A-6--A-7; Inside Macintosh: Text 1993,
    // p. 3-64, Listings 3-10--3-11.
    let mut pict_font_id: i16 = 3;
    let mut pict_font_size: i16 = 12;
    let mut pict_text_face: u8 = 0;
    let mut text_ratio = [1i16; 4];
    let mut text_extra = PpcTextExtra::default();
    // Imaging With QuickDraw (1994), Appendix A, pp. A-7--A-8, defines
    // relative text opcodes in terms of the current text position. Keep it
    // distinct from the graphics pen updated by LineFrom/ShortLineFrom;
    // recorded pictures routinely interleave framing lines and DHDVText.
    let mut line_pen_v: i16 = 0;
    let mut line_pen_h: i16 = 0;
    let mut text_pen_v: i16 = 0;
    let mut text_pen_h: i16 = 0;
    // PnSize(0x07) so frameRect / frameOval / frameArc / frame-variants
    // honor thick pens. Default (1, 1) matches QuickDraw initPort.
    let mut pen_size: (i16, i16) = (1, 1);
    let mut oval_size: (i16, i16) = (0, 0);
    // PnPat (0x09) + BkPat (0x02) so paintRect uses the pen pattern and
    // eraseRect uses the background pattern. Defaults patBlack / patWhite.
    let mut pn_pat: [u8; 8] = [0xFF; 8];
    let mut bk_pat: [u8; 8] = [0x00; 8];
    // FillPat (0x0A): PICT fill* use this pattern, NOT the pen pattern.
    // Imaging With QuickDraw 1994, Appendix A, A-7.
    let mut fill_pat: [u8; 8] = [0xFF; 8];
    // PICT FgColor (0x0E) and BkColor (0x0F) tracked as destination CLUT
    // indices. Monochrome BitMap/PixMap sources map 1-bits through the
    // foreground color and 0-bits through the background color; custom
    // application palettes can place logical white somewhere other than 0.
    let (black_idx, white_idx) = if screen_mode.4 == 1 {
        (255, 0)
    } else {
        clut_black_white_indices(device_clut)
    };
    let mut fg_idx: u8 = black_idx;
    let mut bg_idx: u8 = white_idx;
    let mut fg_rgb: [u16; 3] = [0, 0, 0];
    let mut bg_rgb: [u16; 3] = [0xFFFF, 0xFFFF, 0xFFFF];
    // TxMode (PICT opcode 0x05). Default srcOr (1) per QuickDraw initPort
    // (IM:I I-171). Used by draw_picture_text to XOR glyph pixels when the
    // PICT sets mode srcXor (2).
    let mut tx_mode: i16 = 1;
    // PnMode (0x08) and OpColor (0x1F) for pen-drawn shapes.
    let mut pen = PictPen::new(screen_mode.4, device_clut);

    let mut is_v2 = false;
    // Matte from an UncompressedQuickTime opcode ($8201), applied to the
    // bits opcode that follows it.
    let mut pending_matte: Option<matte::PictureMatte> = None;

    loop {
        if opcount > 10000 {
            eprintln!("[PICT] Too many opcodes, stopping");
            break;
        }
        opcount += 1;

        // PICT v1: opcodes are single bytes.
        // PICT v2: opcodes are words, word-aligned.
        // Imaging With QuickDraw (1994), Appendix A, pp. A-3, A-18
        if is_v2 && !pos.is_multiple_of(2) {
            pos += 1;
        }

        let opcode: u16 = if is_v2 {
            let op = bus.read_word(pos);
            pos += 2;
            op
        } else {
            let op = bus.read_byte(pos) as u16;
            pos += 1;
            op
        };

        let matte_backdrop = if is_v2 && matches!(opcode, 0x90 | 0x91 | 0x98 | 0x99 | 0x9A | 0x9B) {
            pending_matte.take().and_then(|matte| {
                let mapping = PictureMapping {
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    dst_top,
                    dst_left,
                };
                matte::MatteBackdrop::save(bus, matte, &mapping, screen_mode)
                    .map(|backdrop| (backdrop, mapping))
            })
        } else {
            None
        };

        match opcode {
            0x00 => {
                // NOP
            }
            0x01 => {
                // ClipRgn
                let rgn_size = bus.read_word(pos) as u32;
                clip_region = parse_picture_region(bus, pos);
                pos += rgn_size;
            }
            0x02 => {
                // BkPat (8 bytes) — track for eraseRect pattern fill
                bus.read_bytes_into(pos, &mut bk_pat);
                pos += 8;
            }
            0x03 => {
                // TxFont (2 bytes) — track for subsequent text opcodes
                pict_font_id = bus.read_word(pos) as i16;
                pos += 2;
            }
            0x04 => {
                // TxFace (1 byte in v1, 2 in v2)
                pict_text_face = bus.read_byte(pos);
                pos += if is_v2 { 2 } else { 1 };
            }
            0x05 => {
                // TxMode (2 bytes) — track for draw_picture_text.
                tx_mode = bus.read_word(pos) as i16;
                pos += 2;
            }
            0x06 => {
                // SpExtra (4 bytes): Fixed pixels added to each space
                text_extra.space_extra = bus.read_long(pos) as i32;
                pos += 4;
            }
            0x07 => {
                // PnSize(v:word, h:word) — track for frame opcodes
                pen_size = (bus.read_word(pos) as i16, bus.read_word(pos + 2) as i16);
                pos += 4;
            }
            0x08 => {
                // PnMode (2 bytes)
                pen.mode = bus.read_word(pos);
                pos += 2;
            }
            0x09 => {
                // PnPat (8 bytes) — track for paint/frame/fillRect
                bus.read_bytes_into(pos, &mut pn_pat);
                pos += 8;
            }
            0x0A => {
                // FillPat (8 bytes) — track for fill-variant shape opcodes
                // (kind=4: fillRect / fillOval / etc.). Imaging With
                // QuickDraw 1994, A-7.
                bus.read_bytes_into(pos, &mut fill_pat);
                pos += 8;
            }
            0x0B => {
                // OvSize(v, h): corner oval used by rounded rectangles.
                oval_size = (bus.read_word(pos) as i16, bus.read_word(pos + 2) as i16);
                pos += 4;
            }
            0x0C => {
                // Origin shifts the picture's source coordinate plane by
                // signed dh,dv; destination scale remains unchanged.
                // Imaging With QuickDraw (1994), Appendix A, p. A-5;
                // Executor qPicstuff.cpp, origin().
                let dh = bus.read_word(pos) as i16;
                let dv = bus.read_word(pos + 2) as i16;
                pos += 4;
                frame_left = frame_left.wrapping_add(dh);
                frame_top = frame_top.wrapping_add(dv);

                // An already-installed clip and cached graphics geometry
                // retain their device positions. Rebase their stored source
                // coordinates into the new plane. Compressed text positions
                // stay in recorded coordinates, so the frame shift moves the
                // following relative text just as it moves absolute text.
                if let Some(region) = clip_region.as_mut() {
                    region.rebase(dh, dv);
                }
                if let Some(region) = last_shape_region.as_mut() {
                    region.rebase(dh, dv);
                }
                if let Some(rect) = last_shape_rect.as_mut() {
                    rect.0 = rect.0.wrapping_add(dv);
                    rect.1 = rect.1.wrapping_add(dh);
                    rect.2 = rect.2.wrapping_add(dv);
                    rect.3 = rect.3.wrapping_add(dh);
                }
                line_pen_v = line_pen_v.wrapping_add(dv);
                line_pen_h = line_pen_h.wrapping_add(dh);
            }
            0x0D => {
                // TxSize (2 bytes) — track for subsequent text opcodes
                pict_font_size = bus.read_word(pos) as i16;
                pos += 2;
            }
            0x0E => {
                // FgColor (4 bytes) — map legacy QD colors into the active
                // destination palette.
                let c = bus.read_long(pos);
                let (r, g, b) = super::quickdraw::LEGACY_QD_COLOR_RGB
                    [super::quickdraw::legacy_qd_color_plane_index(c)];
                fg_rgb = [r, g, b];
                fg_idx = pict_qd_color_to_clut_index(c, black_idx, white_idx, device_clut);
                pos += 4;
            }
            0x0F => {
                // BkColor (4 bytes) — same mapping as FgColor.
                let c = bus.read_long(pos);
                let (r, g, b) = super::quickdraw::LEGACY_QD_COLOR_RGB
                    [super::quickdraw::legacy_qd_color_plane_index(c)];
                bg_rgb = [r, g, b];
                bg_idx = pict_qd_color_to_clut_index(c, black_idx, white_idx, device_clut);
                pos += 4;
            }
            0x10 => {
                // TxRatio: numer then denom, each (v, h), for the text that follows
                text_ratio = std::array::from_fn(|i| bus.read_word(pos + i as u32 * 2) as i16);
                pos += 8;
            }
            0x11 => {
                // picVersion / VersionOp
                let version = bus.read_byte(pos);
                pos += 1;
                if version == 0x02 {
                    // PICT v2: skip 0xFF padding byte, switch to word opcodes
                    pos += 1;
                    is_v2 = true;
                }
            }
            0x12..=0x14 => {
                // BkPixPat / PnPixPat / FillPixPat.
                pos = skip_pixpat(bus, pos);
            }
            0x15 => {
                // PnLocHFrac.
                pos += 2;
            }
            0x16 => {
                // ChExtra: added to each nonspace, in 4.12 pixels per TxSize
                text_extra.char_extra = bus.read_word(pos) as i16;
                pos += 2;
            }
            0x1A => {
                // RGBFgCol (6 bytes) - v2 only. Maps the 48-bit RGB to the
                // closest destination CLUT index.
                let r = bus.read_word(pos);
                let g = bus.read_word(pos + 2);
                let b = bus.read_word(pos + 4);
                pos += 6;
                fg_rgb = [r, g, b];
                fg_idx = closest_clut_index(r, g, b, device_clut);
            }
            0x1B => {
                // RGBBkCol (6 bytes) - v2 only. Same mapping.
                let r = bus.read_word(pos);
                let g = bus.read_word(pos + 2);
                let b = bus.read_word(pos + 4);
                pos += 6;
                bg_rgb = [r, g, b];
                bg_idx = closest_clut_index(r, g, b, device_clut);
            }
            0x1C => {
                // HiliteMode (0 bytes).
            }
            0x1D => {
                // HiliteColor (6 bytes). Highlight transfer modes are not
                // modelled by this PICT renderer, but the stream must advance.
                pos += 6;
            }
            0x1E => {
                // DefHilite (0 bytes) - v2 only
            }
            0x1F => {
                // OpColor (6 bytes). Only arithmetic transfer modes consult it.
                pen.op_color = [
                    bus.read_word(pos),
                    bus.read_word(pos + 2),
                    bus.read_word(pos + 4),
                ];
                pos += 6;
            }
            0x20..=0x23 => {
                // Line and ShortLine carry an explicit start. Their From
                // forms continue from the graphics pen's last position.
                if opcode & 1 == 0 {
                    line_pen_v = bus.read_word(pos) as i16;
                    line_pen_h = bus.read_word(pos + 2) as i16;
                    pos += 4;
                }
                let (new_v, new_h) = if opcode & 2 == 0 {
                    let point = (bus.read_word(pos) as i16, bus.read_word(pos + 2) as i16);
                    pos += 4;
                    point
                } else {
                    let dh = bus.read_byte(pos) as i8 as i16;
                    let dv = bus.read_byte(pos + 1) as i8 as i16;
                    pos += 2;
                    (line_pen_v.saturating_add(dv), line_pen_h.saturating_add(dh))
                };

                // Classic QuickDraw DrawLine forces the pattern bit and
                // rejects reserved boolean modes. DoLine still moves the
                // pen, so subsequent From opcodes must keep their origin.
                if !(16..=31).contains(&pen.base_mode()) {
                    draw_picture_line(
                        bus,
                        screen_mode,
                        line_pen_v,
                        line_pen_h,
                        new_v,
                        new_h,
                        dst_top,
                        dst_left,
                        frame_top,
                        frame_left,
                        scale_x,
                        scale_y,
                        clip_region.as_ref(),
                        dst_clip,
                        pen_size,
                        pn_pat,
                        fg_idx,
                    );
                }
                line_pen_v = new_v;
                line_pen_h = new_h;
            }
            0x28 => {
                // LongText: txLoc(v:word, h:word) + count(1) + text
                text_pen_v = bus.read_word(pos) as i16;
                text_pen_h = bus.read_word(pos + 2) as i16;
                pos += 4;
                let len = bus.read_byte(pos) as u32;
                pos += 1;
                let text_start = pos;
                pos += len;
                draw_picture_text(
                    bus,
                    screen_mode,
                    text_pen_v,
                    text_pen_h,
                    text_start,
                    len,
                    pict_font_id,
                    pict_font_size,
                    text_ratio,
                    text_extra,
                    pict_text_face,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    clip_region.as_ref(),
                    dst_clip,
                    fg_idx,
                    bg_idx,
                    tx_mode,
                );
                if is_v2 && !(1 + len).is_multiple_of(2) {
                    pos += 1;
                }
            }
            0x29 => {
                // DHText: dh(1) + count(1) + text
                let dh = i16::from(bus.read_byte(pos));
                pos += 1;
                let len = bus.read_byte(pos) as u32;
                pos += 1;
                let text_start = pos;
                pos += len;
                text_pen_h = text_pen_h.saturating_add(dh);
                draw_picture_text(
                    bus,
                    screen_mode,
                    text_pen_v,
                    text_pen_h,
                    text_start,
                    len,
                    pict_font_id,
                    pict_font_size,
                    text_ratio,
                    text_extra,
                    pict_text_face,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    clip_region.as_ref(),
                    dst_clip,
                    fg_idx,
                    bg_idx,
                    tx_mode,
                );
                if is_v2 && !len.is_multiple_of(2) {
                    pos += 1;
                }
            }
            0x2A => {
                // DVText: dv(1) + count(1) + text
                let dv = i16::from(bus.read_byte(pos));
                pos += 1;
                let len = bus.read_byte(pos) as u32;
                pos += 1;
                let text_start = pos;
                pos += len;
                text_pen_v = text_pen_v.saturating_add(dv);
                draw_picture_text(
                    bus,
                    screen_mode,
                    text_pen_v,
                    text_pen_h,
                    text_start,
                    len,
                    pict_font_id,
                    pict_font_size,
                    text_ratio,
                    text_extra,
                    pict_text_face,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    clip_region.as_ref(),
                    dst_clip,
                    fg_idx,
                    bg_idx,
                    tx_mode,
                );
                if is_v2 && !len.is_multiple_of(2) {
                    pos += 1;
                }
            }
            0x2B => {
                // DHDVText: dh(1) + dv(1) + count(1) + text
                let dh = i16::from(bus.read_byte(pos));
                let dv = i16::from(bus.read_byte(pos + 1));
                pos += 2;
                let len = bus.read_byte(pos) as u32;
                pos += 1;
                let text_start = pos;
                pos += len;
                text_pen_h = text_pen_h.saturating_add(dh);
                text_pen_v = text_pen_v.saturating_add(dv);
                draw_picture_text(
                    bus,
                    screen_mode,
                    text_pen_v,
                    text_pen_h,
                    text_start,
                    len,
                    pict_font_id,
                    pict_font_size,
                    text_ratio,
                    text_extra,
                    pict_text_face,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    clip_region.as_ref(),
                    dst_clip,
                    fg_idx,
                    bg_idx,
                    tx_mode,
                );
                if is_v2 && !(1 + len).is_multiple_of(2) {
                    pos += 1;
                }
            }
            0x2C => {
                // FontName (v2)
                let data_len = bus.read_word(pos) as u32;
                pos += 2 + data_len;
                if is_v2 {
                    pos = align_pict_pos(pos);
                }
            }
            0x2D | 0x2E => {
                // lineJustify / glyphState: word data length followed by data.
                let data_len = bus.read_word(pos) as u32;
                pos += 2 + data_len;
                if is_v2 {
                    pos = align_pict_pos(pos);
                }
            }
            0x24..=0x27 | 0x2F => {
                // Reserved data-bearing opcodes: word length + data.
                let data_len = bus.read_word(pos) as u32;
                pos += 2 + data_len;
                if is_v2 {
                    pos = align_pict_pos(pos);
                }
            }
            // Rectangle drawing opcodes ($30-$34, $38-$3C)
            // Imaging With QuickDraw 1994, Appendix A, A-7
            0x30..=0x34 => {
                // frame/paint/erase/invert/fillRect: Rect(8)
                let (t, l, b, r) = read_shape_rect(bus, pos);
                pos += 8;
                last_shape_rect = Some((t, l, b, r));
                draw_shape_rect(
                    bus,
                    opcode as u8,
                    t,
                    l,
                    b,
                    r,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    screen_mode,
                    clip_region.as_ref(),
                    dst_clip,
                    pen_size,
                    pn_pat,
                    bk_pat,
                    fill_pat,
                    fg_idx,
                    bg_idx,
                    &pen,
                );
            }
            0x38..=0x3C => {
                // frameSameRect etc: 0 bytes; reuse the most recent rect
                if let Some((t, l, b, r)) = last_shape_rect {
                    draw_shape_rect(
                        bus,
                        (opcode - 0x38 + 0x30) as u8,
                        t,
                        l,
                        b,
                        r,
                        dst_top,
                        dst_left,
                        frame_top,
                        frame_left,
                        scale_x,
                        scale_y,
                        screen_mode,
                        clip_region.as_ref(),
                        dst_clip,
                        pen_size,
                        pn_pat,
                        bk_pat,
                        fill_pat,
                        fg_idx,
                        bg_idx,
                        &pen,
                    );
                }
            }
            // Rounded rectangle opcodes ($40-$44, $48-$4C)
            // Imaging With QuickDraw 1994, Appendix A, A-8.
            0x40..=0x44 => {
                let (t, l, b, r) = read_shape_rect(bus, pos);
                pos += 8;
                last_shape_rect = Some((t, l, b, r));
                draw_shape_round_rect(
                    bus,
                    (opcode - 0x40) as u8,
                    t,
                    l,
                    b,
                    r,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    screen_mode,
                    clip_region.as_ref(),
                    dst_clip,
                    oval_size,
                    pen_size,
                    pn_pat,
                    bk_pat,
                    fill_pat,
                    fg_idx,
                    bg_idx,
                    &pen,
                );
            }
            0x48..=0x4C => {
                if let Some((t, l, b, r)) = last_shape_rect {
                    draw_shape_round_rect(
                        bus,
                        (opcode - 0x48) as u8,
                        t,
                        l,
                        b,
                        r,
                        dst_top,
                        dst_left,
                        frame_top,
                        frame_left,
                        scale_x,
                        scale_y,
                        screen_mode,
                        clip_region.as_ref(),
                        dst_clip,
                        oval_size,
                        pen_size,
                        pn_pat,
                        bk_pat,
                        fill_pat,
                        fg_idx,
                        bg_idx,
                        &pen,
                    );
                }
            }
            // Oval opcodes ($50-$54, $58-$5C)
            // Imaging With QuickDraw 1994, Appendix A, A-9
            0x50..=0x54 => {
                let (t, l, b, r) = read_shape_rect(bus, pos);
                pos += 8;
                last_shape_rect = Some((t, l, b, r));
                draw_shape_oval(
                    bus,
                    (opcode - 0x50) as u8,
                    t,
                    l,
                    b,
                    r,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    screen_mode,
                    clip_region.as_ref(),
                    dst_clip,
                    pen_size,
                    pn_pat,
                    bk_pat,
                    fill_pat,
                    fg_idx,
                    bg_idx,
                    &pen,
                );
            }
            0x58..=0x5C => {
                if let Some((t, l, b, r)) = last_shape_rect {
                    draw_shape_oval(
                        bus,
                        (opcode - 0x58) as u8,
                        t,
                        l,
                        b,
                        r,
                        dst_top,
                        dst_left,
                        frame_top,
                        frame_left,
                        scale_x,
                        scale_y,
                        screen_mode,
                        clip_region.as_ref(),
                        dst_clip,
                        pen_size,
                        pn_pat,
                        bk_pat,
                        fill_pat,
                        fg_idx,
                        bg_idx,
                        &pen,
                    );
                }
            }
            // Arc opcodes ($60-$64: rect(8)+startAngle(2)+arcAngle(2)=12;
            // $68-$6C: same-rect variants with just the two angles = 4).
            // Mac convention: 0°=north, positive angle sweeps clockwise.
            // Same-rect variants ($68-$6C) reuse last_shape_rect just
            // like $48-$4C for round rects.
            0x60..=0x64 => {
                let (t, l, b, r) = read_shape_rect(bus, pos);
                let start_angle = bus.read_word(pos + 8) as i16;
                let arc_angle = bus.read_word(pos + 10) as i16;
                pos += 12;
                last_shape_rect = Some((t, l, b, r));
                draw_shape_oval_or_arc(
                    bus,
                    (opcode - 0x60) as u8,
                    t,
                    l,
                    b,
                    r,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    screen_mode,
                    clip_region.as_ref(),
                    dst_clip,
                    Some((start_angle, arc_angle)),
                    pen_size,
                    pn_pat,
                    bk_pat,
                    fill_pat,
                    fg_idx,
                    bg_idx,
                    &pen,
                );
            }
            0x68..=0x6C => {
                let start_angle = bus.read_word(pos) as i16;
                let arc_angle = bus.read_word(pos + 2) as i16;
                pos += 4;
                if let Some((t, l, b, r)) = last_shape_rect {
                    draw_shape_oval_or_arc(
                        bus,
                        (opcode - 0x68) as u8,
                        t,
                        l,
                        b,
                        r,
                        dst_top,
                        dst_left,
                        frame_top,
                        frame_left,
                        scale_x,
                        scale_y,
                        screen_mode,
                        clip_region.as_ref(),
                        dst_clip,
                        Some((start_angle, arc_angle)),
                        pen_size,
                        pn_pat,
                        bk_pat,
                        fill_pat,
                        fg_idx,
                        bg_idx,
                        &pen,
                    );
                }
            }
            // Polygon opcodes ($70-$74: frame/paint/erase/invert/fillPoly).
            // Each has a PolyRec inline: polySize(2) + polyBBox(8) +
            // N*(v,h) vertex pairs.
            0x70..=0x74 => {
                let poly_size = bus.read_word(pos) as u32;
                let poly_ptr = pos;
                pos += poly_size;
                // Pass kind so paint/erase/invert/fill get scanline-filled
                // interior pixels; framePoly (kind=0) uses the edge-draw
                // path. Pass pen_size + pn_pat so framePoly honors PnSize
                // and PnPat.
                render_pict_polygon(
                    bus,
                    poly_ptr,
                    (opcode - 0x70) as u8,
                    pen_size,
                    pn_pat,
                    bk_pat,
                    fill_pat,
                    screen_mode,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    clip_region.as_ref(),
                    dst_clip,
                    fg_idx,
                    bg_idx,
                    &pen,
                );
            }
            0x78..=0x7C => {}
            // Region opcodes ($80-$84: frame/paint/erase/invert/fillRgn,
            // $88-$8C: same-region variants). Decode full scanline regions
            // via parse_picture_region so non-rectangular regions preserve
            // their exact geometry rather than collapsing to their bbox.
            0x80..=0x84 => {
                let rgn_size = bus.read_word(pos) as u32;
                let parsed = parse_picture_region(bus, pos);
                pos += rgn_size;
                last_shape_region = parsed;
                if let Some(ref region) = last_shape_region {
                    let kind = (opcode - 0x80) as u8; // 0=frame .. 4=fill
                    draw_shape_region(
                        bus,
                        kind,
                        region,
                        dst_top,
                        dst_left,
                        frame_top,
                        frame_left,
                        scale_x,
                        scale_y,
                        screen_mode,
                        clip_region.as_ref(),
                        dst_clip,
                        pen_size,
                        pn_pat,
                        bk_pat,
                        fill_pat,
                        fg_idx,
                        bg_idx,
                        &pen,
                    );
                }
            }
            0x88..=0x8C => {
                if let Some(ref region) = last_shape_region {
                    let kind = (opcode - 0x88) as u8; // 0=frame .. 4=fill
                    draw_shape_region(
                        bus,
                        kind,
                        region,
                        dst_top,
                        dst_left,
                        frame_top,
                        frame_left,
                        scale_x,
                        scale_y,
                        screen_mode,
                        clip_region.as_ref(),
                        dst_clip,
                        pen_size,
                        pn_pat,
                        bk_pat,
                        fill_pat,
                        fg_idx,
                        bg_idx,
                        &pen,
                    );
                }
            }
            0x90 | 0x91 => {
                // BitsRect / BitsRgn. The rowBytes high bit selects an
                // indexed PixMap instead of a 1-bit BitMap; unlike the
                // $0098/$0099 forms, its pixel data is unpacked.
                // Imaging With QuickDraw 1994, Appendix A, pp. A-13 and A-17.
                if bus.read_word(pos) & 0x8000 != 0 {
                    let (new_pos, clut16) = parse_indexed_bits_rect(
                        bus,
                        pos,
                        opcode == 0x91,
                        false,
                        dst_top,
                        dst_left,
                        frame_top,
                        frame_left,
                        scale_x,
                        scale_y,
                        screen_mode,
                        device_clut,
                        device_ct_seed,
                        fg_idx,
                        bg_idx,
                        clip_region.as_ref(),
                        dst_clip,
                    );
                    pos = new_pos;
                    if preferred_clut.is_none() {
                        preferred_clut = clut16.clone();
                    }
                    last_clut = clut16.or(last_clut);
                } else {
                    pos = parse_bits_rect(
                        bus,
                        pos,
                        opcode == 0x91,
                        dst_top,
                        dst_left,
                        frame_top,
                        frame_left,
                        scale_x,
                        scale_y,
                        screen_mode,
                        device_clut,
                        fg_idx,
                        bg_idx,
                        clip_region.as_ref(),
                        dst_clip,
                    );
                }
            }
            0x98 | 0x99 => {
                // PackBitsRect / PackBitsRgn - packed bitmap
                let (new_pos, clut16) = parse_indexed_bits_rect(
                    bus,
                    pos,
                    opcode == 0x99,
                    true,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    screen_mode,
                    device_clut,
                    device_ct_seed,
                    fg_idx,
                    bg_idx,
                    clip_region.as_ref(),
                    dst_clip,
                );
                pos = new_pos;
                if let Some(ct) = clut16 {
                    // Always track the most-recent CTab as a fallback. Also
                    // track the FIRST CTab seen — that's usually the
                    // scene-defining PICT drawn before any decorative overlay
                    // PICTs inside a multi-PICT DrawPicture stream.
                    if preferred_clut.is_none() {
                        preferred_clut = Some(ct.clone());
                    } else if !clut_resembles_canonical_8bpp(&ct) {
                        // If we see a non-canonical CTab later, prefer
                        // it over an earlier canonical one (covers
                        // PICT streams where canonical helper PICTs
                        // draw first).
                        if let Some(ref existing) = preferred_clut {
                            if clut_resembles_canonical_8bpp(existing) {
                                preferred_clut = Some(ct.clone());
                            }
                        }
                    }
                    last_clut = Some(ct);
                }
            }
            0x9A | 0x9B => {
                // DirectBitsRect / DirectBitsRgn - direct RGB
                pos = parse_direct_bits_rect(
                    bus,
                    pos,
                    opcode == 0x9B,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    screen_mode,
                    device_clut,
                    fg_rgb,
                    bg_rgb,
                    pen.op_color,
                    clip_region.as_ref(),
                    dst_clip,
                );
            }
            0xA0 => {
                // ShortComment (2 bytes)
                pos += 2;
            }
            0xA1 => {
                // LongComment: kind(2) + size(2) + data
                pos += 2;
                let data_len = bus.read_word(pos) as u32;
                pos += 2 + data_len;
                if is_v2 && !data_len.is_multiple_of(2) {
                    pos += 1;
                }
            }
            0xFF => {
                // EndOfPicture (v1: $FF, v2: $00FF)
                break;
            }
            // --- v2-only opcodes below ---
            0x0C00 => {
                // HeaderOp: extended version 2 pictures record drawing
                // coordinates in the optimal source rectangle, which can
                // differ from the 72-dpi picFrame. Imaging With QuickDraw
                // (1994), Appendix A, pp. A-3 and A-23.
                if bus.read_word(pos) == 0xFFFE {
                    let source_top = bus.read_word(pos + 12) as i16;
                    let source_left = bus.read_word(pos + 14) as i16;
                    let source_bottom = bus.read_word(pos + 16) as i16;
                    let source_right = bus.read_word(pos + 18) as i16;
                    let source_h = i32::from(source_bottom) - i32::from(source_top);
                    let source_w = i32::from(source_right) - i32::from(source_left);
                    if source_h > 0 && source_w > 0 {
                        frame_top = source_top;
                        frame_left = source_left;
                        scale_x = dst_w / f64::from(source_w);
                        scale_y = dst_h / f64::from(source_h);
                    }
                }
                pos += 24;
            }
            0x02FF => {
                // Version (v2, 2 bytes)
                pos += 2;
            }
            0x8201 => {
                // UncompressedQuickTime: a matte for the bits opcode that
                // follows. Inside Macintosh: QuickTime (1993), Table 3-1.
                pending_matte = matte::parse_uncompressed_quicktime_matte(bus, pos);
                let data_len = bus.read_long(pos);
                let Some(next) = checked_skip_pict_data(pos, 4, data_len) else {
                    break;
                };
                pos = next;
            }
            0x8200 => {
                // CompressedQuickTime. QuickTime 1993, Table 3-1:
                // fixed opcode header, optional matte/mask data, an
                // ImageDescription, then the compressed image bytes.
                let (new_pos, clut) = parse_compressed_quicktime(
                    bus,
                    pos,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    scale_x,
                    scale_y,
                    screen_mode,
                    device_clut,
                    clip_region.as_ref(),
                    dst_clip,
                );
                pos = new_pos;
                if let Some(ct) = clut {
                    if preferred_clut.is_none()
                        || preferred_clut
                            .as_ref()
                            .is_some_and(|existing| clut_resembles_canonical_8bpp(existing))
                    {
                        preferred_clut = Some(ct.clone());
                    }
                    last_clut = Some(ct);
                }
            }
            _ => {
                if is_v2 {
                    // v2 reserved opcode skip rules
                    if (0x00A2..=0x00AF).contains(&opcode) {
                        let data_len = bus.read_word(pos) as u32;
                        let Some(next) = checked_skip_pict_data(pos, 2, data_len) else {
                            eprintln!(
                                "[PICT] Reserved v2 opcode 0x{opcode:04X} length overflow - stopping"
                            );
                            break;
                        };
                        pos = next;
                    } else if (0x00B0..=0x00CF).contains(&opcode)
                        || (0x8000..=0x80FF).contains(&opcode)
                    {
                        // 0 bytes — both reserved-range blocks have no payload
                    } else if (0x00D0..=0x00FE).contains(&opcode) || opcode >= 0x8100 {
                        let data_len = bus.read_long(pos);
                        let Some(next) = checked_skip_pict_data(pos, 4, data_len) else {
                            eprintln!(
                                "[PICT] Reserved v2 opcode 0x{opcode:04X} length overflow - stopping"
                            );
                            break;
                        };
                        pos = next;
                    } else if (0x0100..=0x7FFF).contains(&opcode) {
                        pos += u32::from(opcode >> 8) * 2;
                    } else {
                        eprintln!(
                            "[PICT] Unknown v2 opcode 0x{:04X} at offset {} - stopping",
                            opcode,
                            pos - 2 - pic_ptr
                        );
                        break;
                    }
                } else {
                    if let Some(new_pos) = skip_reserved_v1_opcode(bus, opcode, pos) {
                        pos = new_pos;
                        continue;
                    }
                    eprintln!(
                        "[PICT] Unknown v1 opcode 0x{:02X} at offset {} - stopping",
                        opcode,
                        pos - 1 - pic_ptr
                    );
                    break;
                }
            }
        }

        if let Some((backdrop, mapping)) = matte_backdrop {
            backdrop.composite(bus, &mapping, screen_mode, device_clut, dst_clip);
        }
    }

    // Prefer the first non-canonical CTab if any PackBitsRect emitted
    // one (scene palette); fall back to the last CTab seen otherwise.
    let returned_clut = preferred_clut.or(last_clut);
    (true, returned_clut)
}

#[allow(clippy::too_many_arguments)]
fn parse_compressed_quicktime(
    bus: &mut MacMemoryBus,
    pos: u32,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    screen_mode: (u32, u32, u16, u16, u16),
    device_clut: &[[u16; 3]; 256],
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
) -> (u32, Option<Vec<[u16; 3]>>) {
    let payload_size = bus.read_long(pos);
    let end = align_pict_pos(pos.saturating_add(4).saturating_add(payload_size));
    let mut cursor = pos + 4;
    if payload_size < 68 {
        return (end, None);
    }

    let _version = bus.read_word(cursor);
    cursor += 2;
    // The final row of a QuickTime MatrixRecord contains 16.16 translation.
    // Apply it in picture coordinates before mapping the picture to its destination.
    let matrix_dx = (bus.read_long(cursor + 24) as i32) >> 16;
    let matrix_dy = (bus.read_long(cursor + 28) as i32) >> 16;
    cursor += 36; // MatrixRecord
    let matte_size = bus.read_long(cursor);
    cursor += 4;
    cursor += 8; // matteRect
    let _mode = bus.read_word(cursor);
    cursor += 2;
    let src_top = bus.read_word(cursor) as i16;
    let src_left = bus.read_word(cursor + 2) as i16;
    let src_bottom = bus.read_word(cursor + 4) as i16;
    let src_right = bus.read_word(cursor + 6) as i16;
    cursor += 8;
    cursor += 4; // accuracy
    let mask_size = bus.read_long(cursor);
    cursor += 4;

    if matte_size != 0 {
        let matte_description_size = bus.read_long(cursor);
        cursor = cursor
            .saturating_add(matte_description_size)
            .saturating_add(matte_size);
    }
    cursor = cursor.saturating_add(mask_size);
    if cursor.saturating_add(86) > end {
        return (end, None);
    }

    let description_size = bus.read_long(cursor);
    let codec = bus.read_long(cursor + 4);
    let width = usize::from(bus.read_word(cursor + 32));
    let height = usize::from(bus.read_word(cursor + 34));
    let data_size = bus.read_long(cursor + 44);
    let depth = bus.read_word(cursor + 82);

    let mut source_clut = vec![[0u16; 3]; 256];
    if depth <= 8 && description_size >= 94 {
        let mut table = cursor + 86;
        let _seed = bus.read_long(table);
        table += 4;
        let flags = bus.read_word(table);
        table += 2;
        let size = usize::from(bus.read_word(table));
        table += 2;
        for index in 0..=size.min(255) {
            let value = usize::from(bus.read_word(table));
            let destination = if flags & 0x8000 != 0 { index } else { value };
            if destination < source_clut.len() {
                source_clut[destination] = [
                    bus.read_word(table + 2),
                    bus.read_word(table + 4),
                    bus.read_word(table + 6),
                ];
            }
            table += 8;
        }
    }

    if trace_pict_enabled() {
        let codec_bytes = codec.to_be_bytes();
        eprintln!(
            "[PICT] CompressedQuickTime codec='{}' size={}x{} depth={} data={} src=({},{}..{},{})",
            String::from_utf8_lossy(&codec_bytes),
            width,
            height,
            depth,
            data_size,
            src_top,
            src_left,
            src_bottom,
            src_right,
        );
    }

    let is_smc = codec == u32::from_be_bytes(*b"smc ");
    let is_rle = codec == u32::from_be_bytes(*b"rle ");
    let is_still_image = codec == u32::from_be_bytes(*b"jpeg")
        || codec == u32::from_be_bytes(*b"png ");

    if (!is_smc && !is_rle && !is_still_image) || width == 0 || height == 0 {
        return (end, Some(source_clut));
    }
    let data_start = cursor.saturating_add(description_size);
    if description_size < 86 || data_start.saturating_add(data_size) > end
        || (is_still_image && data_size > 64 * 1024 * 1024) {
        return (end, Some(source_clut));
    }
    let compressed = bus.read_bytes(data_start, data_size as usize);

    let (screen_base, screen_rb, screen_w, screen_h, pixel_size) = (
        screen_mode.0,
        screen_mode.1,
        i32::from(screen_mode.2),
        i32::from(screen_mode.3),
        screen_mode.4,
    );

    let crop_top = i32::from(src_top).max(0).min(height as i32);
    let crop_left = i32::from(src_left).max(0).min(width as i32);
    let crop_bottom = i32::from(src_bottom).max(crop_top).min(height as i32);
    let crop_right = i32::from(src_right).max(crop_left).min(width as i32);

    if is_still_image {
        let Some(pixels) = super::pict_image::decode(codec, &compressed, width, height) else {
            return (end, None);
        };
        for source_y in crop_top..crop_bottom {
            for source_x in crop_left..crop_right {
                if clip_region.is_some_and(|clip| !clip.contains(source_y + matrix_dy, source_x + matrix_dx)) {
                    continue;
                }
                let x = ((source_x + matrix_dx - i32::from(frame_left)) as f64 * scale_x) as i32
                    + i32::from(dst_left);
                let y = ((source_y + matrix_dy - i32::from(frame_top)) as f64 * scale_y) as i32
                    + i32::from(dst_top);
                let [r, g, b] = pixels.get_pixel(source_x as u32, source_y as u32).0;
                let rgb = [u16::from(r) * 257, u16::from(g) * 257, u16::from(b) * 257];
                match pixel_size {
                    16 => write_rgb555_pixel_clipped(bus, screen_base, screen_rb, x, y,
                        (u16::from(r >> 3) << 10) | (u16::from(g >> 3) << 5) | u16::from(b >> 3),
                        screen_w, screen_h, dst_clip),
                    32 => write_rgb32_pixel_clipped(bus, screen_base, screen_rb, x, y,
                        rgb, screen_w, screen_h, dst_clip),
                    _ => write_pixel_clipped(bus, screen_base, screen_rb, x, y,
                        closest_clut_index(rgb[0], rgb[1], rgb[2], device_clut),
                        screen_w, screen_h, pixel_size, dst_clip),
                }
            }
        }
    } else if is_rle && depth == 16 {
        let mut decoder = super::qtrle::QtRle16Decoder::new(width, height);
        let Ok(pixels) = decoder.decode(&compressed) else {
            return (end, Some(source_clut));
        };
        for source_y in crop_top..crop_bottom {
            for source_x in crop_left..crop_right {
                if clip_region.is_some_and(|clip| !clip.contains(source_y + matrix_dy, source_x + matrix_dx)) {
                    continue;
                }
                let x =
                    ((source_x + matrix_dx - i32::from(frame_left)) as f64 * scale_x) as i32 + i32::from(dst_left);
                let y =
                    ((source_y + matrix_dy - i32::from(frame_top)) as f64 * scale_y) as i32 + i32::from(dst_top);
                let pixel = pixels[source_y as usize * width + source_x as usize];
                if pixel_size == 16 {
                    write_rgb555_pixel_clipped(
                        bus,
                        screen_base,
                        screen_rb,
                        x,
                        y,
                        pixel,
                        screen_w,
                        screen_h,
                        dst_clip,
                    );
                } else if pixel_size == 32 {
                    if x >= 0
                        && y >= 0
                        && x < screen_w
                        && y < screen_h
                        && dst_clip_contains(dst_clip, x, y)
                    {
                        let r = (((pixel >> 10) & 0x1F) * 255 / 31) as u32;
                        let g = (((pixel >> 5) & 0x1F) * 255 / 31) as u32;
                        let b = ((pixel & 0x1F) * 255 / 31) as u32;
                        let addr = screen_base + (y as u32) * screen_rb + (x as u32) * 4;
                        bus.write_long(addr, (r << 16) | (g << 8) | b);
                    }
                } else {
                    let r = (((pixel >> 10) & 0x1F) * 255 / 31) as u8;
                    let g = (((pixel >> 5) & 0x1F) * 255 / 31) as u8;
                    let b = ((pixel & 0x1F) * 255 / 31) as u8;
                    let idx = closest_clut_index(
                        r as u16 * 257,
                        g as u16 * 257,
                        b as u16 * 257,
                        device_clut,
                    );
                    write_pixel_clipped(
                        bus,
                        screen_base,
                        screen_rb,
                        x,
                        y,
                        idx,
                        screen_w,
                        screen_h,
                        pixel_size,
                        dst_clip,
                    );
                }
            }
        }
    } else {
        let mut smc_dec;
        let mut rle_dec;
        let pixels: &[u8] = if is_smc {
            smc_dec = super::smc::SmcDecoder::new(width, height);
            let Ok(px) = smc_dec.decode(&compressed) else {
                return (end, Some(source_clut));
            };
            px
        } else if is_rle && depth <= 8 {
            rle_dec = super::qtrle::QtRleDecoder::new(width, height);
            let Ok(px) = rle_dec.decode(&compressed) else {
                return (end, Some(source_clut));
            };
            px
        } else {
            return (end, Some(source_clut));
        };

        let color_map = build_src_to_dst_table(&source_clut, device_clut);
        for source_y in crop_top..crop_bottom {
            for source_x in crop_left..crop_right {
                if clip_region.is_some_and(|clip| !clip.contains(source_y + matrix_dy, source_x + matrix_dx)) {
                    continue;
                }
                let x =
                    ((source_x + matrix_dx - i32::from(frame_left)) as f64 * scale_x) as i32 + i32::from(dst_left);
                let y =
                    ((source_y + matrix_dy - i32::from(frame_top)) as f64 * scale_y) as i32 + i32::from(dst_top);
                let source_index = pixels[source_y as usize * width + source_x as usize];
                let rgb = source_clut[usize::from(source_index)];
                if pixel_size == 16 {
                    let pixel = ((rgb[0] >> 11) << 10) | ((rgb[1] >> 11) << 5) | (rgb[2] >> 11);
                    write_rgb555_pixel_clipped(
                        bus,
                        screen_base,
                        screen_rb,
                        x,
                        y,
                        pixel,
                        screen_w,
                        screen_h,
                        dst_clip,
                    );
                    continue;
                }
                if pixel_size == 32 {
                    write_rgb32_pixel_clipped(
                        bus,
                        screen_base,
                        screen_rb,
                        x,
                        y,
                        rgb,
                        screen_w,
                        screen_h,
                        dst_clip,
                    );
                    continue;
                }
                write_pixel_clipped(
                    bus,
                    screen_base,
                    screen_rb,
                    x,
                    y,
                    color_map[usize::from(source_index)],
                    screen_w,
                    screen_h,
                    pixel_size,
                    dst_clip,
                );
            }
        }
    }

    // QuickTime appends a QuickDraw-only warning after compressed image
    // data so systems without the Image Compression Manager can explain
    // why the picture was not drawn. The installed ICM suppresses that
    // fallback after a successful decode. Its stream begins with a
    // deliberately bogus PnSize opcode whose vertical value is $00AE and
    // whose horizontal value gives the byte count to skip.
    //
    // QuickTime 1993, pp. 3-25 to 3-26 documents the warning and the
    // $8200 payload. Apple DTS's August 1992 Macintosh Q&A additionally
    // confirms that QuickTime ignores the following fallback after it has
    // displayed the compressed image.
    let final_pos = if bus.read_long(end) == 0x0007_00AE {
        end.saturating_add(6)
            .saturating_add(u32::from(bus.read_word(end + 4)))
    } else {
        // Some QuickTime versions emit the standard 69-by-44 monochrome
        // warning as PackBitsRect instead of the PnSize-delimited form.
        skip_quicktime_packbits_warning(bus, end, 0xaa7e_c993_dc0c_a746).unwrap_or(end)
    };

    (final_pos, if is_still_image { None } else { Some(source_clut) })
}

// Recognize the standard warning by its geometry and packed-pixel fingerprint.
// Do not skip arbitrary monochrome drawing following a compressed image.
fn skip_quicktime_packbits_warning(bus: &MacMemoryBus, pos: u32, fingerprint: u64) -> Option<u32> {
    if bus.read_word(pos) != 0x0098 || bus.read_word(pos + 2) != 10
        || bus.read_long(pos + 4) != 0 || bus.read_long(pos + 8) != 0x002c_0045
        || bus.read_long(pos + 12) != 0 || bus.read_long(pos + 16) != 0x002c_0045
        || bus.read_word(pos + 28) != 0
    {
        return None;
    }
    let mut cursor = pos.checked_add(30)?;
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for _ in 0..44 {
        let row_len = u32::from(bus.read_byte(cursor));
        if row_len > 20 { return None; }
        for offset in 0..=row_len {
            hash ^= u64::from(bus.read_byte(cursor.checked_add(offset)?));
            hash = hash.wrapping_mul(0x100_0000_01b3);
        }
        cursor = cursor.checked_add(1 + row_len)?;
    }
    (hash == fingerprint).then(|| align_pict_pos(cursor))
}

pub(crate) fn peek_initial_packbits_clut(
    bus: &MacMemoryBus,
    pic_ptr: u32,
) -> Option<Vec<[u16; 3]>> {
    if pic_ptr == 0 {
        return None;
    }

    let frame_top = bus.read_word(pic_ptr + 2) as i16;
    let frame_left = bus.read_word(pic_ptr + 4) as i16;
    let frame_bottom = bus.read_word(pic_ptr + 6) as i16;
    let frame_right = bus.read_word(pic_ptr + 8) as i16;
    if frame_bottom <= frame_top || frame_right <= frame_left {
        return None;
    }

    let mut pos = pic_ptr + 10;
    let mut is_v2 = false;
    for _ in 0..10000 {
        if is_v2 && !pos.is_multiple_of(2) {
            pos += 1;
        }
        let opcode = if is_v2 {
            let opcode = bus.read_word(pos);
            pos += 2;
            opcode
        } else {
            let opcode = bus.read_byte(pos) as u16;
            pos += 1;
            opcode
        };

        match opcode {
            0x00 => {}
            0x01 => {
                let rgn_size = bus.read_word(pos) as u32;
                pos += rgn_size;
            }
            0x02 | 0x09 | 0x0A | 0x10 => pos += 8,
            0x03 | 0x05 | 0x08 | 0x0D | 0x15 | 0x16 | 0xA0 | 0x02FF => pos += 2,
            0x04 => pos += if is_v2 { 2 } else { 1 },
            0x06 | 0x07 | 0x0B | 0x0C | 0x0E | 0x0F => pos += 4,
            0x11 => {
                let version = bus.read_byte(pos);
                pos += 1;
                if version == 0x02 {
                    pos += 1;
                    is_v2 = true;
                }
            }
            0x12..=0x14 => pos = skip_pixpat(bus, pos),
            0x1A | 0x1B | 0x1D | 0x1F => pos += 6,
            0x1C | 0x1E => {}
            0x24..=0x27 | 0x2C..=0x2F => {
                let data_len = bus.read_word(pos) as u32;
                pos += 2 + data_len;
                if is_v2 {
                    pos = align_pict_pos(pos);
                }
            }
            0x90 | 0x91 if bus.read_word(pos) & 0x8000 != 0 => {
                return peek_pack_bits_rect_clut(bus, pos);
            }
            0x98 | 0x99 => return peek_pack_bits_rect_clut(bus, pos),
            0xA1 => {
                pos += 2;
                let data_len = bus.read_word(pos) as u32;
                pos += 2 + data_len;
                if is_v2 && !data_len.is_multiple_of(2) {
                    pos += 1;
                }
            }
            0xFF => return None,
            0x0C00 => pos += 24,
            _ => {
                if is_v2 {
                    if (0x00A2..=0x00AF).contains(&opcode) {
                        let data_len = bus.read_word(pos) as u32;
                        pos = checked_skip_pict_data(pos, 2, data_len)?;
                    } else if (0x00B0..=0x00CF).contains(&opcode)
                        || (0x8000..=0x80FF).contains(&opcode)
                    {
                    } else if (0x00D0..=0x00FE).contains(&opcode) || opcode >= 0x8100 {
                        let data_len = bus.read_long(pos);
                        pos = checked_skip_pict_data(pos, 4, data_len)?;
                    } else if (0x0100..=0x7FFF).contains(&opcode) {
                        pos += u32::from(opcode >> 8) * 2;
                    } else {
                        return None;
                    }
                } else if let Some(new_pos) = skip_reserved_v1_opcode(bus, opcode, pos) {
                    pos = new_pos;
                } else {
                    return None;
                }
            }
        }
    }

    None
}

fn peek_pack_bits_rect_clut(bus: &MacMemoryBus, pos: u32) -> Option<Vec<[u16; 3]>> {
    let row_bytes_raw = bus.read_word(pos);
    if (row_bytes_raw & 0x8000) == 0 {
        return None;
    }
    let (pos, pm) = read_pixmap(bus, pos);
    let (pos, colors16, _ct_seed) = read_color_table(bus, pos);
    let mode = bus.read_word(pos + 16);
    if pm.pixel_size == 8 && pm.cmp_count == 1 && (mode & 0x003F) == 0 {
        Some(colors16)
    } else {
        None
    }
}

/// Read a PixMap structure from PICT data. Returns (pos, PixMapInfo).
struct PixMapInfo {
    row_bytes: u16,
    bounds_top: i16,
    bounds_left: i16,
    bounds_bottom: i16,
    bounds_right: i16,
    pixel_size: u16,
    cmp_count: u16,
    /// PixMap.packType: 0=default (no compression for >8bpp; PackBits for ≤8bpp),
    /// 1=no packing, 2=drop pad byte, 3=byte-PackBits on 16-bit pixels, 4=byte-PackBits
    /// on cmpCount component planes per row.
    /// Imaging With QuickDraw 1994, 4-29.
    pack_type: u16,
}

/// Read PixMap with baseAddr prefix (for DirectBitsRect).
fn read_pixmap_with_base(bus: &MacMemoryBus, mut pos: u32) -> (u32, PixMapInfo) {
    let _base_addr = bus.read_long(pos);
    pos += 4;
    read_pixmap(bus, pos)
}

/// Read PixMap starting from rowBytes (for PackBitsRect).
fn read_pixmap(bus: &MacMemoryBus, mut pos: u32) -> (u32, PixMapInfo) {
    let row_bytes_raw = bus.read_word(pos);
    pos += 2;
    let row_bytes = row_bytes_raw & 0x3FFF;
    let bounds_top = bus.read_word(pos) as i16;
    pos += 2;
    let bounds_left = bus.read_word(pos) as i16;
    pos += 2;
    let bounds_bottom = bus.read_word(pos) as i16;
    pos += 2;
    let bounds_right = bus.read_word(pos) as i16;
    pos += 2;
    let _version = bus.read_word(pos);
    pos += 2;
    let pack_type = bus.read_word(pos);
    pos += 2;
    let _pack_size = bus.read_long(pos);
    pos += 4;
    let _h_res = bus.read_long(pos);
    pos += 4;
    let _v_res = bus.read_long(pos);
    pos += 4;
    let _pixel_type = bus.read_word(pos);
    pos += 2;
    let pixel_size = bus.read_word(pos);
    pos += 2;
    let cmp_count = bus.read_word(pos);
    pos += 2;
    let _cmp_size = bus.read_word(pos);
    pos += 2;
    let _plane_bytes = bus.read_long(pos);
    pos += 4;
    let _pm_table = bus.read_long(pos);
    pos += 4;
    let _pm_reserved = bus.read_long(pos);
    pos += 4;

    (
        pos,
        PixMapInfo {
            row_bytes,
            bounds_top,
            bounds_left,
            bounds_bottom,
            bounds_right,
            pixel_size,
            cmp_count,
            pack_type,
        },
    )
}

fn skip_pixpat(bus: &MacMemoryBus, mut pos: u32) -> u32 {
    let pat_type = bus.read_word(pos);
    pos += 2;
    pos += 8; // Pat1Data.

    if pat_type == 2 {
        // ditherPat: RGBColor follows the old Pattern.
        return pos + 6;
    }

    if pat_type != 1 {
        return pos;
    }

    let (new_pos, pm) = read_pixmap(bus, pos);
    pos = new_pos;
    let (new_pos, _colors16, _ct_seed) = read_color_table(bus, pos);
    pos = new_pos;
    skip_pixdata(bus, pos, &pm)
}

fn skip_pixdata(bus: &MacMemoryBus, mut pos: u32, pm: &PixMapInfo) -> u32 {
    let height = (pm.bounds_bottom - pm.bounds_top).max(0) as u32;
    let row_bytes = u32::from(pm.row_bytes);

    if pm.pack_type == 1 || pm.row_bytes < 8 {
        return pos + row_bytes.saturating_mul(height);
    }

    if pm.pack_type == 2 {
        let data_bytes = if pm.pixel_size == 32 {
            row_bytes.saturating_mul(height).saturating_mul(3) / 4
        } else {
            row_bytes.saturating_mul(height)
        };
        return pos + data_bytes;
    }

    for _ in 0..height {
        let byte_count = if pm.row_bytes > 250 {
            let count = u32::from(bus.read_word(pos));
            pos += 2;
            count
        } else {
            let count = u32::from(bus.read_byte(pos));
            pos += 1;
            count
        };
        pos += byte_count;
    }

    pos
}

// A bounded view shared by complete and incremental picture scans.
struct PictureBytes<'a> {
    data: &'a [u8],
    needed: std::cell::Cell<usize>,
}

impl<'a> PictureBytes<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            needed: std::cell::Cell::new(0),
        }
    }

    fn require(&self, end: usize) -> bool {
        if end <= self.data.len() {
            return true;
        }
        self.needed.set(self.needed.get().max(end));
        false
    }

    fn get(&self, pos: usize) -> Option<&u8> {
        self.require(pos.checked_add(1)?).then(|| &self.data[pos])
    }
}

fn read_pict_u16(bytes: &PictureBytes<'_>, pos: usize) -> Option<u16> {
    let hi = *bytes.get(pos)?;
    let lo = *bytes.get(pos + 1)?;
    Some(u16::from_be_bytes([hi, lo]))
}

fn read_pict_u32(bytes: &PictureBytes<'_>, pos: usize) -> Option<u32> {
    let b0 = *bytes.get(pos)?;
    let b1 = *bytes.get(pos + 1)?;
    let b2 = *bytes.get(pos + 2)?;
    let b3 = *bytes.get(pos + 3)?;
    Some(u32::from_be_bytes([b0, b1, b2, b3]))
}

fn pict_add(pos: usize, amount: usize, bytes: &PictureBytes<'_>) -> Option<usize> {
    let next = pos.checked_add(amount)?;
    if bytes.require(next) {
        Some(next)
    } else {
        None
    }
}

fn pict_align_index(pos: usize, bytes: &PictureBytes<'_>) -> Option<usize> {
    pict_add(pos, usize::from(!pos.is_multiple_of(2)), bytes)
}

fn read_pixmap_bytes(bytes: &PictureBytes<'_>, mut pos: usize) -> Option<(usize, PixMapInfo)> {
    let row_bytes_raw = read_pict_u16(bytes, pos)?;
    pos += 2;
    let row_bytes = row_bytes_raw & 0x3FFF;
    let bounds_top = read_pict_u16(bytes, pos)? as i16;
    pos += 2;
    let bounds_left = read_pict_u16(bytes, pos)? as i16;
    pos += 2;
    let bounds_bottom = read_pict_u16(bytes, pos)? as i16;
    pos += 2;
    let bounds_right = read_pict_u16(bytes, pos)? as i16;
    pos += 2;
    pos = pict_add(pos, 2, bytes)?; // version
    let pack_type = read_pict_u16(bytes, pos)?;
    pos += 2;
    pos = pict_add(pos, 4 + 4 + 4 + 2, bytes)?; // packSize, hRes, vRes, pixelType
    let pixel_size = read_pict_u16(bytes, pos)?;
    pos += 2;
    let cmp_count = read_pict_u16(bytes, pos)?;
    pos += 2;
    pos = pict_add(pos, 2 + 4 + 4 + 4, bytes)?; // cmpSize, planeBytes, pmTable, pmReserved

    Some((
        pos,
        PixMapInfo {
            row_bytes,
            bounds_top,
            bounds_left,
            bounds_bottom,
            bounds_right,
            pixel_size,
            cmp_count,
            pack_type,
        },
    ))
}

fn skip_color_table_bytes(bytes: &PictureBytes<'_>, pos: usize) -> Option<usize> {
    let ct_size = usize::from(read_pict_u16(bytes, pos + 6)?);
    pict_add(
        pos,
        8usize.checked_add((ct_size + 1).checked_mul(8)?)?,
        bytes,
    )
}

fn skip_pixpat_bytes(bytes: &PictureBytes<'_>, mut pos: usize) -> Option<usize> {
    let pat_type = read_pict_u16(bytes, pos)?;
    pos = pict_add(pos, 2 + 8, bytes)?;

    if pat_type == 2 {
        return pict_add(pos, 6, bytes);
    }
    if pat_type != 1 {
        return Some(pos);
    }

    let (new_pos, pm) = read_pixmap_bytes(bytes, pos)?;
    let new_pos = skip_color_table_bytes(bytes, new_pos)?;
    skip_pixdata_bytes(bytes, new_pos, &pm)
}

fn skip_pixdata_bytes(bytes: &PictureBytes<'_>, mut pos: usize, pm: &PixMapInfo) -> Option<usize> {
    let height =
        usize::try_from((i32::from(pm.bounds_bottom) - i32::from(pm.bounds_top)).max(0)).ok()?;
    let row_bytes = usize::from(pm.row_bytes);

    if pm.pack_type == 1 || pm.row_bytes < 8 {
        return pict_add(pos, row_bytes.checked_mul(height)?, bytes);
    }

    if pm.pack_type == 2 {
        let data_bytes = if pm.pixel_size == 32 {
            row_bytes.checked_mul(height)?.checked_mul(3)? / 4
        } else {
            row_bytes.checked_mul(height)?
        };
        return pict_add(pos, data_bytes, bytes);
    }

    for _ in 0..height {
        let byte_count = if pm.row_bytes > 250 {
            let count = usize::from(read_pict_u16(bytes, pos)?);
            pos = pict_add(pos, 2, bytes)?;
            count
        } else {
            let count = usize::from(*bytes.get(pos)?);
            pos = pict_add(pos, 1, bytes)?;
            count
        };
        pos = pict_add(pos, byte_count, bytes)?;
    }

    Some(pos)
}

fn skip_bits_rect_bytes(bytes: &PictureBytes<'_>, mut pos: usize, has_rgn: bool) -> Option<usize> {
    if read_pict_u16(bytes, pos)? & 0x8000 != 0 {
        return skip_indexed_bits_rect_bytes(bytes, pos, has_rgn, false);
    }
    let row_bytes = usize::from(read_pict_u16(bytes, pos)? & 0x3FFF);
    let bounds_top = read_pict_u16(bytes, pos + 2)? as i16;
    let bounds_bottom = read_pict_u16(bytes, pos + 6)? as i16;
    pos = pict_add(pos, 10 + 18, bytes)?;
    if has_rgn {
        let rgn_size = usize::from(read_pict_u16(bytes, pos)?);
        pos = pict_add(pos, rgn_size, bytes)?;
    }
    let height = usize::try_from((i32::from(bounds_bottom) - i32::from(bounds_top)).max(0)).ok()?;
    pict_add(pos, row_bytes.checked_mul(height)?, bytes)
}

fn skip_pack_bits_rect_bytes(bytes: &PictureBytes<'_>, pos: usize, has_rgn: bool) -> Option<usize> {
    skip_indexed_bits_rect_bytes(bytes, pos, has_rgn, true)
}

fn skip_indexed_bits_rect_bytes(
    bytes: &PictureBytes<'_>,
    mut pos: usize,
    has_rgn: bool,
    packed: bool,
) -> Option<usize> {
    let row_bytes_raw = read_pict_u16(bytes, pos)?;
    let is_pixmap = (row_bytes_raw & 0x8000) != 0;
    let pm = if is_pixmap {
        let (new_pos, pm) = read_pixmap_bytes(bytes, pos)?;
        pos = skip_color_table_bytes(bytes, new_pos)?;
        pm
    } else {
        let row_bytes = row_bytes_raw & 0x3FFF;
        let bounds_top = read_pict_u16(bytes, pos + 2)? as i16;
        let bounds_left = read_pict_u16(bytes, pos + 4)? as i16;
        let bounds_bottom = read_pict_u16(bytes, pos + 6)? as i16;
        let bounds_right = read_pict_u16(bytes, pos + 8)? as i16;
        pos = pict_add(pos, 10, bytes)?;
        PixMapInfo {
            row_bytes,
            bounds_top,
            bounds_left,
            bounds_bottom,
            bounds_right,
            pixel_size: 1,
            cmp_count: 1,
            pack_type: 0,
        }
    };

    pos = pict_add(pos, 18, bytes)?;
    if has_rgn {
        let rgn_size = usize::from(read_pict_u16(bytes, pos)?);
        pos = pict_add(pos, rgn_size, bytes)?;
    }
    if packed {
        skip_pixdata_bytes(bytes, pos, &pm)
    } else {
        let height =
            usize::try_from((i32::from(pm.bounds_bottom) - i32::from(pm.bounds_top)).max(0))
                .ok()?;
        pict_add(pos, usize::from(pm.row_bytes).checked_mul(height)?, bytes)
    }
}

fn skip_direct_bits_rect_bytes(
    bytes: &PictureBytes<'_>,
    mut pos: usize,
    has_rgn: bool,
) -> Option<usize> {
    pos = pict_add(pos, 4, bytes)?; // baseAddr
    let (new_pos, pm) = read_pixmap_bytes(bytes, pos)?;
    // Direct pixels have no ColorTable.
    pos = pict_add(new_pos, 18, bytes)?;
    if has_rgn {
        let rgn_size = usize::from(read_pict_u16(bytes, pos)?);
        pos = pict_add(pos, rgn_size, bytes)?;
    }
    skip_pixdata_bytes(bytes, pos, &pm)
}

fn skip_v1_reserved_bytes(bytes: &PictureBytes<'_>, opcode: u16, pos: usize) -> Option<usize> {
    match opcode {
        0x35..=0x37 | 0x45..=0x47 | 0x55..=0x57 => pict_add(pos, 8, bytes),
        0x3D..=0x3F | 0x4D..=0x4F | 0x5D..=0x5F | 0x7D..=0x7F | 0x8D..=0x8F => Some(pos),
        0x65..=0x67 => pict_add(pos, 12, bytes),
        0x6D..=0x6F => pict_add(pos, 4, bytes),
        0x75..=0x77 | 0x85..=0x87 => {
            let data_len = usize::from(read_pict_u16(bytes, pos)?);
            pict_add(pos, data_len, bytes)
        }
        _ => None,
    }
}

/// Return the byte length of a Picture record through EndOfPicture.
///
/// Color QuickDraw can ignore the 16-bit `picSize` field and read a picture
/// until the end-of-picture opcode, which is required for large spooled PICT
/// files. Inside Macintosh Volume V, V-92.
pub(crate) fn picture_stream_len(bytes: &[u8]) -> Option<usize> {
    match picture_stream_progress(bytes) {
        PictureStreamProgress::Complete(length) => Some(length),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PictureStreamProgress {
    Complete(usize),
    Need(usize),
    Invalid,
}

/// Inspect only available bytes and report the next required total length.
/// Callers can request exactly the missing suffix from getPicProc, without
/// trusting picSize or reading through EndOfPicture into a following record.
pub(crate) fn picture_stream_progress(data: &[u8]) -> PictureStreamProgress {
    let bytes = PictureBytes::new(data);
    match walk_picture_bytes(&bytes, |_, _, _| Some(())) {
        Some(length) => PictureStreamProgress::Complete(length),
        None if bytes.needed.get() > data.len() => PictureStreamProgress::Need(bytes.needed.get()),
        None => PictureStreamProgress::Invalid,
    }
}

/// A validated PICT operation, excluding its opcode but retaining any
/// format-required payload padding. Data remains independent of guest memory
/// while a cooperative callback is executing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PictureCommand {
    pub opcode: u16,
    pub data: Vec<u8>,
}

/// Decode the same bounded stream used by getPicProc and picture metadata.
/// Validate every complete operation before exposing it to guest playback;
/// malformed or truncated streams must not execute a partial script.
pub(crate) fn picture_commands(data: &[u8]) -> Option<Vec<PictureCommand>> {
    let bytes = PictureBytes::new(data);
    let mut commands = Vec::new();
    walk_picture_bytes(&bytes, |opcode, start, end| {
        commands.push(PictureCommand {
            opcode,
            data: data.get(start..end)?.to_vec(),
        });
        Some(())
    })?;
    Some(commands)
}

/// Basic Picture Utilities metadata, independent of the destination display.
/// Imaging With QuickDraw (1994), PictInfo, pp. 7-31--7-34.
pub(crate) struct PictureBasicInfo {
    pub depth: u16,
    pub h_res: u32,
    pub v_res: u32,
    pub source_rect: [i16; 4],
}

pub(crate) fn picture_basic_info(data: &[u8]) -> Option<PictureBasicInfo> {
    let reader = PictureBytes::new(data);
    let bytes = &reader;
    let rect_at = |pos| -> Option<[i16; 4]> {
        Some([
            read_pict_u16(bytes, pos)? as i16,
            read_pict_u16(bytes, pos + 2)? as i16,
            read_pict_u16(bytes, pos + 4)? as i16,
            read_pict_u16(bytes, pos + 6)? as i16,
        ])
    };
    let mut info = PictureBasicInfo {
        depth: 1,
        h_res: 72 << 16,
        v_res: 72 << 16,
        source_rect: rect_at(2)?,
    };
    walk_picture_bytes(bytes, |opcode, pos, _end| {
        let pixmap = match opcode {
            0x90 | 0x91 | 0x98 | 0x99 if read_pict_u16(bytes, pos)? & 0x8000 != 0 => Some(pos),
            0x9A | 0x9B => Some(pos + 4),
            0x12..=0x14 if read_pict_u16(bytes, pos)? == 1 => Some(pos + 10),
            _ => None,
        };
        if let Some(pos) = pixmap {
            let (_, pm) = read_pixmap_bytes(bytes, pos)?;
            info.depth = info.depth.max(pm.pixel_size);
        }
        if opcode == 0x0C00 && read_pict_u16(bytes, pos)? == 0xFFFE {
            info.h_res = read_pict_u32(bytes, pos + 4)?;
            info.v_res = read_pict_u32(bytes, pos + 8)?;
            info.source_rect = rect_at(pos + 12)?;
        }
        Some(())
    })?;
    let [top, left, bottom, right] = info.source_rect;
    info.source_rect = [0, 0, bottom.checked_sub(top)?, right.checked_sub(left)?];
    Some(info)
}

fn walk_picture_bytes(
    bytes: &PictureBytes<'_>,
    mut visit: impl FnMut(u16, usize, usize) -> Option<()>,
) -> Option<usize> {
    if !bytes.require(10) {
        return None;
    }

    let mut pos = 10usize;
    let mut opcount = 0usize;
    let mut is_v2 = false;

    loop {
        if opcount > 1_000_000 {
            return None;
        }
        opcount += 1;

        if is_v2 {
            pos = pict_align_index(pos, bytes)?;
        }

        let opcode = if is_v2 {
            let op = read_pict_u16(bytes, pos)?;
            pos = pict_add(pos, 2, bytes)?;
            op
        } else {
            let op = u16::from(*bytes.get(pos)?);
            pos = pict_add(pos, 1, bytes)?;
            op
        };

        let payload_start = pos;
        pos = match opcode {
            0x00
            | 0x1C
            | 0x1E
            | 0x38..=0x3C
            | 0x48..=0x4C
            | 0x58..=0x5C
            | 0x78..=0x7C
            | 0x88..=0x8C => pos,
            0x01 | 0x70..=0x74 | 0x80..=0x84 => {
                let data_len = usize::from(read_pict_u16(bytes, pos)?);
                pict_add(pos, data_len, bytes)?
            }
            0x02 | 0x09 | 0x0A | 0x10 => pict_add(pos, 8, bytes)?,
            0x03 | 0x05 | 0x08 | 0x0D | 0x15 | 0x16 => pict_add(pos, 2, bytes)?,
            0x04 => pict_add(pos, if is_v2 { 2 } else { 1 }, bytes)?,
            0x06 | 0x07 | 0x0B | 0x0C | 0x0E | 0x0F | 0x21 | 0x68..=0x6C => {
                pict_add(pos, 4, bytes)?
            }
            0x11 => {
                let version = *bytes.get(pos)?;
                let next = pict_add(pos, 1, bytes)?;
                if version == 0x02 {
                    pos = pict_add(next, 1, bytes)?;
                    is_v2 = true;
                    pos
                } else {
                    next
                }
            }
            0x12..=0x14 => skip_pixpat_bytes(bytes, pos)?,
            0x1A | 0x1B | 0x1D | 0x1F | 0x22 => pict_add(pos, 6, bytes)?,
            0x20 | 0x30..=0x34 | 0x40..=0x44 | 0x50..=0x54 => pict_add(pos, 8, bytes)?,
            0x23 | 0xA0 => pict_add(pos, 2, bytes)?,
            0x28 => {
                let len = usize::from(*bytes.get(pos + 4)?);
                let mut next = pict_add(pos, 5usize.checked_add(len)?, bytes)?;
                if is_v2 && !(1 + len).is_multiple_of(2) {
                    next = pict_add(next, 1, bytes)?;
                }
                next
            }
            0x29 | 0x2A => {
                let len = usize::from(*bytes.get(pos + 1)?);
                let mut next = pict_add(pos, 2usize.checked_add(len)?, bytes)?;
                if is_v2 && !len.is_multiple_of(2) {
                    next = pict_add(next, 1, bytes)?;
                }
                next
            }
            0x2B => {
                let len = usize::from(*bytes.get(pos + 2)?);
                let mut next = pict_add(pos, 3usize.checked_add(len)?, bytes)?;
                if is_v2 && !(1 + len).is_multiple_of(2) {
                    next = pict_add(next, 1, bytes)?;
                }
                next
            }
            0x2C | 0x2D | 0x2E | 0x24..=0x27 | 0x2F => {
                let data_len = usize::from(read_pict_u16(bytes, pos)?);
                let next = pict_add(pos, 2usize.checked_add(data_len)?, bytes)?;
                if is_v2 {
                    pict_align_index(next, bytes)?
                } else {
                    next
                }
            }
            0x60..=0x64 => pict_add(pos, 12, bytes)?,
            0x90 => skip_bits_rect_bytes(bytes, pos, false)?,
            0x91 => skip_bits_rect_bytes(bytes, pos, true)?,
            0x98 => skip_pack_bits_rect_bytes(bytes, pos, false)?,
            0x99 => skip_pack_bits_rect_bytes(bytes, pos, true)?,
            0x9A => skip_direct_bits_rect_bytes(bytes, pos, false)?,
            0x9B => skip_direct_bits_rect_bytes(bytes, pos, true)?,
            0xA1 => {
                let data_len = usize::from(read_pict_u16(bytes, pos + 2)?);
                let mut next = pict_add(pos, 4usize.checked_add(data_len)?, bytes)?;
                if is_v2 && !data_len.is_multiple_of(2) {
                    next = pict_add(next, 1, bytes)?;
                }
                next
            }
            0xFF => pos,
            0x0C00 => pict_add(pos, 24, bytes)?,
            0x02FF => pict_add(pos, 2, bytes)?,
            _ if is_v2 => {
                if (0x00A2..=0x00AF).contains(&opcode) {
                    let data_len = usize::from(read_pict_u16(bytes, pos)?);
                    let next = pict_add(pos, 2usize.checked_add(data_len)?, bytes)?;
                    pict_align_index(next, bytes)?
                } else if (0x00B0..=0x00CF).contains(&opcode) || (0x8000..=0x80FF).contains(&opcode)
                {
                    pos
                } else if (0x00D0..=0x00FE).contains(&opcode) || opcode >= 0x8100 {
                    let data_len = usize::try_from(read_pict_u32(bytes, pos)?).ok()?;
                    let next = pict_add(pos, 4usize.checked_add(data_len)?, bytes)?;
                    pict_align_index(next, bytes)?
                } else if (0x0100..=0x7FFF).contains(&opcode) {
                    pict_add(pos, usize::from(opcode >> 8).checked_mul(2)?, bytes)?
                } else {
                    return None;
                }
            }
            _ => skip_v1_reserved_bytes(bytes, opcode, pos)?,
        };
        visit(opcode, payload_start, pos)?;
        if opcode == 0xff {
            return Some(pos);
        }
    }
}

/// Read a ColorTable from PICT data.
/// Returns (pos, color_table_16bit, ct_seed).
/// color_table_16bit: 256 entries of [r16, g16, b16].
/// ct_seed is the PICT CTab's ctSeed field; used by
/// `parse_pack_bits_rect` to skip remapping when the PICT CTab
/// and current GDevice CTab share a seed (matching CopyBits seed behavior).
fn read_color_table(bus: &MacMemoryBus, mut pos: u32) -> (u32, Vec<[u16; 3]>, u32) {
    let ct_seed = bus.read_long(pos);
    pos += 4;
    let ct_flags = bus.read_word(pos);
    pos += 2;
    let ct_size = bus.read_word(pos) as u32;
    pos += 2;

    if trace_pict_enabled() {
        eprintln!(
            "[PICT] ColorTable ctSeed=${:08X} ctFlags=0x{:04X} ctSize={} at ${:08X}",
            ct_seed,
            ct_flags,
            ct_size,
            pos - 8
        );
    }

    let mut colors16 = vec![[0u16; 3]; 256];
    for i in 0..=ct_size {
        let value = bus.read_word(pos) as usize;
        pos += 2;
        let r = bus.read_word(pos);
        pos += 2;
        let g = bus.read_word(pos);
        pos += 2;
        let b = bus.read_word(pos);
        pos += 2;
        let idx = if ct_flags & 0x8000 != 0 {
            i as usize
        } else {
            value
        };
        if idx < 256 {
            colors16[idx] = [r, g, b];
        }
    }

    if trace_pict_palette_enabled() {
        for index in [
            0usize, 1, 2, 15, 16, 17, 32, 43, 50, 93, 100, 150, 185, 220, 245,
        ] {
            if index < colors16.len() {
                let [r, g, b] = colors16[index];
                eprintln!("[PICT]   clut[{}]=({:04X},{:04X},{:04X})", index, r, g, b);
            }
        }
    }

    (pos, colors16, ct_seed)
}

/// Decompress 16-bit chunked PackBits for one scanline (PixMap.packType=3).
///
/// At 16bpp packType=3 the run-length encoding operates on 16-bit pixels
/// rather than bytes: a literal run of N+1 emits N+1 pixels (2 bytes each),
/// and a repeat run of -N+1 emits -N+1 copies of one 2-byte pixel.
/// The leading byte-count word/byte selects between word/byte length per
/// the same `rowBytes > 250` rule as byte PackBits.
/// Imaging With QuickDraw 1994, 4-30.
fn unpack_bits_chunk16_into(
    bus: &MacMemoryBus,
    mut pos: u32,
    row_bytes: u16,
    result: &mut Vec<u8>,
) -> u32 {
    let byte_count = if row_bytes > 250 {
        let bc = bus.read_word(pos) as u32;
        pos += 2;
        bc
    } else {
        let bc = bus.read_byte(pos) as u32;
        pos += 1;
        bc
    };

    let end_pos = pos + byte_count;
    result.clear();
    result.reserve(row_bytes as usize);
    if end_pos <= bus.ram_size() {
        unpack_bits_chunk16_data_into(bus.ram_slice(pos, byte_count), row_bytes, result);
        return end_pos;
    }

    while pos < end_pos && result.len() < row_bytes as usize {
        let flag = bus.read_byte(pos) as i8;
        pos += 1;

        if flag >= 0 {
            // Literal run: flag+1 pixels (each 2 bytes) follow.
            let count = (flag as usize) + 1;
            for _ in 0..count {
                if pos + 1 < end_pos {
                    result.push(bus.read_byte(pos));
                    result.push(bus.read_byte(pos + 1));
                    pos += 2;
                }
            }
        } else if flag != -128 {
            // Repeat run: -(flag)+1 copies of next pixel (2 bytes).
            let count = (-(flag as i16)) as usize + 1;
            let hi = bus.read_byte(pos);
            let lo = bus.read_byte(pos + 1);
            pos += 2;
            for _ in 0..count {
                result.push(hi);
                result.push(lo);
            }
        }
        // flag == -128 (0x80) is a NOP
    }

    end_pos
}

fn unpack_bits_chunk16_data_into(data: &[u8], row_bytes: u16, result: &mut Vec<u8>) {
    let mut pos = 0usize;
    while pos < data.len() && result.len() < row_bytes as usize {
        let flag = data[pos] as i8;
        pos += 1;

        if flag >= 0 {
            let count = (flag as usize) + 1;
            let byte_count = count.saturating_mul(2).min(data.len().saturating_sub(pos));
            result.extend_from_slice(&data[pos..pos + byte_count]);
            pos += byte_count;
        } else if flag != -128 {
            let count = (-(flag as i16)) as usize + 1;
            if pos + 1 >= data.len() {
                break;
            }
            let hi = data[pos];
            let lo = data[pos + 1];
            pos += 2;
            for _ in 0..count {
                result.push(hi);
                result.push(lo);
            }
        }
    }
}

fn unpack_bits_chunk16(bus: &MacMemoryBus, pos: u32, row_bytes: u16) -> (u32, Vec<u8>) {
    let mut result = Vec::with_capacity(row_bytes as usize);
    let end_pos = unpack_bits_chunk16_into(bus, pos, row_bytes, &mut result);
    (end_pos, result)
}

/// Decompress PackBits data when the decoded row length differs from the
/// PixMap rowBytes value used to size the scanline byte count.
fn unpack_bits_with_byte_count_row_bytes(
    bus: &MacMemoryBus,
    pos: u32,
    decoded_row_bytes: u16,
    byte_count_row_bytes: u16,
) -> (u32, Vec<u8>) {
    let mut result = Vec::with_capacity(decoded_row_bytes as usize);
    let end_pos = unpack_bits_with_byte_count_row_bytes_into(
        bus,
        pos,
        decoded_row_bytes,
        byte_count_row_bytes,
        &mut result,
    );
    (end_pos, result)
}

fn unpack_bits_with_byte_count_row_bytes_into(
    bus: &MacMemoryBus,
    mut pos: u32,
    decoded_row_bytes: u16,
    byte_count_row_bytes: u16,
    result: &mut Vec<u8>,
) -> u32 {
    // Read byte count for this scanline
    let byte_count = if byte_count_row_bytes > 250 {
        let bc = bus.read_word(pos) as u32;
        pos += 2;
        bc
    } else {
        let bc = bus.read_byte(pos) as u32;
        pos += 1;
        bc
    };

    let end_pos = pos + byte_count;
    result.clear();
    result.reserve(decoded_row_bytes as usize);
    if end_pos <= bus.ram_size() {
        unpack_bits_data_into(bus.ram_slice(pos, byte_count), decoded_row_bytes, result);
        return end_pos;
    }

    while pos < end_pos && result.len() < (decoded_row_bytes as usize) * 2 {
        let flag = bus.read_byte(pos) as i8;
        pos += 1;

        if flag >= 0 {
            // Literal run: flag+1 bytes follow
            let count = (flag as usize) + 1;
            for _ in 0..count {
                if pos < end_pos {
                    result.push(bus.read_byte(pos));
                    pos += 1;
                }
            }
        } else if flag != -128 {
            // Repeat run: -(flag)+1 copies of next byte
            let count = (-(flag as i16)) as usize + 1;
            let val = bus.read_byte(pos);
            pos += 1;
            for _ in 0..count {
                result.push(val);
            }
        }
        // flag == -128 (0x80) is a NOP
    }

    end_pos
}

fn unpack_bits_with_byte_count_row_bytes_mapped_into(
    bus: &MacMemoryBus,
    mut pos: u32,
    decoded_row_bytes: u16,
    byte_count_row_bytes: u16,
    src_to_dst: &[u8; 256],
    result: &mut Vec<u8>,
) -> u32 {
    let byte_count = if byte_count_row_bytes > 250 {
        let bc = bus.read_word(pos) as u32;
        pos += 2;
        bc
    } else {
        let bc = bus.read_byte(pos) as u32;
        pos += 1;
        bc
    };

    let end_pos = pos + byte_count;
    result.clear();
    result.reserve(decoded_row_bytes as usize);
    if end_pos <= bus.ram_size() {
        unpack_bits_data_mapped_into(
            bus.ram_slice(pos, byte_count),
            decoded_row_bytes,
            src_to_dst,
            result,
        );
        return end_pos;
    }

    while pos < end_pos && result.len() < (decoded_row_bytes as usize) * 2 {
        let flag = bus.read_byte(pos) as i8;
        pos += 1;

        if flag >= 0 {
            let count = (flag as usize) + 1;
            for _ in 0..count {
                if pos < end_pos {
                    result.push(src_to_dst[bus.read_byte(pos) as usize]);
                    pos += 1;
                }
            }
        } else if flag != -128 {
            let count = (-(flag as i16)) as usize + 1;
            let val = src_to_dst[bus.read_byte(pos) as usize];
            pos += 1;
            result.extend(std::iter::repeat(val).take(count));
        }
    }

    end_pos
}

fn unpack_bits_data_into(data: &[u8], decoded_row_bytes: u16, result: &mut Vec<u8>) {
    let mut pos = 0usize;
    while pos < data.len() && result.len() < (decoded_row_bytes as usize) * 2 {
        let flag = data[pos] as i8;
        pos += 1;

        if flag >= 0 {
            let count = (flag as usize) + 1;
            let end = pos.saturating_add(count).min(data.len());
            result.extend_from_slice(&data[pos..end]);
            pos = end;
        } else if flag != -128 {
            let count = (-(flag as i16)) as usize + 1;
            let Some(&val) = data.get(pos) else {
                break;
            };
            pos += 1;
            result.extend(std::iter::repeat(val).take(count));
        }
    }
}

fn unpack_bits_data_mapped_into(
    data: &[u8],
    decoded_row_bytes: u16,
    src_to_dst: &[u8; 256],
    result: &mut Vec<u8>,
) {
    let mut pos = 0usize;
    while pos < data.len() && result.len() < (decoded_row_bytes as usize) * 2 {
        let flag = data[pos] as i8;
        pos += 1;

        if flag >= 0 {
            let count = (flag as usize) + 1;
            let end = pos.saturating_add(count).min(data.len());
            result.extend(
                data[pos..end]
                    .iter()
                    .map(|&pixel| src_to_dst[pixel as usize]),
            );
            pos = end;
        } else if flag != -128 {
            let count = (-(flag as i16)) as usize + 1;
            let Some(&val) = data.get(pos) else {
                break;
            };
            pos += 1;
            result.extend(std::iter::repeat(src_to_dst[val as usize]).take(count));
        }
    }
}

/// Write a pixel to an indexed screen framebuffer.
fn write_pixel(
    bus: &mut MacMemoryBus,
    screen_base: u32,
    screen_rb: u32,
    x: i32,
    y: i32,
    color_index: u8,
    screen_w: i32,
    screen_h: i32,
    pixel_size: u16,
) {
    if x < 0 || y < 0 || x >= screen_w || y >= screen_h {
        return;
    }
    match pixel_size {
        1 => {
            // 1bpp: each byte holds 8 pixels, MSB = leftmost
            let byte_offset = (x as u32) / 8;
            let bit = 7 - ((x as u32) % 8);
            let addr = screen_base + (y as u32) * screen_rb + byte_offset;
            let byte = bus.read_byte(addr);
            // In 1bpp Mac, bit set = black (color_index 255), bit clear = white (0)
            if color_index != 0 {
                bus.write_byte(addr, byte | (1 << bit));
            } else {
                bus.write_byte(addr, byte & !(1 << bit));
            }
        }
        bits @ (2 | 4) => {
            let pixels_per_byte = 8 / u32::from(bits);
            let pixel = x as u32;
            let shift = 8 - u32::from(bits) - (pixel % pixels_per_byte) * u32::from(bits);
            let pixel_mask = (1u8 << bits) - 1;
            let shifted_mask = pixel_mask << shift;
            let addr = screen_base + (y as u32) * screen_rb + pixel / pixels_per_byte;
            let byte = bus.read_byte(addr);
            bus.write_byte(
                addr,
                (byte & !shifted_mask) | ((color_index & pixel_mask) << shift),
            );
        }
        16 => {
            let device_clut = STANDARD_MAC_8BPP_CLUT
                .get_or_init(crate::trap::dispatch::TrapDispatcher::standard_mac_8bpp_clut);
            let [red, green, blue] = device_clut[usize::from(color_index)];
            let pixel = ((red >> 11) << 10) | ((green >> 11) << 5) | (blue >> 11);
            let addr = screen_base + (y as u32) * screen_rb + (x as u32) * 2;
            bus.write_word(addr, pixel);
        }
        32 => {
            let device_clut = STANDARD_MAC_8BPP_CLUT
                .get_or_init(crate::trap::dispatch::TrapDispatcher::standard_mac_8bpp_clut);
            let [red, green, blue] = device_clut[usize::from(color_index)];
            let pixel =
                (u32::from(red >> 8) << 16) | (u32::from(green >> 8) << 8) | u32::from(blue >> 8);
            let addr = screen_base + (y as u32) * screen_rb + (x as u32) * 4;
            bus.write_long(addr, pixel);
        }
        _ => {
            // 8bpp: one byte per pixel
            let addr = screen_base + (y as u32) * screen_rb + (x as u32);
            bus.write_byte(addr, color_index);
        }
    }
}

/// Pen transfer state recorded by PnMode (0x08) and OpColor (0x1F).
///
/// DrawPicture replays shape opcodes through the port's pen, so frame and
/// paint shapes combine the pen pattern with the destination using the
/// recorded transfer mode. Inside Macintosh: Imaging With QuickDraw (1994),
/// pp. 3-11 (pattern modes), 4-38--4-40 (arithmetic modes) and A-6, A-7.
#[derive(Clone, Debug)]
struct PictPen {
    mode: u16,
    op_color: [u16; 3],
    /// Table that resolves the tracked FgColor/BkColor indices to RGB.
    source_clut: [[u16; 3]; 256],
    /// Table of the destination's indexed pixels.
    destination_clut: [[u16; 3]; 256],
}

impl PictPen {
    /// initPort: pnMode = patCopy; OpColor black.
    fn new(pixel_size: u16, device_clut: &[[u16; 3]; 256]) -> Self {
        let destination_clut = indexed_destination_clut(device_clut, pixel_size);
        // 16/32-bit destinations draw indices from the standard table (see
        // `write_pixel`); indexed destinations use the device table.
        let source_clut = if matches!(pixel_size, 16 | 32) {
            *STANDARD_MAC_8BPP_CLUT
                .get_or_init(crate::trap::dispatch::TrapDispatcher::standard_mac_8bpp_clut)
        } else {
            destination_clut
        };
        Self {
            mode: 8,
            op_color: [0, 0, 0],
            source_clut,
            destination_clut,
        }
    }

    /// The ditherCopy flag (64) only affects colour quality.
    fn base_mode(&self) -> u16 {
        self.mode & !64
    }

    /// patCopy (and its srcCopy alias) overwrite the destination with the
    /// pattern colours, which every shape plotter already does.
    fn is_copy(&self) -> bool {
        matches!(self.base_mode(), 0 | 8)
    }
}

/// RGB of a pixel already in the destination, in the destination's own
/// representation. Indexed pixels resolve through `clut`.
fn pen_destination_rgb(pixel: u32, pixel_size: u16, clut: &[[u16; 3]; 256]) -> [u16; 3] {
    match pixel_size {
        16 => {
            [pixel >> 10 & 31, pixel >> 5 & 31, pixel & 31].map(|v| ((v * 65535 + 15) / 31) as u16)
        }
        32 => [pixel >> 16 & 255, pixel >> 8 & 255, pixel & 255].map(|v| (v * 257) as u16),
        _ => clut[(pixel & 0xFF) as usize],
    }
}

/// Combine one pen pattern pixel with the destination pixel under `pen`.
/// `set` is the pattern bit; set bits draw the foreground colour and clear
/// bits the background colour, as for any QuickDraw pattern. Returns the
/// new destination pixel value, or `None` to leave the destination as is.
///
/// `old` and the result use the destination representation: a bit for
/// 1-bit, an index for 2/4/8-bit, and xRGB values for 16/32-bit. Indices
/// `fg_idx` / `bg_idx` resolve through `source_clut`.
#[allow(clippy::too_many_arguments)]
fn pen_transfer_pixel(
    old: u32,
    pixel_size: u16,
    set: bool,
    fg_idx: u8,
    bg_idx: u8,
    pen: &PictPen,
) -> Option<u32> {
    let (source_clut, destination_clut) = (&pen.source_clut, &pen.destination_clut);
    let mode = pen.base_mode();
    let source_idx = if set { fg_idx } else { bg_idx };
    let encode = |rgb: [u16; 3]| -> u32 {
        match pixel_size {
            1 => u32::from(rgb.iter().map(|&c| u32::from(c)).sum::<u32>() < 0x18000),
            16 => {
                u32::from(rgb[0] >> 11) << 10
                    | u32::from(rgb[1] >> 11) << 5
                    | u32::from(rgb[2] >> 11)
            }
            32 => {
                u32::from(rgb[0] >> 8) << 16 | u32::from(rgb[1] >> 8) << 8 | u32::from(rgb[2] >> 8)
            }
            _ => u32::from(closest_clut_index(rgb[0], rgb[1], rgb[2], destination_clut)),
        }
    };
    let from_index = |index: u8| -> u32 {
        match pixel_size {
            1 => u32::from(index != 0),
            16 | 32 => encode(source_clut[usize::from(index)]),
            _ => u32::from(index),
        }
    };
    let invert = |pixel: u32| -> u32 {
        match pixel_size {
            1 => pixel ^ 1,
            2 | 4 => pixel ^ ((1 << pixel_size) - 1),
            16 => !pixel & 0x7FFF,
            32 => !pixel & 0x00FF_FFFF,
            _ => !pixel & 0xFF,
        }
    };
    match mode {
        0..=15 => {
            let boolean = mode & 7;
            let source_is_black = set ^ (boolean & 4 != 0);
            match boolean & 3 {
                0 => Some(from_index(if source_is_black { fg_idx } else { bg_idx })),
                1 => source_is_black.then(|| from_index(fg_idx)),
                2 => source_is_black.then(|| invert(old)),
                _ => source_is_black.then(|| from_index(bg_idx)),
            }
        }
        // transparent: background-coloured pattern pixels are not drawn.
        36 => (source_idx != bg_idx).then(|| from_index(source_idx)),
        32..=39 if pixel_size == 1 => {
            // One-bit destinations reduce arithmetic modes to boolean ones.
            // Inside Macintosh: Imaging With QuickDraw (1994), p. 4-40.
            let source = from_index(source_idx);
            Some(match mode {
                32 => source,
                33 | 37 => old & !source,
                34 | 38 => old ^ source,
                _ => old | source,
            })
        }
        32..=39 => {
            let source = source_clut[usize::from(source_idx)];
            let destination = pen_destination_rgb(old, pixel_size, destination_clut);
            let rgb: [u16; 3] = std::array::from_fn(|i| {
                let (s, d, op) = (source[i], destination[i], pen.op_color[i]);
                if mode == 32 {
                    ((u64::from(s) * u64::from(op) + u64::from(d) * (65536 - u64::from(op))) >> 16)
                        as u16
                } else {
                    crate::loader::ppc::quickdraw::ppc_arithmetic_transfer_channel(mode, s, d, op)
                }
            });
            Some(encode(rgb))
        }
        // Highlighting and unknown modes keep the historical patCopy result.
        _ => Some(from_index(source_idx)),
    }
}

/// Plot one pen pattern pixel through `pen`, after the same destination and
/// picture clipping as `plot_dst_pixel`.
#[allow(clippy::too_many_arguments)]
fn plot_dst_pen_pixel(
    bus: &mut MacMemoryBus,
    screen_mode: (u32, u32, u16, u16, u16),
    x: i32,
    y: i32,
    set: bool,
    fg_idx: u8,
    bg_idx: u8,
    pen: &PictPen,
    frame_top: i16,
    frame_left: i16,
    dst_top: i16,
    dst_left: i16,
    scale_x: f64,
    scale_y: f64,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
) {
    let (base, row_bytes, width, height, pixel_size) = screen_mode;
    if pen.is_copy() {
        plot_dst_pixel(
            bus,
            base,
            row_bytes,
            width as i32,
            height as i32,
            pixel_size,
            x,
            y,
            if set { fg_idx } else { bg_idx },
            frame_top,
            frame_left,
            dst_top,
            dst_left,
            scale_x,
            scale_y,
            clip_region,
            dst_clip,
        );
        return;
    }
    if x < 0
        || y < 0
        || x >= width as i32
        || y >= height as i32
        || !dst_clip_contains(dst_clip, x, y)
    {
        return;
    }
    if let Some(rgn) = clip_region {
        let inv_sx = if scale_x > 0.0 { 1.0 / scale_x } else { 1.0 };
        let inv_sy = if scale_y > 0.0 { 1.0 / scale_y } else { 1.0 };
        let pic_x = ((x - dst_left as i32) as f64 * inv_sx + frame_left as f64).floor() as i32;
        let pic_y = ((y - dst_top as i32) as f64 * inv_sy + frame_top as f64).floor() as i32;
        if !rgn.contains(pic_y, pic_x) {
            return;
        }
    }
    let row = base + (y as u32) * row_bytes;
    let (x, bits) = (x as u32, u32::from(pixel_size));
    let (addr, shift) = match pixel_size {
        1 | 2 | 4 => {
            let per_byte = 8 / bits;
            (row + x / per_byte, 8 - bits - (x % per_byte) * bits)
        }
        16 => (row + x * 2, 0),
        32 => (row + x * 4, 0),
        _ => (row + x, 0),
    };
    let old = match pixel_size {
        1 | 2 | 4 => u32::from(bus.read_byte(addr) >> shift) & ((1 << bits) - 1),
        16 => u32::from(bus.read_word(addr)) & 0x7FFF,
        32 => bus.read_long(addr) & 0x00FF_FFFF,
        _ => u32::from(bus.read_byte(addr)),
    };
    let Some(new) = pen_transfer_pixel(old, pixel_size, set, fg_idx, bg_idx, pen) else {
        return;
    };
    match pixel_size {
        1 | 2 | 4 => {
            let mask = (((1u32 << bits) - 1) << shift) as u8;
            let byte = bus.read_byte(addr);
            bus.write_byte(addr, (byte & !mask) | (((new << shift) as u8) & mask));
        }
        16 => bus.write_word(addr, new as u16),
        32 => bus.write_long(addr, new),
        _ => bus.write_byte(addr, new as u8),
    }
}

fn dst_clip_contains(clip: Option<&DstClip>, x: i32, y: i32) -> bool {
    clip.is_none_or(|clip| clip.contains(x, y))
}

#[allow(clippy::too_many_arguments)]
fn write_pixel_clipped(
    bus: &mut MacMemoryBus,
    screen_base: u32,
    screen_rb: u32,
    x: i32,
    y: i32,
    color_index: u8,
    screen_w: i32,
    screen_h: i32,
    pixel_size: u16,
    dst_clip: Option<&DstClip>,
) {
    if dst_clip_contains(dst_clip, x, y) {
        write_pixel(
            bus,
            screen_base,
            screen_rb,
            x,
            y,
            color_index,
            screen_w,
            screen_h,
            pixel_size,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn write_rgb555_pixel_clipped(
    bus: &mut MacMemoryBus,
    screen_base: u32,
    screen_rb: u32,
    x: i32,
    y: i32,
    pixel: u16,
    screen_w: i32,
    screen_h: i32,
    dst_clip: Option<&DstClip>,
) {
    if x < 0 || y < 0 || x >= screen_w || y >= screen_h || !dst_clip_contains(dst_clip, x, y) {
        return;
    }
    let addr = screen_base + (y as u32) * screen_rb + (x as u32) * 2;
    bus.write_word(addr, pixel & 0x7fff);
}

#[allow(clippy::too_many_arguments)]
fn write_rgb32_pixel_clipped(
    bus: &mut MacMemoryBus,
    screen_base: u32,
    screen_rb: u32,
    x: i32,
    y: i32,
    rgb: [u16; 3],
    screen_w: i32,
    screen_h: i32,
    dst_clip: Option<&DstClip>,
) {
    if x < 0 || y < 0 || x >= screen_w || y >= screen_h || !dst_clip_contains(dst_clip, x, y) {
        return;
    }
    let addr = screen_base + (y as u32) * screen_rb + (x as u32) * 4;
    bus.write_long(
        addr,
        (u32::from(rgb[0] >> 8) << 16) | (u32::from(rgb[1] >> 8) << 8) | u32::from(rgb[2] >> 8),
    );
}

fn indexed_src_copy_rgb555(
    source_index: usize,
    source_clut: &[[u16; 3]],
    source_to_destination: &[u8; 256],
    device_clut: &[[u16; 3]; 256],
) -> u16 {
    let [red, green, blue] = source_clut
        .get(source_index)
        .copied()
        .unwrap_or_else(|| device_clut[usize::from(source_to_destination[source_index.min(255)])]);
    ((red >> 11) << 10) | ((green >> 11) << 5) | (blue >> 11)
}

fn clut_black_white_indices(clut: &[[u16; 3]; 256]) -> (u8, u8) {
    let mut black_idx = 0u8;
    let mut black_luma = u64::MAX;
    let mut white_idx = 0u8;
    let mut white_luma = 0u64;

    for (idx, entry) in clut.iter().enumerate() {
        let luma = u64::from(entry[0]) + u64::from(entry[1]) + u64::from(entry[2]);
        if luma < black_luma || (luma == black_luma && idx as u8 > black_idx) {
            black_idx = idx as u8;
            black_luma = luma;
        }
        if luma > white_luma || (luma == white_luma && (idx as u8) < white_idx) {
            white_idx = idx as u8;
            white_luma = luma;
        }
    }

    (black_idx, white_idx)
}

fn one_bit_destination_clut() -> [[u16; 3]; 256] {
    let mut clut = [[0x0000u16, 0x0000, 0x0000]; 256];
    clut[0] = [0xFFFF, 0xFFFF, 0xFFFF];
    clut[255] = [0x0000, 0x0000, 0x0000];
    clut
}

fn indexed_destination_clut(device_clut: &[[u16; 3]; 256], pixel_size: u16) -> [[u16; 3]; 256] {
    if pixel_size == 1 {
        return one_bit_destination_clut();
    }
    let mut clut = *device_clut;
    if matches!(pixel_size, 2 | 4) {
        let entry_count = 1usize << pixel_size;
        let terminal = clut[entry_count - 1];
        clut[entry_count..].fill(terminal);
    }
    clut
}

/// Resolve a PICT FgColor/BkColor (0x0E/0x0F) planar color value. Playback
/// applies these through ForeColor/BackColor, which select one of the eight
/// QuickDraw colors; Color QuickDraw then matches that RGB in the destination
/// color table.
fn pict_qd_color_to_clut_index(
    color: u32,
    black_idx: u8,
    white_idx: u8,
    device_clut: &[[u16; 3]; 256],
) -> u8 {
    match super::quickdraw::legacy_qd_color_plane_index(color) {
        0 => black_idx,
        7 => white_idx,
        index => {
            let (r, g, b) = super::quickdraw::LEGACY_QD_COLOR_RGB[index];
            closest_clut_index(r, g, b, device_clut)
        }
    }
}

fn read_shape_rect(bus: &MacMemoryBus, pos: u32) -> (i16, i16, i16, i16) {
    let t = bus.read_word(pos) as i16;
    let l = bus.read_word(pos + 2) as i16;
    let b = bus.read_word(pos + 4) as i16;
    let r = bus.read_word(pos + 6) as i16;
    (t, l, b, r)
}

/// Transform a PICT-space rect to dst-space pixel coordinates.
fn transform_shape_rect(
    src_top: i16,
    src_left: i16,
    src_bottom: i16,
    src_right: i16,
    frame_top: i16,
    frame_left: i16,
    dst_top: i16,
    dst_left: i16,
    scale_x: f64,
    scale_y: f64,
) -> (i32, i32, i32, i32) {
    let x1 = ((src_left as f64 - frame_left as f64) * scale_x + dst_left as f64).round() as i32;
    let y1 = ((src_top as f64 - frame_top as f64) * scale_y + dst_top as f64).round() as i32;
    let x2 = ((src_right as f64 - frame_left as f64) * scale_x + dst_left as f64).round() as i32;
    let y2 = ((src_bottom as f64 - frame_top as f64) * scale_y + dst_top as f64).round() as i32;
    (x1, y1, x2, y2)
}

/// Plot a dst-space pixel, honoring the PICT clip region (checked in
/// picture-space via a back-transform).
#[allow(clippy::too_many_arguments)]
fn plot_dst_pixel(
    bus: &mut MacMemoryBus,
    screen_base: u32,
    screen_rb: u32,
    screen_w: i32,
    screen_h: i32,
    pixel_size: u16,
    x: i32,
    y: i32,
    color_index: u8,
    frame_top: i16,
    frame_left: i16,
    dst_top: i16,
    dst_left: i16,
    scale_x: f64,
    scale_y: f64,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
) {
    if let Some(rgn) = clip_region {
        let inv_sx = if scale_x > 0.0 { 1.0 / scale_x } else { 1.0 };
        let inv_sy = if scale_y > 0.0 { 1.0 / scale_y } else { 1.0 };
        let pic_x = ((x - dst_left as i32) as f64 * inv_sx + frame_left as f64).floor() as i32;
        let pic_y = ((y - dst_top as i32) as f64 * inv_sy + frame_top as f64).floor() as i32;
        if !rgn.contains(pic_y, pic_x) {
            return;
        }
    }
    write_pixel_clipped(
        bus,
        screen_base,
        screen_rb,
        x,
        y,
        color_index,
        screen_w,
        screen_h,
        pixel_size,
        dst_clip,
    );
}

/// Fill a dst-space axis-aligned rectangle with `color_index`.
#[allow(clippy::too_many_arguments)]
fn fill_dst_rect(
    bus: &mut MacMemoryBus,
    screen_mode: (u32, u32, u16, u16, u16),
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    frame_top: i16,
    frame_left: i16,
    dst_top: i16,
    dst_left: i16,
    scale_x: f64,
    scale_y: f64,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    color_index: u8,
) {
    let (sb, srb, sw, sh, ps) = screen_mode;
    for y in y1..y2 {
        for x in x1..x2 {
            plot_dst_pixel(
                bus,
                sb,
                srb,
                sw as i32,
                sh as i32,
                ps,
                x,
                y,
                color_index,
                frame_top,
                frame_left,
                dst_top,
                dst_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
            );
        }
    }
}

/// Fill a dst-space axis-aligned rectangle with an 8x8 QuickDraw pattern.
/// Pattern bit set → `on_color`; bit clear → `off_color`. Pattern is
/// sampled in dst-pixel coords modulo 8.
#[allow(clippy::too_many_arguments)]
fn fill_dst_rect_pat(
    bus: &mut MacMemoryBus,
    screen_mode: (u32, u32, u16, u16, u16),
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    frame_top: i16,
    frame_left: i16,
    dst_top: i16,
    dst_left: i16,
    scale_x: f64,
    scale_y: f64,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    pattern: [u8; 8],
    on_color: u8,
    off_color: u8,
) {
    // Fast path for the two monochrome patterns (solid black/white)
    // so we don't do per-pixel bit lookups for the common case.
    if pattern == [0xFF; 8] {
        fill_dst_rect(
            bus,
            screen_mode,
            x1,
            y1,
            x2,
            y2,
            frame_top,
            frame_left,
            dst_top,
            dst_left,
            scale_x,
            scale_y,
            clip_region,
            dst_clip,
            on_color,
        );
        return;
    }
    if pattern == [0x00; 8] {
        fill_dst_rect(
            bus,
            screen_mode,
            x1,
            y1,
            x2,
            y2,
            frame_top,
            frame_left,
            dst_top,
            dst_left,
            scale_x,
            scale_y,
            clip_region,
            dst_clip,
            off_color,
        );
        return;
    }
    let (sb, srb, sw, sh, ps) = screen_mode;
    for y in y1..y2 {
        let row = pattern[y.rem_euclid(8) as usize];
        for x in x1..x2 {
            let bit = 1u8 << (7 - x.rem_euclid(8));
            let color = if row & bit != 0 { on_color } else { off_color };
            plot_dst_pixel(
                bus,
                sb,
                srb,
                sw as i32,
                sh as i32,
                ps,
                x,
                y,
                color,
                frame_top,
                frame_left,
                dst_top,
                dst_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
            );
        }
    }
}

/// Render a PICT shape-rect opcode ($30-$34 family).
/// `kind` = low 4 bits of opcode: 0=frame, 1=paint, 2=erase, 3=invert,
/// 4=fill. `pen_size` (h, w) controls frame thickness. `pn_pat` /
/// `bk_pat` are the 8x8 pen + background patterns from the PICT state
/// opcodes 0x09 / 0x02. Inside Macintosh Volume I, I-190 + Imaging With
/// QuickDraw 1994, Appendix A, A-7.
///
/// `fg_idx` / `bg_idx` are 8bpp CLUT indices tracked from FgColor (0x0E)
/// / BkColor (0x0F) state opcodes. paintRect / fillRect / frameRect draw
/// with fg_idx for pen bits; eraseRect uses bg_idx per IM:V V-66.
#[allow(clippy::too_many_arguments)]
fn draw_shape_region(
    bus: &mut MacMemoryBus,
    kind: u8,
    region: &PictureRegion,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    screen_mode: (u32, u32, u16, u16, u16),
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    pen_size: (i16, i16),
    pn_pat: [u8; 8],
    bk_pat: [u8; 8],
    fill_pat: [u8; 8],
    fg_idx: u8,
    bg_idx: u8,
    pen: &PictPen,
) {
    if region.rows.is_empty() {
        draw_shape_rect(
            bus,
            kind,
            region.top,
            region.left,
            region.bottom,
            region.right,
            dst_top,
            dst_left,
            frame_top,
            frame_left,
            scale_x,
            scale_y,
            screen_mode,
            clip_region,
            dst_clip,
            pen_size,
            pn_pat,
            bk_pat,
            fill_pat,
            fg_idx,
            bg_idx,
            pen,
        );
        return;
    }

    let (effective_kind, shape_mask) = if kind == 0 {
        let Some(frame_rgn) = frame_picture_region(region, pen_size) else {
            return;
        };
        (1, frame_rgn)
    } else {
        (kind, region.clone())
    };

    let effective_clip = match clip_region {
        Some(existing) => intersect_picture_regions(existing, &shape_mask),
        None => shape_mask,
    };

    draw_shape_rect(
        bus,
        effective_kind,
        region.top,
        region.left,
        region.bottom,
        region.right,
        dst_top,
        dst_left,
        frame_top,
        frame_left,
        scale_x,
        scale_y,
        screen_mode,
        Some(&effective_clip),
        dst_clip,
        pen_size,
        pn_pat,
        bk_pat,
        fill_pat,
        fg_idx,
        bg_idx,
        pen,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_shape_rect(
    bus: &mut MacMemoryBus,
    kind: u8,
    src_top: i16,
    src_left: i16,
    src_bottom: i16,
    src_right: i16,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    screen_mode: (u32, u32, u16, u16, u16),
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    pen_size: (i16, i16),
    pn_pat: [u8; 8],
    bk_pat: [u8; 8],
    fill_pat: [u8; 8],
    fg_idx: u8,
    bg_idx: u8,
    pen: &PictPen,
) {
    let kind = kind & 0x0F;
    if src_bottom <= src_top || src_right <= src_left {
        return;
    }
    let (x1, y1, x2, y2) = transform_shape_rect(
        src_top, src_left, src_bottom, src_right, frame_top, frame_left, dst_top, dst_left,
        scale_x, scale_y,
    );
    if x2 <= x1 || y2 <= y1 {
        return;
    }
    if kind <= 1 && !pen.is_copy() {
        // Frame and paint draw with the pen: its pattern combined with the
        // destination through PnMode. Frames cover the PnSize-thick edges.
        let (pen_h, pen_w) = pen_size;
        let eh = ((pen_h as f64 * scale_y).round() as i32).max(1);
        let ew = ((pen_w as f64 * scale_x).round() as i32).max(1);
        for y in y1..y2 {
            let row = pn_pat[y.rem_euclid(8) as usize];
            for x in x1..x2 {
                if kind == 0 && y >= y1 + eh && y < y2 - eh && x >= x1 + ew && x < x2 - ew {
                    continue;
                }
                let set = row & (1 << (7 - x.rem_euclid(8))) != 0;
                plot_dst_pen_pixel(
                    bus,
                    screen_mode,
                    x,
                    y,
                    set,
                    fg_idx,
                    bg_idx,
                    pen,
                    frame_top,
                    frame_left,
                    dst_top,
                    dst_left,
                    scale_x,
                    scale_y,
                    clip_region,
                    dst_clip,
                );
            }
        }
        return;
    }
    // fg/bg colors come from tracked FgColor/BkColor state (default
    // fg_idx=255 black, bg_idx=0 white per QD initPort). Invert (kind=3)
    // is still pure XOR and ignores fg/bg.
    match kind {
        0 => {
            // frameRect — 4 edges, thickness = PnSize (in picture-
            // space, scaled along with the rect).  Scale each PnSize
            // dim separately so 1.5× horizontal + 1.0× vertical draws
            // still produce distinguishable thicknesses.  Per IM:I
            // I-163, pen_h applies to top/bottom edges, pen_w to
            // left/right edges; PnSize(h, w) stored with pen_size.0 = h.
            let (pen_h, pen_w) = pen_size;
            let eh = ((pen_h as f64 * scale_y).round() as i32).max(1);
            let ew = ((pen_w as f64 * scale_x).round() as i32).max(1);
            fill_dst_rect(
                bus,
                screen_mode,
                x1,
                y1,
                x2,
                y1 + eh,
                frame_top,
                frame_left,
                dst_top,
                dst_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
                fg_idx,
            );
            fill_dst_rect(
                bus,
                screen_mode,
                x1,
                y2 - eh,
                x2,
                y2,
                frame_top,
                frame_left,
                dst_top,
                dst_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
                fg_idx,
            );
            fill_dst_rect(
                bus,
                screen_mode,
                x1,
                y1,
                x1 + ew,
                y2,
                frame_top,
                frame_left,
                dst_top,
                dst_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
                fg_idx,
            );
            fill_dst_rect(
                bus,
                screen_mode,
                x2 - ew,
                y1,
                x2,
                y2,
                frame_top,
                frame_left,
                dst_top,
                dst_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
                fg_idx,
            );
        }
        1 => {
            // paintRect — interior uses pn_pat with fg_idx / bg_idx for
            // set / clear bits.
            fill_dst_rect_pat(
                bus,
                screen_mode,
                x1,
                y1,
                x2,
                y2,
                frame_top,
                frame_left,
                dst_top,
                dst_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
                pn_pat,
                fg_idx,
                bg_idx,
            );
        }
        4 => {
            // fillRect — interior uses fill_pat (tracked via state opcode
            // 0x0A) instead of pn_pat. Per IM:I I-169 fillRect "paints the
            // area ... using pat as a pattern"; the pat arg on the 68k trap
            // comes from the FillPat state, distinct from the pen pattern
            // used by paintRect.
            fill_dst_rect_pat(
                bus,
                screen_mode,
                x1,
                y1,
                x2,
                y2,
                frame_top,
                frame_left,
                dst_top,
                dst_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
                fill_pat,
                fg_idx,
                bg_idx,
            );
        }
        2 => {
            // Erase uses the background pattern in patCopy mode. Its zero
            // bits retain background color; set bits use foreground color.
            fill_dst_rect_pat(
                bus,
                screen_mode,
                x1,
                y1,
                x2,
                y2,
                frame_top,
                frame_left,
                dst_top,
                dst_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
                bk_pat,
                fg_idx,
                bg_idx,
            );
        }
        3 => {
            // invertRect — XOR each pixel in the interior.
            invert_dst_rect(
                bus,
                screen_mode,
                x1,
                y1,
                x2,
                y2,
                frame_top,
                frame_left,
                dst_top,
                dst_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
            );
        }
        _ => {}
    }
}

/// XOR-invert each pixel in a dst-space axis-aligned rectangle.
#[allow(clippy::too_many_arguments)]
fn invert_dst_rect(
    bus: &mut MacMemoryBus,
    screen_mode: (u32, u32, u16, u16, u16),
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    frame_top: i16,
    frame_left: i16,
    dst_top: i16,
    dst_left: i16,
    scale_x: f64,
    scale_y: f64,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
) {
    let (sb, srb, sw, sh, ps) = screen_mode;
    let sw = sw as i32;
    let sh = sh as i32;
    for y in y1..y2 {
        if y < 0 || y >= sh {
            continue;
        }
        for x in x1..x2 {
            if x < 0 || x >= sw {
                continue;
            }
            if !dst_clip_contains(dst_clip, x, y) {
                continue;
            }
            if let Some(rgn) = clip_region {
                let inv_sx = if scale_x > 0.0 { 1.0 / scale_x } else { 1.0 };
                let inv_sy = if scale_y > 0.0 { 1.0 / scale_y } else { 1.0 };
                let pic_x =
                    ((x - dst_left as i32) as f64 * inv_sx + frame_left as f64).floor() as i32;
                let pic_y =
                    ((y - dst_top as i32) as f64 * inv_sy + frame_top as f64).floor() as i32;
                if !rgn.contains(pic_y, pic_x) {
                    continue;
                }
            }
            if ps == 1 {
                let addr = sb + (y as u32) * srb + (x as u32) / 8;
                let bit = 7 - ((x as u32) % 8);
                let byte = bus.read_byte(addr);
                bus.write_byte(addr, byte ^ (1 << bit));
            } else {
                let addr = sb + (y as u32) * srb + (x as u32);
                bus.invert_screen_byte(addr);
            }
        }
    }
}

fn rounded_rect_contains(
    x: f64,
    y: f64,
    top: f64,
    left: f64,
    bottom: f64,
    right: f64,
    oval_height: f64,
    oval_width: f64,
) -> bool {
    if x < left || x >= right || y < top || y >= bottom {
        return false;
    }
    let radius_x = (oval_width.max(0.0).min(right - left) * 0.5).max(0.0);
    let radius_y = (oval_height.max(0.0).min(bottom - top) * 0.5).max(0.0);
    if radius_x == 0.0 || radius_y == 0.0 {
        return true;
    }
    let center_x = x.clamp(left + radius_x, right - radius_x);
    let center_y = y.clamp(top + radius_y, bottom - radius_y);
    let dx = (x - center_x) / radius_x;
    let dy = (y - center_y) / radius_y;
    dx * dx + dy * dy <= 1.0
}

/// Render a PICT rounded-rectangle opcode using the current OvSize state.
/// Imaging With QuickDraw (1994), Appendix A, p. A-8.
#[allow(clippy::too_many_arguments)]
fn draw_shape_round_rect(
    bus: &mut MacMemoryBus,
    kind: u8,
    src_top: i16,
    src_left: i16,
    src_bottom: i16,
    src_right: i16,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    screen_mode: (u32, u32, u16, u16, u16),
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    oval_size: (i16, i16),
    pen_size: (i16, i16),
    pn_pat: [u8; 8],
    bk_pat: [u8; 8],
    fill_pat: [u8; 8],
    fg_idx: u8,
    bg_idx: u8,
    pen: &PictPen,
) {
    if src_bottom <= src_top || src_right <= src_left {
        return;
    }
    let (x1, y1, x2, y2) = transform_shape_rect(
        src_top, src_left, src_bottom, src_right, frame_top, frame_left, dst_top, dst_left,
        scale_x, scale_y,
    );
    let (screen_base, screen_rb, screen_w, screen_h, pixel_size) = screen_mode;
    let screen_w = i32::from(screen_w);
    let screen_h = i32::from(screen_h);
    let (pen_h, pen_w) = (pen_size.0.max(1), pen_size.1.max(1));
    for y in y1..y2 {
        for x in x1..x2 {
            let pic_x =
                (f64::from(x) + 0.5 - f64::from(dst_left)) / scale_x + f64::from(frame_left);
            let pic_y = (f64::from(y) + 0.5 - f64::from(dst_top)) / scale_y + f64::from(frame_top);
            let outside = rounded_rect_contains(
                pic_x,
                pic_y,
                f64::from(src_top),
                f64::from(src_left),
                f64::from(src_bottom),
                f64::from(src_right),
                f64::from(oval_size.0),
                f64::from(oval_size.1),
            );
            if !outside {
                continue;
            }
            let inside = rounded_rect_contains(
                pic_x,
                pic_y,
                f64::from(src_top.saturating_add(pen_h)),
                f64::from(src_left.saturating_add(pen_w)),
                f64::from(src_bottom.saturating_sub(pen_h)),
                f64::from(src_right.saturating_sub(pen_w)),
                f64::from(oval_size.0.saturating_sub(pen_h.saturating_mul(2))),
                f64::from(oval_size.1.saturating_sub(pen_w.saturating_mul(2))),
            );
            if kind == 0 && inside {
                continue;
            }
            if kind > 4 || x < 0 || x >= screen_w || y < 0 || y >= screen_h {
                continue;
            }
            if !dst_clip_contains(dst_clip, x, y) {
                continue;
            }
            if clip_region
                .is_some_and(|region| !region.contains(pic_y.floor() as i32, pic_x.floor() as i32))
            {
                continue;
            }
            if kind == 3 {
                if pixel_size == 1 {
                    let addr = screen_base + (y as u32) * screen_rb + (x as u32) / 8;
                    let bit = 7 - ((x as u32) % 8);
                    bus.write_byte(addr, bus.read_byte(addr) ^ (1 << bit));
                } else {
                    let addr = screen_base + (y as u32) * screen_rb + x as u32;
                    bus.invert_screen_byte(addr);
                }
                continue;
            }
            if kind <= 1 && !pen.is_copy() {
                let set = pn_pat[y.rem_euclid(8) as usize] & (1 << (7 - x.rem_euclid(8))) != 0;
                plot_dst_pen_pixel(
                    bus,
                    screen_mode,
                    x,
                    y,
                    set,
                    fg_idx,
                    bg_idx,
                    pen,
                    frame_top,
                    frame_left,
                    dst_top,
                    dst_left,
                    scale_x,
                    scale_y,
                    clip_region,
                    dst_clip,
                );
                continue;
            }
            let pattern = match kind {
                1 => pn_pat,
                2 => bk_pat,
                4 => fill_pat,
                _ => [0xFF; 8],
            };
            let set = pattern[y.rem_euclid(8) as usize] & (1 << (7 - x.rem_euclid(8))) != 0;
            let color = if set { fg_idx } else { bg_idx };
            plot_dst_pixel(
                bus,
                screen_base,
                screen_rb,
                screen_w,
                screen_h,
                pixel_size,
                x,
                y,
                color,
                frame_top,
                frame_left,
                dst_top,
                dst_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
            );
        }
    }
}

/// Render a PICT shape-oval opcode ($50-$54 family).
/// `kind` = low 4 bits of opcode (0=frame, 1=paint, 2=erase, 3=invert,
/// 4=fill). Inside Macintosh Volume I, I-193 + Imaging With QuickDraw
/// 1994, Appendix A, A-9.
#[allow(clippy::too_many_arguments)]
fn draw_shape_oval(
    bus: &mut MacMemoryBus,
    kind: u8,
    src_top: i16,
    src_left: i16,
    src_bottom: i16,
    src_right: i16,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    screen_mode: (u32, u32, u16, u16, u16),
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    pen_size: (i16, i16),
    pn_pat: [u8; 8],
    bk_pat: [u8; 8],
    fill_pat: [u8; 8],
    fg_idx: u8,
    bg_idx: u8,
    pen: &PictPen,
) {
    draw_shape_oval_or_arc(
        bus,
        kind,
        src_top,
        src_left,
        src_bottom,
        src_right,
        dst_top,
        dst_left,
        frame_top,
        frame_left,
        scale_x,
        scale_y,
        screen_mode,
        clip_region,
        dst_clip,
        None,
        pen_size,
        pn_pat,
        bk_pat,
        fill_pat,
        fg_idx,
        bg_idx,
        pen,
    );
}

/// Shared renderer for shape oval + arc opcodes. When `arc_angles` is
/// Some((start, extent)) the pixel filter gates by Mac-convention
/// angle-from-center (0°=north, CW positive). Frame mode becomes
/// arc-outline; paint/erase/invert/fill become wedge fill. Full-oval
/// behavior is preserved when None.
#[allow(clippy::too_many_arguments)]
fn draw_shape_oval_or_arc(
    bus: &mut MacMemoryBus,
    kind: u8,
    src_top: i16,
    src_left: i16,
    src_bottom: i16,
    src_right: i16,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    screen_mode: (u32, u32, u16, u16, u16),
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    arc_angles: Option<(i16, i16)>,
    pen_size: (i16, i16),
    pn_pat: [u8; 8],
    bk_pat: [u8; 8],
    fill_pat: [u8; 8],
    fg_idx: u8,
    bg_idx: u8,
    pen: &PictPen,
) {
    let kind = kind & 0x0F;
    if src_bottom <= src_top || src_right <= src_left {
        return;
    }
    let (x1, y1, x2, y2) = transform_shape_rect(
        src_top, src_left, src_bottom, src_right, frame_top, frame_left, dst_top, dst_left,
        scale_x, scale_y,
    );
    if x2 <= x1 || y2 <= y1 {
        return;
    }
    let cx = (x1 as f64 + x2 as f64) * 0.5;
    let cy = (y1 as f64 + y2 as f64) * 0.5;
    let rx = (x2 - x1) as f64 * 0.5;
    let ry = (y2 - y1) as f64 * 0.5;
    // Frame mode inset = pen_size, scaled by the picture→dst ratio so a
    // thick PnSize doesn't degenerate to a 1-pixel ring.
    let (pen_h, pen_w) = pen_size;
    let stamp_w = ((pen_w.max(1) as f64) * scale_x).max(1.0);
    let stamp_h = ((pen_h.max(1) as f64) * scale_y).max(1.0);
    let rx_in = (rx - stamp_w).max(0.0);
    let ry_in = (ry - stamp_h).max(0.0);
    let (sb, srb, sw, sh, ps) = screen_mode;
    let sw = sw as i32;
    let sh = sh as i32;
    // Prepare arc-angle gating state. Empty extent → skip everything
    // (matches IM: arcAngle=0 draws nothing).
    let arc_range = arc_angles.map(|(start_raw, extent_raw)| {
        if extent_raw == 0 {
            // sentinel: unreachable range so every pixel fails the test.
            (f64::INFINITY, f64::INFINITY)
        } else {
            let mut start = start_raw as f64;
            let mut extent = extent_raw as f64;
            if extent < 0.0 {
                start += extent;
                extent = -extent;
            }
            if extent > 360.0 {
                extent = 360.0;
            }
            start = start.rem_euclid(360.0);
            (start, start + extent)
        }
    });
    for y in y1..y2 {
        let ny = (y as f64 + 0.5 - cy) / ry;
        let ny2 = 1.0 - ny * ny;
        if ny2 < 0.0 {
            continue;
        }
        let hw_out = ny2.sqrt() * rx;
        let xl_out = (cx - hw_out).round() as i32;
        let xr_out = (cx + hw_out).round() as i32;
        let (xl_in, xr_in) = if rx_in <= 0.0 || ry_in <= 0.0 {
            (i32::MAX, i32::MIN)
        } else {
            let ny_in = (y as f64 + 0.5 - cy) / ry_in;
            let ny2_in = 1.0 - ny_in * ny_in;
            if ny2_in <= 0.0 {
                (i32::MAX, i32::MIN)
            } else {
                let hw_in = ny2_in.sqrt() * rx_in;
                ((cx - hw_in).round() as i32, (cx + hw_in).round() as i32)
            }
        };
        for x in xl_out..xr_out {
            let inside_inner = x >= xl_in && x < xr_in;
            let do_draw = match kind {
                0 => !inside_inner, // frame
                1..=4 => true,
                _ => false,
            };
            if !do_draw {
                continue;
            }
            // Arc-angle gate. Mac convention 0°=north CW; the atan2 below
            // converts screen-space (y down) → Mac angle.
            if let Some((a_start, a_end)) = arc_range {
                if !a_start.is_finite() {
                    continue;
                }
                let angle = (-(y as f64 + 0.5 - cy)).atan2(x as f64 + 0.5 - cx);
                let mut mac_angle = 90.0 - angle.to_degrees();
                if mac_angle < 0.0 {
                    mac_angle += 360.0;
                }
                let in_range = (mac_angle >= a_start && mac_angle < a_end)
                    || (a_end > 360.0 && mac_angle + 360.0 < a_end);
                if !in_range {
                    continue;
                }
            }
            // Pick color from tracked FgColor/BkColor state and sample the
            // appropriate 8×8 pattern per pixel so paint/erase/fill honor
            // PnPat / BkPat / FillPat. Frame (kind=0) keeps solid fg
            // (pen-thickness frame doesn't participate in fill patterning).
            // Invert ignores fg/bg (pure XOR).
            // Imaging With QuickDraw 1994, Appendix A, A-7.
            let pat_row_idx = (y.rem_euclid(8)) as usize;
            let pat_bit = 1u8 << (7 - x.rem_euclid(8) as u32);
            if kind <= 1 && !pen.is_copy() {
                plot_dst_pen_pixel(
                    bus,
                    screen_mode,
                    x,
                    y,
                    pn_pat[pat_row_idx] & pat_bit != 0,
                    fg_idx,
                    bg_idx,
                    pen,
                    frame_top,
                    frame_left,
                    dst_top,
                    dst_left,
                    scale_x,
                    scale_y,
                    clip_region,
                    dst_clip,
                );
                continue;
            }
            let color = match kind {
                0 => fg_idx,
                1 => {
                    // paint — pn_pat, set bit = fg.
                    if pn_pat[pat_row_idx] & pat_bit != 0 {
                        fg_idx
                    } else {
                        bg_idx
                    }
                }
                2 => {
                    // Background patterns use the same color mapping as pen patterns.
                    if bk_pat[pat_row_idx] & pat_bit != 0 {
                        fg_idx
                    } else {
                        bg_idx
                    }
                }
                4 => {
                    // fill — fill_pat, set bit = fg.
                    if fill_pat[pat_row_idx] & pat_bit != 0 {
                        fg_idx
                    } else {
                        bg_idx
                    }
                }
                _ => fg_idx,
            };
            if kind == 3 {
                if x < 0 || x >= sw || y < 0 || y >= sh {
                    continue;
                }
                if !dst_clip_contains(dst_clip, x, y) {
                    continue;
                }
                if let Some(rgn) = clip_region {
                    let inv_sx = if scale_x > 0.0 { 1.0 / scale_x } else { 1.0 };
                    let inv_sy = if scale_y > 0.0 { 1.0 / scale_y } else { 1.0 };
                    let pic_x =
                        ((x - dst_left as i32) as f64 * inv_sx + frame_left as f64).floor() as i32;
                    let pic_y =
                        ((y - dst_top as i32) as f64 * inv_sy + frame_top as f64).floor() as i32;
                    if !rgn.contains(pic_y, pic_x) {
                        continue;
                    }
                }
                if ps == 1 {
                    let addr = sb + (y as u32) * srb + (x as u32) / 8;
                    let bit = 7 - ((x as u32) % 8);
                    let byte = bus.read_byte(addr);
                    bus.write_byte(addr, byte ^ (1 << bit));
                } else {
                    let addr = sb + (y as u32) * srb + (x as u32);
                    bus.invert_screen_byte(addr);
                }
            } else {
                plot_dst_pixel(
                    bus,
                    sb,
                    srb,
                    sw,
                    sh,
                    ps,
                    x,
                    y,
                    color,
                    frame_top,
                    frame_left,
                    dst_top,
                    dst_left,
                    scale_x,
                    scale_y,
                    clip_region,
                    dst_clip,
                );
            }
        }
    }
}

/// Render a PICT Poly record. `poly_ptr` points to the polySize word; the
/// record is `polySize(2) + bbox(8) + N*(v,h)(4)`. Frame variants use the
/// edge-only Bresenham path; paint/erase/invert/fill use a scanline-fill
/// rasteriser.
///
/// kind: 0=frame, 1=paint, 2=erase, 3=invert, 4=fill.
/// The fill color maps as in draw_shape_rect: paint/fill → 255
/// (Mac CLUT black), erase → 0 (white), invert → pixel XOR.
#[allow(clippy::too_many_arguments)]
fn render_pict_polygon(
    bus: &mut MacMemoryBus,
    poly_ptr: u32,
    kind: u8,
    pen_size: (i16, i16),
    pn_pat: [u8; 8],
    bk_pat: [u8; 8],
    fill_pat: [u8; 8],
    screen_mode: (u32, u32, u16, u16, u16),
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    fg_idx: u8,
    bg_idx: u8,
    pen: &PictPen,
) {
    let poly_size = bus.read_word(poly_ptr) as u32;
    if poly_size < 10 {
        return;
    }
    let n = (poly_size - 10) / 4;
    if n < 2 {
        return;
    }
    let verts_ptr = poly_ptr + 10;
    let mut verts: Vec<(i16, i16)> = Vec::with_capacity(n as usize);
    for i in 0..n {
        let v = bus.read_word(verts_ptr + i * 4) as i16;
        let h = bus.read_word(verts_ptr + i * 4 + 2) as i16;
        verts.push((v, h));
    }
    if kind == 0 {
        // framePoly: edge-only outline via draw_picture_line.
        for i in 0..verts.len() {
            let (v0, h0) = verts[i];
            let (v1, h1) = verts[(i + 1) % verts.len()];
            if v0 == v1 && h0 == h1 {
                continue;
            }
            draw_picture_line(
                bus,
                screen_mode,
                v0,
                h0,
                v1,
                h1,
                dst_top,
                dst_left,
                frame_top,
                frame_left,
                scale_x,
                scale_y,
                clip_region,
                dst_clip,
                pen_size,
                pn_pat,
                fg_idx,
            );
        }
        return;
    }

    // Scanline fill (even-odd rule). Build edge list excluding
    // horizontal edges (they contribute no crossings).
    struct Edge {
        y_min: i16,
        y_max: i16,
        x_at_ymin: f32,
        inv_slope: f32,
    }
    let mut edges: Vec<Edge> = Vec::with_capacity(verts.len());
    for i in 0..verts.len() {
        let (v0, h0) = verts[i];
        let (v1, h1) = verts[(i + 1) % verts.len()];
        if v0 == v1 {
            continue;
        }
        let (y_min, y_max, x_at_ymin) = if v0 < v1 {
            (v0, v1, h0 as f32)
        } else {
            (v1, v0, h1 as f32)
        };
        let inv_slope = (h1 as f32 - h0 as f32) / (v1 as f32 - v0 as f32);
        edges.push(Edge {
            y_min,
            y_max,
            x_at_ymin,
            inv_slope,
        });
    }
    if edges.is_empty() {
        return;
    }

    // Read polyBBox for scanline bounds.
    let bbox_top = bus.read_word(poly_ptr + 2) as i16;
    let bbox_left = bus.read_word(poly_ptr + 4) as i16;
    let bbox_bottom = bus.read_word(poly_ptr + 6) as i16;
    let bbox_right = bus.read_word(poly_ptr + 8) as i16;

    let (screen_base, screen_rb, screen_w, screen_h, pixel_size) = screen_mode;
    let screen_w = screen_w as i32;
    let screen_h = screen_h as i32;

    for y in bbox_top..bbox_bottom {
        // Gather x-intersections for edges active at this scanline.
        let mut xs: Vec<f32> = Vec::with_capacity(edges.len());
        for edge in &edges {
            if y < edge.y_min || y >= edge.y_max {
                continue;
            }
            let x = edge.x_at_ymin + (i32::from(y) - i32::from(edge.y_min)) as f32 * edge.inv_slope;
            xs.push(x);
        }
        if xs.len() < 2 {
            continue;
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        // Walk spans in pairs (even-odd rule: fill between pair 0-1,
        // 2-3, etc).
        let mut i = 0;
        while i + 1 < xs.len() {
            let x_start = xs[i].ceil() as i16;
            let x_end = xs[i + 1].ceil() as i16;
            for x in x_start..x_end.min(bbox_right) {
                if x < bbox_left {
                    continue;
                }
                // Clip region check in picture-space.
                if let Some(rgn) = clip_region {
                    if !rgn.contains(y as i32, x as i32) {
                        continue;
                    }
                }
                // Map picture-space (y, x) to dst-space. Widen to i32
                // before arithmetic — POD ships PICTs whose poly bbox
                // and the surrounding frame straddle the i16 range, so
                // the literal i16 subtractions panic on overflow.
                let dx = ((i32::from(x) - i32::from(bbox_left)) as f64 * scale_x
                    + (i32::from(dst_left) + i32::from(bbox_left) - i32::from(frame_left)) as f64)
                    as i32;
                let dy = ((i32::from(y) - i32::from(bbox_top)) as f64 * scale_y
                    + (i32::from(dst_top) + i32::from(bbox_top) - i32::from(frame_top)) as f64)
                    as i32;
                // Sample the appropriate 8×8 pattern at (dx mod 8, dy mod 8)
                // so paint/erase/fill honor PnPat / BkPat / FillPat. Pattern
                // set bit → "on" color (fg for paint/fill, bg for erase);
                // clear bit → "off" color. Imaging With QuickDraw 1994, A-7.
                let pat_row_idx = (dy.rem_euclid(8)) as usize;
                let pat_bit = 1u8 << (7 - dx.rem_euclid(8) as u32);
                match kind {
                    1 if !pen.is_copy() => {
                        // The picture clip was tested above in picture space.
                        plot_dst_pen_pixel(
                            bus,
                            screen_mode,
                            dx,
                            dy,
                            pn_pat[pat_row_idx] & pat_bit != 0,
                            fg_idx,
                            bg_idx,
                            pen,
                            frame_top,
                            frame_left,
                            dst_top,
                            dst_left,
                            scale_x,
                            scale_y,
                            None,
                            dst_clip,
                        );
                    }
                    1 => {
                        // paintPoly — pn_pat.
                        let bit_set = pn_pat[pat_row_idx] & pat_bit != 0;
                        let color = if bit_set { fg_idx } else { bg_idx };
                        write_pixel_clipped(
                            bus,
                            screen_base,
                            screen_rb,
                            dx,
                            dy,
                            color,
                            screen_w,
                            screen_h,
                            pixel_size,
                            dst_clip,
                        );
                    }
                    4 => {
                        // fillPoly — fill_pat.
                        let bit_set = fill_pat[pat_row_idx] & pat_bit != 0;
                        let color = if bit_set { fg_idx } else { bg_idx };
                        write_pixel_clipped(
                            bus,
                            screen_base,
                            screen_rb,
                            dx,
                            dy,
                            color,
                            screen_w,
                            screen_h,
                            pixel_size,
                            dst_clip,
                        );
                    }
                    2 => {
                        // erasePoly uses the background pattern in patCopy mode.
                        let bit_set = bk_pat[pat_row_idx] & pat_bit != 0;
                        let color = if bit_set { fg_idx } else { bg_idx };
                        write_pixel_clipped(
                            bus,
                            screen_base,
                            screen_rb,
                            dx,
                            dy,
                            color,
                            screen_w,
                            screen_h,
                            pixel_size,
                            dst_clip,
                        );
                    }
                    3 => {
                        // invert: XOR pixel value
                        if dx < 0 || dx >= screen_w || dy < 0 || dy >= screen_h {
                            continue;
                        }
                        if !dst_clip_contains(dst_clip, dx, dy) {
                            continue;
                        }
                        if pixel_size == 8 {
                            let addr = screen_base + (dy as u32) * screen_rb + (dx as u32);
                            bus.invert_screen_byte(addr);
                        } else {
                            // 1bpp not commonly hit by PICT invert;
                            // skip for now.
                        }
                    }
                    _ => {}
                }
            }
            i += 2;
        }
    }
}

/// Draw a line between two picture-space points using Bresenham's
/// algorithm. Plots each pixel through the picture→dst coord transform
/// so scaling / clipping match the shape-opcode handlers.
///
/// Honors PICT PnSize (tracked via state opcode 0x07): each Bresenham
/// pixel stamps a pen_h × pen_w rectangle in dst-space, scaled by the
/// picture→dst ratio per IM:V V-102. Pen sizes of (1, 1) take the fast
/// single-pixel path; (0, 0) suppresses the draw entirely per IM:I I-170
/// ("if either component is 0 or negative, no drawing is performed").
#[allow(clippy::too_many_arguments)]
fn draw_picture_line(
    bus: &mut MacMemoryBus,
    screen_mode: (u32, u32, u16, u16, u16),
    v0: i16,
    h0: i16,
    v1: i16,
    h1: i16,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    pen_size: (i16, i16),
    pn_pat: [u8; 8],
    fg_idx: u8,
) {
    let (pen_h, pen_w) = pen_size;
    if pen_h <= 0 || pen_w <= 0 {
        return;
    }
    // All-zero PnPat means the pen is transparent per the same IM:I I-170
    // rule that gates pen size. Fast-skip.
    if pn_pat == [0u8; 8] {
        return;
    }
    // Scale pen dimensions per picture→dst ratio, floor at 1 pixel
    // so a pen of 1 stays visible at any scale.
    let stamp_w = ((pen_w as f64 * scale_x).round() as i32).max(1);
    let stamp_h = ((pen_h as f64 * scale_y).round() as i32).max(1);
    let (screen_base, screen_rb, screen_w, screen_h, pixel_size) = screen_mode;
    let screen_w = screen_w as i32;
    let screen_h = screen_h as i32;
    // Fast path for solid pen skips the per-pixel pn_pat lookup. Every
    // other pattern goes through the 8×8 mod-sampling plot branch below.
    let solid_black = pn_pat == [0xFFu8; 8];
    let plot = |bus: &mut MacMemoryBus, cx: i32, cy: i32| {
        if stamp_w == 1 && stamp_h == 1 {
            if solid_black {
                write_pixel_clipped(
                    bus,
                    screen_base,
                    screen_rb,
                    cx,
                    cy,
                    fg_idx,
                    screen_w,
                    screen_h,
                    pixel_size,
                    dst_clip,
                );
            } else {
                let row = pn_pat[cy.rem_euclid(8) as usize];
                let bit = 1u8 << (7 - cx.rem_euclid(8));
                if row & bit != 0 {
                    write_pixel_clipped(
                        bus,
                        screen_base,
                        screen_rb,
                        cx,
                        cy,
                        fg_idx,
                        screen_w,
                        screen_h,
                        pixel_size,
                        dst_clip,
                    );
                }
            }
        } else {
            for dy in 0..stamp_h {
                for dx in 0..stamp_w {
                    let ox = cx + dx;
                    let oy = cy + dy;
                    if solid_black {
                        write_pixel_clipped(
                            bus,
                            screen_base,
                            screen_rb,
                            ox,
                            oy,
                            fg_idx,
                            screen_w,
                            screen_h,
                            pixel_size,
                            dst_clip,
                        );
                    } else {
                        let row = pn_pat[oy.rem_euclid(8) as usize];
                        let bit = 1u8 << (7 - ox.rem_euclid(8));
                        if row & bit != 0 {
                            write_pixel_clipped(
                                bus,
                                screen_base,
                                screen_rb,
                                ox,
                                oy,
                                fg_idx,
                                screen_w,
                                screen_h,
                                pixel_size,
                                dst_clip,
                            );
                        }
                    }
                }
            }
        }
    };
    let mut x0 = h0 as i32;
    let mut y0 = v0 as i32;
    let x1 = h1 as i32;
    let y1 = v1 as i32;
    let dx = (x1 - x0).abs();
    let sx: i32 = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy: i32 = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        let plot_here = match clip_region {
            Some(rgn) => rgn.contains(y0, x0),
            None => true,
        };
        if plot_here {
            let x = ((x0 - i32::from(frame_left)) as f64 * scale_x + dst_left as f64) as i32;
            let y = ((y0 - i32::from(frame_top)) as f64 * scale_y + dst_top as f64) as i32;
            plot(bus, x, y);
        }
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

/// The strike size of text under a TxRatio (numer v, h, denom v, h) and the
/// horizontal stretch left for its columns. As in StdText, the vertical ratio
/// picks the size. A ratio with a term that is not positive does not scale.
fn picture_text_scale(font_size: i16, ratio: [i16; 4]) -> (i16, (i64, i64)) {
    let [numer_v, numer_h, denom_v, denom_h] = ratio.map(i32::from);
    let term = |numer: i32, denom: i32| {
        if numer > 0 && denom > 0 {
            (numer, denom)
        } else {
            (1, 1)
        }
    };
    let (numer_v, denom_v) = term(numer_v, denom_v);
    let (numer_h, denom_h) = term(numer_h, denom_h);
    if numer_v == denom_v {
        return (font_size, (numer_h.into(), denom_h.into()));
    }
    let base = match i32::from(font_size) {
        0 => 12,
        size => size.max(1),
    };
    let size = (base * numer_v / denom_v).clamp(1, i32::from(i16::MAX));
    let stretch = if numer_h * denom_v == denom_h * numer_v {
        (1, 1)
    } else {
        (
            i64::from(numer_h) * i64::from(base),
            i64::from(denom_h) * i64::from(size),
        )
    };
    (size as i16, stretch)
}

/// Render PICT text at pen (v, h) in picture coordinates. Pixels are
/// plotted through `write_pixel` after the picture→dst coord transform so
/// scaling + clipping match the shape-opcode paths.
#[allow(clippy::too_many_arguments)]
fn draw_picture_text(
    bus: &mut MacMemoryBus,
    screen_mode: (u32, u32, u16, u16, u16),
    pen_v: i16,
    pen_h: i16,
    text_ptr: u32,
    len: u32,
    font_id: i16,
    font_size: i16,
    text_ratio: [i16; 4],
    text_extra: PpcTextExtra,
    text_face: u8,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    fg_idx: u8,
    bg_idx: u8,
    tx_mode: i16,
) {
    let (screen_base, screen_rb, screen_w, screen_h, pixel_size) = screen_mode;
    let screen_w = screen_w as i32;
    let screen_h = screen_h as i32;
    let (font_size, stretch) = picture_text_scale(font_size, text_ratio);
    // Distance from the pen in strike units.
    let mut run_h = 0i32;
    let (mut spaces, mut nonspaces) = (0i32, 0i32);
    let (font_id, text_face) = crate::quickdraw::fonts::styled_face(font_id, font_size, text_face);
    // A size without its own strike scales the nearest one, as direct text does.
    let (_, strike_numer, strike_denom) =
        crate::quickdraw::fonts::get_font_face_scale_ratio(font_id, font_size);
    // The picture pixels from the pen that strike pixel `at` covers: at least
    // one. `extra` is the spacing before it, in unstretched picture pixels.
    let span = |at: i32, extra: i32, (numer, denom): (i64, i64)| {
        let edge = |at: i32| {
            (i64::from(at) * i64::from(strike_numer)).div_euclid(i64::from(strike_denom))
                + i64::from(extra)
        };
        let start = (edge(at) * numer).div_euclid(denom);
        let end = (edge(at + 1).max(edge(at) + 1) * numer).div_euclid(denom);
        (start, end.max(start + 1))
    };
    let styled_advance = |advance: i32| advance + i32::from(text_face & 0x01 != 0);
    let inv_sx = if scale_x > 0.0 { 1.0 / scale_x } else { 1.0 };
    let inv_sy = if scale_y > 0.0 { 1.0 / scale_y } else { 1.0 };
    // Strike pixels can share a screen pixel, which srcXor must invert only once.
    let mut inverted = (tx_mode & 0x3F == 2).then(std::collections::HashSet::new);
    // The picture coordinate under screen pixel `at`, kept inside `start..end`.
    let under = |at: i32, dst: i16, inv: f64, frame: i16, (start, end): (i64, i64)| {
        let at = (f64::from(at - i32::from(dst)) * inv + f64::from(frame)).floor() as i64;
        at.clamp(start, end - 1) as i32
    };
    for i in 0..len {
        let ch = bus.read_byte(text_ptr + i) as char;
        let extra = text_extra.pixels(font_size, spaces, nonspaces);
        if let Some((glyph, data)) = super::framebuffer::get_glyph(font_id, font_size, ch) {
            let gx0 = run_h + glyph.origin_x as i32;
            let gy0 = glyph.origin_y as i32;
            let gw = glyph.width as usize;
            let gh = glyph.height as usize;
            for row in 0..gh {
                for col in 0..gw {
                    let idx = glyph.data_offset + row * gw + col;
                    if idx >= data.len() || data[idx] < 128 {
                        continue;
                    }
                    let (top, bottom) = span(gy0 + row as i32, 0, (1, 1));
                    let rows = (i64::from(pen_v) + top, i64::from(pen_v) + bottom);
                    let bold_pixels = if text_face & 0x01 != 0 { 2 } else { 1 };
                    for bold_offset in 0..bold_pixels {
                        let (left, right) = span(gx0 + col as i32 + bold_offset, extra, stretch);
                        let columns = (i64::from(pen_h) + left, i64::from(pen_h) + right);
                        let x_start = ((columns.0 - i64::from(frame_left)) as f64 * scale_x
                            + dst_left as f64)
                            .floor() as i32;
                        let x_end = (((columns.1 - i64::from(frame_left)) as f64 * scale_x
                            + dst_left as f64)
                            .ceil() as i32)
                            .max(x_start.saturating_add(1));
                        let y_start = ((rows.0 - i64::from(frame_top)) as f64 * scale_y
                            + dst_top as f64)
                            .floor() as i32;
                        let y_end = (((rows.1 - i64::from(frame_top)) as f64 * scale_y
                            + dst_top as f64)
                            .ceil() as i32)
                            .max(y_start.saturating_add(1));
                        for y in y_start.max(0)..y_end.min(screen_h) {
                            for x in x_start.max(0)..x_end.min(screen_w) {
                                if clip_region.is_some_and(|rgn| {
                                    !rgn.contains(
                                        under(y, dst_top, inv_sy, frame_top, rows),
                                        under(x, dst_left, inv_sx, frame_left, columns),
                                    )
                                }) {
                                    continue;
                                }
                    // Honor TxMode. srcCopy (0) / srcOr (1) overwrite;
                    // srcXor (2) XORs the dst byte with fg_idx; srcBic (3)
                    // clears dst to bg_idx at glyph pixels. Modes >= 32 fall
                    // back to plain overwrite.
                    if !dst_clip_contains(dst_clip, x, y) {
                        continue;
                    }
                                if inverted.as_mut().is_some_and(|seen| !seen.insert((x, y))) {
                                    continue;
                                }
                    if pixel_size == 8 {
                        let addr = screen_base + (y as u32) * screen_rb + (x as u32);
                        match tx_mode & 0x3F {
                            2 => {
                                let old = bus.read_byte(addr);
                                bus.write_byte(addr, old ^ fg_idx);
                            }
                                        3 => bus.write_byte(addr, bg_idx),
                                        _ => bus.write_byte(addr, fg_idx),
                        }
                    } else {
                        write_pixel_clipped(
                            bus,
                            screen_base,
                            screen_rb,
                            x,
                            y,
                            fg_idx,
                            screen_w,
                            screen_h,
                            pixel_size,
                            dst_clip,
                        );
                    }
                }
            }
                    }
                }
            }
            run_h += styled_advance(glyph.advance as i32);
        } else {
            run_h += styled_advance(6);
        }
        spaces += i32::from(ch == ' ');
        nonspaces += i32::from(ch != ' ');
    }
}

/// Find the closest index in a CLUT for a given 16-bit RGB color.
/// Quantizes to 5-bit precision then compares in 8-bit space, matching
/// the Mac's MakeITable 32x32x32 inverse table approach.
/// Imaging With QuickDraw 1994, p. 4-82
pub(crate) fn closest_clut_index(r: u16, g: u16, b: u16, clut: &[[u16; 3]; 256]) -> u8 {
    // ITable-style 4-bit-per-channel quantized lookup, gated by env var
    // for initial rollout. The Mac ROM's MakeITable uses a default 4-bit
    // inverse table: each 16-bit input channel is quantized to its top
    // 4 bits, giving 16x16x16 = 4096 cube cells. Within each cell, the
    // first-encountered CLUT entry whose top-4-bits match is used.
    // This produces different results than full-precision Euclidean
    // closest-match when the input is numerically close to two different
    // CLUT entries but falls in the same 4-bit cube as one of them.
    //
    // Example: input (F0F0, F0F0, F0F0) has 4-bit cube (F, F, F);
    //   clut[0] = (FFFF, FFFF, FFFF) has cube (F, F, F)   -> MATCH, idx 0
    //   clut[245] = (EEEE, EEEE, EEEE) has cube (E, E, E) -> different cube
    // Full-precision Euclidean would pick 245 (exact-distance from F0F0).
    // ITable picks 0 (first-bin-match). The Mac ROM uses ITable.
    // Imaging With QuickDraw 1994, p. 4-82 (MakeITable, default res 4)
    if clut_match_itable_enabled() {
        // Opt-in path: cached ITable from the System 8bpp CLUT. Improves
        // splash fidelity but regresses some menu renders — the System
        // ITable picks dst indices assuming the System CLUT, while games
        // may have overwritten device_clut entries via SetEntries.
        //
        // Correct long-term fix: rebuild the ITable when the Palette
        // Manager changes the GDevice CTab (not on every SetEntries).
        let _ = clut;
        return crate::trap::TrapDispatcher::standard_itable_lookup(r, g, b);
    }

    // QuickDraw's inverse tables pin exact white/black to the first/last
    // entries when the CLUT endpoints are white/black, instead of picking an
    // arbitrary duplicate from the 8bpp color cube. During all-black fade
    // steps index 0 can temporarily collapse to black too; preserve canonical
    // black drawing by preferring index 255 in that case.
    // Imaging With QuickDraw 1994, p. 4-82
    // references/executor/src/quickdraw/qColorMgr.cpp (MakeITable)
    let rgb = [r, g, b];
    if rgb == [0, 0, 0] && clut[255] == [0, 0, 0] {
        return 255;
    }
    if rgb == [0xFFFF, 0xFFFF, 0xFFFF] && clut[0] == [0xFFFF, 0xFFFF, 0xFFFF] {
        return 0;
    }
    if rgb == clut[255] {
        return 255;
    }
    if rgb == clut[0] {
        return 0;
    }

    // Grayscale source colors should stay on the destination grayscale ramp
    // when one is available. A pure Euclidean search across the 8bpp system
    // palette can pick tinted cube entries that are numerically close but
    // visibly wrong for grayscale title art (notably EV's splash PICTs).
    if r == g && g == b {
        let mut best_gray_idx = None;
        let mut best_gray_dist = i64::MAX;
        for (idx, entry) in clut.iter().enumerate() {
            if entry[0] != entry[1] || entry[1] != entry[2] {
                continue;
            }
            let dr = i64::from(r) - i64::from(entry[0]);
            let d = dr * dr;
            if d < best_gray_dist {
                best_gray_dist = d;
                best_gray_idx = Some(idx as u8);
                if d == 0 {
                    break;
                }
            }
        }
        if let Some(idx) = best_gray_idx {
            return idx;
        }
    }

    // Use full 16-bit precision for the distance calculation.
    // The Mac Color Manager's MakeITable quantizes to 5-bit bins for the
    // lookup table index, but the actual nearest-match is computed from
    // full-precision color values.
    // Imaging With QuickDraw 1994, p. 4-82
    let mut best_idx = 0u8;
    let mut best_dist = i64::MAX;
    for (idx, entry) in clut.iter().enumerate() {
        let dr = i64::from(r) - i64::from(entry[0]);
        let dg = i64::from(g) - i64::from(entry[1]);
        let db = i64::from(b) - i64::from(entry[2]);
        let d = dr * dr + dg * dg + db * db;
        if d < best_dist {
            best_dist = d;
            best_idx = idx as u8;
            if d == 0 {
                break;
            }
        }
    }
    best_idx
}

// DirectBitsRect can contain hundreds of thousands of true-colour pixels.
// Searching the entire destination CTable for every pixel stalls the browser
// while a picture is drawn. A 3D k-d tree gives the same full-precision
// nearest colour (including the lowest-index tie break) with far fewer
// comparisons. The endpoint and grayscale rules stay in closest_clut_index.
struct DirectColorMatcher<'a> {
    clut: &'a [[u16; 3]; 256],
    nodes: Vec<ColorNode>,
    root: usize,
    gray: [u8; 256],
}

struct ColorNode {
    index: u8,
    axis: usize,
    left: Option<usize>,
    right: Option<usize>,
}

impl<'a> DirectColorMatcher<'a> {
    fn new(clut: &'a [[u16; 3]; 256]) -> Self {
        fn build(
            indices: &mut [u8],
            depth: usize,
            clut: &[[u16; 3]; 256],
            nodes: &mut Vec<ColorNode>,
        ) -> Option<usize> {
            if indices.is_empty() {
                return None;
            }
            let axis = depth % 3;
            indices.sort_unstable_by_key(|&index| (clut[index as usize][axis], index));
            let mid = indices.len() / 2;
            let node = nodes.len();
            nodes.push(ColorNode {
                index: indices[mid],
                axis,
                left: None,
                right: None,
            });
            let (left, rest) = indices.split_at_mut(mid);
            let (_, right) = rest.split_first_mut().unwrap();
            nodes[node].left = build(left, depth + 1, clut, nodes);
            nodes[node].right = build(right, depth + 1, clut, nodes);
            Some(node)
        }

        let mut nodes = Vec::with_capacity(256);
        let mut indices: [u8; 256] = std::array::from_fn(|index| index as u8);
        let root = build(&mut indices, 0, clut, &mut nodes).unwrap();
        let gray = std::array::from_fn(|value| {
            let channel = value as u16 * 257;
            closest_clut_index(channel, channel, channel, clut)
        });
        Self {
            clut,
            nodes,
            root,
            gray,
        }
    }

    #[inline]
    fn match_rgb(&self, r: u8, g: u8, b: u8) -> u8 {
        if r == g && g == b {
            return self.gray[r as usize];
        }
        let rgb = [r as u16 * 257, g as u16 * 257, b as u16 * 257];
        if rgb == self.clut[255] {
            return 255;
        }
        if rgb == self.clut[0] {
            return 0;
        }
        let mut best = (i64::MAX, u8::MAX);
        self.search(self.root, rgb, &mut best);
        best.1
    }

    fn search(&self, node_index: usize, rgb: [u16; 3], best: &mut (i64, u8)) {
        let node = &self.nodes[node_index];
        let color = self.clut[node.index as usize];
        let dr = i64::from(rgb[0]) - i64::from(color[0]);
        let dg = i64::from(rgb[1]) - i64::from(color[1]);
        let db = i64::from(rgb[2]) - i64::from(color[2]);
        let candidate = (dr * dr + dg * dg + db * db, node.index);
        if candidate < *best {
            *best = candidate;
        }

        let delta = i64::from(rgb[node.axis]) - i64::from(color[node.axis]);
        let (near, far) = if delta < 0 {
            (node.left, node.right)
        } else {
            (node.right, node.left)
        };
        if let Some(near) = near {
            self.search(near, rgb, best);
        }
        if delta * delta <= best.0 {
            if let Some(far) = far {
                self.search(far, rgb, best);
            }
        }
    }
}

/// Build a 256-entry mapping table from source CLUT indices to device CLUT indices.
/// For each source palette entry, finds the closest match in the device CLUT.
/// This is the core of CopyBits color translation for indexed pixmaps.
fn build_src_to_dst_table(src_clut: &[[u16; 3]], device_clut: &[[u16; 3]; 256]) -> [u8; 256] {
    let cache = SRC_TO_DST_TABLE_CACHE.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut entries) = cache.lock() {
        if let Some(pos) = entries.iter().position(|entry| {
            entry.src_clut.as_slice() == src_clut && entry.dst_clut == *device_clut
        }) {
            let entry = entries.remove(pos);
            let table = entry.table;
            entries.push(entry);
            return table;
        }
    }

    let table = build_src_to_dst_table_uncached(src_clut, device_clut);
    if let Ok(mut entries) = cache.lock() {
        entries.push(SrcToDstTableCacheEntry {
            src_clut: src_clut.to_vec(),
            dst_clut: *device_clut,
            table,
        });
        if entries.len() > SRC_TO_DST_TABLE_CACHE_LIMIT {
            entries.remove(0);
        }
    }
    table
}

fn build_src_to_dst_table_uncached(
    src_clut: &[[u16; 3]],
    device_clut: &[[u16; 3]; 256],
) -> [u8; 256] {
    let mut table = [0u8; 256];
    if super::dispatch::TrapDispatcher::uses_standard_mac_4bpp_gworld_clut(device_clut)
        && device_clut[16..]
            .iter()
            .all(|entry| *entry == device_clut[15])
    {
        for (index, entry) in src_clut.iter().take(256).enumerate() {
            table[index] = super::dispatch::TrapDispatcher::standard_mac_4bpp_gworld_color2index(
                entry[0], entry[1], entry[2],
            );
        }
        return table;
    }
    if should_preserve_source_palette_indices(src_clut, device_clut) {
        for (i, slot) in table.iter_mut().enumerate() {
            *slot = i as u8;
        }
        return table;
    }
    // Color QuickDraw matches indexed PICT colors through the current
    // GDevice's inverse table. Build that 4-bit table once and consult it for
    // each source ColorSpec. Dense grayscale PICTs retain their diagnostic
    // legacy opt-out because their older luminance-only matcher predates the
    // general Color Manager path.
    let use_itable = !pict_clut_is_dense_grayscale(src_clut) || !clut_match_legacy_gray_enabled();
    if use_itable {
        let itable = build_device_itable(device_clut);
        for (i, entry) in src_clut.iter().enumerate() {
            if i >= 256 {
                break;
            }
            table[i] = if *entry == device_clut[i] {
                i as u8
            } else if let Some(index) = device_clut
                .iter()
                .position(|destination| destination == entry)
            {
                // Color2Index returns an exact CTable entry before consulting
                // the quantized inverse-table cell. This matters when source
                // and device palettes contain the same colors at different
                // indices: a lower-index color in the same 4-bit cell must not
                // replace an exact match.
                index as u8
            } else if let Some(index) = device_clut.iter().position(|destination| {
                destination[0] >> 8 == entry[0] >> 8
                    && destination[1] >> 8 == entry[1] >> 8
                    && destination[2] >> 8 == entry[2] >> 8
            }) {
                // Indexed 8-bit video exposes the most-significant byte of
                // each 16-bit RGB component. Some classic PICT generators
                // leave bookkeeping values in the low bytes, so colors that
                // are identical on the device must match before the coarser
                // inverse-table lookup. Imaging With QuickDraw 1994, p. 4-13.
                index as u8
            } else {
                let qr = (entry[0] >> 12) as u32;
                let qg = (entry[1] >> 12) as u32;
                let qb = (entry[2] >> 12) as u32;
                itable[((qr << 8) | (qg << 4) | qb) as usize]
            };
        }
        return table;
    }
    for (i, entry) in src_clut.iter().enumerate() {
        if i >= 256 {
            break;
        }
        table[i] = if *entry == device_clut[i] {
            // If a PICT's source table and the active port table share an
            // exact color at the same index, preserve the authored pixel
            // value. Games such as Prince of Destruction duplicate colors
            // in custom palettes; a nearest-color search can otherwise move
            // art to an earlier duplicate with a very different intended use.
            i as u8
        } else if pict_clut_is_dense_grayscale(src_clut)
            && entry[0] == entry[1]
            && entry[1] == entry[2]
        {
            closest_grayscale_luminance_index(entry[0], device_clut)
        } else {
            closest_clut_index(entry[0], entry[1], entry[2], device_clut)
        };
    }
    table
}

#[cfg(test)]
fn clear_src_to_dst_table_cache_for_tests() {
    if let Some(cache) = SRC_TO_DST_TABLE_CACHE.get() {
        cache.lock().expect("src-to-dst cache lock").clear();
    }
}

/// Build the 4-bit inverse table (16 x 16 x 16 cells) `MakeITable` makes for
/// `device_clut`, except that a nonblack shade displaces black in the darkest
/// cell: exact black is resolved separately before the table is consulted.
/// The cell index is `qr<<8 | qg<<4 | qb`.
///
/// Called once per `build_src_to_dst_table` invocation (once per PICT parse),
/// not per pixel.
///
/// Imaging With QuickDraw 1994, p. 4-82 (MakeITable, default 4 bits)
fn build_device_itable(device_clut: &[[u16; 3]; 256]) -> Vec<u8> {
    use crate::quickdraw::color::{
        build_inverse_table_bytes, indexed_colors, inverse_table_cell,
    };
    let mut colors = indexed_colors(device_clut);
    let dark_shade = colors
        .iter()
        .copied()
        .find(|&(_, rgb)| rgb != [0; 3] && inverse_table_cell(rgb, 4) == 0);
    if let Some(dark_shade) = dark_shade {
        for color in colors.iter_mut().filter(|(_, rgb)| *rgb == [0; 3]) {
            *color = dark_shade;
        }
    }
    build_inverse_table_bytes(&colors, 4)
}

fn closest_grayscale_luminance_index(luma: u16, clut: &[[u16; 3]; 256]) -> u8 {
    let grayscale_entries = clut
        .iter()
        .enumerate()
        .filter_map(|(idx, entry)| (entry[0] == entry[1] && entry[1] == entry[2]).then_some(idx))
        .collect::<Vec<_>>();
    let distinct_grays = grayscale_entries
        .iter()
        .map(|&idx| clut[idx][0])
        .collect::<std::collections::BTreeSet<_>>();
    let search_indices = if distinct_grays.len() >= 8 {
        grayscale_entries
    } else {
        (0..clut.len()).collect()
    };

    // Opt-in cached-ITable path for grayscale (matches the colour
    // path's SYSTEMLESS_CLUT_MATCH_ITABLE gate). This remains gated because
    // the direct luminance path better matches menu artwork in common apps.
    if clut_match_itable_enabled() {
        let _ = clut;
        let _ = search_indices;
        return crate::trap::TrapDispatcher::standard_itable_lookup(luma, luma, luma);
    }
    let match_target = luma;

    let mut best_idx = 0u8;
    let mut best_luma_diff = u64::MAX;
    let mut best_chroma = u64::MAX;
    for idx in search_indices {
        let entry = clut[idx];
        let entry_luma =
            (u64::from(entry[0]) * 30 + u64::from(entry[1]) * 59 + u64::from(entry[2]) * 11) / 100;
        let luma_diff = entry_luma.abs_diff(u64::from(match_target));
        let max_component = entry[0].max(entry[1]).max(entry[2]);
        let min_component = entry[0].min(entry[1]).min(entry[2]);
        let chroma = u64::from(max_component - min_component);
        if luma_diff < best_luma_diff || (luma_diff == best_luma_diff && chroma < best_chroma) {
            best_idx = idx as u8;
            best_luma_diff = luma_diff;
            best_chroma = chroma;
        }
    }
    best_idx
}

fn pict_clut_is_dense_grayscale(clut: &[[u16; 3]]) -> bool {
    let grayscale_entries = clut
        .iter()
        .take(192)
        .filter(|rgb| rgb[0] == rgb[1] && rgb[1] == rgb[2] && rgb[0] != 0)
        .count();
    grayscale_entries >= 96
}

/// True if `clut` looks like the canonical Mac 8bpp system palette.
/// Used by draw_picture to distinguish a scene-defining CTab from
/// canonical helper CTabs inside a multi-PICT stream. Checks a handful
/// of landmark entries — custom CTabs are statistically unlikely to
/// have all of them match.
fn clut_resembles_canonical_8bpp(clut: &[[u16; 3]]) -> bool {
    // Landmark entries from the 6x6x6 colour cube used across Mac OS:
    //   idx 0  = (FFFF, FFFF, FFFF) — white
    //   idx 1  = (FFFF, FFFF, CCCC)
    //   idx 16 = (FFFF, 9999, 3333)
    //   idx 42 = (CCCC, CCCC, FFFF)
    //   idx 255= (0000, 0000, 0000) — black
    if clut.len() < 256 {
        return false;
    }
    clut[0] == [0xFFFF, 0xFFFF, 0xFFFF]
        && clut[1] == [0xFFFF, 0xFFFF, 0xCCCC]
        && clut[16] == [0xFFFF, 0x9999, 0x3333]
        && clut[42] == [0xCCCC, 0xCCCC, 0xFFFF]
        && clut[255] == [0x0000, 0x0000, 0x0000]
}

fn should_preserve_source_palette_indices(
    src_clut: &[[u16; 3]],
    device_clut: &[[u16; 3]; 256],
) -> bool {
    // Diagnostic gate: SYSTEMLESS_PICT_IDENTITY_REMAP=1 forces identity
    // mapping (src idx = dst idx, no remap through device_clut) for every
    // 256-entry source CTab.
    if pict_identity_remap_enabled() && src_clut.len() == 256 {
        return true;
    }
    // Preserve identity only when source and destination really use the same
    // table. Grayscale PICTs drawn into the canonical 8bpp system palette
    // still need color translation; preserving raw source indices there turns
    // gray art into the orange/green system cube.
    if src_clut.len() == 256 {
        // Indexed 8-bit hardware exposes the high byte of each 16-bit RGB
        // component. ColorTable bookkeeping may differ in the low bytes even
        // when every displayed entry is identical; remapping such a table can
        // move authored pixels to duplicate colors at unrelated indexes.
        // Imaging With QuickDraw (1994), p. 4-13.
        src_clut.iter().zip(device_clut.iter()).all(|(source, destination)| {
            source
                .iter()
                .zip(destination)
                .all(|(s, d)| s >> 8 == d >> 8)
        })
    } else {
        false
    }
}

/// Map a source bitmap pixel from a CopyBits srcRect to the destination span it
/// covers. BitsRect, PackBitsRect, and DirectBitsRect use CopyBits-style
/// rectangles, so pixels outside srcRect must not be transferred.
/// Inside Macintosh Volume I, I-158; Imaging With QuickDraw 1994, A-17
fn map_src_pixel_span(
    src_coord: i32,
    src_start: i16,
    src_end: i16,
    pic_dst_start: i16,
    pic_dst_end: i16,
    frame_start: i16,
    dst_start: i16,
    scale: f64,
) -> Option<(i32, i32, i32)> {
    // CopyBits scales every source pixel to cover its corresponding area in
    // the destination rectangle; mapping only the pixel origin leaves holes
    // whenever an indexed PICT is enlarged.
    // Imaging With QuickDraw (1994), pp. 3-113, 3-116
    let src_span = i32::from(src_end) - i32::from(src_start);
    let pic_dst_span = i32::from(pic_dst_end) - i32::from(pic_dst_start);
    let rel = src_coord - i32::from(src_start);
    if src_span <= 0 || pic_dst_span <= 0 || rel < 0 || rel >= src_span {
        return None;
    }

    let centered_edge = |source_edge: i32| {
        ((source_edge as f64 * pic_dst_span as f64 / src_span as f64) - 0.5)
            .ceil()
            .clamp(0.0, pic_dst_span as f64) as i32
    };
    let pic_start = i32::from(pic_dst_start) + centered_edge(rel);
    let pic_end = i32::from(pic_dst_start) + centered_edge(rel + 1);
    let screen_start = (((pic_start - i32::from(frame_start)) as f64 * scale) - 0.5).ceil() as i32
        + i32::from(dst_start);
    let screen_end = (((pic_end - i32::from(frame_start)) as f64 * scale) - 0.5).ceil() as i32
        + i32::from(dst_start);
    Some((pic_start, screen_start, screen_end))
}

/// Like `map_src_pixel_span`, but only fills spans along an axis that is
/// enlarged or copied 1:1. Reductions map each source pixel to one
/// destination pixel; 1-bit callers OR the source pixels that share a
/// destination pixel (see `OneBitRowMerge` and `blit_one_bit_row`).
fn map_src_pixel_enlarged_span(
    src_coord: i32,
    src_start: i16,
    src_end: i16,
    pic_dst_start: i16,
    pic_dst_end: i16,
    frame_start: i16,
    dst_start: i16,
    scale: f64,
) -> Option<(i32, i32, i32)> {
    let src_span = i32::from(src_end) - i32::from(src_start);
    let pic_dst_span = i32::from(pic_dst_end) - i32::from(pic_dst_start);
    if src_span > 0 && f64::from(pic_dst_span) * scale >= f64::from(src_span) {
        return map_src_pixel_span(
            src_coord,
            src_start,
            src_end,
            pic_dst_start,
            pic_dst_end,
            frame_start,
            dst_start,
            scale,
        );
    }

    let rel = src_coord - i32::from(src_start);
    if src_span <= 0 || pic_dst_span <= 0 || rel < 0 || rel >= src_span {
        return None;
    }
    let pic = i32::from(pic_dst_start) + (rel * pic_dst_span) / src_span;
    let screen = ((pic - i32::from(frame_start)) as f64 * scale) as i32 + i32::from(dst_start);
    Some((pic, screen, screen + 1))
}

/// Vertical merge for shrunk 1-bit picture rows. QuickDraw ORs every source
/// scan line that lands on one destination row before drawing it (Stretch.a
/// DoSrcMergeCase/ONEDEEP), so a thin black line survives a reduction instead
/// of being overwritten by the next white source row.
#[derive(Default)]
struct OneBitRowMerge {
    /// Source row index and destination rows of the pending merged row.
    pending: Option<(u32, (i32, i32))>,
    data: Vec<u8>,
}

impl OneBitRowMerge {
    /// Queue `row_data`, drawing the pending merged row through `draw` once a
    /// row maps to different destination rows. Rows outside the source rect
    /// (`dst_rows` is `None`) are drawn straight away.
    fn push(
        &mut self,
        row: u32,
        dst_rows: Option<(i32, i32)>,
        row_data: &[u8],
        mut draw: impl FnMut(u32, &[u8]),
    ) {
        if let (Some(rows), Some((_, pending_rows))) = (dst_rows, self.pending) {
            if rows == pending_rows {
                for (merged, &byte) in self.data.iter_mut().zip(row_data) {
                    *merged |= byte;
                }
                return;
            }
        }
        self.flush(&mut draw);
        match dst_rows {
            Some(rows) => {
                self.pending = Some((row, rows));
                self.data.clear();
                self.data.extend_from_slice(row_data);
            }
            None => draw(row, row_data),
        }
    }

    fn flush(&mut self, mut draw: impl FnMut(u32, &[u8])) {
        if let Some((row, _)) = self.pending.take() {
            draw(row, &self.data);
        }
    }
}

/// Draw one 1-bit picture row. Source pixels that land on the same
/// destination pixel are ORed (Stretch.a SHRINK: any black source bit sets
/// the destination bit), so shrinking keeps thin black lines.
fn blit_one_bit_row(
    bus: &mut MacMemoryBus,
    row_data: &[u8],
    width: u32,
    pic_y: i32,
    y_start: i32,
    y_end: i32,
    map_x: impl Fn(u32) -> Option<(i32, i32, i32)>,
    src_copy: bool,
    fg_idx: u8,
    bg_idx: u8,
    screen_base: u32,
    screen_rb: u32,
    screen_w: i32,
    screen_h: i32,
    scrn_ps: u16,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
) {
    let y0 = y_start.max(0);
    let y1 = y_end.min(screen_h);
    if y0 >= y1 || screen_w <= 0 {
        return;
    }

    if scrn_ps == 8 && !crate::memory::bus::mem_write_trace_active() {
        // Coalesce contiguous horizontal pixel runs across the merged 1-bit row
        // and write each visible span in a single `bus.write_bytes` call.
        let mut run_bytes: Vec<u8> = Vec::new();
        let mut runs: Vec<(i32, usize, usize)> = Vec::new();
        let mut push_group = |(pic_x, x_start, x_end, is_set): (i32, i32, i32, bool)| {
            let color_idx = if is_set {
                fg_idx
            } else if src_copy {
                bg_idx
            } else {
                return;
            };
            if clip_region.is_some_and(|clip| !clip.contains(pic_y, pic_x)) {
                return;
            }
            let x0 = x_start.max(0);
            let x1 = x_end.min(screen_w);
            if x0 >= x1 {
                return;
            }
            let count = (x1 - x0) as usize;
            if let Some(last) = runs.last_mut() {
                if last.0 + last.2 as i32 == x0 {
                    run_bytes.resize(run_bytes.len() + count, color_idx);
                    last.2 += count;
                    return;
                }
            }
            let off = run_bytes.len();
            run_bytes.resize(off + count, color_idx);
            runs.push((x0, off, count));
        };

        let mut pending: Option<(i32, i32, i32, bool)> = None;
        for px in 0..width {
            let Some(&byte) = row_data.get((px / 8) as usize) else {
                break;
            };
            let is_set = byte & (0x80 >> (px % 8)) != 0;
            let Some((pic_x, x_start, x_end)) = map_x(px) else {
                continue;
            };
            if let Some(group) = pending.as_mut() {
                if group.1 == x_start && group.2 == x_end {
                    group.3 |= is_set;
                    continue;
                }
            }
            if let Some(group) = pending.replace((pic_x, x_start, x_end, is_set)) {
                push_group(group);
            }
        }
        if let Some(group) = pending {
            push_group(group);
        }
        if runs.is_empty() {
            return;
        }
        for y in y0..y1 {
            let row_addr = screen_base + (y as u32) * screen_rb;
            match dst_clip_simple_row_span(dst_clip, y, 0, screen_w) {
                RowClipSpan::Empty => continue,
                RowClipSpan::Single(clip_left, clip_right) => {
                    for &(rx, off, len) in &runs {
                        let cx0 = rx.max(clip_left);
                        let cx1 = (rx + len as i32).min(clip_right);
                        if cx0 < cx1 {
                            let start = off + (cx0 - rx) as usize;
                            let end = off + (cx1 - rx) as usize;
                            bus.write_bytes(row_addr + cx0 as u32, &run_bytes[start..end]);
                        }
                    }
                }
                RowClipSpan::Complex => {
                    let spans = dst_clip_row_spans(dst_clip, y, 0, screen_w);
                    for &(rx, off, len) in &runs {
                        let rx1 = rx + len as i32;
                        for &(sl, sr) in &spans {
                            let cx0 = rx.max(sl);
                            let cx1 = rx1.min(sr);
                            if cx0 < cx1 {
                                let start = off + (cx0 - rx) as usize;
                                let end = off + (cx1 - rx) as usize;
                                bus.write_bytes(row_addr + cx0 as u32, &run_bytes[start..end]);
                            }
                        }
                    }
                }
            }
        }
        return;
    }

    if scrn_ps == 1
        && !crate::memory::bus::read_hooks_active()
        && !crate::memory::bus::mem_write_trace_active()
    {
        // Pack touched 1bpp destination pixels into byte-level (mask, bits)
        // vectors so each contiguous modified byte span writes once via
        // `bus.write_bytes` instead of reading/writing per bit.
        let byte_width = ((screen_w as usize) + 7) / 8;
        let mut mask_row = vec![0u8; byte_width];
        let mut bits_row = vec![0u8; byte_width];
        let mut min_byte = byte_width;
        let mut max_byte = 0usize;
        let mut push_group = |(pic_x, x_start, x_end, is_set): (i32, i32, i32, bool)| {
            let color_idx = if is_set {
                fg_idx
            } else if src_copy {
                bg_idx
            } else {
                return;
            };
            if clip_region.is_some_and(|clip| !clip.contains(pic_y, pic_x)) {
                return;
            }
            let x0 = x_start.max(0);
            let x1 = x_end.min(screen_w);
            if x0 >= x1 {
                return;
            }
            let set_bit = color_idx != 0;
            let b0 = (x0 as usize) / 8;
            let b1 = ((x1 - 1) as usize) / 8;
            min_byte = min_byte.min(b0);
            max_byte = max_byte.max(b1 + 1);
            for x in x0..x1 {
                let bi = (x as usize) / 8;
                let bit = 1u8 << (7 - ((x as u32) % 8));
                mask_row[bi] |= bit;
                if set_bit {
                    bits_row[bi] |= bit;
                } else {
                    bits_row[bi] &= !bit;
                }
            }
        };

        let mut pending: Option<(i32, i32, i32, bool)> = None;
        for px in 0..width {
            let Some(&byte) = row_data.get((px / 8) as usize) else {
                break;
            };
            let is_set = byte & (0x80 >> (px % 8)) != 0;
            let Some((pic_x, x_start, x_end)) = map_x(px) else {
                continue;
            };
            if let Some(group) = pending.as_mut() {
                if group.1 == x_start && group.2 == x_end {
                    group.3 |= is_set;
                    continue;
                }
            }
            if let Some(group) = pending.replace((pic_x, x_start, x_end, is_set)) {
                push_group(group);
            }
        }
        if let Some(group) = pending {
            push_group(group);
        }
        if min_byte >= max_byte {
            return;
        }
        let mut scratch = Vec::with_capacity(max_byte - min_byte);
        let mut write_clipped_span_1bpp = |bus: &mut MacMemoryBus, row_addr: u32, cl: i32, cr: i32| {
            let start_b = min_byte.max((cl as usize) / 8);
            let end_b = max_byte.min(((cr - 1) as usize) / 8 + 1);
            if start_b >= end_b {
                return;
            }
            let mut b = start_b;
            while b < end_b {
                let mut m = mask_row[b];
                let px_start = (b * 8) as i32;
                if px_start < cl {
                    let drop = (cl - px_start) as u32;
                    m &= 0xFFu8 >> drop;
                }
                if px_start + 8 > cr {
                    let keep = (cr - px_start) as u32;
                    m &= !((1u8 << (8 - keep)) - 1);
                }
                if m == 0 {
                    b += 1;
                    continue;
                }
                // Gather a maximal contiguous run of touched bytes.
                let run_start = b;
                let mut all_full = m == 0xFF;
                let mut run_end = b + 1;
                while run_end < end_b {
                    let mut rm = mask_row[run_end];
                    let rpx = (run_end * 8) as i32;
                    if rpx < cl {
                        rm &= 0xFFu8 >> (cl - rpx) as u32;
                    }
                    if rpx + 8 > cr {
                        let keep = (cr - rpx) as u32;
                        rm &= !((1u8 << (8 - keep)) - 1);
                    }
                    if rm == 0 {
                        break;
                    }
                    all_full &= rm == 0xFF;
                    run_end += 1;
                }
                let run_len = run_end - run_start;
                let addr = row_addr + run_start as u32;
                if all_full {
                    bus.write_bytes(addr, &bits_row[run_start..run_end]);
                } else {
                    scratch.resize(run_len, 0);
                    bus.read_bytes_into(addr, &mut scratch);
                    for (i, dst) in scratch.iter_mut().enumerate() {
                        let bi = run_start + i;
                        let mut rm = mask_row[bi];
                        let rpx = (bi * 8) as i32;
                        if rpx < cl {
                            rm &= 0xFFu8 >> (cl - rpx) as u32;
                        }
                        if rpx + 8 > cr {
                            let keep = (cr - rpx) as u32;
                            rm &= !((1u8 << (8 - keep)) - 1);
                        }
                        *dst = (*dst & !rm) | (bits_row[bi] & rm);
                    }
                    bus.write_bytes(addr, &scratch);
                }
                b = run_end;
            }
        };
        for y in y0..y1 {
            let row_addr = screen_base + (y as u32) * screen_rb;
            match dst_clip_simple_row_span(dst_clip, y, 0, screen_w) {
                RowClipSpan::Empty => continue,
                RowClipSpan::Single(cl, cr) => write_clipped_span_1bpp(bus, row_addr, cl, cr),
                RowClipSpan::Complex => {
                    for (cl, cr) in dst_clip_row_spans(dst_clip, y, 0, screen_w) {
                        write_clipped_span_1bpp(bus, row_addr, cl, cr);
                    }
                }
            }
        }
        return;
    }

    let draw = |bus: &mut MacMemoryBus, (pic_x, x_start, x_end, is_set): (i32, i32, i32, bool)| {
        let color_idx = if is_set {
            fg_idx
        } else if src_copy {
            bg_idx
        } else {
            return;
        };
        if clip_region.is_some_and(|clip| !clip.contains(pic_y, pic_x)) {
            return;
        }
        // Enlarged bitmaps cover every destination pixel, as CopyBits does.
        // Imaging With QuickDraw (1994), pp. 3-113, 3-116
        for y in y0..y1 {
            for x in x_start..x_end {
                write_pixel_clipped(
                    bus,
                    screen_base,
                    screen_rb,
                    x,
                    y,
                    color_idx,
                    screen_w,
                    screen_h,
                    scrn_ps,
                    dst_clip,
                );
            }
        }
    };

    let mut pending: Option<(i32, i32, i32, bool)> = None;
    for px in 0..width {
        let Some(&byte) = row_data.get((px / 8) as usize) else {
            break;
        };
        let is_set = byte & (0x80 >> (px % 8)) != 0;
        let Some((pic_x, x_start, x_end)) = map_x(px) else {
            continue;
        };
        if let Some(group) = pending.as_mut() {
            if group.1 == x_start && group.2 == x_end {
                group.3 |= is_set;
                continue;
            }
        }
        if let Some(group) = pending.replace((pic_x, x_start, x_end, is_set)) {
            draw(bus, group);
        }
    }
    if let Some(group) = pending {
        draw(bus, group);
    }
}

/// Parse BitsRect / BitsRgn (1bpp bitmap, opcode 0x0090/0x0091)
fn parse_bits_rect(
    bus: &mut MacMemoryBus,
    mut pos: u32,
    has_rgn: bool,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    screen_mode: (u32, u32, u16, u16, u16),
    _device_clut: &[[u16; 3]; 256],
    fg_idx: u8,
    bg_idx: u8,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
) -> u32 {
    // Read BitMap structure (not full PixMap)
    let row_bytes = bus.read_word(pos) & 0x3FFF;
    pos += 2;
    let bounds_top = bus.read_word(pos) as i16;
    pos += 2;
    let bounds_left = bus.read_word(pos) as i16;
    pos += 2;
    let bounds_bottom = bus.read_word(pos) as i16;
    pos += 2;
    let bounds_right = bus.read_word(pos) as i16;
    pos += 2;
    // srcRect
    let src_top = bus.read_word(pos) as i16;
    pos += 2;
    let src_left = bus.read_word(pos) as i16;
    pos += 2;
    let src_bottom = bus.read_word(pos) as i16;
    pos += 2;
    let src_right = bus.read_word(pos) as i16;
    pos += 2;
    // dstRect
    let pic_dst_top = bus.read_word(pos) as i16;
    pos += 2;
    let pic_dst_left = bus.read_word(pos) as i16;
    pos += 2;
    let pic_dst_bottom = bus.read_word(pos) as i16;
    pos += 2;
    let pic_dst_right = bus.read_word(pos) as i16;
    pos += 2;
    // mode
    let mode = bus.read_word(pos);
    pos += 2;

    if trace_pict_enabled() {
        eprintln!(
            "[PICT] Bits{} mode={} src=({},{}..{},{} ) dst=({},{}..{},{} )",
            if has_rgn { "Rgn" } else { "Rect" },
            mode,
            src_top,
            src_left,
            src_bottom,
            src_right,
            pic_dst_top,
            pic_dst_left,
            pic_dst_bottom,
            pic_dst_right,
        );
    }

    if has_rgn {
        let rgn_size = bus.read_word(pos) as u32;
        pos += rgn_size;
    }

    let width = (bounds_right - bounds_left).max(0) as u32;
    let height = (bounds_bottom - bounds_top).max(0) as u32;
    let (screen_base, screen_rb, screen_w, screen_h, scrn_ps) = (
        screen_mode.0,
        screen_mode.1,
        screen_mode.2 as i32,
        screen_mode.3 as i32,
        screen_mode.4,
    );

    // Read unpacked bitmap data (row_bytes * height bytes)
    let map_y = |row: u32| {
        map_src_pixel_enlarged_span(
            i32::from(bounds_top) + row as i32,
            src_top,
            src_bottom,
            pic_dst_top,
            pic_dst_bottom,
            frame_top,
            dst_top,
            scale_y,
        )
    };
    let map_x = |px: u32| {
        map_src_pixel_enlarged_span(
            i32::from(bounds_left) + px as i32,
            src_left,
            src_right,
            pic_dst_left,
            pic_dst_right,
            frame_left,
            dst_left,
            scale_x,
        )
    };
    let mut draw = |bus: &mut MacMemoryBus, row: u32, row_data: &[u8]| {
        let Some((pic_y, y_start, y_end)) = map_y(row) else {
            return;
        };
        blit_one_bit_row(
            bus,
            row_data,
            width,
            pic_y,
            y_start,
            y_end,
            map_x,
            mode == 0,
            fg_idx,
            bg_idx,
            screen_base,
            screen_rb,
            screen_w,
            screen_h,
            scrn_ps,
            clip_region,
            dst_clip,
        );
    };
    let mut merge = OneBitRowMerge::default();
    let mut row_data = vec![0; row_bytes as usize];
    for row in 0..height {
        bus.read_bytes_into(pos, &mut row_data);
        pos += u32::from(row_bytes);
        let dst_rows = map_y(row).map(|(_, y_start, y_end)| (y_start, y_end));
        merge.push(row, dst_rows, &row_data, |row, data| draw(bus, row, data));
    }
    merge.flush(|row, data| draw(bus, row, data));

    pos
}

/// Parse indexed PixMap forms of BitsRect/BitsRgn and PackBitsRect/PackBitsRgn.
fn parse_indexed_bits_rect(
    bus: &mut MacMemoryBus,
    mut pos: u32,
    has_rgn: bool,
    packed: bool,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    screen_mode: (u32, u32, u16, u16, u16),
    device_clut: &[[u16; 3]; 256],
    device_ct_seed: u32,
    fg_idx: u8,
    bg_idx: u8,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
) -> (u32, Option<Vec<[u16; 3]>>) {
    // These PICT opcodes start with rowBytes directly (no baseAddr).
    // Check if this is a PixMap (row_bytes high bit set) or BitMap
    let row_bytes_raw = bus.read_word(pos); // peek at rowBytes field (first word)
    let is_pixmap = (row_bytes_raw & 0x8000) != 0;

    let (new_pos, pm, colors16, src_ct_seed) = if is_pixmap {
        let (p, pm) = read_pixmap(bus, pos);
        let (p2, colors16, ct_seed) = read_color_table(bus, p);
        (p2, pm, Some(colors16), ct_seed)
    } else {
        // 1bpp BitMap: just rowBytes + bounds
        let row_bytes = bus.read_word(pos) & 0x3FFF;
        pos += 2;
        let bt = bus.read_word(pos) as i16;
        pos += 2;
        let bl = bus.read_word(pos) as i16;
        pos += 2;
        let bb = bus.read_word(pos) as i16;
        pos += 2;
        let br = bus.read_word(pos) as i16;
        pos += 2;
        let pm = PixMapInfo {
            row_bytes,
            bounds_top: bt,
            bounds_left: bl,
            bounds_bottom: bb,
            bounds_right: br,
            pixel_size: 1,
            cmp_count: 1,
            pack_type: 0,
        };
        (pos, pm, None, 0)
    };
    pos = new_pos;

    if trace_pict_enabled() {
        let kind = if packed { "PackBits" } else { "Bits" };
        // Include destination base + rowBytes so each PackBitsRect decode
        // can be correlated to the specific offscreen GWorld buffer it
        // writes into.
        eprintln!(
            "[PICT] {}{} pixelSize={} cmpCount={} rowBytes={} bounds=({}, {}, {}, {}) dstBase=${:08X} dstRowBytes={}",
            kind,
            if has_rgn { "Rgn" } else { "Rect" },
            pm.pixel_size,
            pm.cmp_count,
            pm.row_bytes,
            pm.bounds_top,
            pm.bounds_left,
            pm.bounds_bottom,
            pm.bounds_right,
            screen_mode.0,
            screen_mode.1,
        );
    }

    // srcRect
    let src_top = bus.read_word(pos) as i16;
    pos += 2;
    let src_left = bus.read_word(pos) as i16;
    pos += 2;
    let src_bottom = bus.read_word(pos) as i16;
    pos += 2;
    let src_right = bus.read_word(pos) as i16;
    pos += 2;
    // dstRect (within picture coordinates)
    let pic_dst_top = bus.read_word(pos) as i16;
    pos += 2;
    let pic_dst_left = bus.read_word(pos) as i16;
    pos += 2;
    let pic_dst_bottom = bus.read_word(pos) as i16;
    pos += 2;
    let pic_dst_right = bus.read_word(pos) as i16;
    pos += 2;
    // mode
    let mode = bus.read_word(pos);
    pos += 2;
    // Strip ditherCopy (bit 6, $40) and the pattern-mode bit (bit 3, $08).
    let mode_base = mode & 0x0037;

    if trace_pict_enabled() {
        let kind = if packed { "PackBits" } else { "Bits" };
        eprintln!(
            "[PICT] {}{} mode={} src=({},{}..{},{} ) dst=({},{}..{},{} )",
            kind,
            if has_rgn { "Rgn" } else { "Rect" },
            mode,
            src_top,
            src_left,
            src_bottom,
            src_right,
            pic_dst_top,
            pic_dst_left,
            pic_dst_bottom,
            pic_dst_right,
        );
    }

    // BitsRgn and PackBitsRgn carry an operation-local mask in picture
    // coordinates. It restricts the picture clip; it does not replace it.
    let mask_region = if has_rgn {
        let region = parse_picture_region(bus, pos).unwrap_or(PictureRegion {
            top: 0,
            left: 0,
            bottom: 0,
            right: 0,
            rows: Vec::new(),
        });
        let rgn_size = bus.read_word(pos) as u32;
        pos += rgn_size;
        Some(region)
    } else {
        None
    };
    let combined_clip = mask_region
        .as_ref()
        .zip(clip_region)
        .map(|(mask, clip)| intersect_picture_regions(mask, clip));
    let clip_region = combined_clip
        .as_ref()
        .or(mask_region.as_ref())
        .or(clip_region);
    let height = (pm.bounds_bottom - pm.bounds_top) as u32;
    let (screen_base, screen_rb, screen_w, screen_h, scrn_ps) = (
        screen_mode.0,
        screen_mode.1,
        screen_mode.2 as i32,
        screen_mode.3 as i32,
        screen_mode.4,
    );

    // Build source→destination CLUT mapping for indexed pixel formats.
    // Each PICT pixel index is remapped to the closest match in the
    // destination port's color table (passed as device_clut).
    //
    // Seed-match identity gate: ctSeed is a ColorTable identifier
    // (Inside Macintosh Volume V, V-48; Imaging With QuickDraw 1994,
    // 4-56). Some PICTs carry the depth-convention seed (for example
    // 8) even when their inline table differs from the active device
    // table, so a seed match alone is not enough to bypass RGB
    // translation. Preserve raw source indices only when the source and
    // destination tables actually match.
    let src_clut = colors16.as_deref().unwrap_or(&[][..]);
    // Black-and-white devices can display PixMaps in pictures, but color
    // pixels must be matched to the colors actually available in that
    // destination, not to the full 8bpp screen CLUT. Imaging With QuickDraw
    // 1994, pp. 4-13 and A-13; Inside Macintosh Volume V, V-57.
    let restricted_clut = indexed_destination_clut(device_clut, scrn_ps);
    let dst_clut = &restricted_clut;
    let seed_and_table_match = scrn_ps != 1
        && src_ct_seed != 0
        && src_ct_seed == device_ct_seed
        && should_preserve_source_palette_indices(src_clut, dst_clut);
    let src_to_dst = if seed_and_table_match {
        let mut t = [0u8; 256];
        for (i, slot) in t.iter_mut().enumerate() {
            *slot = i as u8;
        }
        t
    } else {
        build_src_to_dst_table(src_clut, dst_clut)
    };
    let src_to_dst_is_identity = src_to_dst
        .iter()
        .enumerate()
        .all(|(idx, &value)| value == idx as u8);
    let indexed_transfer = build_pict_indexed_transfer_table(
        mode_base,
        src_clut,
        &src_to_dst,
        dst_clut,
        fg_idx,
        bg_idx,
    );
    let can_direct_blit_8bpp_src_copy = !trace_pict_enabled()
        && pm.pixel_size == 8
        && can_blit_8bpp_src_copy_rows_fast(
            mode_base,
            &pm,
            src_top,
            src_left,
            src_bottom,
            src_right,
            pic_dst_top,
            pic_dst_left,
            pic_dst_bottom,
            pic_dst_right,
            scale_x,
            scale_y,
            scrn_ps,
            clip_region,
        );
    let mut traced_min_index = u8::MAX;
    let mut traced_max_index = 0u8;
    let mut traced_have_index = false;

    let mut update_trace_index_range = |row_data: &[u8]| {
        if !trace_pict_enabled() || pm.pixel_size != 8 {
            return;
        }
        for &pixel in row_data {
            traced_min_index = traced_min_index.min(pixel);
            traced_max_index = traced_max_index.max(pixel);
            traced_have_index = true;
        }
    };

    let mut row_data = Vec::with_capacity(pm.row_bytes as usize);
    let mut blit_scratch = Vec::new();

    let draw_row = |bus: &mut MacMemoryBus, row_data: &[u8], row: u32, scratch: &mut Vec<u8>| {
        blit_row(
            bus,
            row_data,
            mode_base,
            &pm,
            src_clut,
            device_clut,
            &src_to_dst,
            src_to_dst_is_identity,
            &indexed_transfer,
            row,
            src_top,
            src_left,
            src_bottom,
            src_right,
            dst_top,
            dst_left,
            frame_top,
            frame_left,
            pic_dst_top,
            pic_dst_left,
            pic_dst_bottom,
            pic_dst_right,
            scale_x,
            scale_y,
            screen_base,
            screen_rb,
            screen_w,
            screen_h,
            scrn_ps,
            fg_idx,
            bg_idx,
            clip_region,
            dst_clip,
            scratch,
        );
    };
    // 1-bit sources OR the scan lines that share a destination row.
    let one_bit_dst_rows = |row: u32| {
        map_src_pixel_enlarged_span(
            i32::from(pm.bounds_top) + row as i32,
            src_top,
            src_bottom,
            pic_dst_top,
            pic_dst_bottom,
            frame_top,
            dst_top,
            scale_y,
        )
        .map(|(_, y_start, y_end)| (y_start, y_end))
    };
    let mut one_bit_merge = OneBitRowMerge::default();

    if !packed || pm.row_bytes < 8 {
        // BitsRect/BitsRgn data is always unpacked. PackBits forms also
        // store small rows unpacked. Imaging With QuickDraw 1994, A-13.
        for row in 0..height {
            row_data.resize(pm.row_bytes as usize, 0);
            bus.read_bytes_into(pos, &mut row_data);
            pos += pm.row_bytes as u32;
            if can_direct_blit_8bpp_src_copy && row_data.len() >= pm.row_bytes as usize {
                let copied = try_blit_row_8bpp_src_copy_fast(
                    bus,
                    &row_data,
                    mode_base,
                    &pm,
                    &src_to_dst,
                    src_to_dst_is_identity,
                    row,
                    src_top,
                    src_left,
                    src_bottom,
                    src_right,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    pic_dst_top,
                    pic_dst_left,
                    pic_dst_bottom,
                    pic_dst_right,
                    scale_x,
                    scale_y,
                    screen_base,
                    screen_rb,
                    screen_w,
                    screen_h,
                    scrn_ps,
                    clip_region,
                    dst_clip,
                    &mut blit_scratch,
                );
                debug_assert!(copied);
                continue;
            }
            update_trace_index_range(&row_data);
            if pm.pixel_size == 1 {
                one_bit_merge.push(row, one_bit_dst_rows(row), &row_data, |row, data| {
                    draw_row(bus, data, row, &mut blit_scratch)
                });
            } else {
                draw_row(bus, &row_data, row, &mut blit_scratch);
            }
        }
    } else if let Some(fast_pos) = try_blit_packbits_8bpp_src_copy_fast(
        bus,
        pos,
        height,
        &pm,
        mode_base,
        &src_to_dst,
        src_to_dst_is_identity,
        src_top,
        src_left,
        src_bottom,
        src_right,
        dst_top,
        dst_left,
        frame_top,
        frame_left,
        pic_dst_top,
        pic_dst_left,
        pic_dst_bottom,
        pic_dst_right,
        scale_x,
        scale_y,
        screen_base,
        screen_rb,
        screen_w,
        screen_h,
        scrn_ps,
        clip_region,
        dst_clip,
    ) {
        pos = fast_pos;
    } else {
        // PackBits compressed
        for row in 0..height {
            let map_during_unpack = can_direct_blit_8bpp_src_copy
                && pm.pixel_size == 8
                && !src_to_dst_is_identity
                && scrn_ps == 8;
            pos = if map_during_unpack {
                unpack_bits_with_byte_count_row_bytes_mapped_into(
                    bus,
                    pos,
                    pm.row_bytes,
                    pm.row_bytes,
                    &src_to_dst,
                    &mut row_data,
                )
            } else {
                unpack_bits_with_byte_count_row_bytes_into(
                    bus,
                    pos,
                    pm.row_bytes,
                    pm.row_bytes,
                    &mut row_data,
                )
            };
            if can_direct_blit_8bpp_src_copy && row_data.len() >= pm.row_bytes as usize {
                let copied = try_blit_row_8bpp_src_copy_fast(
                    bus,
                    &row_data,
                    mode_base,
                    &pm,
                    &src_to_dst,
                    src_to_dst_is_identity || map_during_unpack,
                    row,
                    src_top,
                    src_left,
                    src_bottom,
                    src_right,
                    dst_top,
                    dst_left,
                    frame_top,
                    frame_left,
                    pic_dst_top,
                    pic_dst_left,
                    pic_dst_bottom,
                    pic_dst_right,
                    scale_x,
                    scale_y,
                    screen_base,
                    screen_rb,
                    screen_w,
                    screen_h,
                    scrn_ps,
                    clip_region,
                    dst_clip,
                    &mut blit_scratch,
                );
                debug_assert!(copied);
                continue;
            }
            update_trace_index_range(&row_data);
            if pm.pixel_size == 1 {
                one_bit_merge.push(row, one_bit_dst_rows(row), &row_data, |row, data| {
                    draw_row(bus, data, row, &mut blit_scratch)
                });
            } else {
                draw_row(bus, &row_data, row, &mut blit_scratch);
            }
        }
    }
    one_bit_merge.flush(|row, data| draw_row(bus, data, row, &mut blit_scratch));

    if trace_pict_enabled() && pm.pixel_size == 8 && traced_have_index {
        eprintln!(
            "[PICT] PackBits index range {}..={}",
            traced_min_index, traced_max_index
        );
    }

    // Return the 16-bit color table for 8bpp PICTs so the caller can
    // install it as the device CLUT if needed.
    (pos, if pm.pixel_size == 8 { colors16 } else { None })
}

/// Identity source-to-destination index map, for rows that already hold
/// destination indices.
static IDENTITY_INDEX_MAP: [u8; 256] = {
    let mut map = [0u8; 256];
    let mut index = 0;
    while index < 256 {
        map[index] = index as u8;
        index += 1;
    }
    map
};

/// Blit a decompressed row of pixel data to the screen.
fn blit_row(
    bus: &mut MacMemoryBus,
    row_data: &[u8],
    mode_base: u16,
    pm: &PixMapInfo,
    src_clut: &[[u16; 3]],
    device_clut: &[[u16; 3]; 256],
    src_to_dst: &[u8; 256],
    src_to_dst_is_identity: bool,
    indexed_transfer: &[PictIndexedTransfer; 256],
    row: u32,
    src_top: i16,
    src_left: i16,
    src_bottom: i16,
    src_right: i16,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    pic_dst_top: i16,
    pic_dst_left: i16,
    pic_dst_bottom: i16,
    pic_dst_right: i16,
    scale_x: f64,
    scale_y: f64,
    screen_base: u32,
    screen_rb: u32,
    screen_w: i32,
    screen_h: i32,
    scrn_ps: u16,
    fg_idx: u8,
    bg_idx: u8,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    scratch: &mut Vec<u8>,
) {
    let width = (pm.bounds_right - pm.bounds_left).max(0) as u32;
    // A 1-bit srcCopy source onto an 8-bit screen is the 8-bit row path in
    // disguise: expand the row's bits to the destination indices they map to
    // (set -> fg, clear -> bg, exactly the per-pixel arm's choice) and let
    // that path place them, region and dst_clip spans included. EV
    // Override's intro draws a zoom sequence of region-masked 1-bit frames.
    if !trace_pict_enabled() && pm.pixel_size == 1 && mode_base == 0 && scrn_ps == 8 {
        let expanded: Vec<u8> = row_data
            .iter()
            .flat_map(|&byte| {
                (0..8).map(move |bit| {
                    if byte & (0x80 >> bit) != 0 {
                        fg_idx
                    } else {
                        bg_idx
                    }
                })
            })
            .take(width as usize)
            .collect();
        if try_blit_row_8bpp_src_copy_fast(
            bus,
            &expanded,
            mode_base,
            pm,
            &IDENTITY_INDEX_MAP,
            true,
            row,
            src_top,
            src_left,
            src_bottom,
            src_right,
            dst_top,
            dst_left,
            frame_top,
            frame_left,
            pic_dst_top,
            pic_dst_left,
            pic_dst_bottom,
            pic_dst_right,
            scale_x,
            scale_y,
            screen_base,
            screen_rb,
            screen_w,
            screen_h,
            scrn_ps,
            clip_region,
            dst_clip,
            scratch,
        ) {
            return;
        }
    }
    if !trace_pict_enabled()
        && pm.pixel_size == 8
        && try_blit_row_8bpp_src_copy_fast(
            bus,
            row_data,
            mode_base,
            pm,
            src_to_dst,
            src_to_dst_is_identity,
            row,
            src_top,
            src_left,
            src_bottom,
            src_right,
            dst_top,
            dst_left,
            frame_top,
            frame_left,
            pic_dst_top,
            pic_dst_left,
            pic_dst_bottom,
            pic_dst_right,
            scale_x,
            scale_y,
            screen_base,
            screen_rb,
            screen_w,
            screen_h,
            scrn_ps,
            clip_region,
            dst_clip,
            scratch,
        )
    {
        return;
    }

    let src_y = i32::from(pm.bounds_top) + row as i32;
    // Every source pixel covers its whole destination span, as in the 4- and
    // 8-bit paths below, so enlarged 1-, 2- and 16-bit pictures leave no holes.
    // Imaging With QuickDraw (1994), pp. 3-113, 3-116
    let Some((pic_y, y_start, y_end)) = map_src_pixel_enlarged_span(
        src_y,
        src_top,
        src_bottom,
        pic_dst_top,
        pic_dst_bottom,
        frame_top,
        dst_top,
        scale_y,
    ) else {
        return;
    };

    let map_x = |px: u32| {
        let src_x = i32::from(pm.bounds_left) + px as i32;
        map_src_pixel_enlarged_span(
            src_x,
            src_left,
            src_right,
            pic_dst_left,
            pic_dst_right,
            frame_left,
            dst_left,
            scale_x,
        )
    };

    match pm.pixel_size {
        1 => blit_one_bit_row(
            bus,
            row_data,
            width,
            pic_y,
            y_start,
            y_end,
            map_x,
            mode_base == 0,
            fg_idx,
            bg_idx,
            screen_base,
            screen_rb,
            screen_w,
            screen_h,
            scrn_ps,
            clip_region,
            dst_clip,
        ),
        2 => {
            for px in 0..width {
                let byte_idx = (px / 4) as usize;
                let shift = (3 - (px % 4)) * 2;
                if byte_idx < row_data.len() {
                    let ci = ((row_data[byte_idx] >> shift) & 0x03) as usize;
                    if mode_base == 36 && ci == 0 {
                        continue;
                    }
                    let Some((pic_x, x_start, x_end)) = map_x(px) else {
                        continue;
                    };
                    if clip_region.is_some_and(|clip| !clip.contains(pic_y, pic_x)) {
                        continue;
                    }
                    for y in y_start..y_end {
                        for x in x_start..x_end {
                            if scrn_ps == 16 && mode_base == 0 {
                                write_rgb555_pixel_clipped(
                                    bus,
                                    screen_base,
                                    screen_rb,
                                    x,
                                    y,
                                    indexed_src_copy_rgb555(ci, src_clut, src_to_dst, device_clut),
                                    screen_w,
                                    screen_h,
                                    dst_clip,
                                );
                                continue;
                            }
                            let Some(pixel) = pict_indexed_transfer_pixel(
                                bus,
                                ci,
                                indexed_transfer,
                                screen_base,
                                screen_rb,
                                x,
                                y,
                                screen_w,
                                screen_h,
                                scrn_ps,
                                device_clut,
                            ) else {
                                continue;
                            };
                            write_pixel_clipped(
                                bus,
                                screen_base,
                                screen_rb,
                                x,
                                y,
                                pixel,
                                screen_w,
                                screen_h,
                                scrn_ps,
                                dst_clip,
                            );
                        }
                    }
                }
            }
        }
        4 => {
            let Some((pic_y, y_start, y_end)) = map_src_pixel_span(
                src_y,
                src_top,
                src_bottom,
                pic_dst_top,
                pic_dst_bottom,
                frame_top,
                dst_top,
                scale_y,
            ) else {
                return;
            };
            for px in 0..width {
                let byte_idx = (px / 2) as usize;
                let shift = if px % 2 == 0 { 4 } else { 0 };
                if byte_idx < row_data.len() {
                    let ci = ((row_data[byte_idx] >> shift) & 0x0F) as usize;
                    if mode_base == 36 && ci == 0 {
                        continue;
                    }
                    let src_x = i32::from(pm.bounds_left) + px as i32;
                    let Some((pic_x, x_start, x_end)) = map_src_pixel_span(
                        src_x,
                        src_left,
                        src_right,
                        pic_dst_left,
                        pic_dst_right,
                        frame_left,
                        dst_left,
                        scale_x,
                    ) else {
                        continue;
                    };
                    if clip_region.is_some_and(|clip| !clip.contains(pic_y, pic_x)) {
                        continue;
                    }
                    for y in y_start..y_end {
                        for x in x_start..x_end {
                            if scrn_ps == 16 && mode_base == 0 {
                                write_rgb555_pixel_clipped(
                                    bus,
                                    screen_base,
                                    screen_rb,
                                    x,
                                    y,
                                    indexed_src_copy_rgb555(ci, src_clut, src_to_dst, device_clut),
                                    screen_w,
                                    screen_h,
                                    dst_clip,
                                );
                                continue;
                            }
                            if scrn_ps == 32 && mode_base == 0 {
                                let rgb = src_clut
                                    .get(ci)
                                    .copied()
                                    .unwrap_or(device_clut[usize::from(src_to_dst[ci.min(255)])]);
                                write_rgb32_pixel_clipped(
                                    bus,
                                    screen_base,
                                    screen_rb,
                                    x,
                                    y,
                                    rgb,
                                    screen_w,
                                    screen_h,
                                    dst_clip,
                                );
                                continue;
                            }
                            let Some(pixel) = pict_indexed_transfer_pixel(
                                bus,
                                ci,
                                indexed_transfer,
                                screen_base,
                                screen_rb,
                                x,
                                y,
                                screen_w,
                                screen_h,
                                scrn_ps,
                                device_clut,
                            ) else {
                                continue;
                            };
                            write_pixel_clipped(
                                bus,
                                screen_base,
                                screen_rb,
                                x,
                                y,
                                pixel,
                                screen_w,
                                screen_h,
                                scrn_ps,
                                dst_clip,
                            );
                        }
                    }
                }
            }
        }
        8 => {
            let Some((pic_y, y_start, y_end)) = map_src_pixel_span(
                src_y,
                src_top,
                src_bottom,
                pic_dst_top,
                pic_dst_bottom,
                frame_top,
                dst_top,
                scale_y,
            ) else {
                return;
            };
            for px in 0..width {
                let byte_idx = px as usize;
                if byte_idx < row_data.len() {
                    let src_pixel = row_data[byte_idx] as usize;
                    if mode_base == 36 && src_pixel == 0 {
                        continue;
                    }
                    let src_x = i32::from(pm.bounds_left) + px as i32;
                    let Some((pic_x, x_start, x_end)) = map_src_pixel_span(
                        src_x,
                        src_left,
                        src_right,
                        pic_dst_left,
                        pic_dst_right,
                        frame_left,
                        dst_left,
                        scale_x,
                    ) else {
                        continue;
                    };
                    if clip_region.is_some_and(|clip| !clip.contains(pic_y, pic_x)) {
                        continue;
                    }
                    for y in y_start..y_end {
                        for x in x_start..x_end {
                            if scrn_ps == 16 && mode_base == 0 {
                                write_rgb555_pixel_clipped(
                                    bus,
                                    screen_base,
                                    screen_rb,
                                    x,
                                    y,
                                    indexed_src_copy_rgb555(
                                        src_pixel,
                                        src_clut,
                                        src_to_dst,
                                        device_clut,
                                    ),
                                    screen_w,
                                    screen_h,
                                    dst_clip,
                                );
                                continue;
                            }
                            if scrn_ps == 32 && mode_base == 0 {
                                let rgb = src_clut.get(src_pixel).copied().unwrap_or(
                                    device_clut[usize::from(src_to_dst[src_pixel.min(255)])],
                                );
                                write_rgb32_pixel_clipped(
                                    bus,
                                    screen_base,
                                    screen_rb,
                                    x,
                                    y,
                                    rgb,
                                    screen_w,
                                    screen_h,
                                    dst_clip,
                                );
                                continue;
                            }
                            let Some(pixel) = pict_indexed_transfer_pixel(
                                bus,
                                src_pixel,
                                indexed_transfer,
                                screen_base,
                                screen_rb,
                                x,
                                y,
                                screen_w,
                                screen_h,
                                scrn_ps,
                                device_clut,
                            ) else {
                                continue;
                            };
                            if trace_pict_samples_enabled() {
                                for (label, sample_x, sample_y) in [
                                    ("center", 400i32, 300i32),
                                    ("title_right", 580, 350),
                                    ("title_low", 400, 430),
                                ] {
                                    if x == sample_x && y == sample_y {
                                        let src_rgb = device_clut[pixel as usize];
                                        eprintln!(
                                            "[PICT] sample {} dst=({}, {}) src_row={} src_px={} src_idx={} dst_idx={} dst_rgb=({:04X},{:04X},{:04X})",
                                            label,
                                            x,
                                            y,
                                            row,
                                            px,
                                            src_pixel,
                                            pixel,
                                            src_rgb[0],
                                            src_rgb[1],
                                            src_rgb[2],
                                        );
                                    }
                                }
                            }
                            write_pixel_clipped(
                                bus,
                                screen_base,
                                screen_rb,
                                x,
                                y,
                                pixel,
                                screen_w,
                                screen_h,
                                scrn_ps,
                                dst_clip,
                            );
                        }
                    }
                }
            }
        }
        16 => {
            for px in 0..width {
                let byte_idx = (px * 2) as usize;
                if byte_idx + 1 < row_data.len() {
                    let hi = row_data[byte_idx] as u16;
                    let lo = row_data[byte_idx + 1] as u16;
                    let pixel = (hi << 8) | lo;
                    // Mac 16-bit: xRRRRRGG GGGBBBBB
                    let r = (((pixel >> 10) & 0x1F) * 255 / 31) as u8;
                    let g = (((pixel >> 5) & 0x1F) * 255 / 31) as u8;
                    let b = ((pixel & 0x1F) * 255 / 31) as u8;
                    let idx = closest_clut_index(
                        r as u16 * 257,
                        g as u16 * 257,
                        b as u16 * 257,
                        device_clut,
                    );
                    let Some((pic_x, x_start, x_end)) = map_x(px) else {
                        continue;
                    };
                    if clip_region.is_some_and(|clip| !clip.contains(pic_y, pic_x)) {
                        continue;
                    }
                    for y in y_start..y_end {
                        for x in x_start..x_end {
                            write_pixel_clipped(
                                bus,
                                screen_base,
                                screen_rb,
                                x,
                                y,
                                idx,
                                screen_w,
                                screen_h,
                                scrn_ps,
                                dst_clip,
                            );
                        }
                    }
                }
            }
        }
        _ => {
            // Unsupported pixel size
        }
    }
}

fn intersect_spans_with_range(spans: &mut Vec<(i32, i32)>, left: i32, right: i32) {
    spans.retain_mut(|(span_left, span_right)| {
        *span_left = (*span_left).max(left);
        *span_right = (*span_right).min(right);
        *span_right > *span_left
    });
}

fn intersect_spans_with_region_row(spans: &mut Vec<(i32, i32)>, region: &DstClipRegion, y: i32) {
    if y < region.top || y >= region.bottom {
        spans.clear();
        return;
    }
    let Some(rows) = region.rows.as_ref() else {
        intersect_spans_with_range(spans, region.left, region.right);
        return;
    };
    let Some(edges) = rows.get((y - region.top) as usize) else {
        spans.clear();
        return;
    };

    let mut row_spans = Vec::new();
    for pair in edges.chunks(2) {
        if pair.len() != 2 {
            break;
        }
        let left = pair[0].max(region.left);
        let right = pair[1].min(region.right);
        if right > left {
            row_spans.push((left, right));
        }
    }
    if row_spans.is_empty() {
        spans.clear();
        return;
    }

    let mut clipped = Vec::new();
    for &(span_left, span_right) in spans.iter() {
        for &(row_left, row_right) in &row_spans {
            let left = span_left.max(row_left);
            let right = span_right.min(row_right);
            if right > left {
                clipped.push((left, right));
            }
        }
    }
    *spans = clipped;
}

pub(super) fn dst_clip_row_spans(
    dst_clip: Option<&DstClip>,
    y: i32,
    left: i32,
    right: i32,
) -> Vec<(i32, i32)> {
    if right <= left {
        return Vec::new();
    }
    let mut spans = vec![(left, right)];
    let Some(dst_clip) = dst_clip else {
        return spans;
    };

    let (clip_top, clip_left, clip_bottom, clip_right) = dst_clip.rect();
    if y < clip_top || y >= clip_bottom {
        return Vec::new();
    }
    intersect_spans_with_range(&mut spans, clip_left, clip_right);
    for region in &dst_clip.regions {
        intersect_spans_with_region_row(&mut spans, region, y);
        if spans.is_empty() {
            break;
        }
    }
    spans
}

enum RowClipSpan {
    Empty,
    Single(i32, i32),
    Complex,
}

fn dst_clip_simple_row_span(
    dst_clip: Option<&DstClip>,
    y: i32,
    mut left: i32,
    mut right: i32,
) -> RowClipSpan {
    if right <= left {
        return RowClipSpan::Empty;
    }
    let Some(dst_clip) = dst_clip else {
        return RowClipSpan::Single(left, right);
    };

    let (clip_top, clip_left, clip_bottom, clip_right) = dst_clip.rect();
    if y < clip_top || y >= clip_bottom {
        return RowClipSpan::Empty;
    }
    left = left.max(clip_left);
    right = right.min(clip_right);
    if right <= left {
        return RowClipSpan::Empty;
    }

    for region in &dst_clip.regions {
        if region.rows.is_some() {
            return RowClipSpan::Complex;
        }
        if y < region.top || y >= region.bottom {
            return RowClipSpan::Empty;
        }
        left = left.max(region.left);
        right = right.min(region.right);
        if right <= left {
            return RowClipSpan::Empty;
        }
    }
    RowClipSpan::Single(left, right)
}

#[allow(clippy::too_many_arguments)]
fn can_blit_8bpp_src_copy_rows_fast(
    mode_base: u16,
    pm: &PixMapInfo,
    src_top: i16,
    src_left: i16,
    src_bottom: i16,
    src_right: i16,
    pic_dst_top: i16,
    pic_dst_left: i16,
    pic_dst_bottom: i16,
    pic_dst_right: i16,
    scale_x: f64,
    scale_y: f64,
    scrn_ps: u16,
    clip_region: Option<&PictureRegion>,
) -> bool {
    // A PackBitsRgn / BitsRgn mask region does not disqualify the row path:
    // it is applied per row as span intersections, exactly like the port's
    // dst_clip regions. (Unused here beyond that; kept for the signature.)
    let _ = clip_region;
    if mode_base != 0
        || (scrn_ps != 8 && scrn_ps != 1)
        || pm.cmp_count != 1
        || scale_x != 1.0
        || scale_y != 1.0
    {
        return false;
    }

    let src_span_x = i32::from(src_right) - i32::from(src_left);
    let dst_span_x = i32::from(pic_dst_right) - i32::from(pic_dst_left);
    let src_span_y = i32::from(src_bottom) - i32::from(src_top);
    let dst_span_y = i32::from(pic_dst_bottom) - i32::from(pic_dst_top);
    src_span_x > 0
        && src_span_y > 0
        && src_span_x == dst_span_x
        && src_span_y == dst_span_y
        && pm.bounds_right > pm.bounds_left
        && pm.bounds_bottom > pm.bounds_top
}

#[allow(clippy::too_many_arguments)]
fn try_blit_row_8bpp_src_copy_fast(
    bus: &mut MacMemoryBus,
    row_data: &[u8],
    mode_base: u16,
    pm: &PixMapInfo,
    src_to_dst: &[u8; 256],
    src_to_dst_is_identity: bool,
    row: u32,
    src_top: i16,
    src_left: i16,
    src_bottom: i16,
    src_right: i16,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    pic_dst_top: i16,
    pic_dst_left: i16,
    pic_dst_bottom: i16,
    pic_dst_right: i16,
    scale_x: f64,
    scale_y: f64,
    screen_base: u32,
    screen_rb: u32,
    screen_w: i32,
    screen_h: i32,
    scrn_ps: u16,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
    scratch: &mut Vec<u8>,
) -> bool {
    if !can_blit_8bpp_src_copy_rows_fast(
        mode_base,
        pm,
        src_top,
        src_left,
        src_bottom,
        src_right,
        pic_dst_top,
        pic_dst_left,
        pic_dst_bottom,
        pic_dst_right,
        scale_x,
        scale_y,
        scrn_ps,
        clip_region,
    ) {
        return false;
    }

    let src_span_x = i32::from(src_right) - i32::from(src_left);
    let dst_span_x = i32::from(pic_dst_right) - i32::from(pic_dst_left);
    let src_span_y = i32::from(src_bottom) - i32::from(src_top);
    let dst_span_y = i32::from(pic_dst_bottom) - i32::from(pic_dst_top);
    if src_span_x <= 0 || src_span_y <= 0 || src_span_x != dst_span_x || src_span_y != dst_span_y {
        return false;
    }

    let source_left = i32::from(pm.bounds_left).max(i32::from(src_left));
    let source_right = i32::from(pm.bounds_right).min(i32::from(src_right));
    let mut run_len = source_right - source_left;
    if run_len <= 0 {
        return true;
    }

    let src_y = i32::from(pm.bounds_top) + row as i32;
    if src_y < i32::from(src_top) || src_y >= i32::from(src_bottom) {
        return true;
    }

    let pic_y = i32::from(pic_dst_top) + src_y - i32::from(src_top);
    let y = i32::from(dst_top) + pic_y - i32::from(frame_top);
    if y < 0 || y >= screen_h {
        return true;
    }

    let mut src_offset = source_left - i32::from(pm.bounds_left);
    let mut dst_x = i32::from(dst_left) + source_left - i32::from(src_left)
        + i32::from(pic_dst_left)
        - i32::from(frame_left);

    if dst_x < 0 {
        src_offset -= dst_x;
        run_len += dst_x;
        dst_x = 0;
    }
    if dst_x + run_len > screen_w {
        run_len = screen_w - dst_x;
    }
    if run_len <= 0 {
        return true;
    }

    if scrn_ps == 1
        && !crate::memory::bus::read_hooks_active()
        && !crate::memory::bus::mem_write_trace_active()
    {
        let write_span_1bpp = |bus: &mut MacMemoryBus, span_left: i32, span_right: i32| {
            let span_len = span_right - span_left;
            let src_start = (src_offset + span_left - dst_x) as usize;
            let src_end = src_start + span_len as usize;
            if src_end > row_data.len() {
                return false;
            }

            let mut x = span_left;
            while x < span_right {
                let byte_left = x & !7;
                let byte_right = byte_left + 8;
                let write_left = x.max(byte_left);
                let write_right = span_right.min(byte_right);
                let addr = screen_base + (y as u32) * screen_rb + (byte_left as u32 / 8);
                let mut byte = if write_left == byte_left && write_right == byte_right {
                    0
                } else {
                    bus.read_byte(addr)
                };

                for px in write_left..write_right {
                    let source_index = src_start + (px - span_left) as usize;
                    let bit = 7 - (px & 7);
                    let pixel = if src_to_dst_is_identity {
                        row_data[source_index]
                    } else {
                        src_to_dst[row_data[source_index] as usize]
                    };
                    if pixel != 0 {
                        byte |= 1 << bit;
                    } else {
                        byte &= !(1 << bit);
                    }
                }
                bus.write_byte(addr, byte);
                x = write_right;
            }
            true
        };

        if clip_region.is_none() {
            match dst_clip_simple_row_span(dst_clip, y, dst_x, dst_x + run_len) {
                RowClipSpan::Empty => return true,
                RowClipSpan::Single(span_left, span_right) => {
                    return write_span_1bpp(bus, span_left, span_right);
                }
                RowClipSpan::Complex => {}
            }
        }

        let mut spans = dst_clip_row_spans(dst_clip, y, dst_x, dst_x + run_len);
        if let Some(region) = clip_region {
            intersect_spans_with_picture_region_row(
                &mut spans,
                region,
                pic_y,
                i32::from(dst_left) - i32::from(frame_left),
            );
        }
        for (span_left, span_right) in spans {
            if !write_span_1bpp(bus, span_left, span_right) {
                return false;
            }
        }
        return true;
    }

    let mut write_span = |bus: &mut MacMemoryBus, span_left: i32, span_right: i32| {
        let span_len = span_right - span_left;
        let src_start = (src_offset + span_left - dst_x) as usize;
        let src_end = src_start + span_len as usize;
        if src_end > row_data.len() {
            return false;
        }

        let row_slice = &row_data[src_start..src_end];
        let dst_addr = screen_base + (y as u32) * screen_rb + span_left as u32;
        if src_to_dst_is_identity {
            bus.write_bytes(dst_addr, row_slice);
        } else {
            scratch.resize(row_slice.len(), 0);
            for (dst, &pixel) in scratch.iter_mut().zip(row_slice.iter()) {
                *dst = src_to_dst[pixel as usize];
            }
            bus.write_bytes(dst_addr, scratch);
        }
        true
    };

    if clip_region.is_none() {
        match dst_clip_simple_row_span(dst_clip, y, dst_x, dst_x + run_len) {
            RowClipSpan::Empty => return true,
            RowClipSpan::Single(span_left, span_right) => {
                return write_span(bus, span_left, span_right)
            }
            RowClipSpan::Complex => {}
        }
    }

    let mut spans = dst_clip_row_spans(dst_clip, y, dst_x, dst_x + run_len);
    if let Some(region) = clip_region {
        intersect_spans_with_picture_region_row(
            &mut spans,
            region,
            pic_y,
            i32::from(dst_left) - i32::from(frame_left),
        );
    }
    for (span_left, span_right) in spans {
        if !write_span(bus, span_left, span_right) {
            return false;
        }
    }
    true
}

/// Intersect destination-x `spans` on picture row `pic_y` with a PICT op's
/// own mask region (PackBitsRgn / BitsRgn), whose edges are in picture
/// coordinates: destination x = picture x + `dx`. Mirrors
/// `PictureRegion::contains`, which the per-pixel path consults: outside the
/// bounding box is out; an empty edge list is the whole box; otherwise the
/// row's edges toggle membership, a trailing unpaired edge running to the
/// box's right.
fn intersect_spans_with_picture_region_row(
    spans: &mut Vec<(i32, i32)>,
    region: &PictureRegion,
    pic_y: i32,
    dx: i32,
) {
    let (top, left, bottom, right) = (
        i32::from(region.top),
        i32::from(region.left),
        i32::from(region.bottom),
        i32::from(region.right),
    );
    if pic_y < top || pic_y >= bottom {
        spans.clear();
        return;
    }
    intersect_spans_with_range(spans, left + dx, right + dx);
    if region.rows.is_empty() || spans.is_empty() {
        return;
    }
    let Some(edges) = region.rows.get((pic_y - top) as usize) else {
        spans.clear();
        return;
    };
    let mut row_spans = Vec::with_capacity(edges.len() / 2 + 1);
    let mut index = 0;
    while index < edges.len() {
        let span_left = i32::from(edges[index]).max(left);
        let span_right = edges
            .get(index + 1)
            .map_or(right, |&edge| i32::from(edge).min(right));
        if span_right > span_left {
            row_spans.push((span_left + dx, span_right + dx));
        }
        index += 2;
    }
    let mut clipped = Vec::new();
    for &(span_left, span_right) in spans.iter() {
        for &(row_left, row_right) in &row_spans {
            let left = span_left.max(row_left);
            let right = span_right.min(row_right);
            if right > left {
                clipped.push((left, right));
            }
        }
    }
    *spans = clipped;
}

fn packbits_row_data_bounds(
    bus: &MacMemoryBus,
    pos: u32,
    byte_count_row_bytes: u16,
) -> Option<(u32, u32, u32)> {
    let (data_start, byte_count) = if byte_count_row_bytes > 250 {
        (pos.checked_add(2)?, u32::from(bus.read_word(pos)))
    } else {
        (pos.checked_add(1)?, u32::from(bus.read_byte(pos)))
    };
    let data_end = data_start.checked_add(byte_count)?;
    (data_end <= bus.ram_size()).then_some((data_start, data_end, data_end))
}

#[allow(clippy::too_many_arguments)]
fn try_blit_packbits_8bpp_src_copy_fast(
    bus: &mut MacMemoryBus,
    mut pos: u32,
    height: u32,
    pm: &PixMapInfo,
    mode_base: u16,
    src_to_dst: &[u8; 256],
    src_to_dst_is_identity: bool,
    src_top: i16,
    src_left: i16,
    src_bottom: i16,
    src_right: i16,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    pic_dst_top: i16,
    pic_dst_left: i16,
    pic_dst_bottom: i16,
    pic_dst_right: i16,
    scale_x: f64,
    scale_y: f64,
    screen_base: u32,
    screen_rb: u32,
    screen_w: i32,
    screen_h: i32,
    scrn_ps: u16,
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
) -> Option<u32> {
    if pm.pixel_size != 8
        || pm.row_bytes < 8
        || scrn_ps != 8
        || !can_blit_8bpp_src_copy_rows_fast(
            mode_base,
            pm,
            src_top,
            src_left,
            src_bottom,
            src_right,
            pic_dst_top,
            pic_dst_left,
            pic_dst_bottom,
            pic_dst_right,
            scale_x,
            scale_y,
            scrn_ps,
            clip_region,
        )
    {
        return None;
    }
    if clip_region.is_some()
        || dst_clip
            .map(|clip| clip.regions.iter().any(|region| region.rows.is_some()))
            .unwrap_or(false)
    {
        // Region-masked rows are multi-span; the per-row path handles them.
        return None;
    }

    let mut scan_pos = pos;
    for _ in 0..height {
        let (_, _, next_pos) = packbits_row_data_bounds(bus, scan_pos, pm.row_bytes)?;
        scan_pos = next_pos;
    }

    let source_left = i32::from(pm.bounds_left).max(i32::from(src_left));
    let source_right = i32::from(pm.bounds_right).min(i32::from(src_right));
    let source_run_len = source_right - source_left;
    if source_run_len <= 0 {
        return Some(scan_pos);
    }

    for row in 0..height {
        let (row_start, row_end, next_pos) = packbits_row_data_bounds(bus, pos, pm.row_bytes)?;
        pos = next_pos;

        let src_y = i32::from(pm.bounds_top) + row as i32;
        if src_y < i32::from(src_top) || src_y >= i32::from(src_bottom) {
            continue;
        }

        let pic_y = i32::from(pic_dst_top) + src_y - i32::from(src_top);
        let y = i32::from(dst_top) + pic_y - i32::from(frame_top);
        if y < 0 || y >= screen_h {
            continue;
        }

        let mut src_offset = source_left - i32::from(pm.bounds_left);
        let mut run_len = source_run_len;
        let mut dst_x = i32::from(dst_left) + source_left - i32::from(src_left)
            + i32::from(pic_dst_left)
            - i32::from(frame_left);

        if dst_x < 0 {
            src_offset -= dst_x;
            run_len += dst_x;
            dst_x = 0;
        }
        if dst_x + run_len > screen_w {
            run_len = screen_w - dst_x;
        }
        if run_len <= 0 {
            continue;
        }

        let (span_left, span_right) =
            match dst_clip_simple_row_span(dst_clip, y, dst_x, dst_x + run_len) {
                RowClipSpan::Empty => continue,
                RowClipSpan::Single(left, right) => (left, right),
                RowClipSpan::Complex => return None,
            };
        let span_len = span_right - span_left;
        if span_len <= 0 {
            continue;
        }
        let src_start = (src_offset + span_left - dst_x) as usize;
        let src_end = src_start + span_len as usize;
        if src_end > pm.row_bytes as usize {
            return None;
        }
        let dst_addr = screen_base + (y as u32) * screen_rb + span_left as u32;
        if !write_packbits_span_8bpp(
            bus,
            row_start,
            row_end,
            pm.row_bytes as usize,
            src_start,
            src_end,
            dst_addr,
            src_to_dst,
            src_to_dst_is_identity,
        ) {
            return None;
        }
    }

    Some(pos)
}

#[allow(clippy::too_many_arguments)]
fn write_packbits_span_8bpp(
    bus: &mut MacMemoryBus,
    mut pos: u32,
    end_pos: u32,
    decoded_row_bytes: usize,
    src_start: usize,
    src_end: usize,
    dst_addr: u32,
    src_to_dst: &[u8; 256],
    src_to_dst_is_identity: bool,
) -> bool {
    let mut out_pos = 0usize;
    while pos < end_pos && out_pos < decoded_row_bytes {
        let flag = bus.read_byte(pos) as i8;
        pos += 1;

        if flag >= 0 {
            let count = (flag as usize) + 1;
            let literal_start = pos;
            let available = (end_pos - pos) as usize;
            let actual_count = count.min(available);
            let run_start = out_pos;
            let run_end = out_pos.saturating_add(actual_count).min(decoded_row_bytes);
            if run_end > src_start && run_start < src_end {
                let copy_start = run_start.max(src_start);
                let copy_end = run_end.min(src_end);
                let copy_len = copy_end - copy_start;
                let input_addr = literal_start + (copy_start - run_start) as u32;
                let write_addr = dst_addr + (copy_start - src_start) as u32;
                let copied = if src_to_dst_is_identity {
                    bus.copy_ram_bytes(input_addr, write_addr, copy_len as u32)
                } else {
                    bus.copy_mapped_ram_bytes(input_addr, write_addr, copy_len as u32, src_to_dst)
                };
                if !copied {
                    return false;
                }
            }
            out_pos = out_pos.saturating_add(actual_count);
            pos += actual_count as u32;
        } else if flag != -128 {
            if pos >= end_pos {
                return false;
            }
            let count = (-(flag as i16)) as usize + 1;
            let pixel = if src_to_dst_is_identity {
                bus.read_byte(pos)
            } else {
                src_to_dst[bus.read_byte(pos) as usize]
            };
            pos += 1;
            let run_start = out_pos;
            let run_end = out_pos.saturating_add(count).min(decoded_row_bytes);
            if run_end > src_start && run_start < src_end {
                let copy_start = run_start.max(src_start);
                let copy_end = run_end.min(src_end);
                let copy_len = copy_end - copy_start;
                let write_addr = dst_addr + (copy_start - src_start) as u32;
                bus.fill_bytes(write_addr, copy_len as u32, pixel);
            }
            out_pos = out_pos.saturating_add(count);
        }
    }

    out_pos >= src_end
}

fn read_screen_pixel_index(
    bus: &MacMemoryBus,
    screen_base: u32,
    screen_rb: u32,
    x: i32,
    y: i32,
    screen_w: i32,
    screen_h: i32,
) -> Option<u8> {
    if x < 0 || y < 0 || x >= screen_w || y >= screen_h {
        return None;
    }
    Some(bus.read_byte(screen_base + (y as u32) * screen_rb + x as u32))
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum PictIndexedTransfer {
    Write(u8),
    Skip,
    InvertDestination(u8),
}

fn build_pict_indexed_transfer_table(
    mode_base: u16,
    src_clut: &[[u16; 3]],
    src_to_dst: &[u8; 256],
    device_clut: &[[u16; 3]; 256],
    fg_idx: u8,
    bg_idx: u8,
) -> [PictIndexedTransfer; 256] {
    if mode_base == 0 {
        return std::array::from_fn(|source_index| {
            PictIndexedTransfer::Write(src_to_dst[source_index])
        });
    }

    std::array::from_fn(|source_index| {
        let translated_pixel = src_to_dst[source_index];
        pict_indexed_source_mode_transfer(
            mode_base,
            source_index,
            translated_pixel,
            fg_idx,
            bg_idx,
            src_clut,
            device_clut,
        )
    })
}

fn pict_indexed_transfer_pixel(
    bus: &MacMemoryBus,
    source_index: usize,
    transfer_table: &[PictIndexedTransfer; 256],
    screen_base: u32,
    screen_rb: u32,
    x: i32,
    y: i32,
    screen_w: i32,
    screen_h: i32,
    scrn_ps: u16,
    device_clut: &[[u16; 3]; 256],
) -> Option<u8> {
    let transfer = transfer_table[source_index];
    match transfer {
        PictIndexedTransfer::Write(pixel) => Some(pixel),
        PictIndexedTransfer::Skip => None,
        PictIndexedTransfer::InvertDestination(fallback) => {
            if scrn_ps != 8 {
                return Some(fallback);
            }
            let dst_pixel =
                read_screen_pixel_index(bus, screen_base, screen_rb, x, y, screen_w, screen_h)?;
            Some(pict_inverted_clut_index(device_clut, dst_pixel))
        }
    }
}

fn pict_source_rgb(
    source_index: usize,
    translated_pixel: u8,
    src_clut: &[[u16; 3]],
    device_clut: &[[u16; 3]; 256],
) -> [u16; 3] {
    src_clut
        .get(source_index)
        .copied()
        .unwrap_or(device_clut[translated_pixel as usize])
}

fn pict_colorize_src_copy_rgb(src_rgb: [u16; 3], fg_rgb: [u16; 3], bg_rgb: [u16; 3]) -> [u16; 3] {
    let mut out = [0u16; 3];
    for component in 0..3 {
        let src = u32::from(src_rgb[component]);
        let fg = u32::from(fg_rgb[component]);
        let bg = u32::from(bg_rgb[component]);
        out[component] = ((((0xFFFF - src) * fg) + (src * bg) + 0x7FFF) / 0xFFFF) as u16;
    }
    out
}

fn pict_colorize_src_or_rgb(src_rgb: [u16; 3], fg_rgb: [u16; 3]) -> [u16; 3] {
    let mut out = [0u16; 3];
    for component in 0..3 {
        let src = u32::from(src_rgb[component]);
        let fg = u32::from(fg_rgb[component]);
        out[component] = (((0xFFFF - src) * fg + 0x7FFF) / 0xFFFF) as u16;
    }
    out
}

fn pict_colorize_not_src_or_rgb(src_rgb: [u16; 3], fg_rgb: [u16; 3]) -> [u16; 3] {
    let mut out = [0u16; 3];
    for component in 0..3 {
        let src = u32::from(src_rgb[component]);
        let fg = u32::from(fg_rgb[component]);
        out[component] = ((src * fg + 0x7FFF) / 0xFFFF) as u16;
    }
    out
}

fn pict_inverted_clut_index(clut: &[[u16; 3]; 256], pixel: u8) -> u8 {
    let rgb = clut[pixel as usize];
    closest_clut_index(0xFFFF - rgb[0], 0xFFFF - rgb[1], 0xFFFF - rgb[2], clut)
}

fn pict_indexed_source_mode_transfer(
    mode_base: u16,
    source_index: usize,
    translated_pixel: u8,
    fg_idx: u8,
    bg_idx: u8,
    src_clut: &[[u16; 3]],
    device_clut: &[[u16; 3]; 256],
) -> PictIndexedTransfer {
    // Plain srcCopy copies indexed PixMap colors through the source and
    // destination ColorTables. Boolean source modes apply foreground/background
    // colors on colored pixels; white/black source pixels preserve or modify
    // the destination according to Table 4-1.
    // Imaging With QuickDraw 1994, p. 4-33.
    let src_rgb = pict_source_rgb(source_index, translated_pixel, src_clut, device_clut);
    let is_black = src_rgb == [0, 0, 0];
    let is_white = src_rgb == [0xFFFF, 0xFFFF, 0xFFFF];
    let fg_rgb = device_clut[fg_idx as usize];
    let bg_rgb = device_clut[bg_idx as usize];
    let map_rgb = |rgb: [u16; 3]| closest_clut_index(rgb[0], rgb[1], rgb[2], device_clut);

    match mode_base {
        0 => PictIndexedTransfer::Write(translated_pixel),
        1 => {
            if is_white {
                PictIndexedTransfer::Skip
            } else if is_black {
                PictIndexedTransfer::Write(fg_idx)
            } else {
                PictIndexedTransfer::Write(map_rgb(pict_colorize_src_or_rgb(src_rgb, fg_rgb)))
            }
        }
        2 => {
            if is_black {
                PictIndexedTransfer::InvertDestination(translated_pixel)
            } else {
                PictIndexedTransfer::Skip
            }
        }
        3 => {
            if is_white {
                PictIndexedTransfer::Skip
            } else if is_black {
                PictIndexedTransfer::Write(bg_idx)
            } else {
                PictIndexedTransfer::Write(map_rgb(pict_colorize_src_or_rgb(src_rgb, bg_rgb)))
            }
        }
        4 => PictIndexedTransfer::Write(if is_black {
            bg_idx
        } else if is_white {
            fg_idx
        } else {
            map_rgb(pict_colorize_src_copy_rgb(src_rgb, bg_rgb, fg_rgb))
        }),
        5 => {
            if is_black {
                PictIndexedTransfer::Skip
            } else if is_white {
                PictIndexedTransfer::Write(fg_idx)
            } else {
                PictIndexedTransfer::Write(map_rgb(pict_colorize_not_src_or_rgb(src_rgb, fg_rgb)))
            }
        }
        6 => {
            if is_white {
                PictIndexedTransfer::InvertDestination(translated_pixel)
            } else {
                PictIndexedTransfer::Skip
            }
        }
        7 => {
            if is_black {
                PictIndexedTransfer::Skip
            } else if is_white {
                PictIndexedTransfer::Write(bg_idx)
            } else {
                PictIndexedTransfer::Write(map_rgb(pict_colorize_not_src_or_rgb(src_rgb, bg_rgb)))
            }
        }
        36 => {
            if source_index == 0 {
                PictIndexedTransfer::Skip
            } else {
                PictIndexedTransfer::Write(translated_pixel)
            }
        }
        _ => PictIndexedTransfer::Write(translated_pixel),
    }
}

/// Parse DirectBitsRect / DirectBitsRgn (opcode 0x009A/0x009B)
#[allow(clippy::too_many_arguments)]
fn parse_direct_bits_rect(
    bus: &mut MacMemoryBus,
    mut pos: u32,
    has_rgn: bool,
    dst_top: i16,
    dst_left: i16,
    frame_top: i16,
    frame_left: i16,
    scale_x: f64,
    scale_y: f64,
    screen_mode: (u32, u32, u16, u16, u16),
    device_clut: &[[u16; 3]; 256],
    fg_rgb: [u16; 3],
    bg_rgb: [u16; 3],
    op_color: [u16; 3],
    clip_region: Option<&PictureRegion>,
    dst_clip: Option<&DstClip>,
) -> u32 {
    // DirectBitsRect has PixMap WITH baseAddr prefix (usually 0x000000FF)
    let (new_pos, pm) = read_pixmap_with_base(bus, pos);
    pos = new_pos;
    // No ColorTable for direct pixels

    if trace_pict_enabled() {
        eprintln!(
            "[PICT] DirectBits{} pixelSize={} cmpCount={} packType={} rowBytes={} bounds=({}, {}, {}, {})",
            if has_rgn { "Rgn" } else { "Rect" },
            pm.pixel_size,
            pm.cmp_count,
            pm.pack_type,
            pm.row_bytes,
            pm.bounds_top,
            pm.bounds_left,
            pm.bounds_bottom,
            pm.bounds_right
        );
    }

    // srcRect
    let src_top = bus.read_word(pos) as i16;
    pos += 2;
    let src_left = bus.read_word(pos) as i16;
    pos += 2;
    let src_bottom = bus.read_word(pos) as i16;
    pos += 2;
    let src_right = bus.read_word(pos) as i16;
    pos += 2;
    // dstRect
    let pic_dst_top = bus.read_word(pos) as i16;
    pos += 2;
    let pic_dst_left = bus.read_word(pos) as i16;
    pos += 2;
    let pic_dst_bottom = bus.read_word(pos) as i16;
    pos += 2;
    let pic_dst_right = bus.read_word(pos) as i16;
    pos += 2;
    // mode
    let mode = bus.read_word(pos);
    pos += 2;
    // Strip ditherCopy (bit 6, $40) and the pattern-mode bit (bit 3, $08).
    let mode_base = mode & 0x0037;

    if trace_pict_enabled() {
        eprintln!(
            "[PICT] DirectBits{} mode={} src=({},{}..{},{} ) dst=({},{}..{},{} )",
            if has_rgn { "Rgn" } else { "Rect" },
            mode,
            src_top,
            src_left,
            src_bottom,
            src_right,
            pic_dst_top,
            pic_dst_left,
            pic_dst_bottom,
            pic_dst_right,
        );
    }

    if has_rgn {
        let rgn_size = bus.read_word(pos) as u32;
        pos += rgn_size;
    }

    let height = (pm.bounds_bottom - pm.bounds_top).max(0) as u32;
    let width = (pm.bounds_right - pm.bounds_left).max(0) as u32;
    let (screen_base, screen_rb, screen_w, screen_h, scrn_ps) = (
        screen_mode.0,
        screen_mode.1,
        screen_mode.2 as i32,
        screen_mode.3 as i32,
        screen_mode.4,
    );
    let dst_clut = indexed_destination_clut(device_clut, scrn_ps);
    let direct_matcher = (scrn_ps <= 8 && !clut_match_itable_enabled())
        .then(|| DirectColorMatcher::new(&dst_clut));

    for row in 0..height {
        // Per PixMap.packType (Imaging With QuickDraw 1994, 4-29):
        //   0 = default (no compression for >8bpp; PackBits for ≤8bpp)
        //   1 = unpacked
        //   2 = drop pad byte (32bpp only — 4-byte → 3-byte conversion)
        //   3 = byte-PackBits on 16-bit pixels (16bpp)
        //   4 = byte-PackBits on cmpCount component planes per row
        //       (16bpp uses RGB planes; 32bpp uses ARGB or RGB planes)
        let unpacked_len = match (pm.pixel_size, pm.pack_type) {
            (32, 4) => (pm.bounds_right - pm.bounds_left) as u16 * pm.cmp_count,
            _ => pm.row_bytes,
        };
        let (new_pos, row_data) = if pm.row_bytes < 8 || pm.pack_type == 0 || pm.pack_type == 1 {
            // Uncompressed: raw bytes equal to rowBytes.
            let data: Vec<u8> = (0..pm.row_bytes as u32)
                .map(|i| bus.read_byte(pos + i))
                .collect();
            (pos + pm.row_bytes as u32, data)
        } else if pm.pack_type == 3 && pm.pixel_size == 16 {
            unpack_bits_chunk16(bus, pos, unpacked_len)
        } else {
            unpack_bits_with_byte_count_row_bytes(bus, pos, unpacked_len, pm.row_bytes)
        };
        pos = new_pos;

        let src_y = i32::from(pm.bounds_top) + row as i32;
        // CopyBits scales each source pixel to cover its whole share of the
        // destination rectangle, so an enlarged direct-colour picture must
        // fill every destination pixel rather than only each pixel origin.
        // Imaging With QuickDraw (1994), pp. 3-113, 3-116.
        let Some((pic_y, y_start, y_end)) = map_src_pixel_span(
            src_y,
            src_top,
            src_bottom,
            pic_dst_top,
            pic_dst_bottom,
            frame_top,
            dst_top,
            scale_y,
        ) else {
            continue;
        };

        // Source pixel as 8-bit RGB components plus the raw 16-bit pixel
        // for 16-bit sources, or None past the row data.
        let source_rgb = |px: u32| -> Option<([u8; 3], Option<u16>)> {
            match pm.pixel_size {
                16 => {
                    let byte_idx = (px * 2) as usize;
                    (byte_idx + 1 < row_data.len()).then(|| {
                        let pixel = (u16::from(row_data[byte_idx]) << 8)
                            | u16::from(row_data[byte_idx + 1]);
                        let rgb =
                            [10, 5, 0].map(|shift| (((pixel >> shift) & 0x1F) * 255 / 31) as u8);
                        (rgb, Some(pixel))
                    })
                }
                32 => {
                    // 32-bit direct: data is arranged as component planes
                    // cmpCount=3: R plane, G plane, B plane (each width bytes)
                    // cmpCount=4: A, R, G, B (each width bytes)
                    let skip = if pm.cmp_count == 4 { width as usize } else { 0 };
                    let ri = skip + px as usize;
                    let gi = ri + width as usize;
                    let bi = gi + width as usize;
                    (bi < row_data.len())
                        .then(|| ([row_data[ri], row_data[gi], row_data[bi]], None))
                }
                _ => None,
            }
        };

        for px in 0..width {
            let Some(([r, g, b], pixel555)) = source_rgb(px) else {
                continue;
            };
            let src_x = i32::from(pm.bounds_left) + px as i32;
            let Some((pic_x, x_start, x_end)) = map_src_pixel_span(
                src_x,
                src_left,
                src_right,
                pic_dst_left,
                pic_dst_right,
                frame_left,
                dst_left,
                scale_x,
            ) else {
                continue;
            };
            if clip_region.is_some_and(|clip| !clip.contains(pic_y, pic_x)) {
                continue;
            }
            let src_rgb = pixel555.map_or_else(
                || [u16::from(r) * 257, u16::from(g) * 257, u16::from(b) * 257],
                |pixel| {
                    let expand5 = |component: u16| {
                        (component << 11) | (component << 6) | (component << 1) | (component >> 4)
                    };
                    [
                        expand5((pixel >> 10) & 0x1F),
                        expand5((pixel >> 5) & 0x1F),
                        expand5(pixel & 0x1F),
                    ]
                },
            );
            if mode_base == 36
                && super::TrapDispatcher::direct_pixel_matches_transparent_bg(
                    src_rgb,
                    bg_rgb,
                    u32::from(pm.pixel_size),
                )
            {
                continue;
            }
            let needs_destination = matches!(mode_base, 1..=7 | 32..=35 | 37..=39);
            if needs_destination {
                for y in y_start..y_end {
                    for x in x_start..x_end {
                        if x < 0
                            || y < 0
                            || x >= screen_w
                            || y >= screen_h
                            || !dst_clip_contains(dst_clip, x, y)
                        {
                            continue;
                        }
                        let row_addr = screen_base + (y as u32) * screen_rb;
                        let (ux, bits) = (x as u32, u32::from(scrn_ps));
                        let old = match scrn_ps {
                            1 | 2 | 4 => {
                                let per_byte = 8 / bits;
                                let shift = 8 - bits - (ux % per_byte) * bits;
                                u32::from(bus.read_byte(row_addr + ux / per_byte) >> shift)
                                    & ((1 << bits) - 1)
                            }
                            16 => u32::from(bus.read_word(row_addr + ux * 2)) & 0x7FFF,
                            32 => bus.read_long(row_addr + ux * 4) & 0x00FF_FFFF,
                            _ => u32::from(bus.read_byte(row_addr + ux)),
                        };
                        let dst_rgb = pen_destination_rgb(old, scrn_ps, &dst_clut);
                        let result_rgb = match mode_base {
                            1..=7 => {
                                let Some(rgb) =
                                    super::TrapDispatcher::copy_bits_direct_source_mode_rgb(
                                        src_rgb, dst_rgb, mode_base, fg_rgb, bg_rgb,
                                    )
                                else {
                                    continue;
                                };
                                rgb
                            }
                            32 => std::array::from_fn(|i| {
                                ((u64::from(src_rgb[i]) * u64::from(op_color[i])
                                    + u64::from(dst_rgb[i]) * (65536 - u64::from(op_color[i])))
                                    >> 16) as u16
                            }),
                            _ => std::array::from_fn(|i| {
                                crate::loader::ppc::quickdraw::ppc_arithmetic_transfer_channel(
                                    mode_base,
                                    src_rgb[i],
                                    dst_rgb[i],
                                    op_color[i],
                                )
                            }),
                        };
                        match scrn_ps {
                            16 => {
                                let pixel = ((result_rgb[0] >> 11) << 10)
                                    | ((result_rgb[1] >> 11) << 5)
                                    | (result_rgb[2] >> 11);
                                write_rgb555_pixel_clipped(
                                    bus,
                                    screen_base,
                                    screen_rb,
                                    x,
                                    y,
                                    pixel,
                                    screen_w,
                                    screen_h,
                                    dst_clip,
                                );
                            }
                            32 => {
                                write_rgb32_pixel_clipped(
                                    bus,
                                    screen_base,
                                    screen_rb,
                                    x,
                                    y,
                                    result_rgb,
                                    screen_w,
                                    screen_h,
                                    dst_clip,
                                );
                            }
                            _ => {
                                let idx = direct_matcher.as_ref().map_or_else(
                                    || {
                                        closest_clut_index(
                                            result_rgb[0],
                                            result_rgb[1],
                                            result_rgb[2],
                                            &dst_clut,
                                        )
                                    },
                                    |matcher| {
                                        matcher.match_rgb(
                                            (result_rgb[0] >> 8) as u8,
                                            (result_rgb[1] >> 8) as u8,
                                            (result_rgb[2] >> 8) as u8,
                                        )
                                    },
                                );
                                write_pixel_clipped(
                                    bus,
                                    screen_base,
                                    screen_rb,
                                    x,
                                    y,
                                    idx,
                                    screen_w,
                                    screen_h,
                                    scrn_ps,
                                    dst_clip,
                                );
                            }
                        }
                    }
                }
                continue;
            }
            // Indexed destinations match the colour once per source pixel.
            let index = (!matches!(scrn_ps, 16 | 32)).then(|| {
                direct_matcher.as_ref().map_or_else(
                    || {
                        closest_clut_index(
                            r as u16 * 257,
                            g as u16 * 257,
                            b as u16 * 257,
                            &dst_clut,
                        )
                    },
                    |matcher| matcher.match_rgb(r, g, b),
                )
            });
            for y in y_start..y_end {
                for x in x_start..x_end {
                    match (scrn_ps, index) {
                        (16, _) => {
                            let pixel = pixel555.unwrap_or_else(|| {
                                let [red, green, blue] = [r, g, b].map(|c| u16::from(c) * 31 / 255);
                                (red << 10) | (green << 5) | blue
                            });
                            write_rgb555_pixel_clipped(
                                bus,
                                screen_base,
                                screen_rb,
                                x,
                                y,
                                pixel,
                                screen_w,
                                screen_h,
                                dst_clip,
                            );
                        }
                        (32, _) => {
                            let rgb = pixel555.map_or_else(
                                || [r, g, b].map(|c| u16::from(c) * 257),
                                |pixel| {
                                    [10, 5, 0].map(|shift| {
                                        (u32::from((pixel >> shift) & 31) * 65535 / 31) as u16
                                    })
                                },
                            );
                            write_rgb32_pixel_clipped(
                                bus,
                                screen_base,
                                screen_rb,
                                x,
                                y,
                                rgb,
                                screen_w,
                                screen_h,
                                dst_clip,
                            );
                        }
                        (_, Some(index)) => write_pixel_clipped(
                            bus,
                            screen_base,
                            screen_rb,
                            x,
                            y,
                            index,
                            screen_w,
                            screen_h,
                            scrn_ps,
                            dst_clip,
                        ),
                        (_, None) => {}
                    }
                }
            }
        }
    }

    pos
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "pict/still_images.rs"]
mod still_image_tests;
