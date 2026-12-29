//! Indexed and direct-color outline presentation. Guest memory and text metrics stay unchanged.
//! Ordinary framebuffer writes replace enlarged pixels in drawing order; supported
//! outline glyphs retain indexed coverage through snapshots and pixel transfers.
//! Frontends consume the presentation at its physical dimensions.
mod compact;
mod controls;
mod ink;
mod offscreen;
mod resample;
mod samples;
pub use compact::{CompactPresentation, CompactPresentationCache};
use offscreen::OffscreenDetail;
use samples::{DetailSamples, TILE_SAMPLES};

use super::page_index::PageIndex;
use super::{MacMemoryBus, MemoryBus};
use crate::quickdraw::fonts::{outline, Glyph};
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::Arc;

const _: () = assert!(
    TILE_SAMPLES <= u16::BITS as usize,
    "ink_mask holds one bit per sample"
);

/// `(offset % row_bytes, offset / row_bytes)` without a divide.
/// `reciprocal` is `floor(2^32 / row_bytes)`, so for any 32-bit `offset` the
/// estimate `offset * reciprocal >> 32` is the true quotient or one less.
#[inline]
fn divide_row(offset: u32, row_bytes: u32, reciprocal: u64) -> (u32, u32) {
    let mut y = ((u64::from(offset) * reciprocal) >> 32) as u32;
    let mut x = offset - y * row_bytes;
    if x >= row_bytes {
        x -= row_bytes;
        y += 1;
    }
    (x, y)
}

/// Shared by both CPU adapters; access is scoped to a single drawing operation.
#[derive(Clone, Default)]
pub(crate) struct PresentationSlot(std::rc::Rc<std::cell::RefCell<Option<Presentation>>>);

/// Page size of the bus's JIT store filter; equal to `PageIndex`'s.
pub(crate) const STORE_FILTER_PAGE_SHIFT: u32 = super::page_index::PAGE_SHIFT;

/// Pages `Presentation::store_filter_new_pages` holds before it gives way to
/// a whole-filter reset (see `include_offscreen_address`).
const STORE_FILTER_NEW_PAGES_LIMIT: usize = 1024;

fn next_store_filter_identity() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
/// Width in pixels of a screen change-tracking tile.
const SCREEN_TILE: u32 = 16;
/// Shortest plain run `paste_plain_screen_run` compares and stores in bulk.
const PLAIN_RUN_MIN: usize = 8;

fn screen_tiles_per_row(width: u32) -> usize {
    width.div_ceil(SCREEN_TILE) as usize
}

/// Offset of the first cell a plain store must touch: one whose value differs
/// or that holds text. Scans a chunk at a time with a branch-free test.
fn first_plain_store(held: &[u8], text: &[bool], values: &[u8]) -> Option<usize> {
    const CHUNK: usize = 16;
    let needs = |((&held, &text), &value): ((&u8, &bool), &u8)| text | (held != value);
    let chunks = held
        .chunks(CHUNK)
        .zip(text.chunks(CHUNK))
        .zip(values.chunks(CHUNK));
    for (index, ((held, text), values)) in chunks.enumerate() {
        let cells = || held.iter().zip(text).zip(values);
        if cells().fold(false, |any, cell| any | needs(cell)) {
            return cells().position(needs).map(|offset| index * CHUNK + offset);
        }
    }
    None
}

/// Offset of the first cell whose value differs on a row known to hold no text.
fn first_plain_diff(held: &[u8], values: &[u8]) -> Option<usize> {
    const CHUNK: usize = 64;
    for (index, (h, v)) in held.chunks(CHUNK).zip(values.chunks(CHUNK)).enumerate() {
        if h != v {
            let offset = h.iter().zip(v).position(|(a, b)| a != b).unwrap();
            return Some(index * CHUNK + offset);
        }
    }
    None
}

/// Offset of the last cell whose value differs; `values[0]` is known to differ.
fn last_plain_diff(held: &[u8], values: &[u8]) -> usize {
    const CHUNK: usize = 64;
    let mut offset = values.len();
    for (h, v) in held.rchunks(CHUNK).zip(values.rchunks(CHUNK)) {
        offset -= v.len();
        if h != v {
            let rev_pos = h.iter().zip(v).rev().position(|(a, b)| a != b).unwrap_or(0);
            return offset + v.len() - 1 - rev_pos;
        }
    }
    0
}

fn next_presentation_identity() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// A point in a presentation's screen history; see
/// [`MacMemoryBus::screen_rect_unchanged_since`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ScreenMark {
    identity: u64,
    epoch: u64,
}

/// A resolved outline image borrowed from the presentation for one present.
///
/// [`MacMemoryBus::presented_argb_scaled`] copies the resolved image into the
/// caller's buffer so host overlays can be patched into it. Frames where no
/// overlay wrote a pixel skip that copy and present this image in place.
pub struct PresentedOutline<'a> {
    slot: std::cell::Ref<'a, Presentation>,
    scale: u32,
    size: (u32, u32),
}

impl PresentedOutline<'_> {
    /// Image size in pixels.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// The resolved ARGB image, valid until the presentation is mutated again.
    pub fn pixels(&self) -> std::cell::Ref<'_, [u32]> {
        self.slot.resolved_argb(self.scale)
    }
}

impl std::fmt::Debug for PresentedOutline<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PresentedOutline")
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for PresentationSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("PresentationSlot")
            .field(&self.is_some())
            .finish()
    }
}
impl PresentationSlot {
    /// The presentation half of a span copy (see
    /// `MacMemoryBus::copy_detail_spans`): copy `spans` (source,
    /// destination, length), whose source bytes are `pixels` laid end to
    /// end, through `palette`, exactly as a per-pixel copy would. `store`
    /// writes a destination span's bytes to guest memory; the caller has
    /// proved every destination writable and that no diagnostic observes
    /// individual stores. Declines, changing nothing, unless every span
    /// qualifies for `can_copy_detail_row`.
    pub(crate) fn copy_detail_spans(
        &self,
        spans: &[(u32, u32, usize)],
        pixels: &[u8],
        palette: Option<&[u8; 256]>,
        mut store: impl FnMut(u32, &[u8]),
    ) -> bool {
        let total: usize = spans.iter().map(|&(_, _, len)| len).sum();
        if spans.is_empty() || total != pixels.len() || spans.iter().any(|&(_, _, len)| len == 0) {
            return false;
        }
        let Some(mut p) = self.as_mut() else {
            return false;
        };
        if !spans
            .iter()
            .all(|&(source, destination, len)| p.can_copy_detail_row(source, destination, len))
        {
            return false;
        }
        let mut copied = std::mem::take(&mut p.copied);
        p.capture_copied_detail(
            spans.iter().map(|&(source, _, len)| (source, len)),
            palette,
            &mut copied,
        );
        p.paste_copied_spans(
            spans
                .iter()
                .map(|&(_, destination, len)| (destination, len)),
            pixels,
            palette,
            &mut copied,
            &mut store,
        );
        p.copied = copied;
        true
    }

    /// `copy_detail_spans` from a saved snapshot instead of live memory:
    /// copy the snapshot's `spans` (destination, offset in `saved`, length)
    /// exactly as `copy_saved_pixel` through `palette` would per pixel, in
    /// order.
    pub(crate) fn copy_saved_spans(
        &self,
        spans: &[(u32, usize, usize)],
        saved: &SavedPixels,
        palette: Option<&[u8; 256]>,
        mut store: impl FnMut(u32, &[u8]),
    ) -> bool {
        if spans.is_empty()
            || spans
                .iter()
                .any(|&(_, offset, len)| len == 0 || offset + len > saved.len())
        {
            return false;
        }
        let Some(mut p) = self.as_mut() else {
            return false;
        };
        if !spans
            .iter()
            .all(|&(destination, _, len)| p.can_paste_copied_row(destination, len))
        {
            return false;
        }
        let mut copied = std::mem::take(&mut p.copied);
        copied.capture_saved(
            spans.iter().map(|&(_, offset, len)| (offset, len)),
            saved,
            palette,
        );
        let mut first = 0;
        let fits = spans.iter().all(|&(destination, _, len)| {
            let from = copied
                .cells
                .partition_point(|cell| (cell.offset as usize) < first);
            let to = copied
                .cells
                .partition_point(|cell| (cell.offset as usize) < first + len);
            first += len;
            p.copied_cells_fit(destination, len, &copied.cells[from..to])
        });
        if fits {
            let mut values = Vec::with_capacity(first);
            for &(_, offset, len) in spans {
                values.extend_from_slice(&saved[offset..offset + len]);
            }
            p.paste_copied_spans(
                spans
                    .iter()
                    .map(|&(destination, _, len)| (destination, len)),
                &values,
                palette,
                &mut copied,
                &mut store,
            );
        }
        copied.cells.clear();
        copied.inks.clear();
        p.copied = copied;
        fits
    }

    pub fn as_ref(&self) -> Option<std::cell::Ref<'_, Presentation>> {
        std::cell::Ref::filter_map(self.0.borrow(), |p| p.as_ref()).ok()
    }
    /// Mark whether stores now come from guest code, returning the previous
    /// setting.
    pub(crate) fn set_guest_stores(&self, guest: bool) -> bool {
        self.as_mut()
            .map(|mut p| {
                if !guest {
                    // A Toolbox call or the end of a slice ends the guest's
                    // stores, as an A-line trap ends 68K code's.
                    p.finish_cpu_recolor();
                }
                std::mem::replace(&mut p.guest_stores, guest)
            })
            .unwrap_or(false)
    }
    pub fn as_mut(&self) -> Option<std::cell::RefMut<'_, Presentation>> {
        std::cell::RefMut::filter_map(self.0.borrow_mut(), |p| p.as_mut()).ok()
    }
    pub fn is_some(&self) -> bool {
        self.0.borrow().is_some()
    }
    pub fn is_none(&self) -> bool {
        !self.is_some()
    }
    pub fn set(&self, value: Option<Presentation>) {
        *self.0.borrow_mut() = value;
        super::note_store_filter_event();
        super::note_observed_page_event();
    }
    /// Whether a store anywhere in the page at `page_start` may change what
    /// this slot presents. See `Presentation::page_may_be_observed`.
    pub(crate) fn page_may_be_observed(&self, page_start: u32) -> bool {
        self.as_ref().is_some_and(|p| p.page_may_be_observed(page_start))
    }
    /// Drop whatever detail `bytes`, now stored at `address`, replaced.
    /// A copy that brings plain pixels replaces the destination's detail
    /// even where a byte is the same as before.
    pub(crate) fn discard_detail(&self, address: u32, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        if let Some(mut p) = self.as_mut() {
            let end = u64::from(address) + bytes.len() as u64;
            if let Some((x, y)) = p.position(address) {
                // Only cells that hold text have detail to lose.
                if p.text_row_counts[y as usize] == 0 {
                    return;
                }
                let start = (y * p.width + x) as usize;
                for (i, &value) in bytes.iter().enumerate() {
                    if p.text_cells.get(start + i).copied().unwrap_or(false) {
                        p.write(address + i as u32, value);
                    }
                }
            } else if p.may_have_offscreen_detail(address, end)
                && p.offscreen.remove_range(address, end)
            {
                p.changed(false);
            }
        }
    }
    /// Whether `[address, end)` may hold retained offscreen text detail.
    pub(crate) fn may_hold_offscreen_detail(&self, address: u32, end: u64) -> bool {
        self.as_ref()
            .is_some_and(|p| p.may_have_offscreen_detail(address, end))
    }
    /// The offsets in `[address, address + len)` that hold offscreen
    /// detail cells, in order.
    pub(crate) fn offscreen_detail_offsets(&self, address: u32, len: usize) -> Vec<usize> {
        let mut offsets = Vec::new();
        if let Some(p) = self.as_ref() {
            if p.may_have_offscreen_detail(address, u64::from(address) + len as u64) {
                p.offscreen.visit_cells(address, len, |offset, _| offsets.push(offset));
            }
        }
        offsets
    }
    pub fn observes(&self, address: u32, len: usize) -> bool {
        self.as_ref()
            .is_some_and(|p| p.observes_range(address, len))
    }
    pub(crate) fn capture_detail<T>(
        &self,
        pixels: &mut SavedPixels<T>,
        offset: usize,
        address: u32,
        len: usize,
    ) {
        pixels.identity = next_snapshot_identity();
        if let Some(p) = self.as_ref() {
            p.capture_detail_range(pixels, offset, address, len);
        }
    }
    pub(crate) fn restore_detail<T>(
        &self,
        pixels: &SavedPixels<T>,
        offset: usize,
        address: u32,
        len: usize,
    ) {
        self.restore_copy_detail(pixels, offset, address, len, None);
    }
    pub(crate) fn restore_copy_detail<T>(
        &self,
        pixels: &SavedPixels<T>,
        offset: usize,
        address: u32,
        len: usize,
        palette: Option<&[u8; 256]>,
    ) {
        if let Some(mut p) = self.as_mut() {
            for byte in 0..len {
                if let Some(detail) = pixels.detail.get(&(offset + byte)) {
                    if let Some(palette) = palette {
                        let mut detail = detail.clone();
                        let mapped = Arc::make_mut(&mut detail);
                        mapped.value = palette[mapped.value as usize];
                        for index in &mut mapped.indices {
                            *index = palette[*index as usize];
                        }
                        for ink in mapped.ink.values_mut() {
                            ink.foreground = palette[ink.foreground as usize];
                            ink.background.map(&mut |index| palette[index as usize]);
                        }
                        p.put_detail(address + byte as u32, &detail);
                    } else {
                        p.put_detail(address + byte as u32, detail);
                    }
                }
            }
        }
    }
    /// Fast path for fixed-width scalar stores (`u8`/`u16`/`u32`/`u64`) from
    /// `GuestAddressSpace`: handles the common plain-screen single-row case in
    /// one `RefCell` borrow with register-width compare/store (avoiding
    /// `memcmp`/`memmove` calls and redundant range checks), and falls back to
    /// [`Self::write_bytes_inner`] for offscreen, text-row, cross-row, or
    /// special drawing modes.
    #[inline]
    pub(crate) fn write_fixed_bytes<const N: usize>(&self, address: u32, bytes: [u8; N]) {
        let Some(mut p) = self.as_mut() else {
            return;
        };
        if N > 0
            && p.superseded_write.is_none()
            && p.glyph.is_none()
            && !p.erasing_text
            && !p.cpu_drawing
            && p.dimming_text.is_none()
            && p.cpu_recolor.is_none()
        {
            if let Some(offset) = address.checked_sub(p.base) {
                let end = u64::from(address) + N as u64;
                let screen_bytes = u64::from(p.row_bytes) * u64::from(p.height);
                if end <= u64::from(u32::MAX) + 1 && u64::from(offset) + N as u64 <= screen_bytes {
                    let (x, y) = divide_row(offset, p.row_bytes, p.row_reciprocal);
                    if x < p.width
                        && N <= (p.width - x) as usize
                        && p.text_row_counts[y as usize] == 0
                    {
                        let start = (y * p.width + x) as usize;
                        let held: &mut [u8; N] = (&mut p.guest_values[start..start + N])
                            .try_into()
                            .unwrap();
                        if *held == bytes {
                            return;
                        }
                        let last_x = x + (N as u32 - 1);
                        if x / SCREEN_TILE == last_x / SCREEN_TILE {
                            *held = bytes;
                            p.touch_screen(x, y);
                            p.changed(true);
                            return;
                        }
                        p.paste_plain_screen_run(x, y, &bytes);
                        return;
                    }
                }
            }
        }
        Self::write_bytes_inner(&mut p, address, &bytes);
    }

    pub fn write_bytes(&self, address: u32, bytes: &[u8]) {
        if let Some(mut p) = self.as_mut() {
            Self::write_bytes_inner(&mut p, address, bytes);
        }
    }

    fn write_bytes_inner(p: &mut Presentation, address: u32, bytes: &[u8]) {
        let end = u64::from(address) + bytes.len() as u64;
        let screen_end = u64::from(p.base) + u64::from(p.row_bytes) * u64::from(p.height);
        let wholly_offscreen = end <= u64::from(p.base) || u64::from(address) >= screen_end;
        if p.glyph.is_none() && !p.erasing_text && wholly_offscreen {
            // Ordinary offscreen writes only invalidate existing detail.
            // A native rectangle fill must not visit every background byte.
            // Most such writes are ordinary heap traffic, far from any
            // retained cell.
            if !p.may_have_offscreen_detail(address, end) {
                return;
            }
            let mut consumed_kept = false;
            if p.guest_stores {
                // Guest code recoloring offscreen text in place (a
                // pressed button drawn through the screen's base address)
                // rewrites each cell through one colour map. The cells'
                // values are the old bytes, so they are its evidence, as
                // the screen's guest values are for 68K code. Cells that
                // run damage removed before the guest reached them count
                // too (`keep_run_removals`).
                let mut cells = p.offscreen.range(address, end);
                let kept = p.offscreen.take_kept(address, end);
                consumed_kept = !kept.is_empty();
                if consumed_kept {
                    cells.extend(kept);
                    cells.sort_unstable_by_key(|&(cell_address, _)| cell_address);
                }
                for (cell_address, cell) in cells {
                    let value = bytes[(cell_address - address) as usize];
                    p.observe_recolor_store(cell_address, cell.value, value, Some(cell));
                }
                let recoloring = p.cpu_recolor.as_ref().is_some_and(|recolor| recolor.valid);
                p.keep_run_removals(recoloring);
            }
            let removed = if p.guest_stores {
                p.offscreen.remove_changed(address, bytes)
            } else {
                p.offscreen.remove_range(address, end)
            };
            if removed {
                p.changed(false);
            }
            if removed || consumed_kept {
                p.forget_emptied_offscreen_pages(address, end);
            }
        } else if p.glyph.is_some()
            && p.superseded_write.is_none()
            && wholly_offscreen
            && end <= u64::from(u32::MAX) + 1
        {
            if !bytes.is_empty() {
                if p.may_have_offscreen_detail(address, end) {
                    p.offscreen.set_glyph_values(address, bytes);
                }
                p.changed(false);
            }
        } else if p.write_plain_screen_bytes(address, bytes) {
            return;
        } else if p.observes_range(address, bytes.len()) {
            for (i, &value) in bytes.iter().enumerate() {
                p.write(address + i as u32, value);
            }
        }
    }
}

#[derive(Clone)]
pub(crate) struct OutlineGlyph {
    pub pixels: std::sync::Arc<[u8]>,
    pub width: i32,
    pub height: i32,
    pub left: i32,
    pub top: i32,
}

// Keep palette indexes through antialiasing so a CLUT change recolors existing
// coverage without rasterizing the guest's one-bit text again.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Ink {
    foreground: u8,
    alpha: u32,
    background: IndexedColor,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum IndexedColor {
    Solid(u8),
    Mix(Box<IndexedColor>, Box<IndexedColor>, u32),
}

impl IndexedColor {
    /// Whether `map` leaves every index in this colour unchanged.
    fn fixed_under(&self, map: &mut impl FnMut(u8) -> u8) -> bool {
        match self {
            Self::Solid(index) => map(*index) == *index,
            Self::Mix(fg, bg, _) => fg.fixed_under(map) && bg.fixed_under(map),
        }
    }

    fn map(&mut self, map: &mut impl FnMut(u8) -> u8) {
        match self {
            Self::Solid(index) => *index = map(*index),
            Self::Mix(fg, bg, _) => {
                fg.map(map);
                bg.map(map);
            }
        }
    }
    fn over(self, foreground: u8, alpha: u32) -> Self {
        if alpha == 0 {
            self
        } else if alpha == 255 {
            Self::Solid(foreground)
        } else {
            Self::Mix(Box::new(Self::Solid(foreground)), Box::new(self), alpha)
        }
    }
    fn combine(&self, dst: &Self, map: &mut impl FnMut(u8, u8) -> u8) -> Self {
        match (self, dst) {
            (Self::Solid(src), Self::Solid(dst)) => Self::Solid(map(*src, *dst)),
            (Self::Mix(fg, bg, alpha), _) => Self::Mix(
                Box::new(fg.combine(dst, map)),
                Box::new(bg.combine(dst, map)),
                *alpha,
            ),
            (_, Self::Mix(fg, bg, alpha)) => Self::Mix(
                Box::new(self.combine(fg, map)),
                Box::new(self.combine(bg, map)),
                *alpha,
            ),
        }
    }
    fn rgb(&self, palette: &[[u8; 3]; 256]) -> [u8; 3] {
        match self {
            Self::Solid(index) => palette[*index as usize],
            Self::Mix(foreground, background, alpha) => {
                blend(foreground.rgb(palette), background.rgb(palette), *alpha)
            }
        }
    }
}

fn blend(foreground: [u8; 3], background: [u8; 3], alpha: u32) -> [u8; 3] {
    std::array::from_fn(|c| {
        ((u32::from(foreground[c]) * alpha + u32::from(background[c]) * (255 - alpha) + 127) / 255)
            as u8
    })
}

impl Ink {
    fn rgb(&self, palette: &[[u8; 3]; 256]) -> [u8; 3] {
        blend(
            palette[self.foreground as usize],
            self.background.rgb(palette),
            self.alpha,
        )
    }
}

/// An owned pixel snapshot carries the indexed subpixels with the guest bytes.
/// Cloning a snapshot preserves its coverage even after its source is erased.
#[derive(Clone, Debug, Default)]
pub struct SavedPixels<T = u8> {
    values: Vec<T>,
    identity: u64,
    detail: HashMap<usize, Arc<DetailCell>, BuildHasherDefault<SampleOffsetHasher>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DetailCell {
    value: u8,
    indices: Vec<u8>,
    ink: HashMap<usize, Ink, BuildHasherDefault<SampleOffsetHasher>>,
    /// Taken from a screen cell showing text dimmed by patBic paints (see
    /// `DimmedCell`): a copy of it is not dimmed again.
    dimmed: bool,
}

/// A snapshot cell copied with `map` applied to its value, indices and ink.
/// Most copies map nothing (no colour translation, same value): those share
/// the snapshot's cell instead of cloning an identical one.
fn mapped_detail_cell(
    cell: &Arc<DetailCell>,
    value: u8,
    map: &mut impl FnMut(u8) -> u8,
) -> Arc<DetailCell> {
    let unchanged = cell.value == value
        && cell.indices.iter().all(|&index| map(index) == index)
        && cell.ink.values().all(|ink| {
            map(ink.foreground) == ink.foreground && ink.background.fixed_under(&mut *map)
        });
    if unchanged {
        return cell.clone();
    }
    let mut cell = cell.clone();
    let mapped = Arc::make_mut(&mut cell);
    mapped.value = value;
    for index in &mut mapped.indices {
        *index = map(*index);
    }
    for ink in mapped.ink.values_mut() {
        ink.foreground = map(ink.foreground);
        ink.background.map(&mut *map);
    }
    cell
}

/// Mapped cells for one CopyBits colour table, keyed by source content and
/// mapped value. A mapped cell is a pure function of those, so sharing it is
/// exact. Keys are owned copies rather than the snapshot's `Arc`s, so the
/// cache never makes a live offscreen cell look shared (which would make the
/// next glyph drawn into it clone the cell).
#[derive(Default)]
pub(crate) struct CopyMapCache {
    table: Option<Box<[u8; 256]>>,
    cells: HashMap<u64, Vec<(DetailCell, u8, Arc<DetailCell>)>>,
    len: usize,
}

/// Entries kept before the cache starts over.
const COPY_MAP_CACHE_LIMIT: usize = 4096;

impl CopyMapCache {
    fn mapped(&mut self, cell: &Arc<DetailCell>, value: u8, table: &[u8; 256]) -> Arc<DetailCell> {
        if self.table.as_deref() != Some(table) {
            self.table = Some(Box::new(*table));
            self.cells.clear();
            self.len = 0;
        }
        let key = detail_fingerprint(cell, value);
        if let Some(entry) = self.cells.get(&key).and_then(|bucket| {
            bucket
                .iter()
                .find(|(source, mapped_value, _)| *mapped_value == value && source == &**cell)
        }) {
            return entry.2.clone();
        }
        let mapped = mapped_detail_cell(cell, value, &mut |index| table[index as usize]);
        if self.len >= COPY_MAP_CACHE_LIMIT {
            self.cells.clear();
            self.len = 0;
        }
        self.cells
            .entry(key)
            .or_default()
            .push(((**cell).clone(), value, mapped.clone()));
        self.len += 1;
        mapped
    }
}

/// A content hash of a cell and the value it is copied as.
fn detail_fingerprint(cell: &DetailCell, value: u8) -> u64 {
    fn mix(hash: u64, word: u64) -> u64 {
        (hash ^ word)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .rotate_left(29)
    }
    fn color(hash: u64, indexed: &IndexedColor) -> u64 {
        match indexed {
            IndexedColor::Solid(index) => mix(hash, u64::from(*index)),
            IndexedColor::Mix(a, b, alpha) => {
                color(color(mix(hash, 0x100 | u64::from(*alpha)), a), b)
            }
        }
    }
    let mut hash = mix(u64::from(value), u64::from(cell.value));
    for (i, &index) in cell.indices.iter().enumerate() {
        hash = mix(hash, u64::from(index));
        if let Some(ink) = cell.ink.get(&i) {
            hash = mix(
                hash,
                (i as u64) << 40 | u64::from(ink.foreground) << 32 | u64::from(ink.alpha),
            );
            hash = color(hash, &ink.background);
        }
    }
    hash
}

/// Evidence for an indexed recoloring performed by guest CPU stores between
/// Toolbox calls. Only a consistent, one-to-one color map can preserve detail;
/// fills, conflicting writes, and unobserved colors retain ordinary invalidation.
struct CpuRecolor {
    map: [u16; 256],
    reverse: [u16; 256],
    last_address: u32,
    valid: bool,
    detail: Vec<(u32, Arc<DetailCell>)>,
}

impl CpuRecolor {
    fn new(address: u32) -> Self {
        Self {
            map: [256; 256],
            reverse: [256; 256],
            last_address: address,
            valid: true,
            detail: Vec::new(),
        }
    }

    fn invalidate(&mut self) {
        self.valid = false;
        self.detail.clear();
    }
}

fn next_snapshot_identity() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
impl<T: PartialEq> PartialEq for SavedPixels<T> {
    fn eq(&self, other: &Self) -> bool {
        self.values == other.values && self.detail == other.detail
    }
}
impl<T: Eq> Eq for SavedPixels<T> {}

impl<T> From<Vec<T>> for SavedPixels<T> {
    fn from(values: Vec<T>) -> Self {
        Self {
            values,
            identity: next_snapshot_identity(),
            detail: HashMap::default(),
        }
    }
}
impl<T> SavedPixels<T> {
    /// The logical offsets that carry retained subpixel detail.
    pub(crate) fn detail_offsets(&self) -> impl Iterator<Item = usize> + '_ {
        self.detail.keys().copied()
    }

    /// Whether the logical byte at `offset` carries retained subpixel detail.
    pub(crate) fn has_detail_at(&self, offset: usize) -> bool {
        self.detail.contains_key(&offset)
    }

    /// Whether any logical byte in `span` carries retained subpixel detail.
    pub(crate) fn has_detail_in(&self, span: std::ops::Range<usize>) -> bool {
        if self.detail.len() < span.len() {
            self.detail.keys().any(|key| span.contains(key))
        } else {
            span.into_iter().any(|key| self.detail.contains_key(&key))
        }
    }
}
impl<T> std::ops::Deref for SavedPixels<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Vec<T> {
        &self.values
    }
}
impl<T> std::ops::DerefMut for SavedPixels<T> {
    fn deref_mut(&mut self) -> &mut Vec<T> {
        // Raw logical edits cannot retain stale coverage. Region refreshes use
        // replace_range so unrelated parts of a snapshot retain their detail.
        self.detail.clear();
        self.identity = next_snapshot_identity();
        &mut self.values
    }
}
impl<'a, T> IntoIterator for &'a SavedPixels<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.values.iter()
    }
}
impl<T> SavedPixels<T> {
    pub(crate) fn transform_detail(&mut self, mut map: impl FnMut(usize, u8) -> u8) {
        self.identity = next_snapshot_identity();
        for (&offset, cell) in &mut self.detail {
            let cell = Arc::make_mut(cell);
            cell.value = map(offset, cell.value);
            for value in &mut cell.indices {
                *value = map(offset, *value);
            }
            for ink in cell.ink.values_mut() {
                ink.foreground = map(offset, ink.foreground);
                ink.background.map(&mut |value| map(offset, value));
            }
        }
    }
    pub fn map<U>(self, map: impl FnMut(T) -> U) -> SavedPixels<U> {
        SavedPixels {
            values: self.values.into_iter().map(map).collect(),
            identity: next_snapshot_identity(),
            detail: self.detail,
        }
    }
    pub fn into_vec(self) -> Vec<T> {
        self.values
    }
    pub(crate) fn slice(&self, range: std::ops::Range<usize>) -> Self
    where
        T: Clone,
    {
        Self {
            values: self.values[range.clone()].to_vec(),
            identity: next_snapshot_identity(),
            detail: self
                .detail
                .iter()
                .filter(|(i, _)| range.contains(i))
                .map(|(i, cell)| (i - range.start, cell.clone()))
                .collect(),
        }
    }
    pub(crate) fn replace_range(&mut self, offset: usize, values: &[T])
    where
        T: Clone,
    {
        self.identity = next_snapshot_identity();
        let end = offset + values.len();
        // A narrow screen draw may refresh one byte from hundreds of rows of
        // a dialog snapshot. HashMap::retain scans its entire capacity each
        // time, including buckets left allocated after earlier text changed.
        // Remove only touched keys when the range is smaller than that scan.
        if values.len() < self.detail.capacity() {
            for key in offset..end {
                self.detail.remove(&key);
            }
        } else {
            self.detail.retain(|i, _| *i < offset || *i >= end);
        }
        self.values[offset..end].clone_from_slice(values);
    }

    /// Replace a span with another snapshot, retaining its subpixel detail.
    pub(crate) fn replace_snapshot_range(&mut self, offset: usize, snapshot: &Self)
    where
        T: Clone,
    {
        self.replace_range(offset, &snapshot.values);
        for (&index, cell) in &snapshot.detail {
            self.detail.insert(offset + index, cell.clone());
        }
    }
}

// These tables use only host-generated offsets into bounded presentation
// surfaces, pixel snapshots, or a cell's subpixel samples. They do not hash guest
// strings or arbitrary resource keys. Mix both the low bucket bits and high tag
// bits without paying SipHash's per-sample cost during painting and restoration.
#[derive(Default)]
struct SampleOffsetHasher(u64);

/// Where a row span keeps its retained detail (see `detail_row_side`).
#[derive(Clone, Copy)]
enum DetailRowSide {
    /// One screen row, from this cell.
    Screen(usize),
    Offscreen,
}

/// One source cell of a row copy, already mapped through the copy's table.
pub(crate) struct CopiedCell {
    /// Byte offset from the start of the copy's first source row.
    offset: u32,
    len: u8,
    indices: [u8; TILE_SAMPLES],
    /// How many of `CopiedDetail::inks`, in order, belong to this cell:
    /// only a cell with blended (side-table) ink lists its ink there.
    inks: u8,
    /// The cell's ink, mapped, when none of it is blended.
    block: ink::CellInk,
    /// See `DetailCell::dimmed`.
    dimmed: bool,
}

/// The retained detail a row copy carries, reused between copies.
#[derive(Default)]
pub(crate) struct CopiedDetail {
    cells: Vec<CopiedCell>,
    inks: Vec<(u8, Ink)>,
}

impl CopiedDetail {
    /// Take the cells of `spans` (offset, length) of a saved snapshot, laid
    /// end to end, mapped through `table`, as `capture_copied_detail` takes
    /// them from live memory.
    fn capture_saved<T>(
        &mut self,
        spans: impl Iterator<Item = (usize, usize)>,
        saved: &SavedPixels<T>,
        table: Option<&[u8; 256]>,
    ) {
        self.cells.clear();
        self.inks.clear();
        let map = |index: u8| table.map_or(index, |table| table[index as usize]);
        let mut keys: Vec<usize> = saved.detail.keys().copied().collect();
        keys.sort_unstable();
        let mut base = 0;
        for (offset, len) in spans {
            let first = keys.partition_point(|&key| key < offset);
            for &key in keys[first..].iter().take_while(|&&key| key < offset + len) {
                let cell = &saved.detail[&key];
                let mut indices = [0u8; TILE_SAMPLES];
                for (index, &source) in indices.iter_mut().zip(&cell.indices) {
                    *index = map(source);
                }
                let first_ink = self.inks.len();
                let mut ink: Vec<(usize, &Ink)> = cell
                    .ink
                    .iter()
                    .filter(|(&sample, _)| sample < cell.indices.len())
                    .map(|(&sample, ink)| (sample, ink))
                    .collect();
                ink.sort_unstable_by_key(|&(sample, _)| sample);
                for (sample, ink) in ink {
                    let mut ink = ink.clone();
                    ink.foreground = map(ink.foreground);
                    ink.background.map(&mut |index| map(index));
                    self.inks.push((sample as u8, ink));
                }
                self.cells.push(CopiedCell {
                    offset: (base + key - offset) as u32,
                    len: cell.indices.len().min(TILE_SAMPLES) as u8,
                    indices,
                    inks: (self.inks.len() - first_ink) as u8,
                    block: ink::CellInk::default(),
                    dimmed: cell.dimmed,
                });
            }
            base += len;
        }
    }
}

/// Offscreen sample bitmask per address inked by the active opaque text run.
type OffscreenRunInk = HashMap<u32, u16, BuildHasherDefault<SampleOffsetHasher>>;

impl Hasher for SampleOffsetHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_usize(usize::from(byte));
        }
    }

    fn write_u32(&mut self, value: u32) {
        self.write_usize(value as usize);
    }

    fn write_usize(&mut self, offset: usize) {
        let mixed = ((offset as u64) ^ self.0).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = mixed ^ (mixed >> 32);
    }
}

// The owned identity prevents an old cache entry from matching a replacement
// surface, including when its geometry and initial revision are identical.
/// An owned token identifying the visible retained image across surface replacement.
#[derive(Clone, Debug)]
pub struct VisibleImageStamp {
    identity: std::rc::Rc<()>,
    revision: u64,
}

impl PartialEq for VisibleImageStamp {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision && std::rc::Rc::ptr_eq(&self.identity, &other.identity)
    }
}

impl Eq for VisibleImageStamp {}

impl VisibleImageStamp {
    fn matches(&self, other: &Self) -> bool {
        self == other
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ResolvedOutputFormat {
    Argb,
    Rgba,
}

enum ResolvedOutput {
    Argb(Vec<u32>),
    Rgba(Vec<u8>),
}

struct ResolvedOutputCache {
    source: VisibleImageStamp,
    size: (u32, u32),
    format: ResolvedOutputFormat,
    pixels: ResolvedOutput,
    // Indexed RGBA can retain unchanged rows across frames. Palette changes
    // affect every plain pixel without changing its screen-cell epoch.
    rgba_rows: Option<(ScreenMark, [[u8; 3]; 256])>,
}

/// A patBic paint with a pattern that is neither empty nor solid, as
/// applications use to dim disabled text.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DimmingPaint {
    /// The palette index the pattern clears to.
    pub(crate) background: u8,
    /// The pattern's bits in screen alignment: bit `(y % 8) * 8 + x % 8` is
    /// set when the paint clears screen pixel `(x, y)`.
    pub(crate) cleared: u64,
}

/// One cell's samples: each sample's index, and the ink of the samples
/// that have it (most samples of a text cell have none).
#[derive(Clone, Debug)]
struct CellSamples {
    indices: [u8; TILE_SAMPLES],
    ink: Vec<(u8, Ink)>,
}

/// A screen text cell dimmed by patBic paints with partial patterns.
///
/// `original` is the cell before the first of them. `cleared` lists, for
/// each color the paints cleared to, the bits of the 8x8 pattern tile (in
/// screen alignment, as `DimmingPaint::cleared`) that were last cleared to
/// it; the masks are disjoint. Each paint redraws the cell from `original`:
/// every sample shows its undimmed color at the share of the tile no paint
/// has cleared, and each cleared color at the share it holds, which is how
/// the guest's pixels average over the tile. So a repeated paint changes
/// nothing, paints that together clear every bit leave only the cleared
/// colors, and paints that clear to different colors keep each.
///
/// The record is dropped whenever the cell is drawn on, stored to or given
/// copied detail; InvertRect recolors it with the cell.
#[derive(Clone, Debug)]
struct DimmedCell {
    original: CellSamples,
    cleared: Vec<(u8, u64)>,
}

impl DimmedCell {
    /// Record a paint that clears the bits of `mask` to `background`.
    /// One entry per color, so blends of the cleared colors stay as
    /// shallow as the number of colors.
    fn clear(&mut self, background: u8, mut mask: u64) {
        for (_, bits) in &mut self.cleared {
            *bits &= !mask;
        }
        if let Some(same) = self
            .cleared
            .iter()
            .position(|&(index, _)| index == background)
        {
            mask |= self.cleared.remove(same).1;
        }
        self.cleared.retain(|&(_, bits)| bits != 0);
        self.cleared.push((background, mask));
    }

    fn coverage(&self) -> u64 {
        self.cleared
            .iter()
            .fold(0, |union, &(_, bits)| union | bits)
    }

    /// The cleared colors mixed in proportion to their bits: a solid index
    /// for one color, a blend for several.
    fn cleared_color(&self) -> IndexedColor {
        let mut layers = self.cleared.iter().rev();
        let &(last, bits) = layers.next().expect("a dimmed cell has a cleared color");
        let mut color = IndexedColor::Solid(last);
        let mut total = bits.count_ones();
        for &(index, bits) in layers {
            let count = bits.count_ones();
            total += count;
            // `color` holds the later layers; this one takes count/total.
            let weight = (255 * count + total / 2) / total;
            color = IndexedColor::Mix(
                Box::new(IndexedColor::Solid(index)),
                Box::new(color),
                weight,
            );
        }
        color
    }
}

/// `held`, which shows its foreground at `held.alpha` over its background,
/// kept at `share` of its color over `cleared`, the color the paints cleared
/// to: the foreground keeps `alpha × share`, and the old background takes the
/// rest of the share inside a blend with `cleared`, so the sample shows
/// exactly its undimmed color mixed with `cleared` in that proportion.
fn dimmed_ink(held: &Ink, cleared: &IndexedColor, share: u32) -> Ink {
    let alpha = (held.alpha * share + 127) / 255;
    let background = if held.background == *cleared {
        cleared.clone()
    } else {
        // Of what the foreground leaves, (255 - alpha), the old background
        // takes share × (255 - held.alpha). `share` is below 255, so `rest`
        // is never zero.
        let rest = 255 - alpha;
        let weight = ((share * (255 - held.alpha) + rest / 2) / rest).min(255);
        IndexedColor::Mix(
            Box::new(held.background.clone()),
            Box::new(cleared.clone()),
            weight,
        )
    };
    Ink {
        foreground: held.foreground,
        alpha,
        background,
    }
}

pub(crate) struct Presentation {
    revision: u64,
    /// Distinguishes presentation objects, so a screen mark taken on one is
    /// never compared with another's epochs.
    identity: u64,
    /// Bumped by every change to an on-screen cell: its guest value, text
    /// flag, samples, ink or cached detail.
    screen_epoch: u64,
    /// Bumped when an 8-bit palette update changes any retained text sample or ink RGB.
    detail_palette_epoch: u64,
    /// Per screen row, per `SCREEN_TILE`-pixel column tile: the `screen_epoch`
    /// of the tile's last change. A rectangle whose tiles all predate a mark
    /// holds exactly what it held at that mark.
    tile_epochs: Vec<u64>,
    visible_image: VisibleImageStamp,
    cpu_drawing: bool,
    cpu_recolor: Option<CpuRecolor>,
    cpu_copy: [Option<Arc<DetailCell>>; 4],
    restored_dialog: Option<(u64, (i16, i16, i16, i16), bool, u64)>,
    output_cache: std::cell::RefCell<Option<ResolvedOutputCache>>,
    offscreen: OffscreenDetail,
    // Conservative bounds: deletion may leave false positives, never false negatives.
    offscreen_bounds: Option<(u32, u32)>,
    /// Page filter over the keys of `offscreen`, with the same conservative
    /// contract as the bounds above. Offscreen detail is scattered through
    /// the same heap that ordinary guest writes walk, so the bounds alone
    /// cannot reject an address landing between two retained cells.
    offscreen_pages: PageIndex,
    /// Pages whose `offscreen_pages` bit went from clear to set since the bus
    /// last read them. The bus's JIT store filter may have proven any such
    /// page plain before; it must stop trusting that proof.
    store_filter_new_pages: Vec<u32>,
    /// Distinguishes presentation objects, so the bus can tell a replacement
    /// (new screen geometry and offscreen set) from the object it filtered.
    store_filter_identity: u64,
    base: u32,
    row_bytes: u32,
    /// `floor(2^32 / row_bytes)`: `position` runs for every guest write, and
    /// a hardware divide showed up in its profile.
    row_reciprocal: u64,
    width: u32,
    height: u32,
    depth: u16,
    direct_palettes: [[[u8; 3]; 256]; 4],
    packed_direct_palettes: [[u32; 256]; 4],
    pub scale: u32,
    palette: [[u8; 3]; 256],
    samples: DetailSamples,
    guest_values: Vec<u8>,
    text_cells: Vec<bool>,
    /// Number of entries set in `text_cells`; maintained on every transition so
    /// `has_visible_outline_detail` does not rescan the whole screen.
    text_cell_count: usize,
    /// Entries set in each screen row of `text_cells`, kept in step with
    /// them, so a row with none needs no scan.
    text_row_counts: Vec<u32>,
    detail_cache: std::cell::RefCell<Vec<Option<Arc<DetailCell>>>>,
    /// Bit `i` of `ink_mask[cell]` is set exactly when the cell's tile holds
    /// ink for sample `i` (screen ink lives with the tile, in `samples`).
    /// Overwriting text visits the ink list only for cells that have ink.
    ink_mask: Vec<u16>,
    run_ink: HashSet<usize, BuildHasherDefault<SampleOffsetHasher>>,
    offscreen_run_ink: OffscreenRunInk,
    in_text_run: bool,
    pub erasing_text: bool,
    /// A partial-pattern patBic paint is in progress (see `dim_text_cell`).
    pub(crate) dimming_text: Option<DimmingPaint>,
    /// Screen text cells under dimmed text (see `DimmedCell`).
    dim_coverage: HashMap<usize, DimmedCell>,
    /// Screen cells whose detail arrived by a copy of dimmed text
    /// (`DetailCell::dimmed`), until they are drawn on or stored to:
    /// dimming them again would dim them twice.
    copied_dimmed: HashSet<usize>,
    /// One bit per screen cell, row by row (`dimmed_words_per_row` words
    /// each): set while the cell shows dimmed text (`shows_dimmed_text`), so
    /// a restore can skip spans without any.
    dimmed_cells: Vec<u64>,
    dimmed_words_per_row: usize,
    /// Stores now come from guest code rather than from a Toolbox call
    /// Systemless performs. Guest blitters read, mask and write back every
    /// byte they compose, so an offscreen store of a byte's own value keeps
    /// its detail; a native fill is drawing, and replaces it.
    guest_stores: bool,
    glyph: Option<(OutlineGlyph, i16, i16)>,
    pub glyph_count: usize,
    /// The address of a pending store whose presentation update the
    /// following `put_detail` supersedes (see `detail_supersedes_store`);
    /// its `write` does nothing.
    superseded_write: Option<u32>,
    /// Scratch for row copies (`MacMemoryBus::copy_detail_rows`).
    copied: CopiedDetail,
    /// Per screen row, the last `sync_presented_bytes` that carried offscreen
    /// detail onto it: its destination and source, the detail generation it
    /// saw and a screen mark taken after it. While neither side has changed,
    /// an identical row brings nothing new.
    synced_rows: Vec<Option<SyncedRow>>,
}

/// See `Presentation::synced_rows`.
#[derive(Clone, Copy)]
struct SyncedRow {
    destination: u32,
    source: u32,
    len: usize,
    generation: u64,
    mark: ScreenMark,
}

impl Presentation {
    /// Record a change to the on-screen cell at (`x`, `y`).
    #[inline]
    fn touch_screen(&mut self, x: u32, y: u32) {
        self.screen_epoch += 1;
        let tile = y as usize * screen_tiles_per_row(self.width) + (x / SCREEN_TILE) as usize;
        if let Some(epoch) = self.tile_epochs.get_mut(tile) {
            *epoch = self.screen_epoch;
        }
    }

    /// `touch_screen` for every cell from `x_first` to `x_last` of row `y`,
    /// with one epoch for the span.
    fn touch_screen_span(&mut self, x_first: u32, x_last: u32, y: u32) {
        self.screen_epoch += 1;
        let row = y as usize * screen_tiles_per_row(self.width);
        let tiles = row + (x_first / SCREEN_TILE) as usize..=row + (x_last / SCREEN_TILE) as usize;
        if let Some(epochs) = self.tile_epochs.get_mut(tiles) {
            epochs.fill(self.screen_epoch);
        }
    }

    /// Whether the last detail sync of `len` bytes from `source` onto the
    /// screen row at `destination` still holds: the source's detail has not
    /// changed since, nor have the row's screen cells.
    fn row_sync_is_current(&self, destination: u32, source: u32, len: usize) -> bool {
        let Some((x, y)) = self.position(destination) else {
            return false;
        };
        let Some(row) = self.synced_rows.get(y as usize).copied().flatten() else {
            return false;
        };
        row.destination == destination
            && row.source == source
            && row.len == len
            && !self.offscreen.changed_since(source, len, row.generation)
            && i16::try_from(len).is_ok_and(|width| {
                self.screen_rect_unchanged_since(row.mark, (y as i16, x as i16, width, 1))
            })
    }

    /// Record a detail sync of `len` bytes from `source` onto `destination`,
    /// which saw the offscreen detail as of `generation`.
    fn note_row_synced(&mut self, destination: u32, source: u32, len: usize, generation: u64) {
        let Some((_, y)) = self.position(destination) else {
            return;
        };
        let mark = self.screen_mark();
        let y = y as usize;
        if self.synced_rows.len() <= y {
            self.synced_rows.resize(y + 1, None);
        }
        self.synced_rows[y] = Some(SyncedRow {
            destination,
            source,
            len,
            generation,
            mark,
        });
    }

    /// Whether a detail sync onto the screen row at `destination` was
    /// recorded, so that `row_sync_is_current` may hold.
    fn row_sync_recorded(&self, destination: u32) -> bool {
        self.position(destination).is_some_and(|(_, y)| {
            self.synced_rows
                .get(y as usize)
                .is_some_and(|row| row.is_some_and(|row| row.destination == destination))
        })
    }

    fn screen_mark(&self) -> ScreenMark {
        ScreenMark {
            identity: self.identity,
            epoch: self.screen_epoch,
        }
    }

    /// Whether every on-screen cell in the rectangle is exactly as it was at
    /// `mark`. Rows and columns outside the screen hold no cells and are
    /// ignored; a mark from another presentation object is never current.
    fn screen_rect_unchanged_since(
        &self,
        mark: ScreenMark,
        (top, left, width, height): (i16, i16, i16, i16),
    ) -> bool {
        if mark.identity != self.identity {
            return false;
        }
        if width <= 0 || height <= 0 {
            return true;
        }
        let x0 = i32::from(left).max(0) as u32;
        let y0 = i32::from(top).max(0) as u32;
        let x1 = (i32::from(left) + i32::from(width)).clamp(0, self.width as i32) as u32;
        let y1 = (i32::from(top) + i32::from(height)).clamp(0, self.height as i32) as u32;
        if x0 >= x1 || y0 >= y1 {
            return true;
        }
        let per_row = screen_tiles_per_row(self.width);
        let (t0, t1) = (
            (x0 / SCREEN_TILE) as usize,
            ((x1 - 1) / SCREEN_TILE) as usize,
        );
        (y0..y1).all(|y| {
            let row = y as usize * per_row;
            self.tile_epochs[row + t0..=row + t1]
                .iter()
                .all(|&epoch| epoch <= mark.epoch)
        })
    }

    fn changed(&mut self, visible: bool) {
        self.changed_many(1, visible);
    }

    fn changed_many(&mut self, count: u64, visible: bool) {
        if count == 0 {
            return;
        }
        let previous = self.revision;
        self.revision = previous.wrapping_add(count);
        if self.revision == 0 || self.revision < previous {
            // Even a wrapping counter cannot alias an older cached image.
            self.visible_image.identity = std::rc::Rc::new(());
        }
        if visible {
            self.visible_image.revision = self.revision;
        }
    }

    fn observe_cpu_recolor(&mut self, address: u32, old: u8, value: u8) {
        let detail = self.detail(address);
        self.observe_recolor_store(address, old, value, detail);
    }

    /// Note a guest store of `value` over `old` at `address`, whose detail
    /// cell (if any) is `detail`.
    fn observe_recolor_store(
        &mut self,
        address: u32,
        old: u8,
        value: u8,
        detail: Option<Arc<DetailCell>>,
    ) {
        if self.depth != 8 {
            return;
        }
        if let Some(recolor) = self.cpu_recolor.as_mut() {
            if address <= recolor.last_address {
                recolor.invalidate();
            }
        }
        let recolor = self
            .cpu_recolor
            .get_or_insert_with(|| CpuRecolor::new(address));
        if !recolor.valid {
            return;
        }
        recolor.last_address = address;
        let mapped = recolor.map[old as usize];
        let source = recolor.reverse[value as usize];
        if (mapped != 256 && mapped != u16::from(value))
            || (source != 256 && source != u16::from(old))
        {
            recolor.invalidate();
            return;
        }
        recolor.map[old as usize] = value.into();
        recolor.reverse[value as usize] = old.into();
        if let Some(detail) = detail {
            let recolor = self.cpu_recolor.as_mut().unwrap();
            // Bound temporary metadata even for a guest that rewrites a whole
            // text-filled screen without returning to the Toolbox.
            if recolor.detail.len() == 4096 {
                recolor.invalidate();
            } else {
                recolor.detail.push((address, detail));
            }
        }
    }

    fn finish_cpu_recolor(&mut self) {
        let Some(recolor) = self.cpu_recolor.take() else {
            return;
        };
        self.keep_run_removals(false);
        if !recolor.valid
            || !recolor
                .map
                .iter()
                .enumerate()
                .any(|(old, &new)| new < 256 && old != new as usize)
        {
            return;
        }
        for (address, mut detail) in recolor.detail {
            let cell = Arc::make_mut(&mut detail);
            // Guest code recoloring a cell in place does not copy dimmed
            // text: the cell is dimmed again from what it shows.
            cell.dimmed = false;
            let mut complete = true;
            let mut map = |index: u8| {
                let mapped = recolor.map[index as usize];
                complete &= mapped < 256;
                mapped as u8
            };
            cell.value = map(cell.value);
            for index in &mut cell.indices {
                *index = map(*index);
            }
            for ink in cell.ink.values_mut() {
                ink.foreground = map(ink.foreground);
                ink.background.map(&mut map);
            }
            if complete {
                self.put_detail(address, &detail);
            }
        }
    }

    fn bytes_per_pixel(&self) -> u32 {
        u32::from(self.depth.max(8) / 8)
    }
    fn logical_width(&self) -> u32 {
        self.width / self.bytes_per_pixel()
    }
    fn palette_at(&self, x: u32) -> &[[u8; 3]; 256] {
        if self.depth == 8 {
            &self.palette
        } else {
            &self.direct_palettes[(x % self.bytes_per_pixel()) as usize]
        }
    }

    fn include_offscreen_address(&mut self, address: u32) {
        self.offscreen_bounds = Some(match self.offscreen_bounds {
            Some((first, last)) => (first.min(address), last.max(address)),
            None => (address, address),
        });
        let fresh = !self
            .offscreen_pages
            .may_overlap(u64::from(address), u64::from(address) + 1);
        self.offscreen_pages
            .mark(u64::from(address), u64::from(address) + 1);
        if fresh {
            // Pages can now be marked again after being forgotten, and only
            // the 68K bus's store filter drains this list. Past a bound,
            // drop it and take a new identity instead: the bus then resets
            // its whole filter, which covers every page the list held.
            if self.store_filter_new_pages.len() >= STORE_FILTER_NEW_PAGES_LIMIT {
                self.store_filter_new_pages.clear();
                self.store_filter_identity = next_store_filter_identity();
            } else {
                self.store_filter_new_pages
                    .push(address >> STORE_FILTER_PAGE_SHIFT);
            }
            super::note_store_filter_event();
            super::note_observed_page_event();
        }
    }

    /// `OffscreenDetail::keep_run_removals`, ending the observation of the
    /// pages left holding nothing once kept cells are forgotten.
    fn keep_run_removals(&mut self, keep: bool) {
        let page_mask = !((1u32 << STORE_FILTER_PAGE_SHIFT) - 1);
        let mut last_page = None;
        for address in self.offscreen.keep_run_removals(keep) {
            let page = address & page_mask;
            if last_page != Some(page) {
                last_page = Some(page);
                self.forget_emptied_offscreen_pages(page, u64::from(page) + 1);
            }
        }
    }

    /// Clear the offscreen page bits of `[address, end)` whose pages no
    /// longer hold a cell. A guest that composes frames over text it drew
    /// earlier erases that text's cells store by store; its pages then stop
    /// being observed, so later stores to them take the plain paths again.
    /// Drawing text there again marks the page afresh and reports it (see
    /// `include_offscreen_address`).
    fn forget_emptied_offscreen_pages(&mut self, address: u32, end: u64) {
        let page_bytes = 1u64 << STORE_FILTER_PAGE_SHIFT;
        let mut page = u64::from(address) & !(page_bytes - 1);
        while page < end {
            let page_end = page + page_bytes;
            // A page with kept cells (`keep_run_removals`) waits for the
            // guest stores that may restore them.
            if !self.offscreen.any_in(page as u32, page_end)
                && !self.offscreen.keeps_any_in(page as u32, page_end)
            {
                self.offscreen_pages.unmark_page(page as u32);
            }
            page = page_end;
        }
    }

    /// Whether any byte of the 4 KiB page at `page_start` may be observed:
    /// it touches the screen, or its offscreen page bit is set. Deliberately
    /// coarser than `observes_range`: the bit, not the exact offscreen map,
    /// is what `include_offscreen_address` reports changes of, so a page is
    /// proven plain only while its bit is clear. A bit is cleared only once
    /// its page holds no cell (`forget_emptied_offscreen_pages`).
    pub(crate) fn page_may_be_observed(&self, page_start: u32) -> bool {
        let start = u64::from(page_start);
        let end = start + (1u64 << STORE_FILTER_PAGE_SHIFT);
        let screen_end = u64::from(self.base) + u64::from(self.row_bytes) * u64::from(self.height);
        (start < screen_end && end > u64::from(self.base))
            || self.offscreen_pages.may_overlap(start, end)
    }

    pub(crate) fn store_filter_identity(&self) -> u64 {
        self.store_filter_identity
    }

    pub(crate) fn take_store_filter_new_pages(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.store_filter_new_pages)
    }

    /// A byte-wise copy outside retained pixels leaves no presentation state
    /// behind only when no glyph or superseded store is in progress.
    pub(super) fn idle_copy_is_quiescent(&self, src: u32, dst: u32, len: usize) -> bool {
        self.glyph.is_none()
            && self.superseded_write.is_none()
            && !self.observes_range(src, len)
            && !self.observes_range(dst, len)
    }

    /// A write to `[address, address + len)` leaves no presentation state
    /// behind when no glyph capture or superseded store is active and the
    /// range touches neither the screen nor any retained offscreen detail.
    #[inline]
    pub(super) fn store_is_quiescent(&self, address: u32, len: usize) -> bool {
        self.glyph.is_none()
            && self.superseded_write.is_none()
            && !self.observes_range(address, len)
    }

    /// A glyph capture observes every byte write, wherever it lands.
    pub(crate) fn glyph_active(&self) -> bool {
        self.glyph.is_some()
    }

    #[inline]
    fn may_have_offscreen_detail(&self, address: u32, end: u64) -> bool {
        self.offscreen_bounds
            .is_some_and(|(first, last)| address <= last && end > u64::from(first))
            && self.offscreen_pages.may_overlap(u64::from(address), end)
    }

    /// Only screen bytes and retained offscreen glyphs need write interception.
    /// Ordinary heap/stack ranges retain the bus's bulk memory paths.
    #[inline]
    pub(super) fn observes_range(&self, address: u32, len: usize) -> bool {
        if len == 0 {
            return false;
        }
        let end = u64::from(address).saturating_add(len as u64);
        if end > u64::from(u32::MAX) + 1 {
            return true;
        }
        if u64::from(address)
            < u64::from(self.base) + u64::from(self.row_bytes) * u64::from(self.height)
            && end > u64::from(self.base)
        {
            return true;
        }
        self.offscreen_bounds
            .is_some_and(|(first, last)| address <= last && end > u64::from(first))
            && self.observes_offscreen_range(address, end)
    }

    // Most scalar stores are rejected by the screen/offscreen bounds above.
    // Keep tree traversal and its stack frame out of those inline checks.
    #[inline(never)]
    fn observes_offscreen_range(&self, address: u32, end: u64) -> bool {
        self.offscreen_pages.may_overlap(u64::from(address), end)
            && self.offscreen.any_in(address, end)
    }

    fn position(&self, address: u32) -> Option<(u32, u32)> {
        let offset = address.checked_sub(self.base)?;
        let (x, y) = divide_row(offset, self.row_bytes, self.row_reciprocal);
        (x < self.width && y < self.height).then_some((x, y))
    }

    fn resolved_argb(&self, scale: u32) -> std::cell::Ref<'_, [u32]> {
        let size = (self.logical_width() * scale, self.height * scale);
        let cache_matches = self.output_cache.borrow().as_ref().is_some_and(|cache| {
            cache.source == self.visible_image
                && cache.size == size
                && cache.format == ResolvedOutputFormat::Argb
        });
        if !cache_matches {
            let mut cache = self.output_cache.borrow_mut();
            let mut pixels = match cache.take() {
                Some(ResolvedOutputCache {
                    pixels: ResolvedOutput::Argb(pixels),
                    ..
                }) => pixels,
                _ => Vec::new(),
            };
            pixels.clear();
            pixels.reserve((self.logical_width() * self.height * scale * scale) as usize);
            self.render_scaled(scale, |rgb, count| {
                let pixel = 0xff000000
                    | (u32::from(rgb[0]) << 16)
                    | (u32::from(rgb[1]) << 8)
                    | u32::from(rgb[2]);
                pixels.extend(std::iter::repeat_n(pixel, count as usize));
            });
            *cache = Some(ResolvedOutputCache {
                source: self.visible_image.clone(),
                size,
                format: ResolvedOutputFormat::Argb,
                pixels: ResolvedOutput::Argb(pixels),
                rgba_rows: None,
            });
        }
        std::cell::Ref::map(self.output_cache.borrow(), |cache| {
            match &cache.as_ref().unwrap().pixels {
                ResolvedOutput::Argb(pixels) => pixels.as_slice(),
                ResolvedOutput::Rgba(_) => unreachable!("resolved output cache format mismatch"),
            }
        })
    }

    fn resolved_rgba(&self, scale: u32) -> std::cell::Ref<'_, [u8]> {
        let size = (self.logical_width() * scale, self.height * scale);
        let cache_matches = self.output_cache.borrow().as_ref().is_some_and(|cache| {
            cache.source == self.visible_image
                && cache.size == size
                && cache.format == ResolvedOutputFormat::Rgba
        });
        if !cache_matches {
            let mut cache = self.output_cache.borrow_mut();
            let previous_rows = cache.as_ref().and_then(|cached| {
                let (mark, palette) = cached.rgba_rows.as_ref()?;
                (self.depth == 8
                    && cached.size == size
                    && cached.format == ResolvedOutputFormat::Rgba
                    && mark.identity == self.identity
                    && *palette == self.palette)
                    .then_some(*mark)
            });
            let mut pixels = match cache.take() {
                Some(ResolvedOutputCache {
                    pixels: ResolvedOutput::Rgba(pixels),
                    ..
                }) => pixels,
                _ => Vec::new(),
            };
            pixels.resize((size.0 * size.1 * 4) as usize, 0);
            let tiles_per_row = screen_tiles_per_row(self.width);
            for y in 0..self.height {
                if previous_rows.is_some_and(|mark| {
                    let start = y as usize * tiles_per_row;
                    self.tile_epochs[start..start + tiles_per_row]
                        .iter().all(|&epoch| epoch <= mark.epoch)
                }) {
                    continue;
                }
                let mut offset = (y * scale * size.0 * 4) as usize;
                self.render_scaled_rows(scale, y..y + 1, |rgb, count| {
                    let pixel = [rgb[0], rgb[1], rgb[2], 255];
                    for _ in 0..count {
                        pixels[offset..offset + 4].copy_from_slice(&pixel);
                        offset += 4;
                    }
                });
            }
            *cache = Some(ResolvedOutputCache {
                source: self.visible_image.clone(),
                size,
                format: ResolvedOutputFormat::Rgba,
                pixels: ResolvedOutput::Rgba(pixels),
                rgba_rows: (self.depth == 8).then(|| (self.screen_mark(), self.palette)),
            });
        }
        std::cell::Ref::map(self.output_cache.borrow(), |cache| {
            match &cache.as_ref().unwrap().pixels {
                ResolvedOutput::Rgba(pixels) => pixels.as_slice(),
                ResolvedOutput::Argb(_) => unreachable!("resolved output cache format mismatch"),
            }
        })
    }

    fn render_scaled(&self, scale: u32, emit: impl FnMut([u8; 3], u32)) {
        self.render_scaled_rows(scale, 0..self.height, emit);
    }

    fn render_scaled_rows(&self, scale: u32, rows: std::ops::Range<u32>, mut emit: impl FnMut([u8; 3], u32)) {
        if self.depth == 8 && self.scale % scale == 0 {
            let factor = self.scale / scale;
            let count = factor * factor;
            for y in rows {
                for dy in 0..scale {
                    for x in 0..self.width {
                        let cell = (y * self.width + x) as usize;
                        if !self.text_cells[cell] {
                            emit(self.palette[self.guest_values[cell] as usize], scale);
                            continue;
                        }
                        let samples = self.samples.get(cell);
                        for dx in 0..scale {
                            let mut sum = [0u32; 3];
                            let start = ((dy * factor) * self.scale + dx * factor) as usize;
                            for sy in 0..factor as usize {
                                let row = start + sy * self.scale as usize;
                                for rgb in &samples.rgb[row..row + factor as usize] {
                                    for c in 0..3 {
                                        sum[c] += u32::from(rgb[c]);
                                    }
                                }
                            }
                            emit(sum.map(|v| ((v + count / 2) / count) as u8), 1);
                        }
                    }
                }
            }
            return;
        }
        let lanes = self.bytes_per_pixel();
        let width = self.logical_width();
        // Integrate each retained coverage cell directly into the requested
        // integer output scale, without materializing a larger RGB frame.
        for y in rows {
            for dy in 0..scale {
                for x in 0..width {
                    let first = (y * self.width + x * lanes) as usize;
                    if !self.text_cells[first..first + lanes as usize]
                        .iter()
                        .any(|&v| v)
                    {
                        let mut rgb = [0u8; 3];
                        for lane in 0..lanes {
                            let color = self.palette_at(x * lanes + lane)
                                [self.guest_values[first + lane as usize] as usize];
                            for c in 0..3 {
                                rgb[c] = rgb[c].saturating_add(color[c]);
                            }
                        }
                        emit(rgb, scale);
                        continue;
                    }
                    for dx in 0..scale {
                        let (left, right, top, bottom, total) = if scale > self.scale {
                            let left = ((dx * 2 + 1) * self.scale / (scale * 2)) * scale;
                            let top = ((dy * 2 + 1) * self.scale / (scale * 2)) * scale;
                            (left, left + scale, top, top + scale, scale * scale)
                        } else {
                            (
                                dx * self.scale,
                                (dx + 1) * self.scale,
                                dy * self.scale,
                                (dy + 1) * self.scale,
                                self.scale * self.scale,
                            )
                        };
                        let mut sum = [0u32; 3];
                        for sy in top / scale..bottom.div_ceil(scale) {
                            let wy = bottom.min((sy + 1) * scale) - top.max(sy * scale);
                            for sx in left / scale..right.div_ceil(scale) {
                                let weight =
                                    wy * (right.min((sx + 1) * scale) - left.max(sx * scale));
                                let mut rgb = [0u8; 3];
                                for lane in 0..lanes {
                                    let bx = x * lanes + lane;
                                    let cell = first + lane as usize;
                                    let color = if self.text_cells[cell] {
                                        self.samples.get(cell).rgb[(sy * self.scale + sx) as usize]
                                    } else {
                                        self.palette_at(bx)[self.guest_values[cell] as usize]
                                    };
                                    for c in 0..3 {
                                        rgb[c] = rgb[c].saturating_add(color[c]);
                                    }
                                }
                                for c in 0..3 {
                                    sum[c] += u32::from(rgb[c]) * weight;
                                }
                            }
                        }
                        emit(sum.map(|v| ((v + total / 2) / total) as u8), 1);
                    }
                }
            }
        }
    }

    fn render_pixels<T: Copy>(&self, map: impl Fn([u8; 3]) -> T) -> Vec<T> {
        if self.depth == 8 {
            return self.render_indexed_pixels(map);
        }
        let lanes = self.bytes_per_pixel();
        let width = self.logical_width();
        let mut output =
            Vec::with_capacity((width * self.height * self.scale * self.scale) as usize);
        for y in 0..self.height {
            for sy in 0..self.scale {
                for x in 0..width {
                    let first = (y * self.width + x * lanes) as usize;
                    if !self.text_cells[first..first + lanes as usize]
                        .iter()
                        .any(|&text| text)
                    {
                        let mut rgb = [0u8; 3];
                        for lane in 0..lanes {
                            let color = self.direct_palettes[lane as usize]
                                [self.guest_values[first + lane as usize] as usize];
                            for channel in 0..3 {
                                rgb[channel] = rgb[channel].saturating_add(color[channel]);
                            }
                        }
                        output.extend(std::iter::repeat_n(map(rgb), self.scale as usize));
                        continue;
                    }
                    for sx in 0..self.scale {
                        let mut rgb = [0u8; 3];
                        for lane in 0..lanes {
                            let bx = x * lanes + lane;
                            let cell = (y * self.width + bx) as usize;
                            let color = if self.text_cells[cell] {
                                self.samples.get(cell).rgb[(sy * self.scale + sx) as usize]
                            } else {
                                self.palette_at(bx)[self.guest_values[cell] as usize]
                            };
                            for c in 0..3 {
                                rgb[c] = rgb[c].saturating_add(color[c]);
                            }
                        }
                        output.push(map(rgb));
                    }
                }
            }
        }
        output
    }

    fn render_indexed_pixels<T: Copy>(&self, map: impl Fn([u8; 3]) -> T) -> Vec<T> {
        let width = (self.width * self.scale) as usize;
        let mut output = Vec::with_capacity(width * (self.height * self.scale) as usize);
        for y in 0..self.height {
            for sy in 0..self.scale {
                for x in 0..self.width {
                    let cell = (y * self.width + x) as usize;
                    if self.text_cells[cell] {
                        let start = (sy * self.scale) as usize;
                        for rgb in &self.samples.get(cell).rgb[start..start + self.scale as usize] {
                            output.push(map([rgb[0], rgb[1], rgb[2]]));
                        }
                    } else {
                        let color = map(self.palette[self.guest_values[cell] as usize]);
                        output.extend(std::iter::repeat_n(color, self.scale as usize));
                    }
                }
            }
        }
        output
    }

    fn detail(&self, address: u32) -> Option<Arc<DetailCell>> {
        let Some((x, y)) = self.position(address) else {
            return if self.may_have_offscreen_detail(address, u64::from(address) + 1) {
                self.offscreen.get(address)
            } else {
                None
            };
        };
        if !self.text_cells[(y * self.width + x) as usize] {
            return None;
        }
        let index = (y * self.width + x) as usize;
        if let Some(cell) = &self.detail_cache.borrow()[index] {
            // A snapshot cached from a copy can carry another cell's dimmed
            // mark (see `DetailCell::dimmed`).
            if cell.dimmed == self.shows_dimmed_text(index) {
                return Some(cell.clone());
            }
        }
        let mut cell = DetailCell {
            value: self.guest_values[(y * self.width + x) as usize],
            indices: Vec::new(),
            ink: HashMap::default(),
            dimmed: self.shows_dimmed_text(index),
        };
        let samples = self.samples.get(index);
        let len = (self.scale * self.scale) as usize;
        cell.indices.extend_from_slice(&samples.indices[..len]);
        for (sample, ink) in self.samples.ink(index).iter() {
            if sample < len {
                cell.ink.insert(sample, ink);
            }
        }
        let cell = Arc::new(cell);
        self.detail_cache.borrow_mut()[index] = Some(cell.clone());
        Some(cell)
    }

    /// Collect the detail cells covering `[address, address + len)` into
    /// `pixels`, keyed by `offset + byte`.
    ///
    /// Equivalent to [`Presentation::detail`] per byte, but shaped for the
    /// range. Screen bytes walk a row at a time, hoisting the address
    /// arithmetic out of the byte loop and reducing the per-byte test to one
    /// `text_cells` bool; bytes outside the screen take one ordered range
    /// query per span, visiting retained glyphs instead of addresses.
    fn capture_detail_range<T>(
        &self,
        pixels: &mut SavedPixels<T>,
        offset: usize,
        address: u32,
        len: usize,
    ) {
        let start = u64::from(address);
        let end = start + len as u64;
        let has_offscreen = self.may_have_offscreen_detail(address, end);

        // Retained glyphs outside the framebuffer, over one address span.
        let offscreen_span = |pixels: &mut SavedPixels<T>, from: u64, to: u64| {
            if !has_offscreen || from >= to {
                return;
            }
            let (Ok(from), Ok(to)) = (u32::try_from(from), u32::try_from(to)) else {
                return;
            };
            for (key, cell) in self.offscreen.range(from, u64::from(to)) {
                pixels
                    .detail
                    .insert(offset + (key - address) as usize, cell);
            }
        };

        let screen_start = u64::from(self.base);
        let screen_end = screen_start + u64::from(self.row_bytes) * u64::from(self.height);
        offscreen_span(pixels, start, end.min(screen_start));
        offscreen_span(pixels, start.max(screen_end), end);

        let mut cursor = start.max(screen_start);
        let screen_end = end.min(screen_end);
        while cursor < screen_end {
            let row_offset = cursor - screen_start;
            let y = (row_offset / u64::from(self.row_bytes)) as u32;
            let x = (row_offset % u64::from(self.row_bytes)) as u32;
            let row_start = cursor - u64::from(x);
            if x >= self.width {
                // Row padding carries no cell; it can still hold a glyph.
                let next_row = (row_start + u64::from(self.row_bytes)).min(screen_end);
                offscreen_span(pixels, cursor, next_row);
                cursor = next_row;
                continue;
            }
            let run = (u64::from(self.width - x)).min(screen_end - cursor) as usize;
            let cell_base = (y * self.width + x) as usize;
            for index in self.text_cells[cell_base..cell_base + run]
                .iter()
                .enumerate()
                .filter_map(|(index, set)| set.then_some(index))
            {
                let byte = cursor + index as u64;
                if let Some(detail) = self.detail(byte as u32) {
                    pixels
                        .detail
                        .insert(offset + (byte - start) as usize, detail);
                }
            }
            cursor += run as u64;
        }
    }

    /// Prove a screen-row span has no retained outline coverage. Other
    /// layouts use the per-byte path, including padding and row crossings.
    fn plain_screen_row(&self, address: u32, len: usize) -> bool {
        if len == 0 {
            return true;
        }
        let Some(last) = u32::try_from(len - 1)
            .ok()
            .and_then(|n| address.checked_add(n))
        else {
            return false;
        };
        let (Some((x, y)), Some((_, last_y))) = (self.position(address), self.position(last))
        else {
            return false;
        };
        if y != last_y {
            return false;
        }
        let Some(length) = u32::try_from(len).ok() else {
            return false;
        };
        let Some(end_x) = x.checked_add(length) else {
            return false;
        };
        if end_x > self.width {
            return false;
        }
        if self.text_row_counts[y as usize] == 0 {
            return true;
        }
        let start = (y * self.width + x) as usize;
        !self.text_cells[start..start + len].iter().any(|&set| set)
    }

    /// Update ordinary framebuffer bytes without walking presentation state
    /// one cell at a time. The caller has already proved that this is a
    /// plain, single-row span with no source detail to transfer.
    pub(crate) fn can_sync_plain_screen_row(&self, address: u32, len: usize) -> bool {
        !self.cpu_drawing
            && self.cpu_recolor.is_none()
            && self.glyph.is_none()
            && self.plain_screen_row(address, len)
    }

    pub(crate) fn sync_plain_screen_row(&mut self, address: u32, bytes: &[u8]) {
        if !self.can_sync_plain_screen_row(address, bytes.len()) {
            return;
        }
        let Some((x, y)) = self.position(address) else {
            return;
        };
        let start = (y * self.width + x) as usize;
        let cells = start..start + bytes.len();
        if self.guest_values[cells.clone()] == *bytes {
            return;
        }
        self.changed(true);
        // One epoch for the row's tiles and one pass over each store: a mark
        // only ever asks whether a tile changed after it was taken.
        self.touch_screen_span(x, x + bytes.len() as u32 - 1, y);
        self.detail_cache.get_mut()[cells.clone()].fill(None);
        self.guest_values[cells].copy_from_slice(bytes);
    }

    /// Prove that the retained coverage over `[address, address + len)` is
    /// exactly what `pixels` recorded at `[offset, offset + len)`.
    ///
    /// The mirror of [`Presentation::capture_detail_range`] for restoration.
    /// The per-byte proof asks, for every byte, "does the snapshot hold a cell
    /// here, and does the screen agree?", which costs a hash probe, a division
    /// and a call even where neither side has ever held a glyph. Restored
    /// chrome is overwhelmingly background, so this walks the two sparse sides
    /// instead: screen bytes a row at a time, reducing an unchanged background
    /// byte to one `text_cells` bool, and bytes outside the screen by one
    /// ordered range query per span.
    ///
    /// Both sides are read on every call. No additional result or index is
    /// cached, so snapshot mutations need no new invalidation protocol.
    ///
    /// Returns `None` when the snapshot table's capacity exceeds eight times
    /// the span length, bounding rescans of large snapshots for tiny restores.
    /// Counting a table entry is cheaper than a hash probe plus per-byte
    /// coordinates, so equal capacity and span length is too restrictive for
    /// short rows inside a larger saved rectangle. This is a cost heuristic;
    /// the declined case keeps the caller's original proof.
    /// The bound is the table's **capacity**, not its length: walking a hash
    /// table costs a pass over its buckets, and `replace_range` and `clear`
    /// empty a table without returning its capacity, so a snapshot that once
    /// held a screenful of glyphs stays expensive to enumerate after it is
    /// emptied.
    ///
    /// Anything this cannot describe exactly answers `Some(false)` rather than
    /// claiming a proof. That only costs the caller its ordinary per-byte
    /// restore pass, which writes nothing where bytes and coverage agree.
    fn coverage_matches<T: Copy + Into<u16>>(
        &self,
        address: u32,
        len: usize,
        pixels: &SavedPixels<T>,
        offset: usize,
    ) -> Option<bool> {
        if pixels.detail.capacity() > len.saturating_mul(8) {
            return None;
        }
        let start = u64::from(address);
        let end = start + len as u64;

        // Count entries without following each Arc to its retained samples.
        // The destination walk below verifies every covered position against a
        // live, matching entry, so covered <= live entries <= all entries.
        let entries = pixels
            .detail
            .keys()
            .filter(|&&index| index >= offset && index - offset < len)
            .count();

        // Every position the screen still covers must be one of those, and
        // must still hold the same cell. Counting both sides is what proves
        // the snapshot holds nothing where the screen now holds nothing.
        let mut covered = 0usize;
        let has_offscreen = self.may_have_offscreen_detail(address, end);
        let offscreen_span = |from: u64, to: u64, covered: &mut usize| {
            if !has_offscreen || from >= to {
                return true;
            }
            // `to` is exclusive and may be one past the last address, which no
            // `u32` holds; the span's final address always is one. A span this
            // cannot express is reported as unproven, never as proven.
            let (Ok(first), Ok(last)) = (u32::try_from(from), u32::try_from(to - 1)) else {
                return false;
            };
            for (key, cell) in self.offscreen.range(first, u64::from(last) + 1) {
                let index = offset + (key - address) as usize;
                let value = pixels[index].into() as u8;
                if pixels
                    .detail
                    .get(&index)
                    .filter(|saved| saved.value == value)
                    != Some(&cell)
                {
                    return false;
                }
                *covered += 1;
            }
            true
        };

        let screen_start = u64::from(self.base);
        let screen_limit = screen_start + u64::from(self.row_bytes) * u64::from(self.height);
        if !offscreen_span(start, end.min(screen_start), &mut covered)
            || !offscreen_span(start.max(screen_limit), end, &mut covered)
        {
            return Some(false);
        }

        let mut cursor = start.max(screen_start);
        let screen_end = end.min(screen_limit);
        while cursor < screen_end {
            let row_offset = cursor - screen_start;
            let y = (row_offset / u64::from(self.row_bytes)) as u32;
            let x = (row_offset % u64::from(self.row_bytes)) as u32;
            let row_start = cursor - u64::from(x);
            if x >= self.width {
                // Row padding carries no cell; it can still hold a glyph.
                let next_row = (row_start + u64::from(self.row_bytes)).min(screen_end);
                if !offscreen_span(cursor, next_row, &mut covered) {
                    return Some(false);
                }
                cursor = next_row;
                continue;
            }
            let run = (u64::from(self.width - x)).min(screen_end - cursor) as usize;
            let cell_base = (y * self.width + x) as usize;
            for column in self.text_cells[cell_base..cell_base + run]
                .iter()
                .enumerate()
                .filter_map(|(column, set)| set.then_some(column))
            {
                let index = offset + (cursor + column as u64 - start) as usize;
                let value = pixels[index].into() as u8;
                let Some(cell) = pixels.detail.get(&index).filter(|cell| cell.value == value)
                else {
                    return Some(false);
                };
                if !self.screen_cell_matches(x + column as u32, y, cell) {
                    return Some(false);
                }
                covered += 1;
            }
            cursor += run as u64;
        }
        if covered == entries {
            return Some(true);
        }
        // A map may leave entries whose value no longer matches the saved
        // byte. If the cheap counts differ, retain the original filtered
        // count so these stale entries cannot change the proof's verdict.
        let retained = pixels
            .detail
            .iter()
            .filter(|&(index, cell)| {
                *index >= offset
                    && *index - offset < len
                    && cell.value == pixels[*index].into() as u8
            })
            .count();
        Some(covered == retained)
    }

    fn matches_detail(&self, address: u32, detail: Option<&Arc<DetailCell>>) -> bool {
        let Some((x, y)) = self.position(address) else {
            return self.offscreen.matches(address, detail.map(|cell| &**cell));
        };
        match detail {
            None => !self.text_cells[(y * self.width + x) as usize],
            Some(cell) => self.screen_cell_matches(x, y, cell),
        }
    }

    /// Calls `mismatch` with the offset of each byte in `[address, address +
    /// len)` for which `matches_detail(byte, None)` is false, in address
    /// order. Screen bytes are tested a row run at a time, so a row with no
    /// text cells costs one check rather than a call per byte.
    fn for_each_plain_mismatch(&self, address: u32, len: usize, mut mismatch: impl FnMut(usize)) {
        let mut offset = 0;
        while offset < len {
            let byte = address + offset as u32;
            let Some((x, y)) = self.position(byte) else {
                if !self.offscreen.matches(byte, None) {
                    mismatch(offset);
                }
                offset += 1;
                continue;
            };
            let run = ((self.width - x) as usize).min(len - offset);
            if self.text_row_counts[y as usize] != 0 {
                let start = (y * self.width + x) as usize;
                for (i, &text) in self.text_cells[start..start + run].iter().enumerate() {
                    if text {
                        mismatch(offset + i);
                    }
                }
            }
            offset += run;
        }
    }

    /// Whether the screen cell at `(x, y)` still carries exactly `cell`.
    ///
    /// The retained half of [`Presentation::matches_detail`], for a caller that
    /// already knows the position and so need not derive it from an address.
    fn screen_cell_matches(&self, x: u32, y: u32, cell: &Arc<DetailCell>) -> bool {
        if !self.text_cells[(y * self.width + x) as usize]
            || self.guest_values[(y * self.width + x) as usize] != cell.value
            || cell.indices.len() != (self.scale * self.scale) as usize
        {
            return false;
        }
        // A cached cell is exactly this cell's current state (`detail`
        // returns it as such), so comparing with it settles the question
        // either way. Snapshots taken each frame hold equal cells with new
        // identities, which would otherwise miss the pointer check and
        // compare every sample against the shared ink map.
        let cached = match self.detail_cache.borrow()[(y * self.width + x) as usize].as_ref() {
            Some(cached) if Arc::ptr_eq(cached, cell) => return true,
            Some(cached) => Some(**cached == **cell),
            None => None,
        };
        match cached {
            Some(false) => return false,
            Some(true) => {
                self.detail_cache.borrow_mut()[(y * self.width + x) as usize] = Some(cell.clone());
                return true;
            }
            None => {}
        }
        let index = (y * self.width + x) as usize;
        let samples = self.samples.get(index);
        let ink = self.samples.ink(index);
        for i in 0..(self.scale * self.scale) as usize {
            if samples.indices[i] != cell.indices[i] || ink.get(i).as_ref() != cell.ink.get(&i) {
                return false;
            }
        }
        // A redraw can create an equal cell with a new identity. Remember it
        // after comparing once, so idle frames do not repeat every ink lookup.
        self.detail_cache.borrow_mut()[(y * self.width + x) as usize] = Some(cell.clone());
        true
    }

    /// Whether a store of `cell.value` at `address`, followed by
    /// `put_detail(address, cell)`, may skip the store's presentation update.
    /// Outside text drawing, glyph capture and CPU recolor tracking, that
    /// update only clears the destination's text, and `put_detail` then
    /// replaces every part of the cell anyway: its value, text flag, samples,
    /// ink and cached detail (or the whole offscreen entry).
    fn detail_supersedes_store(&self, address: u32, cell: &Arc<DetailCell>) -> bool {
        !self.cpu_drawing
            && self.glyph.is_none()
            && !self.erasing_text
            && self.run_ink.is_empty()
            && (self.position(address).is_none()
                || cell.indices.len() == (self.scale * self.scale) as usize)
    }

    fn put_detail(&mut self, address: u32, cell: &Arc<DetailCell>) {
        if self.cpu_drawing {
            // A CPU memory copy supplies its own source coverage. It is not
            // evidence for a recoloring of the destination's previous text.
            if let Some(recolor) = self.cpu_recolor.as_mut() {
                recolor.invalidate();
            }
        } else {
            self.finish_cpu_recolor();
        }
        if self.matches_detail(address, Some(cell)) {
            match self.position(address) {
                Some((x, y)) => self.note_copied_cell((y * self.width + x) as usize, cell.dimmed),
                None => self.offscreen.retag(address),
            }
            return;
        }
        let position = self.position(address);
        self.changed(position.is_some());
        let Some((x, y)) = position else {
            self.include_offscreen_address(address);
            self.offscreen.insert(address, cell);
            return;
        };
        if cell.indices.len() != (self.scale * self.scale) as usize {
            return;
        }
        self.touch_screen(x, y);
        let index = (y * self.width + x) as usize;
        let palette = if self.depth == 8 {
            &self.palette
        } else {
            &self.direct_palettes[(x % self.bytes_per_pixel()) as usize]
        };
        let (samples, mut ink) = self.samples.ensure_with_ink(index);
        Self::set_text_cell(
            &mut self.text_cells,
            &mut self.text_cell_count,
            &mut self.text_row_counts,
            self.width,
            index,
            true,
        );
        self.detail_cache.get_mut()[index] = Some(cell.clone());
        self.guest_values[index] = cell.value;
        let len = (self.scale * self.scale) as usize;
        ink.clear();
        let mut mask = 0u16;
        for i in 0..len {
            samples.indices[i] = cell.indices[i];
            samples.rgb[i] = if let Some(held) = cell.ink.get(&i) {
                ink.set(i, held.clone());
                mask |= 1 << i;
                held.rgb(palette)
            } else {
                palette[cell.indices[i] as usize]
            };
        }
        self.ink_mask[index] = mask;
        self.note_copied_cell(index, cell.dimmed);
    }

    pub fn glyph_bounds(&self) -> Option<(i32, i32, i32, i32)> {
        let (g, h, v) = self.glyph.as_ref()?;
        let scale = self.scale as i32;
        Some((
            i32::from(*v) + g.top.div_euclid(scale),
            i32::from(*h) + g.left.div_euclid(scale),
            i32::from(*v) + (g.top + g.height + scale - 1).div_euclid(scale),
            i32::from(*h) + (g.left + g.width + scale - 1).div_euclid(scale),
        ))
    }

    /// Set one coverage cell, keeping `text_cell_count` in step with the
    /// true/false transitions. Repeated assignments must stay no-ops: the erase
    /// path below can revisit the same cell once per covered sample.
    ///
    /// The two coverage fields are passed separately so callers holding a
    /// `samples` borrow can still update coverage without a second whole-`self`
    /// borrow.
    fn set_text_cell(
        text_cells: &mut [bool],
        text_cell_count: &mut usize,
        text_row_counts: &mut [u32],
        width: u32,
        cell: usize,
        text: bool,
    ) {
        if text_cells[cell] != text {
            text_cells[cell] = text;
            let y = cell / width as usize;
            let row = &mut text_row_counts[y];
            if text {
                *text_cell_count += 1;
                *row += 1;
            } else {
                *text_cell_count -= 1;
                *row -= 1;
            }
            let width = width as usize;
            debug_assert_eq!(
                text_cells[y * width..(y + 1) * width]
                    .iter()
                    .filter(|&&text| text)
                    .count(),
                *row as usize,
                "text_row_counts must track text_cells"
            );
        }
    }

    fn prepare_text_cell(&mut self, x: u32, y: u32) {
        self.touch_screen(x, y);
        self.detail_cache.get_mut()[(y * self.width + x) as usize] = None;
        let cell = (y * self.width + x) as usize;
        self.forget_dim_coverage(cell);
        if !self.text_cells[cell] {
            let index = self.guest_values[cell];
            let color = self.palette_at(x)[index as usize];
            let samples = self.samples.ensure(cell);
            samples.indices.fill(index);
            samples.rgb.fill(color);
        }
        Self::set_text_cell(
            &mut self.text_cells,
            &mut self.text_cell_count,
            &mut self.text_row_counts,
            self.width,
            cell,
            true,
        );
    }

    /// The mask invariant: bits exactly mirror the ink map's keys.
    #[cfg(test)]
    fn ink_mask_matches_ink(&self) -> bool {
        let mut expected = vec![0u16; self.ink_mask.len()];
        for (cell, mask) in expected.iter_mut().enumerate() {
            *mask = self.samples.ink(cell).mask();
        }
        expected == self.ink_mask
    }

    /// The offscreen half of `write`, out of line: every screen byte a game
    /// draws passes through `write`, and few stores reach retained offscreen
    /// text.
    #[inline(never)]
    fn write_offscreen(&mut self, address: u32, value: u8) {
        if self.glyph.is_some() || self.offscreen.contains(address) {
            self.changed(false);
        }
        if self.glyph.is_some() {
            if let Some(mut cell) = self.offscreen.cell_mut(address) {
                cell.set_value(value);
            }
        } else if self.erasing_text {
            if let Some(&mask) = self.offscreen_run_ink.get(&address).filter(|&&mask| mask != 0) {
                if let Some(mut cell) = self.offscreen.cell_mut(address) {
                    cell.set_value(value);
                    for i in 0..cell.len() {
                        if mask & (1u16 << i) == 0 {
                            cell.set_index(i, value);
                            cell.remove_ink(i);
                        }
                    }
                }
            } else {
                self.offscreen.remove(address);
            }
        } else {
            self.offscreen.remove(address);
        }
    }

    /// Update retained offscreen glyph cells' underlying guest bytes over a
    /// contiguous offscreen span while a glyph is active, matching per-byte
    /// `write_offscreen`.
    pub(super) fn write_offscreen_glyph_span(&mut self, address: u32, bytes: &[u8]) -> bool {
        let end = u64::from(address) + bytes.len() as u64;
        let screen_end =
            u64::from(self.base) + u64::from(self.row_bytes) * u64::from(self.height);
        if bytes.is_empty()
            || self.glyph.is_none()
            || self.superseded_write.is_some()
            || end > u64::from(u32::MAX) + 1
            || !(end <= u64::from(self.base) || u64::from(address) >= screen_end)
        {
            return false;
        }
        self.changed_many(bytes.len() as u64, false);
        if self.may_have_offscreen_detail(address, end) {
            self.offscreen.set_glyph_values(address, bytes);
        }
        true
    }

    /// Invalidate the detail under a plain store of `len` bytes at
    /// `address`, exactly as `len` calls to `write` would, when the span lies
    /// wholly offscreen and no glyph or text erase is in progress, and
    /// report whether it did. Plain offscreen stores only drop cells, so a
    /// span erase drops them in one pass.
    pub(super) fn write_offscreen_span(&mut self, address: u32, len: usize) -> bool {
        let end = u64::from(address) + len as u64;
        let screen_end = u64::from(self.base) + u64::from(self.row_bytes) * u64::from(self.height);
        if len == 0
            || self.glyph.is_some()
            || self.erasing_text
            || !(end <= u64::from(self.base) || u64::from(address) >= screen_end)
        {
            return false;
        }
        // The first `write` consumes a superseded store, and skips its byte
        // if it lies in the span.
        let skipped = self
            .superseded_write
            .take()
            .filter(|&skip| skip >= address && u64::from(skip) < end);
        if !self.may_have_offscreen_detail(address, end) {
            return true;
        }
        let removed = match skipped {
            Some(skip) => {
                let before = self.offscreen.remove_range(address, u64::from(skip));
                self.offscreen.remove_range(skip + 1, end) | before
            }
            None => self.offscreen.remove_range(address, end),
        };
        if removed {
            self.changed(false);
        }
        true
    }

    pub fn write(&mut self, address: u32, value: u8) {
        if self.superseded_write.take() == Some(address) {
            return;
        }
        let Some((x, y)) = self.position(address) else {
            if self.glyph.is_none()
                && !self.may_have_offscreen_detail(address, u64::from(address) + 1)
            {
                return;
            }
            self.write_offscreen(address, value);
            return;
        };
        let cell = (y * self.width + x) as usize;
        if let Some(paint) = self.dimming_text {
            if self.text_cells[cell] && self.glyph.is_none() && self.depth == 8 {
                self.finish_cpu_recolor();
                let was = self.shows_dimmed_text(cell);
                let taken = self.take_dim_record(cell);
                self.sync_dimmed_row(cell, was);
                let record = match taken {
                    Some(record) => Some(record),
                    // A copy of dimmed text: dimming it again would dim it
                    // twice.
                    None if self.copied_dimmed.contains(&cell) => None,
                    None => {
                        let original = self.cell_samples(cell);
                        // Ink over a blend (text over text, or text an
                        // earlier paint dimmed and something else then
                        // changed) is not dimmed again, so blends never
                        // nest deeper than the text drawn.
                        let blended = original
                            .ink
                            .iter()
                            .any(|(_, held)| matches!(held.background, IndexedColor::Mix(..)));
                        (!blended).then(|| DimmedCell {
                            original,
                            cleared: Vec::new(),
                        })
                    }
                };
                if let Some(mut record) = record {
                    record.clear(paint.background, paint.cleared);
                    if record.coverage().count_ones() < 64 {
                        self.dim_text_cell(cell, x, y, value, paint.background, &record);
                        let was = self.shows_dimmed_text(cell);
                        self.dim_coverage.insert(cell, record);
                        self.sync_dimmed_row(cell, was);
                        return;
                    }
                }
                // Either the paints so far have cleared every bit of the
                // pattern tile, so no text is left in the guest, or the cell
                // cannot be redrawn from an undimmed copy: store the plain
                // guest pixel below, as before this treatment.
            }
        }
        if self.cpu_drawing && self.glyph.is_none() && !self.erasing_text {
            self.observe_cpu_recolor(address, self.guest_values[cell], value);
        } else {
            self.finish_cpu_recolor();
        }
        if self.glyph.is_some() {
            self.detail_cache.get_mut()[cell] = None;
            self.changed(true);
            // The logical mask can extend beyond the native glyph bounds.
            // Such cells still need their current background preserved.
            // (`prepare_text_cell` records the change for screen marks.)
            self.prepare_text_cell(x, y);
            self.guest_values[cell] = value;
            return;
        }
        if self.guest_values[cell] == value && !self.text_cells[cell] {
            // Same plain pixel: no cell state changes, so no screen mark
            // moves, and a plain cell holds no cached detail to clear.
            return;
        }
        self.touch_screen(x, y);
        self.changed(true);
        self.guest_values[cell] = value;
        if !self.text_cells[cell] {
            // Only text cells ever hold a cached detail cell (`detail` and
            // `put_detail` fill it for text cells, and a cell leaves text
            // only below, after clearing it), so a plain cell has nothing
            // to invalidate.
            // Ordinary game pixels stay indexed until presentation. Expanding
            // each intermediate framebuffer write to scale² RGB samples makes
            // software-rendered animation pay the text cost for every pixel.
            return;
        }
        self.clear_text_cell(cell, x, value);
    }

    /// Bulk-store plain on-screen bytes through `paste_plain_screen_run` when
    /// no per-byte mode (glyph rasterization, CPU recolor observation, text
    /// dimming, or a superseded byte) is active. Returns `false` so callers
    /// fall back to byte-at-a-time `write` for any range that crosses offscreen
    /// or row-padding addresses.
    fn write_plain_screen_bytes(&mut self, address: u32, bytes: &[u8]) -> bool {
        if bytes.is_empty()
            || self.superseded_write.is_some()
            || self.glyph.is_some()
            || self.erasing_text
            || self.cpu_drawing
            || self.dimming_text.is_some()
        {
            return false;
        }
        let end = u64::from(address).saturating_add(bytes.len() as u64);
        if end > u64::from(u32::MAX) + 1 {
            return false;
        }
        let Some(offset) = address.checked_sub(self.base) else {
            return false;
        };
        let screen_bytes = u64::from(self.row_bytes) * u64::from(self.height);
        if u64::from(offset) + bytes.len() as u64 > screen_bytes {
            return false;
        }
        let (mut x, mut y) = divide_row(offset, self.row_bytes, self.row_reciprocal);
        let single_row_visible = x < self.width && bytes.len() <= (self.width - x) as usize;
        if !single_row_visible && self.row_bytes != self.width {
            return false;
        }
        if self.cpu_recolor.is_some() {
            self.finish_cpu_recolor();
        }
        if single_row_visible {
            self.paste_plain_screen_run(x, y, bytes);
            return true;
        }
        let mut rest = bytes;
        while !rest.is_empty() {
            let take = rest.len().min((self.width - x) as usize);
            self.paste_plain_screen_run(x, y, &rest[..take]);
            rest = &rest[take..];
            x = 0;
            y += 1;
        }
        true
    }

    /// New text or a plain pixel in `cell` starts with no dimming paints
    /// behind it.
    fn forget_dim_coverage(&mut self, cell: usize) {
        if !self.has_dimmed_text() {
            return;
        }
        let was = self.shows_dimmed_text(cell);
        self.take_dim_record(cell);
        self.copied_dimmed.remove(&cell);
        self.sync_dimmed_row(cell, was);
    }

    /// Keep `dimmed_cells` in step after `cell`'s dimmed state may have
    /// changed from `was`.
    fn sync_dimmed_row(&mut self, cell: usize, was: bool) {
        let now = self.shows_dimmed_text(cell);
        if now != was {
            let width = self.width as usize;
            let (y, x) = (cell / width, cell % width);
            let word = &mut self.dimmed_cells[y * self.dimmed_words_per_row + x / 64];
            *word ^= 1 << (x % 64);
        }
    }

    /// Whether any screen cell among the `len` bytes from `address` shows
    /// dimmed text.
    pub(crate) fn has_dimmed_text_in(&self, address: u32, len: usize) -> bool {
        if !self.has_dimmed_text() || len == 0 {
            return false;
        }
        let Some((x0, y0)) = self.position(address) else {
            return false;
        };
        let (x1, y1) = self
            .position(address.saturating_add(len as u32 - 1))
            .unwrap_or((self.width - 1, self.height - 1));
        let width = self.width as usize;
        (y0..=y1).any(|y| {
            let from = if y == y0 { x0 as usize } else { 0 };
            let to = if y == y1 { x1 as usize } else { width - 1 };
            let row = &self.dimmed_cells[y as usize * self.dimmed_words_per_row..];
            (from / 64..=to / 64).any(|w| {
                let low = if w == from / 64 { from % 64 } else { 0 };
                let high = if w == to / 64 { to % 64 } else { 63 };
                let span = (u64::MAX >> (63 - high)) & (u64::MAX << low);
                row[w] & span != 0
            })
        })
    }

    /// Whether screen cell `cell` shows text dimmed by patBic paints.
    fn shows_dimmed_text(&self, cell: usize) -> bool {
        self.dim_coverage.contains_key(&cell) || self.copied_dimmed.contains(&cell)
    }

    /// Whether any screen cell shows dimmed text.
    pub(crate) fn has_dimmed_text(&self) -> bool {
        !self.dim_coverage.is_empty() || !self.copied_dimmed.is_empty()
    }

    /// Screen cell `cell` has just been given copied detail, changed or
    /// not, `dimmed` if it was taken from dimmed text: its own dimming
    /// record no longer describes it.
    fn note_copied_cell(&mut self, cell: usize, dimmed: bool) {
        if !dimmed && !self.has_dimmed_text() {
            return;
        }
        let recorded = self.dim_coverage.contains_key(&cell);
        let copied = self.copied_dimmed.contains(&cell);
        if !recorded && copied == dimmed {
            return;
        }
        let was = recorded || copied;
        self.take_dim_record(cell);
        if dimmed {
            self.copied_dimmed.insert(cell);
        } else {
            self.copied_dimmed.remove(&cell);
        }
        self.detail_cache.get_mut()[cell] = None;
        self.sync_dimmed_row(cell, was);
    }

    /// `note_copied_cell` for the screen byte at `address`; nothing for an
    /// address off the screen.
    pub(crate) fn note_copied_detail(&mut self, address: u32, dimmed: bool) {
        if let Some((x, y)) = self.position(address) {
            self.note_copied_cell((y * self.width + x) as usize, dimmed);
        }
    }

    /// Take the dimming record of the screen cell at `address` before the
    /// cell is recolored in place (see `MacMemoryBus::map_screen_byte`).
    fn take_current_dim_record(&mut self, address: u32) -> Option<(usize, DimmedCell)> {
        if self.dim_coverage.is_empty() {
            return None;
        }
        let (x, y) = self.position(address)?;
        let cell = (y * self.width + x) as usize;
        let was = self.shows_dimmed_text(cell);
        let record = self.take_dim_record(cell);
        self.sync_dimmed_row(cell, was);
        Some((cell, record?))
    }

    /// Give `cell`, just recolored in place by `map`, its dimming record
    /// recolored the same way, so a later paint dims the recolored text
    /// and keeps the recolored cleared colors, as the guest's pixels do.
    fn restore_mapped_dim_record(
        &mut self,
        cell: usize,
        mut record: DimmedCell,
        map: &mut impl FnMut(u8) -> u8,
    ) {
        for index in &mut record.original.indices {
            *index = map(*index);
        }
        for (_, held) in &mut record.original.ink {
            held.foreground = map(held.foreground);
            held.background.map(map);
        }
        for (index, _) in &mut record.cleared {
            *index = map(*index);
        }
        let was = self.shows_dimmed_text(cell);
        self.copied_dimmed.remove(&cell);
        self.detail_cache.get_mut()[cell] = None;
        self.dim_coverage.insert(cell, record);
        self.sync_dimmed_row(cell, was);
    }

    /// Remove and return `cell`'s dimming record.
    fn take_dim_record(&mut self, cell: usize) -> Option<DimmedCell> {
        if self.dim_coverage.is_empty() {
            return None;
        }
        let record = self.dim_coverage.remove(&cell)?;
        self.detail_cache.get_mut()[cell] = None;
        Some(record)
    }

    /// The samples and ink of screen cell `cell`.
    fn cell_samples(&mut self, cell: usize) -> CellSamples {
        let len = (self.scale * self.scale) as usize;
        let (samples, ink) = self.samples.get_mut_with_ink(cell);
        let ink = ink.view();
        let mut indices = [0; TILE_SAMPLES];
        indices[..len].copy_from_slice(&samples.indices[..len]);
        CellSamples {
            indices,
            ink: (0..len)
                .filter_map(|i| ink.get(i).map(|held| (i as u8, held)))
                .collect(),
        }
    }

    /// Store `value` in text cell `cell` under a patBic paint with a
    /// partial pattern, keeping its outline. The pattern clears whole guest
    /// pixels, which can remove every pixel of a stroke or dot narrower than
    /// its cells; the presented cell is instead `dimmed.original` with each
    /// sample mixed with the cleared colors in the proportions the paints
    /// so far leave (see `DimmedCell`).
    fn dim_text_cell(
        &mut self,
        cell: usize,
        x: u32,
        y: u32,
        value: u8,
        background: u8,
        dimmed: &DimmedCell,
    ) {
        self.detail_cache.get_mut()[cell] = None;
        self.touch_screen(x, y);
        self.changed(true);
        self.guest_values[cell] = value;
        let left = 64 - dimmed.coverage().count_ones();
        let share = (255 * left + 32) / 64;
        let cleared = dimmed.cleared_color();
        let palette = &self.palette;
        let (samples, mut ink) = self.samples.get_mut_with_ink(cell);
        let mut mask = 0u16;
        let original = &dimmed.original;
        let mut held_ink = original.ink.iter().peekable();
        for i in 0..(self.scale * self.scale) as usize {
            let index = original.indices[i];
            let held = match held_ink.next_if(|(sample, _)| usize::from(*sample) == i) {
                Some((_, held)) => dimmed_ink(held, &cleared, share),
                None => Ink {
                    foreground: index,
                    alpha: share,
                    background: cleared.clone(),
                },
            };
            if held.background == IndexedColor::Solid(held.foreground) {
                // The sample's color is the one it is cleared to.
                samples.rgb[i] = palette[usize::from(held.foreground)];
                samples.indices[i] = held.foreground;
                ink.remove(i);
                continue;
            }
            samples.indices[i] = background;
            samples.rgb[i] = held.rgb(palette);
            ink.set(i, held);
            mask |= 1 << i;
        }
        self.ink_mask[cell] = mask;
    }

    /// Replace the text at screen cell `cell` (column `x`) with plain
    /// `value`: the text half of `write`, shared with
    /// `sync_screen_row_over_text`.
    fn clear_text_cell(&mut self, cell: usize, x: u32, value: u8) {
        self.detail_cache.get_mut()[cell] = None;
        self.forget_dim_coverage(cell);
        Self::set_text_cell(
            &mut self.text_cells,
            &mut self.text_cell_count,
            &mut self.text_row_counts,
            self.width,
            cell,
            false,
        );
        let color = self.palette_at(x)[value as usize];
        let (samples, mut ink) = self.samples.get_mut_with_ink(cell);
        for i in 0..(self.scale * self.scale) as usize {
            let offset = cell * TILE_SAMPLES + i;
            // A following character's opaque background must not shave off
            // an outline overhang already painted by this same text run.
            if self.erasing_text && self.run_ink.contains(&offset) {
                Self::set_text_cell(
                    &mut self.text_cells,
                    &mut self.text_cell_count,
                    &mut self.text_row_counts,
                    self.width,
                    cell,
                    true,
                );
                continue;
            }
            if !self.run_ink.is_empty() {
                self.run_ink.remove(&offset);
            }
            let bit = 1u16 << i;
            if self.ink_mask[cell] & bit != 0 {
                ink.remove(i);
                self.ink_mask[cell] &= !bit;
            }
            samples.indices[i] = value;
            samples.rgb[i] = color;
        }
        if !self.text_cells[cell] {
            self.samples.release(cell);
        }
    }

    /// Whether `sync_screen_row_over_text` may stand in for one `write` per
    /// byte of a single screen-row span: no glyph capture, CPU drawing or
    /// recolor tracking, text erasing or text run in progress, each of which
    /// gives `write` per-byte behaviour.
    pub(crate) fn can_sync_screen_row_over_text(&self, address: u32, len: usize) -> bool {
        !self.cpu_drawing
            && self.cpu_recolor.is_none()
            && self.glyph.is_none()
            && !self.erasing_text
            && self.dimming_text.is_none()
            && self.run_ink.is_empty()
            && self.screen_row_span(address, len).is_some()
    }

    /// The first cell of a span within one screen row, if it is one.
    fn screen_row_span(&self, address: u32, len: usize) -> Option<usize> {
        let len = u32::try_from(len).ok()?;
        let len_minus_one = len.checked_sub(1)?;
        address.checked_add(len_minus_one)?;
        let (x, y) = self.position(address)?;
        let end_x = x.checked_add(len)?;
        (end_x <= self.width.min(self.row_bytes)).then_some((y * self.width + x) as usize)
    }

    /// Apply stored `bytes` at `address` exactly as one `write` per byte
    /// would, for a span `can_sync_screen_row_over_text` admits: unchanged
    /// plain cells stay put, changed plain cells take their value, and text
    /// cells are cleared to plain.
    pub(crate) fn sync_screen_row_over_text(&mut self, address: u32, bytes: &[u8]) {
        let Some((x, y)) = self.position(address) else {
            return;
        };
        let start = (y * self.width + x) as usize;
        for (i, &value) in bytes.iter().enumerate() {
            let cell = start + i;
            let cell_x = x + i as u32;
            if self.guest_values[cell] == value && !self.text_cells[cell] {
                continue;
            }
            self.touch_screen(cell_x, y);
            self.changed(true);
            self.guest_values[cell] = value;
            if self.text_cells[cell] {
                self.clear_text_cell(cell, cell_x, value);
            }
        }
    }

    /// Where a span of `len` bytes at `address` keeps its retained detail,
    /// for row copies: within one screen row, or wholly off the screen.
    fn detail_row_side(&self, address: u32, len: usize) -> Option<DetailRowSide> {
        if let Some(first) = self.screen_row_span(address, len) {
            return Some(DetailRowSide::Screen(first));
        }
        let end = u64::from(address) + len as u64;
        let screen_end = u64::from(self.base) + u64::from(self.row_bytes) * u64::from(self.height);
        (end <= u64::from(self.base) || u64::from(address) >= screen_end)
            .then_some(DetailRowSide::Offscreen)
    }

    /// Whether `capture_copied_detail` and `paste_copied_row` may stand in
    /// for copying the `len` bytes at `source` to `destination` a pixel at a
    /// time: each side is one screen-row span or lies wholly off the screen,
    /// a screen destination receives only full-size cells, and no glyph
    /// capture, CPU drawing or recolor tracking, text erasing or text run is
    /// in progress (each gives stores per-byte behaviour).
    fn can_bulk_copy_detail(&self) -> bool {
        !self.cpu_drawing
            && self.cpu_recolor.is_none()
            && self.glyph.is_none()
            && !self.erasing_text
            && self.run_ink.is_empty()
    }

    pub(crate) fn can_copy_detail_row(&self, source: u32, destination: u32, len: usize) -> bool {
        if !self.can_bulk_copy_detail() {
            return false;
        }
        let Some(destination_side) = self.detail_row_side(destination, len) else {
            return false;
        };
        let Some(source_side) = self.detail_row_side(source, len) else {
            return false;
        };
        match (destination_side, source_side) {
            (DetailRowSide::Screen(_), DetailRowSide::Offscreen) => {
                let end = u64::from(source) + len as u64;
                if !self.may_have_offscreen_detail(source, end) {
                    return true;
                }
                let samples = (self.scale * self.scale) as usize;
                self.offscreen.all_cells_have_len(source, end, samples)
            }
            _ => true,
        }
    }

    /// Whether `paste_copied_row` may stand in for storing `len` copied
    /// bytes at `destination` a pixel at a time: the span is one screen-row
    /// span or lies wholly off the screen, and no glyph capture, CPU drawing
    /// or recolor tracking, text erasing or text run is in progress. A
    /// screen destination also needs full-size cells.
    fn can_paste_copied_row(&self, destination: u32, len: usize) -> bool {
        self.can_bulk_copy_detail() && self.detail_row_side(destination, len).is_some()
    }

    /// Whether every copied cell for a span of `len` bytes to `destination`
    /// fits it: a screen destination takes only full-size cells.
    pub(crate) fn copied_cells_fit(
        &self,
        destination: u32,
        len: usize,
        cells: &[CopiedCell],
    ) -> bool {
        let samples = self.scale * self.scale;
        !matches!(
            self.detail_row_side(destination, len),
            Some(DetailRowSide::Screen(_))
        ) || cells.iter().all(|cell| u32::from(cell.len) == samples)
    }

    /// Snapshot the retained detail of a row copy's source spans (address,
    /// length), laid end to end, into `copied`, mapped through `table` as the copy maps
    /// the bytes. Taking every row first keeps overlapping copies (a scroll)
    /// reading the source as it was.
    pub(crate) fn capture_copied_detail(
        &self,
        sources: impl Iterator<Item = (u32, usize)>,
        table: Option<&[u8; 256]>,
        copied: &mut CopiedDetail,
    ) {
        copied.cells.clear();
        copied.inks.clear();
        if self.text_cell_count == 0 && self.offscreen_bounds.is_none() {
            return;
        }
        let map = |index: u8| table.map_or(index, |table| table[index as usize]);
        let push =
            |copied: &mut CopiedDetail, offset: usize, indices: &[u8], ink: ink::InkView<'_>| {
                let mut mapped = [0u8; TILE_SAMPLES];
                match table {
                    Some(table) => {
                        for (index, &source) in mapped.iter_mut().zip(indices) {
                            *index = table[source as usize];
                        }
                    }
                    None => mapped[..indices.len()].copy_from_slice(indices),
                }
                let block = ink.block().within(indices.len());
                let first = copied.inks.len();
                let block = if block.has_complex() {
                    // Blended ink keeps its full form, in the list.
                    for (sample, mut ink) in ink.iter() {
                        if sample < indices.len() {
                            ink.foreground = map(ink.foreground);
                            ink.background.map(&mut |index| map(index));
                            copied.inks.push((sample as u8, ink));
                        }
                    }
                    ink::CellInk::default()
                } else {
                    block.mapped(table)
                };
                copied.cells.push(CopiedCell {
                    offset: offset as u32,
                    len: indices.len() as u8,
                    indices: mapped,
                    inks: (copied.inks.len() - first) as u8,
                    block,
                    // Offscreen detail does not keep `DetailCell::dimmed`;
                    // screen cells set it below.
                    dimmed: false,
                });
            };
        let samples = (self.scale * self.scale) as usize;
        let mut base = 0;
        for (source, row_len) in sources {
            match self.detail_row_side(source, row_len) {
                Some(DetailRowSide::Screen(first)) => {
                    if self.text_row_counts[first / self.width as usize] != 0 {
                        for i in 0..row_len {
                            let cell = first + i;
                            if self.text_cells[cell] {
                                push(
                                    copied,
                                    base + i,
                                    &self.samples.get(cell).indices[..samples],
                                    self.samples.ink(cell),
                                );
                                if self.shows_dimmed_text(cell) {
                                    if let Some(pushed) = copied.cells.last_mut() {
                                        pushed.dimmed = true;
                                    }
                                }
                            }
                        }
                    }
                }
                Some(DetailRowSide::Offscreen) => {
                    if self.may_have_offscreen_detail(source, u64::from(source) + row_len as u64) {
                        self.offscreen.visit_cells(source, row_len, |i, cell| {
                            push(copied, base + i, cell.indices(), cell.ink());
                        });
                    }
                }
                None => {}
            }
            base += row_len;
        }
    }

    /// Finish one destination row of a row copy exactly as the per-pixel
    /// copy would, after its bytes `values` are stored: a byte with a copied
    /// cell (`cells`, offsets counted from `first`, their ink in order in
    /// `inks`) takes that cell as `put_detail` would, leaving an identical
    /// destination untouched; any other byte is a plain store, as `write`
    /// would make it. The cells' ink is moved out of `inks`.
    /// Store and paste each destination span of a copy in order: its bytes
    /// (`pixels` laid end to end, mapped through `palette`) go to guest
    /// memory through `store`, then its cells from `copied` are pasted.
    /// Leaves `copied` empty.
    fn paste_copied_spans(
        &mut self,
        spans: impl Iterator<Item = (u32, usize)>,
        pixels: &[u8],
        palette: Option<&[u8; 256]>,
        copied: &mut CopiedDetail,
        store: &mut impl FnMut(u32, &[u8]),
    ) {
        let palette = palette.filter(|table| {
            table
                .iter()
                .enumerate()
                .any(|(index, &mapped)| usize::from(mapped) != index)
        });
        let mut row = Vec::new();
        let (mut first, mut next_cell, mut next_ink) = (0, 0, 0);
        let has_copied_cells = !copied.cells.is_empty();
        for (destination, len) in spans {
            let slice = &pixels[first..first + len];
            let bytes: &[u8] = if let Some(palette) = palette {
                row.clear();
                row.extend(slice.iter().map(|&pixel| palette[pixel as usize]));
                &row
            } else {
                slice
            };
            store(destination, bytes);
            if has_copied_cells {
                let end = (first + len) as u32;
                let cell_end = next_cell
                    + copied.cells[next_cell..].partition_point(|cell| cell.offset < end);
                let ink_end = next_ink
                    + copied.cells[next_cell..cell_end]
                        .iter()
                        .map(|cell| usize::from(cell.inks))
                        .sum::<usize>();
                self.paste_copied_row(
                    destination,
                    bytes,
                    first,
                    &copied.cells[next_cell..cell_end],
                    &mut copied.inks[next_ink..ink_end],
                );
                (next_cell, next_ink) = (cell_end, ink_end);
            } else {
                self.paste_copied_row(destination, bytes, first, &[], &mut []);
            }
            first += len;
        }
        copied.cells.clear();
        copied.inks.clear();
    }

    fn paste_copied_row(
        &mut self,
        destination: u32,
        values: &[u8],
        first: usize,
        cells: &[CopiedCell],
        inks: &mut [(u8, Ink)],
    ) {
        match self.detail_row_side(destination, values.len()) {
            Some(DetailRowSide::Screen(_)) => {
                self.paste_screen_row(destination, values, first, cells, inks)
            }
            Some(DetailRowSide::Offscreen) => {
                self.paste_offscreen_row(destination, values, first, cells, inks)
            }
            None => {}
        }
    }

    fn paste_screen_row(
        &mut self,
        destination: u32,
        values: &[u8],
        first: usize,
        cells: &[CopiedCell],
        inks: &mut [(u8, Ink)],
    ) {
        let Some((x0, y)) = self.position(destination) else {
            return;
        };
        let samples = (self.scale * self.scale) as usize;
        let mut cells = cells.iter().peekable();
        let mut inks = inks;
        let mut i = 0;
        while i < values.len() {
            // The bytes up to the next copied cell carry no text: store them
            // a run at a time.
            let run_end = cells.peek().map_or(values.len(), |copied| {
                (copied.offset as usize)
                    .saturating_sub(first)
                    .clamp(i, values.len())
            });
            if i < run_end {
                self.paste_plain_screen_run(x0 + i as u32, y, &values[i..run_end]);
                i = run_end;
                continue;
            }
            let value = values[i];
            let x = x0 + i as u32;
            let cell = (y * self.width + x) as usize;
            let Some(copied) = cells.next_if(|copied| copied.offset as usize == first + i) else {
                self.paste_plain_screen_run(x, y, &values[i..=i]);
                i += 1;
                continue;
            };
            i += 1;
            let (ink, rest) = std::mem::take(&mut inks).split_at_mut(usize::from(copied.inks));
            inks = rest;
            debug_assert_eq!(usize::from(copied.len), samples);
            // Unblended ink travels as a packed block; blended ink as a list.
            let listed = !ink.is_empty();
            let mut mask = copied.block.mask();
            for (sample, _) in ink.iter() {
                mask |= 1 << sample;
            }
            // Unchanged when the value, indices and ink already match, as
            // `put_detail`'s comparison would find.
            if self.text_cells[cell]
                && self.guest_values[cell] == value
                && self.ink_mask[cell] == mask
                && self.samples.get(cell).indices[..samples] == copied.indices[..samples]
                && if listed {
                    self.samples.ink(cell).eq_list(ink)
                } else {
                    self.samples.ink(cell).block().same_as(&copied.block)
                }
            {
                self.note_copied_cell(cell, copied.dimmed);
                continue;
            }
            self.changed(true);
            self.touch_screen(x, y);
            let palette = if self.depth == 8 {
                &self.palette
            } else {
                &self.direct_palettes[(x % self.bytes_per_pixel()) as usize]
            };
            let (tile, mut held) = self.samples.ensure_with_ink(cell);
            Self::set_text_cell(
                &mut self.text_cells,
                &mut self.text_cell_count,
                &mut self.text_row_counts,
                self.width,
                cell,
                true,
            );
            self.detail_cache.get_mut()[cell] = None;
            self.guest_values[cell] = value;
            tile.indices[..samples].copy_from_slice(&copied.indices[..samples]);
            for (rgb, &index) in tile.rgb[..samples]
                .iter_mut()
                .zip(&copied.indices[..samples])
            {
                *rgb = palette[index as usize];
            }
            if listed {
                held.clear();
                for (sample, ink) in ink.iter_mut() {
                    tile.rgb[usize::from(*sample)] = ink.rgb(palette);
                    held.set(usize::from(*sample), offscreen::take_ink(ink));
                }
            } else {
                held.assign(&copied.block);
                for sample in copied.block.samples() {
                    tile.rgb[sample] = copied.block.rgb(sample, palette);
                }
            }
            self.ink_mask[cell] = mask;
            self.note_copied_cell(cell, copied.dimmed);
        }
    }

    /// Store plain bytes onto one screen row exactly as a store per byte
    /// would: an unchanged plain cell stays put, a changed one takes its value,
    /// and a text cell is cleared to plain. One pass finds the first byte with
    /// work to do, so a run over an unchanged destination ends there. From that
    /// byte on, a long run without text cells, the usual case for sprites and
    /// chrome, is recorded with one change and one touch of the tiles between
    /// its first and last changed byte (a tile in between counts as changed,
    /// which only makes an unchanged-since check more conservative).
    fn paste_plain_screen_run(&mut self, x0: u32, y: u32, values: &[u8]) {
        if values.is_empty() {
            return;
        }
        let start = (y * self.width + x0) as usize;
        let end = start + values.len();
        let row_has_text = self.text_row_counts[y as usize] != 0;
        if !row_has_text && values.len() <= PLAIN_RUN_MIN {
            let held = &mut self.guest_values[start..end];
            let unchanged = match values.len() {
                1 => held[0] == values[0],
                2 => {
                    u16::from_ne_bytes([held[0], held[1]])
                        == u16::from_ne_bytes([values[0], values[1]])
                }
                4 => {
                    u32::from_ne_bytes([held[0], held[1], held[2], held[3]])
                        == u32::from_ne_bytes([values[0], values[1], values[2], values[3]])
                }
                8 => {
                    let a: [u8; 8] = held.try_into().unwrap();
                    let b: [u8; 8] = values.try_into().unwrap();
                    u64::from_ne_bytes(a) == u64::from_ne_bytes(b)
                }
                _ => held == values,
            };
            if unchanged {
                return;
            }
            let last_x = x0 + values.len() as u32 - 1;
            if x0 / SCREEN_TILE == last_x / SCREEN_TILE {
                match values.len() {
                    1 => held[0] = values[0],
                    2 => held.copy_from_slice(&[values[0], values[1]]),
                    4 => held.copy_from_slice(&[values[0], values[1], values[2], values[3]]),
                    8 => {
                        let b: [u8; 8] = values.try_into().unwrap();
                        held.copy_from_slice(&b);
                    }
                    _ => held.copy_from_slice(values),
                }
                self.touch_screen(x0, y);
                self.changed(true);
                return;
            }
            let first = held
                .iter()
                .zip(values)
                .position(|(a, b)| a != b)
                .unwrap();
            let last = held
                .iter()
                .zip(values)
                .rposition(|(a, b)| a != b)
                .unwrap();
            held[first..=last].copy_from_slice(&values[first..=last]);
            self.touch_screen_span(x0 + first as u32, x0 + last as u32, y);
            self.changed(true);
            return;
        }
        // Short runs (the gaps between glyph cells in a line of text) cost
        // less a byte at a time than the run setup below.
        let first = if values.len() < PLAIN_RUN_MIN {
            0
        } else {
            let held = &self.guest_values[start..end];
            let first = if row_has_text {
                first_plain_store(held, &self.text_cells[start..end], values)
            } else {
                first_plain_diff(held, values)
            };
            let Some(first) = first else {
                return;
            };
            first
        };
        let values = &values[first..];
        let (x0, start) = (x0 + first as u32, start + first);
        if values.len() < PLAIN_RUN_MIN
            || (row_has_text && self.text_cells[start..end].iter().any(|&text| text))
        {
            for (i, &value) in values.iter().enumerate() {
                let cell = start + i;
                let has_text = row_has_text && self.text_cells[cell];
                if self.guest_values[cell] == value && !has_text {
                    continue;
                }
                let x = x0 + i as u32;
                self.touch_screen(x, y);
                self.changed(true);
                self.guest_values[cell] = value;
                if has_text {
                    self.clear_text_cell(cell, x, value);
                }
            }
            return;
        }
        // No text from here on, and the first byte differs.
        let held = &self.guest_values[start..end];
        let last = last_plain_diff(held, values);
        self.changed(true);
        self.touch_screen_span(x0, x0 + last as u32, y);
        self.guest_values[start..=start + last].copy_from_slice(&values[..=last]);
    }

    fn paste_offscreen_row(
        &mut self,
        destination: u32,
        values: &[u8],
        first: usize,
        cells: &[CopiedCell],
        inks: &mut [(u8, Ink)],
    ) {
        let end = u64::from(destination) + values.len() as u64;
        let mut changed = false;
        // Plain bytes only drop the cells under them, a run at a time.
        let mut plain_from = destination;
        let mut inks = inks;
        for copied in cells {
            let address = destination + (copied.offset as usize - first) as u32;
            if plain_from < address
                && self.may_have_offscreen_detail(plain_from, u64::from(address))
            {
                changed |= self.offscreen.remove_range(plain_from, u64::from(address));
            }
            plain_from = address + 1;
            let (ink, rest) = std::mem::take(&mut inks).split_at_mut(usize::from(copied.inks));
            inks = rest;
            let value = values[copied.offset as usize - first];
            let indices = &copied.indices[..usize::from(copied.len)];
            let stored = if ink.is_empty() {
                self.offscreen
                    .store_block(address, value, indices, &copied.block)
            } else {
                self.offscreen.store_parts(address, value, indices, ink)
            };
            if stored {
                changed = true;
                self.include_offscreen_address(address);
            }
        }
        if u64::from(plain_from) < end && self.may_have_offscreen_detail(plain_from, end) {
            changed |= self.offscreen.remove_range(plain_from, end);
        }
        if changed {
            self.changed(false);
        }
    }

    /// Called for every visible glyph cell, including cells with zero 1x ink.
    /// QuickDraw has already applied both the visibility and clipping regions.
    pub fn glyph_pixel(&mut self, address: u32, x: i16, y: i16, foreground: u8, background: u8) {
        let position = self.position(address);
        self.changed(position.is_some() && self.glyph.is_some());
        let Some((px, py)) = position else {
            if self.glyph.is_none() {
                return;
            }
            self.include_offscreen_address(address);
            let Some((glyph, h, v)) = &self.glyph else {
                return;
            };
            let mut cell = self.offscreen.cell_mut_or_insert(
                address,
                background,
                (self.scale * self.scale) as usize,
            );
            paint_offscreen_glyph_cell(
                &mut cell,
                (glyph, *h, *v),
                self.scale,
                (x, y, foreground),
                (self.in_text_run, &mut self.offscreen_run_ink, address),
            );
            return;
        };
        if self.glyph.is_none() {
            return;
        }
        self.prepare_text_cell(px, py);
        let (glyph, h, v) = self.glyph.as_ref().unwrap();
        let lane = (px % self.bytes_per_pixel()) as usize;
        let palette = if self.depth == 8 {
            &self.palette
        } else {
            &self.direct_palettes[lane]
        };
        let color = palette[foreground as usize];
        let (samples, mut cell_ink) = self
            .samples
            .get_mut_with_ink((py * self.width + px) as usize);
        for sy in 0..self.scale {
            for sx in 0..self.scale {
                let gx =
                    (i32::from(x) - i32::from(*h)) * self.scale as i32 + sx as i32 - glyph.left;
                let gy = (i32::from(y) - i32::from(*v)) * self.scale as i32 + sy as i32 - glyph.top;
                if gx < 0 || gy < 0 || gx >= glyph.width || gy >= glyph.height {
                    continue;
                }
                let alpha = u32::from(glyph.pixels[(gy * glyph.width + gx) as usize]);
                if alpha == 0 {
                    continue;
                }
                let offset = (py * self.width + px) as usize * TILE_SAMPLES
                    + (sy * self.scale + sx) as usize;
                if self.in_text_run {
                    self.run_ink.insert(offset);
                }
                let sample = (sy * self.scale + sx) as usize;
                let ink_cell = (py * self.width + px) as usize;
                let bit = 1u16 << sample;
                if alpha == 255 {
                    samples.rgb[sample] = color;
                    if self.ink_mask[ink_cell] & bit != 0 {
                        cell_ink.remove(sample);
                        self.ink_mask[ink_cell] &= !bit;
                    }
                    samples.indices[sample] = foreground;
                    continue;
                }
                self.ink_mask[ink_cell] |= bit;
                // Inside Macintosh I, "Transfer Modes": srcOr forces source
                // ink on and leaves other bits alone; repeated ink is idempotent.
                // Retain coverage rather than
                // repeatedly blending the same ink into its own antialiased edge.
                let background = samples.indices[sample];
                let mut rgb = [0; 3];
                cell_ink.update(
                    sample,
                    || Ink {
                        foreground,
                        alpha: 0,
                        background: IndexedColor::Solid(background),
                    },
                    |ink| {
                        if ink.foreground != foreground {
                            let previous = std::mem::replace(
                                ink,
                                Ink {
                                    foreground,
                                    alpha: 0,
                                    background: IndexedColor::Solid(0),
                                },
                            );
                            ink.background = previous
                                .background
                                .over(previous.foreground, previous.alpha);
                        }
                        ink.alpha = ink.alpha.max(alpha);
                        rgb = ink.rgb(palette);
                    },
                );
                samples.rgb[sample] = rgb;
            }
        }
    }

    /// Whether `[address, address + len)` is a wholly offscreen, non-wrapping
    /// span with an active glyph and no pending superseded write, so outline
    /// painting and 8bpp glyph stores can run in one offscreen pass.
    pub(super) fn can_paint_and_write_offscreen_glyph_span(
        &self,
        address: u32,
        len: usize,
    ) -> bool {
        let end = u64::from(address) + len as u64;
        let screen_end = u64::from(self.base) + u64::from(self.row_bytes) * u64::from(self.height);
        len > 0
            && self.glyph.is_some()
            && self.superseded_write.is_none()
            && end <= 1 << 32
            && (end <= u64::from(self.base) || u64::from(address) >= screen_end)
    }

    /// Fused `glyph_span` + per-written-pixel `write_offscreen` for an 8bpp
    /// (`lanes == 1`) wholly offscreen glyph row. Callers must first verify
    /// [`Self::can_paint_and_write_offscreen_glyph_span`].
    #[allow(clippy::too_many_arguments)]
    pub(super) fn glyph_span_and_write_offscreen_8bpp(
        &mut self,
        address: u32,
        (x0, y): (i16, i16),
        foreground: u8,
        backgrounds: &[u8],
        stored: &[u8],
        written_values: &[u8],
        written_threshold: u8,
        written_count: usize,
    ) {
        self.changed_many((backgrounds.len() + written_count) as u64, false);
        self.include_offscreen_span(address, backgrounds.len());
        let Some((glyph, h, v)) = &self.glyph else {
            return;
        };
        let scale = self.scale;
        let samples = (scale * scale) as usize;
        let in_text_run = self.in_text_run;
        let run_ink = &mut self.offscreen_run_ink;
        let rows = GlyphRowSamples::new((glyph, *h, *v), scale, y);
        let covered = rows.covered_pixel_range(x0, backgrounds.len());
        let fg = [foreground];
        self.offscreen.paint_glyph_span(
            address,
            x0,
            &rows,
            covered,
            backgrounds,
            samples,
            1,
            &fg,
            stored,
            Some((written_values, written_threshold)),
            in_text_run,
            run_ink,
        );
    }

    /// `glyph_pixel` for a run of consecutive guest pixels of `lanes` bytes
    /// each, starting at `address` (pixel `x0`, row `y`): byte `i` is lane
    /// `i % lanes` of pixel `x0 + i / lanes`, with foreground byte
    /// `foreground[i % lanes]` over `backgrounds[i]`. An offscreen run marks
    /// its pages once and looks each chunk up once; a run touching the
    /// screen takes the per-pixel path.
    pub(crate) fn glyph_span(
        &mut self,
        address: u32,
        (x0, y): (i16, i16),
        lanes: usize,
        foreground: &[u8],
        backgrounds: &[u8],
        stored: &[u8],
    ) {
        let end = u64::from(address) + backgrounds.len() as u64;
        let screen_end = u64::from(self.base) + u64::from(self.row_bytes) * u64::from(self.height);
        let offscreen = end <= u64::from(self.base) || u64::from(address) >= screen_end;
        if backgrounds.is_empty() || self.glyph.is_none() || !offscreen || end > 1 << 32 {
            for (i, &background) in backgrounds.iter().enumerate() {
                let x = x0.wrapping_add((i / lanes) as i16);
                self.glyph_pixel(address + i as u32, x, y, foreground[i % lanes], background);
            }
            return;
        }
        self.changed_many(backgrounds.len() as u64, false);
        self.include_offscreen_span(address, backgrounds.len());
        let Some((glyph, h, v)) = &self.glyph else {
            return;
        };
        let scale = self.scale;
        let samples = (scale * scale) as usize;
        let in_text_run = self.in_text_run;
        let run_ink = &mut self.offscreen_run_ink;
        // A pixel the glyph leaves uncovered keeps a blank cell only where
        // the bitmap glyph may store to it: the cell then holds the
        // background the store must not show. Elsewhere a blank cell would
        // show exactly the unchanged byte, so none is made.
        let rows = GlyphRowSamples::new((glyph, *h, *v), scale, y);
        let pixel_count = backgrounds.len().div_ceil(lanes);
        let covered = rows.covered_pixel_range(x0, pixel_count);
        self.offscreen.paint_glyph_span(
            address,
            x0,
            &rows,
            covered,
            backgrounds,
            samples,
            lanes,
            foreground,
            stored,
            None,
            in_text_run,
            run_ink,
        );
    }

    /// `include_offscreen_address` for every byte of `[address, address +
    /// len)`, which must not wrap: once per page, at the span's first byte in
    /// it, which is where the per-byte calls would first reach the page.
    fn include_offscreen_span(&mut self, address: u32, len: usize) {
        let last = address + (len as u32 - 1);
        let mut at = address;
        loop {
            self.include_offscreen_address(at);
            let next_page = (u64::from(at) >> STORE_FILTER_PAGE_SHIFT) + 1;
            let next = next_page << STORE_FILTER_PAGE_SHIFT;
            if next > u64::from(last) {
                break;
            }
            at = next as u32;
        }
        self.include_offscreen_address(last);
    }
}

/// Branchlessly classify 8 little-endian coverage bytes in `val` into
/// `(full_mask, partial_mask)`: bit `i` of `full_mask` is set iff byte `i`
/// is 255; bit `i` of `partial_mask` is set iff byte `i` is in `1..=254`.
#[inline(always)]
fn classify_u64_le(val: u64) -> (u8, u8) {
    const LO7: u64 = 0x7F7F_7F7F_7F7F_7F7F;
    const HI1: u64 = 0x8080_8080_8080_8080;
    const PACK: u64 = 0x0002_0408_1020_4081;
    let nz_bits = (((val & LO7).wrapping_add(LO7)) | val) & HI1;
    let nval = !val;
    let ff_bits = !(((nval & LO7).wrapping_add(LO7)) | nval) & HI1;
    let nz = (nz_bits.wrapping_mul(PACK) >> 56) as u8;
    let ff = (ff_bits.wrapping_mul(PACK) >> 56) as u8;
    (ff, nz & !ff)
}

/// Paint the glyph's coverage for guest pixel (`x`, `y`) into one offscreen
/// cell: the offscreen half of `Presentation::glyph_pixel`, shared with the
/// span form. Opaque runs record each inked sample in `run_ink`.
fn paint_offscreen_glyph_cell(
    cell: &mut offscreen::OffscreenCellMut<'_>,
    (glyph, h, v): (&OutlineGlyph, i16, i16),
    scale: u32,
    (x, y, foreground): (i16, i16, u8),
    (in_text_run, run_ink, address): (bool, &mut OffscreenRunInk, u32),
) {
    let mut alphas = [0u8; TILE_SAMPLES];
    let (full, partial) = GlyphRowSamples::new((glyph, h, v), scale, y).read_cell_into(x, &mut alphas);
    let mask = full | partial;
    if mask != 0 {
        if in_text_run {
            *run_ink.entry(address).or_insert(0) |= mask;
        }
        cell.paint_glyph_classified(full, partial, &alphas, foreground);
    }
}

/// The glyph's sample rows under guest row `y`, found once for a run of
/// pixels along the row; `read_cell_into` reads each pixel's coverage from
/// them.
pub(super) struct GlyphRowSamples<'a> {
    glyph: &'a OutlineGlyph,
    h: i16,
    scale: usize,
    /// Each sample row's glyph row, empty where the glyph has none.
    rows: [&'a [u8]; 4],
    any_row: bool,
    all_rows: bool,
}

impl<'a> GlyphRowSamples<'a> {
    #[inline]
    fn new((glyph, h, v): (&'a OutlineGlyph, i16, i16), scale: u32, y: i16) -> Self {
        let scale = scale as usize;
        assert!(scale * scale <= TILE_SAMPLES, "cell samples exceed a tile");
        let gy0 = (i32::from(y) - i32::from(v)) * scale as i32 - glyph.top;
        let mut rows: [&[u8]; 4] = [&[]; 4];
        let mut any_row = false;
        let mut all_rows = true;
        for (sy, row) in rows[..scale].iter_mut().enumerate() {
            let gy = gy0 + sy as i32;
            if gy >= 0 && gy < glyph.height {
                *row = &glyph.pixels[(gy * glyph.width) as usize..][..glyph.width as usize];
                any_row = true;
            } else {
                all_rows = false;
            }
        }
        Self {
            glyph,
            h,
            scale,
            rows,
            any_row,
            all_rows,
        }
    }

    /// The sub-range of pixel offsets `0..count` (starting at `x0`) whose
    /// glyph column interval overlaps `[0, glyph.width)` on a non-empty row.
    /// Pixels outside this range are guaranteed uncovered.
    #[inline]
    fn covered_pixel_range(&self, x0: i16, count: usize) -> std::ops::Range<usize> {
        if !self.any_row || count == 0 || self.glyph.width <= 0 {
            return 0..0;
        }
        if i64::from(x0) + count as i64 > i64::from(i16::MAX) + 1 {
            return 0..count;
        }
        let scale = self.scale as i64;
        let base_gx = (i64::from(x0) - i64::from(self.h)) * scale - i64::from(self.glyph.left);
        let width = i64::from(self.glyph.width);
        if base_gx >= width {
            return 0..0;
        }
        let start = if base_gx < 0 {
            ((-base_gx) / scale).min(count as i64) as usize
        } else {
            0
        };
        let end = ((width - base_gx + scale - 1) / scale).clamp(start as i64, count as i64) as usize;
        start..end
    }

    /// Read pixel `x`'s coverage into `alphas` (only guaranteed populated for
    /// lanes set in `partial`) and return `(full_mask, partial_mask)`.
    #[inline(always)]
    pub(super) fn read_cell_into(&self, x: i16, alphas: &mut [u8; TILE_SAMPLES]) -> (u16, u16) {
        let scale = self.scale;
        let width = self.glyph.width;
        let gx0 = (i32::from(x) - i32::from(self.h)) * scale as i32 - self.glyph.left;
        if !self.any_row || gx0 + scale as i32 <= 0 || gx0 >= width {
            return (0, 0);
        }
        if gx0 >= 0 && gx0 + scale as i32 <= width {
            let gx0 = gx0 as usize;
            if scale == 4 {
                let (r0, r1, r2, r3) = if self.all_rows {
                    (
                        u32::from_le_bytes(self.rows[0][gx0..gx0 + 4].try_into().unwrap()),
                        u32::from_le_bytes(self.rows[1][gx0..gx0 + 4].try_into().unwrap()),
                        u32::from_le_bytes(self.rows[2][gx0..gx0 + 4].try_into().unwrap()),
                        u32::from_le_bytes(self.rows[3][gx0..gx0 + 4].try_into().unwrap()),
                    )
                } else {
                    (
                        if self.rows[0].is_empty() {
                            0
                        } else {
                            u32::from_le_bytes(self.rows[0][gx0..gx0 + 4].try_into().unwrap())
                        },
                        if self.rows[1].is_empty() {
                            0
                        } else {
                            u32::from_le_bytes(self.rows[1][gx0..gx0 + 4].try_into().unwrap())
                        },
                        if self.rows[2].is_empty() {
                            0
                        } else {
                            u32::from_le_bytes(self.rows[2][gx0..gx0 + 4].try_into().unwrap())
                        },
                        if self.rows[3].is_empty() {
                            0
                        } else {
                            u32::from_le_bytes(self.rows[3][gx0..gx0 + 4].try_into().unwrap())
                        },
                    )
                };
                let lo = u64::from(r0) | (u64::from(r1) << 32);
                let hi = u64::from(r2) | (u64::from(r3) << 32);
                if (lo | hi) == 0 {
                    return (0, 0);
                }
                let (f_lo, p_lo) = classify_u64_le(lo);
                let (f_hi, p_hi) = classify_u64_le(hi);
                let full = u16::from(f_lo) | (u16::from(f_hi) << 8);
                let partial = u16::from(p_lo) | (u16::from(p_hi) << 8);
                if partial != 0 {
                    alphas[..8].copy_from_slice(&lo.to_le_bytes());
                    alphas[8..16].copy_from_slice(&hi.to_le_bytes());
                }
                return (full, partial);
            }
            let mut full = 0u16;
            let mut partial = 0u16;
            for (sy, row) in self.rows[..scale].iter().enumerate() {
                if row.is_empty() {
                    continue;
                }
                let base = sy * scale;
                for sx in 0..scale {
                    let a = row[gx0 + sx];
                    if a == 255 {
                        full |= 1u16 << (base + sx);
                    } else if a != 0 {
                        partial |= 1u16 << (base + sx);
                        alphas[base + sx] = a;
                    }
                }
            }
            return (full, partial);
        }
        let mut full = 0u16;
        let mut partial = 0u16;
        for (sy, row) in self.rows[..scale].iter().enumerate() {
            if row.is_empty() {
                continue;
            }
            let base = sy * scale;
            for sx in 0..scale {
                let gx = gx0 + sx as i32;
                if gx >= 0 && gx < width {
                    let a = row[gx as usize];
                    if a == 255 {
                        full |= 1u16 << (base + sx);
                    } else if a != 0 {
                        partial |= 1u16 << (base + sx);
                        alphas[base + sx] = a;
                    }
                }
            }
        }
        (full, partial)
    }

    /// The coverage of pixel `x`, one sample per entry, or `None` when the
    /// glyph leaves it uncovered.
    #[cfg(test)]
    fn cell(&self, x: i16) -> Option<[u8; TILE_SAMPLES]> {
        let mut raw = [0u8; TILE_SAMPLES];
        let (full, partial) = self.read_cell_into(x, &mut raw);
        if (full | partial) == 0 {
            return None;
        }
        let mut alphas = [0u8; TILE_SAMPLES];
        for i in 0..self.scale * self.scale {
            if full & (1u16 << i) != 0 {
                alphas[i] = 255;
            } else if partial & (1u16 << i) != 0 {
                alphas[i] = raw[i];
            }
        }
        Some(alphas)
    }
}

impl MacMemoryBus {
    #[cfg(test)]
    pub(crate) fn set_idle_test_superseded_store(&mut self, address: Option<u32>) {
        self.presentation
            .as_mut()
            .expect("presentation enabled")
            .superseded_write = address;
    }

    pub(crate) fn begin_cpu_drawing(&mut self) {
        if let Some(mut p) = self.presentation.as_mut() {
            p.cpu_drawing = true;
        }
    }

    pub(crate) fn end_cpu_drawing(&mut self, finished: bool) {
        if let Some(mut p) = self.presentation.as_mut() {
            p.cpu_drawing = false;
            if finished {
                p.finish_cpu_recolor();
            }
        }
    }

    pub(crate) fn dialog_snapshot_is_current(
        &self,
        saved: &SavedPixels,
        rect: (i16, i16, i16, i16),
        content_only: bool,
    ) -> bool {
        self.presentation.as_ref().is_some_and(|p| {
            p.restored_dialog == Some((saved.identity, rect, content_only, p.revision))
        })
    }
    pub(crate) fn remember_dialog_snapshot(
        &self,
        saved: &SavedPixels,
        rect: (i16, i16, i16, i16),
        content_only: bool,
    ) {
        if let Some(mut p) = self.presentation.as_mut() {
            p.restored_dialog = Some((saved.identity, rect, content_only, p.revision));
        }
    }

    // Only actual drawing invalidates an idle modal filter. Borrowing the store
    // to refresh an unchanged palette or save a snapshot is not a drawing event.
    /// Revision of the retained presentation state for frontend frame caches.
    /// It is a conservative invalidation token: offscreen retained detail may
    /// advance it even when the currently visible image is unchanged.
    pub fn presentation_epoch(&self) -> Option<u64> {
        self.presentation.as_ref().map(|p| p.revision)
    }

    /// Identity and revision of the currently visible retained image.
    /// Offscreen-only drawing deliberately leaves this token unchanged.
    pub fn presentation_visible_epoch(&self) -> Option<VisibleImageStamp> {
        self.presentation.as_ref().map(|p| p.visible_image.clone())
    }

    /// Most CopyBits spans carry no retained text on either side. Such a
    /// span is an ordinary byte copy, so write it in bulk and update the
    /// presentation's guest values once, instead of one presentation write per
    /// pixel. The caller guarantees the source span holds no detail (see
    /// `SavedPixels::has_detail_in`). Returns false, having written nothing,
    /// whenever the per-pixel path could behave differently: an active glyph
    /// capture, observed offscreen detail, a non-plain screen row, or any
    /// diagnostic, probe or protection gate `write_plain_presented_bytes`
    /// refuses.
    /// Store `pixels` (laid end to end) through `palette` at each span
    /// (destination, length) and paste the spans' cells from `copied`, then
    /// hand the scratch back to the presentation.
    /// `copy_detail_spans` from a saved snapshot instead of live memory:
    /// copy the snapshot's `spans` (destination, offset in `saved`, length)
    /// exactly as `copy_saved_pixel` through `palette` would per pixel, in
    /// order. Declines (returning false, having changed nothing) unless
    /// every destination qualifies under open gates and identity translation.
    pub(crate) fn copy_saved_spans(
        &mut self,
        spans: &[(u32, usize, usize)],
        saved: &SavedPixels,
        palette: Option<&[u8; 256]>,
    ) -> bool {
        if spans.is_empty() || !self.presented_bytes_gates_open() {
            return false;
        }
        let eligible = spans.iter().all(|&(destination, _, len)| {
            self.range_translates_contiguously(destination, len) == Some(destination)
                && self.presented_bytes_writable(destination, len)
        });
        if !eligible {
            return false;
        }
        self.with_presentation_and_ram(|presentation, store| {
            presentation.copy_saved_spans(spans, saved, palette, |destination, row| {
                store(destination, row)
            })
        })
    }

    /// Copy `rows` (source, destination), `row_len` bytes each, whose source
    /// bytes are `pixels`: `copy_detail_spans` with equal spans.
    pub(crate) fn copy_detail_rows(
        &mut self,
        rows: &[(u32, u32)],
        pixels: &[u8],
        row_len: usize,
        palette: Option<&[u8; 256]>,
    ) -> bool {
        if row_len == 0 {
            return false;
        }
        let spans: Vec<(u32, u32, usize)> = rows
            .iter()
            .map(|&(source, destination)| (source, destination, row_len))
            .collect();
        self.copy_detail_spans(&spans, pixels, palette)
    }

    /// Copy `spans` (source, destination, length), whose source bytes are
    /// `pixels` laid end to end, exactly as capturing every source span's
    /// detail and then copying each pixel through `palette` would. Declines
    /// (returning false, having changed nothing) unless every span qualifies
    /// for `can_copy_detail_row` under open gates and identity translation.
    pub(crate) fn copy_detail_spans(
        &mut self,
        spans: &[(u32, u32, usize)],
        pixels: &[u8],
        palette: Option<&[u8; 256]>,
    ) -> bool {
        if spans.is_empty() || !self.presented_bytes_gates_open() {
            return false;
        }
        let eligible = spans.iter().all(|&(source, destination, len)| {
            self.range_translates_contiguously(source, len) == Some(source)
                && self.range_translates_contiguously(destination, len) == Some(destination)
                && self.presented_bytes_writable(destination, len)
        });
        if !eligible {
            return false;
        }
        self.with_presentation_and_ram(|presentation, store| {
            presentation.copy_detail_spans(spans, pixels, palette, |destination, row| {
                store(destination, row)
            })
        })
    }

    pub(crate) fn write_plain_copy_span(
        &mut self,
        address: u32,
        pixels: &SavedPixels,
        offset: usize,
        len: usize,
        palette: Option<&[u8; 256]>,
    ) -> bool {
        debug_assert!(!pixels.has_detail_in(offset..offset + len));
        if len == 0 {
            return false;
        }
        let span = offset..offset + len;
        let Some(destination) = self.range_translates_contiguously(address, len) else {
            return false;
        };
        let plain = self.presentation.as_ref().is_some_and(|p| {
            p.glyph.is_none()
                && (p.can_sync_plain_screen_row(destination, len)
                    || !p.observes_range(destination, len))
        });
        // Plain bytes landing on a screen row that holds text (text
        // scrolling away) clear it cell by cell, still in one pass.
        let over_text = !plain
            && self
                .presentation
                .as_ref()
                .is_some_and(|p| p.can_sync_screen_row_over_text(destination, len));
        if !plain && !over_text {
            return false;
        }
        let mut row = pixels.values[span].to_vec();
        if let Some(palette) = palette {
            for pixel in &mut row {
                *pixel = palette[*pixel as usize];
            }
        }
        if over_text {
            return self.write_presented_bytes_over_text(address, &row);
        }
        self.write_plain_presented_bytes(address, &row)
    }

    /// Like [`Self::sync_presented_bytes`], when the caller has already proven
    /// `[destination, destination + bytes.len())` via
    /// [`Self::can_write_plain_presented_span`] at `translated_destination`.
    pub(crate) fn try_sync_plain_presented_bytes(
        &mut self,
        destination: u32,
        translated_destination: u32,
        source: u32,
        bytes: &[u8],
    ) -> bool {
        if destination == source {
            return true;
        }
        let source_end = u64::from(source) + bytes.len() as u64;
        let plain_row = self.presentation.as_ref().is_some_and(|p| {
            p.can_sync_plain_screen_row(translated_destination, bytes.len())
                && (!p.may_have_offscreen_detail(source, source_end)
                    || !p.offscreen.any_in(source, source_end))
        });
        if plain_row {
            self.write_plain_presented_bytes_checked(translated_destination, bytes);
            return true;
        }
        false
    }

    /// Synchronize a native framebuffer mirror without erasing unchanged coverage.
    pub(crate) fn sync_presented_bytes(&mut self, destination: u32, source: u32, bytes: &[u8]) {
        if destination == source {
            return;
        }
        if self.presentation.is_none() {
            self.write_bytes(destination, bytes);
            return;
        }
        let source_end = u64::from(source) + bytes.len() as u64;
        // A row last synced with detail, unchanged on both sides since and
        // holding the same bytes, brings nothing new. Only such rows pay for
        // the comparison.
        let mut same_bytes = None;
        if self
            .presentation
            .as_ref()
            .is_some_and(|p| p.row_sync_recorded(destination))
        {
            let same = self
                .untraced_ram_slice(destination, bytes.len())
                .is_some_and(|previous| previous == bytes);
            if same
                && self
                    .presentation
                    .as_ref()
                    .is_some_and(|p| p.row_sync_is_current(destination, source, bytes.len()))
            {
                return;
            }
            same_bytes = Some(same);
        }
        let destination_address = self.translate_guest_address(destination);
        let plain_row = self.presentation.as_ref().is_some_and(|p| {
            p.can_sync_plain_screen_row(destination_address, bytes.len())
                && (!p.may_have_offscreen_detail(source, source_end)
                    || !p.offscreen.any_in(source, source_end))
        });
        if plain_row && self.write_plain_presented_bytes(destination, bytes) {
            return;
        }
        // Most mirror rows are unchanged. Compare contiguous RAM once while
        // retaining the routed/traced fallback and changed-byte write behavior.
        let same_bytes = same_bytes.unwrap_or_else(|| {
            self.untraced_ram_slice(destination, bytes.len())
                .is_some_and(|previous| previous == bytes)
        });
        if !same_bytes {
            let previous = self.read_bytes(destination, bytes.len());
            for (i, (&old, &new)) in previous.iter().zip(bytes).enumerate() {
                if old != new {
                    self.write_byte(destination + i as u32, new);
                }
            }
        }
        if let Some(mut p) = self.presentation.as_mut() {
            if p.plain_screen_row(destination, bytes.len())
                && (!p.may_have_offscreen_detail(source, source_end)
                    || !p.offscreen.any_in(source, source_end))
            {
                return;
            }
            let generation = offscreen::current_generation();
            let changes = {
                // Most bytes carry no source detail: test each run between
                // the source's detail cells in one pass.
                let mut changes = Vec::new();
                let mut next = 0;
                for (key, cell) in p.offscreen.range(source, source_end) {
                    let at = (key - source) as usize;
                    if at < next || at >= bytes.len() {
                        continue;
                    }
                    p.for_each_plain_mismatch(destination + next as u32, at - next, |i| {
                        let i = next + i;
                        changes.push((destination + i as u32, bytes[i], None));
                    });
                    let address = destination + at as u32;
                    if !p.matches_detail(address, Some(&cell)) {
                        changes.push((address, bytes[at], Some(cell)));
                    }
                    next = at + 1;
                }
                p.for_each_plain_mismatch(destination + next as u32, bytes.len() - next, |i| {
                    let i = next + i;
                    changes.push((destination + i as u32, bytes[i], None));
                });
                changes
            };
            for (address, value, detail) in changes {
                if let Some(detail) = detail {
                    p.put_detail(address, &detail);
                } else {
                    p.write(address, value);
                }
            }
            p.note_row_synced(destination, source, bytes.len(), generation);
        }
    }

    pub(crate) fn outline_glyph_pixel(&mut self, address: u32, x: i16, y: i16, foreground: u8) {
        if self.presentation.is_none() {
            return;
        }
        let background = self.read_byte(address);
        if let Some(mut p) = self.presentation.as_mut() {
            p.glyph_pixel(address, x, y, foreground, background);
        }
    }

    /// `outline_glyph_pixel` for `count` consecutive pixels of `lanes` bytes
    /// from `address` (pixel `x0` of row `y`), each lane taking its byte of
    /// the big-endian `foreground`. The backgrounds are read up front, as
    /// the per-pixel calls would read them before drawing the run. `stored`
    /// holds each pixel's bitmap-glyph coverage: zero where the drawing will
    /// not store to the pixel.
    pub(crate) fn outline_glyph_span(
        &mut self,
        address: u32,
        (x0, y): (i16, i16),
        count: usize,
        lanes: usize,
        foreground: u32,
        stored: &[u8],
    ) {
        if self.presentation.is_none() || count == 0 {
            return;
        }
        // A glyph's run fits on the stack; read longer runs into the heap.
        let len = count * lanes;
        let mut stack = [0u8; 256];
        let heap;
        let backgrounds: &[u8] = if len <= stack.len() {
            self.read_bytes_into(address, &mut stack[..len]);
            &stack[..len]
        } else {
            heap = self.read_bytes(address, len);
            &heap
        };
        let foreground: [u8; 4] = std::array::from_fn(|lane| {
            (foreground >> ((lanes.saturating_sub(1 + lane)) * 8)) as u8
        });
        if let Some(mut p) = self.presentation.as_mut() {
            p.glyph_span(
                address,
                (x0, y),
                lanes,
                &foreground[..lanes],
                backgrounds,
                stored,
            );
        }
    }

    pub(crate) fn save_pixel_bytes(&self, address: u32, len: usize) -> SavedPixels {
        let mut pixels = SavedPixels::from(self.read_bytes(address, len));
        // The sparse range walk, not a `detail` query per byte: callers save
        // whole menu bars and window frames every frame, and only text cells
        // and retained glyphs carry detail.
        self.presentation
            .capture_detail(&mut pixels, 0, address, len);
        pixels
    }

    #[cfg(test)]
    pub(crate) fn test_has_detail(&self, address: u32) -> bool {
        self.presentation
            .as_ref()
            .is_some_and(|p| p.detail(address).is_some())
    }

    #[cfg(test)]
    pub(crate) fn test_detail_signature(&self, address: u32) -> Option<(u8, Vec<u8>, Vec<(usize, String)>)> {
        self.presentation.as_ref()?.detail(address).map(|cell| {
            let mut ink: Vec<(usize, String)> = cell
                .ink
                .iter()
                .map(|(&sample, ink)| (sample, format!("{ink:?}")))
                .collect();
            ink.sort_by_key(|&(sample, _)| sample);
            (cell.value, cell.indices.clone(), ink)
        })
    }

    /// Whether any ink of the cell at `address` lies over a blend.
    #[cfg(test)]
    pub(crate) fn test_ink_over_blend(&self, address: u32) -> bool {
        self.presentation
            .as_ref()
            .and_then(|p| p.detail(address))
            .is_some_and(|cell| {
                cell.ink
                    .values()
                    .any(|ink| matches!(ink.background, IndexedColor::Mix(..)))
            })
    }

    #[cfg(test)]
    pub(crate) fn test_indexed_detail_nodes(&self, address: u32) -> usize {
        fn count(color: &IndexedColor) -> usize {
            match color {
                IndexedColor::Solid(_) => 1,
                IndexedColor::Mix(foreground, background, _) => {
                    1 + count(foreground) + count(background)
                }
            }
        }
        self.presentation
            .as_ref()
            .and_then(|p| p.detail(address))
            .map_or(0, |cell| cell.ink.values().map(|ink| count(&ink.background)).sum())
    }

    pub(crate) fn transfer_saved_pixel(
        &mut self,
        address: u32,
        source: &SavedPixels,
        offset: usize,
        mut map: impl FnMut(&MacMemoryBus, u8, u8) -> u8,
    ) -> bool {
        let src = source.detail.get(&offset);
        let dst = self.presentation.as_ref().and_then(|p| p.detail(address));
        if src.is_none() && dst.is_none() {
            return false;
        }
        let old = self.read_byte(address);
        let value = map(self, source[offset], old);
        let scale = self.presentation.as_ref().unwrap().scale;
        let mut cell = DetailCell {
            value,
            indices: vec![value; (scale * scale) as usize],
            ink: HashMap::default(),
            dimmed: src.is_some_and(|cell| cell.dimmed),
        };
        let color = |cell: Option<&DetailCell>, i: usize, fallback| {
            cell.map_or(IndexedColor::Solid(fallback), |cell| {
                cell.ink
                    .get(&i)
                    .map_or(IndexedColor::Solid(cell.indices[i]), |ink| {
                        ink.background.clone().over(ink.foreground, ink.alpha)
                    })
            })
        };
        for i in 0..cell.indices.len() {
            let src_color = color(src.map(AsRef::as_ref), i, source[offset]);
            let dst_color = color(dst.as_deref(), i, old);
            let output = if src_color == dst_color {
                let mut same = src_color;
                same.map(&mut |index| map(self, index, index));
                same
            } else {
                src_color.combine(&dst_color, &mut |s, d| map(self, s, d))
            };
            match output {
                IndexedColor::Solid(index) => cell.indices[i] = index,
                background => {
                    cell.ink.insert(
                        i,
                        Ink {
                            foreground: value,
                            alpha: 0,
                            background,
                        },
                    );
                }
            }
        }
        self.write_byte(address, value);
        if let Some(mut p) = self.presentation.as_mut() {
            p.put_detail(address, &Arc::new(cell));
        }
        true
    }

    pub(crate) fn copy_saved_pixel(
        &mut self,
        address: u32,
        pixels: &SavedPixels,
        offset: usize,
        mut map: impl Fn(u8) -> u8,
    ) {
        let value = map(pixels[offset]);
        let Some(cell) = pixels.detail.get(&offset) else {
            self.write_byte(address, value);
            return;
        };
        let cell = mapped_detail_cell(cell, value, &mut map);
        self.store_detail_pixel(address, value, &cell);
    }

    /// `copy_saved_pixel` through a CopyBits colour table. Text copied
    /// through the same table repeats the same source cells (a scrolling
    /// crawl redraws its glyphs every frame), so their mapped cells come
    /// from `copy_map_cache` instead of a fresh clone per pixel.
    pub(crate) fn copy_saved_pixel_through(
        &mut self,
        address: u32,
        pixels: &SavedPixels,
        offset: usize,
        table: Option<&[u8; 256]>,
    ) {
        let mut map = |index: u8| table.map_or(index, |table| table[index as usize]);
        let value = map(pixels[offset]);
        let Some(cell) = pixels.detail.get(&offset) else {
            self.write_byte(address, value);
            return;
        };
        let cell = match table {
            Some(table) => self.copy_map_cache.mapped(cell, value, table),
            None => mapped_detail_cell(cell, value, &mut map),
        };
        self.store_detail_pixel(address, value, &cell);
    }

    /// Store a copied text byte and its cell.
    fn store_detail_pixel(&mut self, address: u32, value: u8, cell: &Arc<DetailCell>) {
        // `put_detail` replaces the destination's whole cell, so the store's
        // own presentation update (clearing any text there first) is wasted.
        // When the cell is already in place (a HUD redrawn every frame),
        // `put_detail` then leaves the presentation untouched as well.
        let superseded = self.presentation.as_mut().is_some_and(|mut p| {
            let superseded = p.detail_supersedes_store(address, cell);
            if superseded {
                p.superseded_write = Some(address);
            }
            superseded
        });
        self.write_byte(address, value);
        if let Some(mut p) = self.presentation.as_mut() {
            if superseded {
                p.superseded_write = None;
            }
            p.put_detail(address, cell);
        }
    }

    /// The current point in the screen's change history, or `None` without
    /// a presentation (then no screen write is tracked and nothing can be
    /// proven unchanged).
    pub(crate) fn screen_mark(&self) -> Option<ScreenMark> {
        self.presentation.as_ref().map(|p| p.screen_mark())
    }

    /// Whether every on-screen cell of `rect` (top, left, width, height) --
    /// guest byte, text coverage and ink -- is exactly as it was at `mark`.
    pub(crate) fn screen_rect_unchanged_since(
        &self,
        mark: ScreenMark,
        rect: (i16, i16, i16, i16),
    ) -> bool {
        self.presentation
            .as_ref()
            .is_some_and(|p| p.screen_rect_unchanged_since(mark, rect))
    }

    /// Whether `bytes` already sit at `address` as plain pixels: the same
    /// guest bytes, with no retained text over any of them (a screen span
    /// within one row, or any span when nothing is presented). Storing them
    /// again would change nothing, so a restore may skip the span. False
    /// while read tracing needs to see the bytes.
    pub(crate) fn span_holds_plain_bytes(&self, address: u32, bytes: &[u8]) -> bool {
        self.untraced_ram_slice(address, bytes.len())
            .is_some_and(|held| held == bytes)
            && self
                .presentation
                .as_ref()
                .is_none_or(|p| p.plain_screen_row(address, bytes.len()))
    }

    pub(crate) fn begin_cpu_pixel_copy(&mut self, source: u32, bytes: u32) -> bool {
        let addresses: [u32; 4] =
            std::array::from_fn(|i| self.translate_guest_address(source.wrapping_add(i as u32)));
        let Some(mut p) = self.presentation.as_mut() else {
            return false;
        };
        p.cpu_copy = Default::default();
        if (1..=4).contains(&bytes) {
            let contiguous =
                addresses[bytes as usize - 1].checked_sub(addresses[0]) == Some(bytes - 1);
            if contiguous && !p.observes_range(addresses[0], bytes as usize) {
                return false;
            }
            for offset in 0..bytes as usize {
                p.cpu_copy[offset] = p.detail(addresses[offset]);
            }
        }
        p.cpu_copy.iter().any(Option::is_some)
    }

    pub(crate) fn end_cpu_pixel_copy(&mut self, destination: Option<u32>) {
        let Some(mut p) = self.presentation.as_mut() else {
            return;
        };
        let detail = std::mem::take(&mut p.cpu_copy);
        drop(p);
        let Some(destination) = destination else {
            return;
        };
        for (offset, cell) in detail.into_iter().enumerate() {
            let Some(cell) = cell else { continue };
            let address = destination.wrapping_add(offset as u32);
            // The CPU owns the byte writes, including faults and protection.
            // Restore only metadata for bytes that were actually transferred.
            if self.is_guest_address_writable(address, 1) && self.read_byte(address) == cell.value {
                let address = self.translate_guest_address(address);
                if let Some(mut p) = self.presentation.as_mut() {
                    p.put_detail(address, &cell);
                }
            }
        }
    }

    /// Per-byte capture; also the test oracle for the range walk
    /// `save_pixel_bytes` uses.
    pub(crate) fn capture_pixel_detail<T>(
        &self,
        pixels: &mut SavedPixels<T>,
        offset: usize,
        address: u32,
        len: usize,
    ) {
        // The range walk visits only screen cells holding text and the
        // offscreen cells in the span (row padding included), which is
        // exactly what a `detail` query per byte would find.
        self.presentation
            .capture_detail(pixels, offset, address, len);
    }

    pub(crate) fn restore_saved_pixels<T: Copy + Into<u16>>(
        &mut self,
        address: u32,
        pixels: &SavedPixels<T>,
        offset: usize,
        len: usize,
    ) {
        let end = offset.saturating_add(len).min(pixels.len());
        if offset >= end {
            return;
        }
        if self.presentation.is_none() {
            let bytes: Vec<u8> = pixels[offset..end]
                .iter()
                .map(|value| (*value).into() as u8)
                .collect();
            self.write_bytes(address, &bytes);
            return;
        }
        // Unchanged chrome often restores the same entire row every frame.
        // Check its RAM with one route/tracing gate and borrow presentation
        // once. Equal guest bytes alone cannot establish equal outline ink.
        let same_bytes = self
            .untraced_ram_slice(address, end - offset)
            .is_some_and(|bytes| {
                bytes
                    .iter()
                    .zip(&pixels[offset..end])
                    .all(|(&byte, &value)| byte == value.into() as u8)
            });
        if same_bytes
            && self.presentation.as_ref().is_some_and(|p| {
                // Walking the two sparse sides is cheaper than asking about
                // every byte, but it declines ranges it cannot enumerate
                // cheaply; the per-byte proof stays for those.
                p.coverage_matches(address, end - offset, pixels, offset)
                    .unwrap_or_else(|| {
                        (offset..end).all(|i| {
                            let value = pixels[i].into() as u8;
                            let detail = pixels.detail.get(&i).filter(|cell| cell.value == value);
                            p.matches_detail(address + (i - offset) as u32, detail)
                        })
                    })
            })
        {
            // Identical detail is still a copy: a cell restored from dimmed
            // text must not keep its own record (see `note_copied_cell`).
            if let Some(mut p) = self.presentation.as_mut() {
                if p.has_dimmed_text_in(address, end - offset) {
                    for (&i, cell) in pixels.detail.iter() {
                        if (offset..end).contains(&i) {
                            p.note_copied_detail(address + (i - offset) as u32, cell.dimmed);
                        }
                    }
                }
            }
            return;
        }
        let plain_at = |i: usize| {
            let value = pixels[i].into() as u8;
            pixels
                .detail
                .get(&i)
                .filter(|cell| cell.value == value)
                .is_none()
        };
        let mut next = offset;
        for i in offset..end {
            if i < next {
                continue;
            }
            let dst = address + (i - offset) as u32;
            let value = pixels[i].into() as u8;
            // A run of bytes without text is a plain store, which the bulk
            // store applies a row span at a time; storing a byte's own value
            // over a plain cell changes nothing, as the check below skips.
            if plain_at(i) {
                next = (i..end).find(|&j| !plain_at(j)).unwrap_or(end);
                if next - i > 1 {
                    let run: Vec<u8> = pixels[i..next]
                        .iter()
                        .map(|value| (*value).into() as u8)
                        .collect();
                    self.write_bytes(dst, &run);
                    continue;
                }
            }
            let detail = pixels.detail.get(&i).filter(|cell| cell.value == value);
            if self.read_byte(dst) == value
                && self
                    .presentation
                    .as_ref()
                    .is_some_and(|p| p.matches_detail(dst, detail))
            {
                if let (Some(cell), Some(mut p)) = (detail, self.presentation.as_mut()) {
                    p.note_copied_detail(dst, cell.dimmed);
                }
                continue;
            }
            self.write_byte(dst, value);
            if let Some(cell) = detail {
                if let Some(mut p) = self.presentation.as_mut() {
                    p.put_detail(dst, cell);
                }
            }
        }
    }

    /// Apply the same indexed operation to each physical sample, retaining coverage.
    pub(crate) fn map_screen_byte(&mut self, address: u32, mut map: impl Fn(u8) -> u8) {
        let mut cell = self.presentation.as_ref().and_then(|p| p.detail(address));
        let dimmed = self
            .presentation
            .as_mut()
            .and_then(|mut p| p.take_current_dim_record(address));
        let value = map(self.read_byte(address));
        self.write_byte(address, value);
        if let Some(cell) = &mut cell {
            let mapped = Arc::make_mut(cell);
            mapped.value = value;
            for index in &mut mapped.indices {
                *index = map(*index);
            }
            for ink in mapped.ink.values_mut() {
                ink.foreground = map(ink.foreground);
                ink.background.map(&mut map);
            }
            if let Some(mut p) = self.presentation.as_mut() {
                p.put_detail(address, cell);
                if let Some((index, record)) = dimmed {
                    p.restore_mapped_dim_record(index, record, &mut map);
                }
            }
        }
    }

    /// Invert indexed dialog selection pixels without flattening their outline
    /// coverage. Transform palette indexes, matching the guest's byte inversion.
    pub(crate) fn invert_screen_byte(&mut self, address: u32) {
        self.map_screen_byte(address, |index| !index);
    }

    /// Maintain a 4x outline surface for an indexed screen. Geometry changes
    /// recreate the surface; palette changes recolor the retained coverage.
    pub fn prepare_outline_presentation(
        &mut self,
        screen: (u32, u32, u16, u16, u16),
        palette: [[u8; 3]; 256],
    ) {
        if !matches!(screen.4, 8 | 16 | 32) {
            self.presentation.set(None);
            return;
        }
        let slot = self.presentation.clone();
        if slot.as_ref().is_some_and(|p| {
            (p.base, p.row_bytes, p.logical_width(), p.height, p.depth)
                == (
                    screen.0,
                    screen.1,
                    screen.2 as u32,
                    screen.3 as u32,
                    screen.4,
                )
                && p.scale == 4
        }) {
            let mut guard = slot.as_mut().unwrap();
            let p = &mut *guard;
            if p.depth == 8 && p.palette != palette {
                let changed_indices: [bool; 256] =
                    std::array::from_fn(|i| p.palette[i] != palette[i]);
                p.changed(true);
                // Indexed pixels retain their CLUT indexes when the device's
                // colors change (Imaging With QuickDraw, 1994, 4-5–4-6).
                p.palette = palette;
                if p.text_cell_count != 0 {
                    // Plain image pixels are indexed until output; palette fades
                    // only need to recolor the retained native text samples here.
                    let width = p.width as usize;
                    let sample_count = (p.scale * p.scale) as usize;
                    let mut detail_recolored = false;
                    for (y, &row_count) in p.text_row_counts.iter().enumerate() {
                        if row_count == 0 {
                            continue;
                        }
                        let row_start = y * width;
                        for (x, &detail) in p.text_cells[row_start..row_start + width]
                            .iter()
                            .enumerate()
                        {
                            if !detail {
                                continue;
                            }
                            let samples = p.samples.get_mut(row_start + x);
                            for (sample, (rgb, &index)) in
                                samples.rgb.iter_mut().zip(&samples.indices).enumerate()
                            {
                                if changed_indices[index as usize] {
                                    let next = palette[index as usize];
                                    if sample < sample_count && *rgb != next {
                                        detail_recolored = true;
                                    }
                                    *rgb = next;
                                }
                            }
                        }
                    }
                    p.samples.for_each_ink_mut(|tile, sample, ink| {
                        let next = ink.rgb(&palette);
                        if tile.rgb[sample] != next {
                            tile.rgb[sample] = next;
                            detail_recolored = true;
                        }
                    });
                    if detail_recolored {
                        p.detail_palette_epoch = p.detail_palette_epoch.wrapping_add(1);
                    }
                }
            }
        } else {
            // Drop the slot borrow before replacing its surface.
            self.enable_outline_presentation(screen, palette, 4);
        }
    }

    /// Sampling scale used by cached retained-pixel snapshots.
    pub(crate) fn outline_presentation_scale(&self) -> Option<u32> {
        self.presentation.as_ref().map(|p| p.scale)
    }

    /// Whether an outline presentation surface is available to a frontend.
    pub fn has_outline_presentation(&self) -> bool {
        self.presentation.is_some()
    }

    /// Copy `screen_mode` bytes from `ram_slice(base, length)` into `pixels`,
    /// reusing unchanged rows when the active presentation surface covers `screen_mode`.
    pub(crate) fn capture_packed_screen(
        &self,
        screen_mode: (u32, u32, u16, u16, u16),
        length: u32,
        pixels: &mut Vec<u8>,
        previous_mark: &mut Option<ScreenMark>,
    ) {
        let source = self.ram_slice(screen_mode.0, length);
        let (base, row_bytes, width, height, depth) = screen_mode;
        let matching = self.presentation.as_ref().filter(|p| {
            (p.base, p.row_bytes, p.logical_width(), p.height, p.depth)
                == (base, row_bytes, u32::from(width), u32::from(height), depth)
        });
        if let Some(p) = matching {
            let current = p.screen_mark();
            if pixels.len() == length as usize {
                if *previous_mark == Some(current) {
                    #[cfg(debug_assertions)]
                    Self::debug_assert_packed_rows_match(
                        pixels,
                        source,
                        row_bytes as usize,
                        p.width as usize,
                        usize::from(height),
                    );
                    return;
                }
                if let Some(prev) =
                    (*previous_mark).filter(|prev| prev.identity == current.identity)
                {
                    let stride = row_bytes as usize;
                    for y in 0..usize::from(height) {
                        if !p.screen_row_unchanged_since(prev, y) {
                            let start = y * stride;
                            let end = (start + stride).min(source.len());
                            pixels[start..end].copy_from_slice(&source[start..end]);
                        }
                    }
                    *previous_mark = Some(current);
                    #[cfg(debug_assertions)]
                    Self::debug_assert_packed_rows_match(
                        pixels,
                        source,
                        stride,
                        p.width as usize,
                        usize::from(height),
                    );
                    return;
                }
            }
            pixels.clear();
            pixels.extend_from_slice(source);
            *previous_mark = Some(current);
            return;
        }
        pixels.clear();
        pixels.extend_from_slice(source);
        *previous_mark = None;
    }

    #[cfg(debug_assertions)]
    fn debug_assert_packed_rows_match(
        pixels: &[u8],
        source: &[u8],
        stride: usize,
        visible_row_bytes: usize,
        height: usize,
    ) {
        for y in 0..height {
            let start = y * stride;
            let end = (start + visible_row_bytes).min(source.len());
            debug_assert_eq!(&pixels[start..end], &source[start..end], "row {y}");
        }
    }

    /// Frames without visible retained text can use the ordinary framebuffer
    /// presenter while continuing to track offscreen text for later copies.
    pub fn has_visible_outline_detail(&self) -> bool {
        let Some(p) = self.presentation.as_ref() else {
            return false;
        };
        debug_assert_eq!(
            p.text_cell_count,
            p.text_cells.iter().filter(|&&text| text).count(),
            "text_cell_count must track text_cells"
        );
        debug_assert!(
            p.text_cells
                .chunks(p.width.max(1) as usize)
                .zip(&p.text_row_counts)
                .all(|(row, &count)| row.iter().filter(|&&text| text).count() == count as usize),
            "text_row_counts must track text_cells"
        );
        p.text_cell_count != 0
    }

    /// Composite host overlays onto the outline surface. Overlay positions stay
    /// in guest coordinates; only the returned presentation dimensions change.
    pub fn presented_argb(
        &self,
        guest: &[u32],
        with_overlays: &[u32],
    ) -> Option<(u32, u32, Vec<u32>)> {
        let p = self.presentation.as_ref()?;
        if guest.len() != (p.logical_width() * p.height) as usize
            || with_overlays.len() != guest.len()
        {
            return None;
        }
        let width = p.logical_width() * p.scale;
        let height = p.height * p.scale;
        let mut pixels = p.render_pixels(|c| {
            0xff000000 | ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32
        });
        for (index, (&before, &after)) in guest.iter().zip(with_overlays).enumerate() {
            if before == after {
                continue;
            }
            let x = index as u32 % p.logical_width();
            let y = index as u32 / p.logical_width();
            for dy in 0..p.scale {
                let start = ((y * p.scale + dy) * width + x * p.scale) as usize;
                pixels[start..start + p.scale as usize].fill(after);
            }
        }
        Some((width, height, pixels))
    }

    /// Render retained coverage into a reusable output buffer at the scale
    /// needed by the drawable, independently of the internal sampling scale.
    pub fn presented_argb_scaled(
        &self,
        guest: &[u32],
        with_overlays: &[u32],
        scale: u32,
        output: &mut Vec<u32>,
    ) -> Option<(u32, u32)> {
        let p = self.presentation.as_ref()?;
        if !(1..=4).contains(&scale)
            || guest.len() != (p.logical_width() * p.height) as usize
            || with_overlays.len() != guest.len()
        {
            return None;
        }
        output.clear();
        output.extend_from_slice(&p.resolved_argb(scale));
        let width = p.logical_width() * scale;
        if !std::ptr::eq(guest.as_ptr(), with_overlays.as_ptr()) {
            for (index, (&before, &after)) in guest.iter().zip(with_overlays).enumerate() {
                if before == after {
                    continue;
                }
                let x = index as u32 % p.logical_width();
                let y = index as u32 / p.logical_width();
                for dy in 0..scale {
                    let start = ((y * scale + dy) * width + x * scale) as usize;
                    output[start..start + scale as usize].fill(after);
                }
            }
        }
        Some((width, p.height * scale))
    }

    /// Borrow the resolved outline image at `scale` for a caller that knows no
    /// overlay changed a pixel this frame.
    ///
    /// [`MacMemoryBus::presented_argb_scaled`] copies the resolved image into
    /// the caller's buffer so that host overlays can be patched in. When the
    /// cursor is hidden and no debug overlay is drawn, that buffer would be a
    /// byte-for-byte copy, so the present path can read the image in place and
    /// skip both the copy and the guest/overlay comparison.
    pub fn presented_argb_cached(&self, scale: u32) -> Option<PresentedOutline<'_>> {
        let slot = self.presentation.as_ref()?;
        if !(1..=4).contains(&scale) {
            return None;
        }
        let size = (slot.logical_width() * scale, slot.height * scale);
        if size.0 == 0 || size.1 == 0 {
            return None;
        }
        Some(PresentedOutline { slot, scale, size })
    }

    /// RGBA version of `presented_argb_scaled`, using the same coverage rules.
    pub fn presented_rgba_scaled(
        &self,
        guest: &[u8],
        with_overlays: &[u8],
        scale: u32,
        output: &mut Vec<u8>,
    ) -> Option<(u32, u32)> {
        let p = self.presentation.as_ref()?;
        if !(1..=4).contains(&scale)
            || guest.len() != (p.logical_width() * p.height * 4) as usize
            || with_overlays.len() != guest.len()
        {
            return None;
        }
        let pixels = p.resolved_rgba(scale);
        output.clear();
        output.extend_from_slice(&pixels);
        let width = p.logical_width() * scale;
        if !std::ptr::eq(guest.as_ptr(), with_overlays.as_ptr()) {
            for (index, (before, after)) in guest
                .chunks_exact(4)
                .zip(with_overlays.chunks_exact(4))
                .enumerate()
            {
                if before == after {
                    continue;
                }
                let x = index as u32 % p.logical_width();
                let y = index as u32 / p.logical_width();
                for dy in 0..scale {
                    let start = ((y * scale + dy) * width + x * scale) as usize * 4;
                    for pixel in output[start..start + scale as usize * 4].chunks_exact_mut(4) {
                        pixel.copy_from_slice(after);
                    }
                }
            }
        }
        Some((width, p.height * scale))
    }

    /// RGBA counterpart of `presented_argb` for browser and image frontends.
    pub fn presented_rgba(
        &self,
        guest: &[u8],
        with_overlays: &[u8],
    ) -> Option<(u32, u32, Vec<u8>)> {
        let p = self.presentation.as_ref()?;
        let logical_width = p.logical_width();
        if guest.len() != (logical_width * p.height * 4) as usize
            || with_overlays.len() != guest.len()
        {
            return None;
        }
        let width = logical_width * p.scale;
        let mut pixels: Vec<u8> = p
            .render_pixels(|c| [c[0], c[1], c[2], 255])
            .into_iter()
            .flatten()
            .collect();
        for (index, (before, after)) in guest
            .chunks_exact(4)
            .zip(with_overlays.chunks_exact(4))
            .enumerate()
        {
            if before == after {
                continue;
            }
            let x = index as u32 % logical_width;
            let y = index as u32 / logical_width;
            for dy in 0..p.scale {
                let start = ((y * p.scale + dy) * width + x * p.scale) as usize * 4;
                for pixel in pixels[start..start + p.scale as usize * 4].chunks_exact_mut(4) {
                    pixel.copy_from_slice(after);
                }
            }
        }
        Some((width, p.height * p.scale, pixels))
    }

    /// Start an indexed outline surface at 2x through 4x resolution.
    /// Frontends normally use `prepare_outline_presentation` to track mode changes.
    pub fn enable_outline_presentation(
        &mut self,
        screen: (u32, u32, u16, u16, u16),
        palette: [[u8; 3]; 256],
        scale: u32,
    ) {
        let (base, row_bytes, width, height, depth) = screen;
        assert!(matches!(depth, 8 | 16 | 32));
        let width = u32::from(width) * u32::from(depth / 8);
        assert!((2..=4).contains(&scale));
        assert!(width > 0 && height > 0 && row_bytes >= u32::from(width));
        assert!(
            u64::from(base) + u64::from(row_bytes) * u64::from(height)
                <= u64::from(self.ram_size())
        );
        let retained = self.presentation.as_mut().and_then(|mut previous| {
            (previous.depth == depth && previous.scale == scale).then(|| {
                (
                    std::mem::take(&mut previous.offscreen),
                    previous.glyph_count,
                )
            })
        });
        let initial_epoch = u64::from(width > 0 && height > 0);
        let mut guest_values = vec![0u8; width as usize * height as usize];
        let hooks_active = super::bus::read_hooks_active();
        for y in 0..u32::from(height) {
            let row_start = (y * width) as usize;
            let row_addr = base + y * row_bytes;
            let row_end = row_start + width as usize;
            if hooks_active {
                for (i, slot) in guest_values[row_start..row_end].iter_mut().enumerate() {
                    *slot = self.read_byte(row_addr + i as u32);
                }
            } else {
                self.read_bytes_into(row_addr, &mut guest_values[row_start..row_end]);
            }
        }
        let mut presentation = Presentation {
            revision: initial_epoch,
            identity: next_presentation_identity(),
            screen_epoch: initial_epoch,
            detail_palette_epoch: 0,
            tile_epochs: vec![initial_epoch; screen_tiles_per_row(width.into()) * usize::from(height)],
            visible_image: VisibleImageStamp {
                identity: std::rc::Rc::new(()),
                revision: initial_epoch,
            },
            cpu_drawing: false,
            cpu_recolor: None,
            cpu_copy: Default::default(),
            restored_dialog: None,
            output_cache: std::cell::RefCell::new(None),
            offscreen: OffscreenDetail::default(),
            offscreen_bounds: None,
            offscreen_pages: PageIndex::default(),
            store_filter_new_pages: Vec::new(),
            store_filter_identity: next_store_filter_identity(),
            base,
            row_bytes,
            row_reciprocal: (1u64 << 32) / u64::from(row_bytes.max(1)),
            width: width.into(),
            height: height.into(),
            depth,
            direct_palettes: std::array::from_fn(|lane| {
                std::array::from_fn(|i| {
                    let byte = i as u8;
                    let expand = |v: u8| (v << 3) | (v >> 2);
                    match (depth, lane) {
                        (16, 0) => [expand((byte >> 2) & 31), (byte & 3) * 66, 0],
                        (16, 1) => [0, ((byte >> 5) & 7) * 8 + (byte >> 7), expand(byte & 31)],
                        (32, 1) => [byte, 0, 0],
                        (32, 2) => [0, byte, 0],
                        (32, 3) => [0, 0, byte],
                        _ => [0; 3],
                    }
                })
            }),
            packed_direct_palettes: std::array::from_fn(|lane| {
                std::array::from_fn(|i| {
                    let byte = i as u8;
                    let expand = |v: u8| (v << 3) | (v >> 2);
                    let rgb = match (depth, lane) {
                        (16, 0) => [expand((byte >> 2) & 31), (byte & 3) * 66, 0],
                        (16, 1) => [0, ((byte >> 5) & 7) * 8 + (byte >> 7), expand(byte & 31)],
                        (32, 1) => [byte, 0, 0],
                        (32, 2) => [0, byte, 0],
                        (32, 3) => [0, 0, byte],
                        _ => [0; 3],
                    };
                    (u32::from(rgb[0]) << 16) | (u32::from(rgb[1]) << 8) | u32::from(rgb[2])
                })
            }),
            scale,
            palette,
            samples: DetailSamples::new(width as usize * height as usize),
            guest_values,
            text_cells: vec![false; width as usize * height as usize],
            text_cell_count: 0,
            text_row_counts: vec![0; height as usize],
            detail_cache: std::cell::RefCell::new(vec![None; width as usize * height as usize]),
            ink_mask: vec![0; width as usize * height as usize],
            run_ink: HashSet::default(),
            offscreen_run_ink: OffscreenRunInk::default(),
            in_text_run: false,
            erasing_text: false,
            dimming_text: None,
            dim_coverage: HashMap::new(),
            copied_dimmed: HashSet::new(),
            dimmed_cells: vec![0; height as usize * (width as usize).div_ceil(64)],
            dimmed_words_per_row: (width as usize).div_ceil(64),
            guest_stores: false,
            glyph: None,
            glyph_count: 0,
            superseded_write: None,
            copied: CopiedDetail::default(),
            synced_rows: Vec::new(),
        };
        if let Some((offscreen, glyph_count)) = retained {
            let addresses = offscreen.addresses();
            presentation.offscreen_bounds = addresses
                .first()
                .zip(addresses.last())
                .map(|(&first, &last)| (first, last));
            for &address in &addresses {
                presentation
                    .offscreen_pages
                    .mark(u64::from(address), u64::from(address) + 1);
            }
            presentation.offscreen = offscreen;
            presentation.glyph_count = glyph_count;
        }
        self.presentation.set(Some(presentation));
    }

    /// Return the real guest's presentation capture and number of outline draws.
    pub fn outline_presentation_rgb(&self) -> Option<(u32, u32, Vec<u8>, usize)> {
        let p = self.presentation.as_ref()?;
        Some((
            p.logical_width() * p.scale,
            p.height * p.scale,
            p.render_pixels(|rgb| rgb).into_iter().flatten().collect(),
            p.glyph_count,
        ))
    }

    pub(crate) fn begin_presentation_text_run(&mut self, opaque: bool) {
        self.presentation.begin_presentation_text_run(opaque);
    }
    pub(crate) fn end_presentation_text_run(&mut self) {
        self.presentation.end_presentation_text_run();
    }
    pub(crate) fn begin_outline_glyph(
        &mut self,
        glyph: &Glyph,
        data: &[u8],
        x: i16,
        y: i16,
        bold: bool,
        italic: Option<i16>,
        underline: Option<(i16, i16)>,
    ) {
        self.presentation
            .begin_outline_glyph(glyph, data, x, y, bold, italic, underline);
    }
    pub(crate) fn style_outline_glyph(
        &mut self,
        style: crate::quickdraw::text::QuickDrawTextStyle,
    ) {
        self.presentation.style_outline_glyph(style);
    }
    pub(crate) fn end_outline_glyph(&mut self) {
        self.presentation.end_outline_glyph();
    }
}
impl PresentationSlot {
    #[cfg(test)]
    pub(crate) fn set_test_outline_glyph(&mut self, glyph: Option<(OutlineGlyph, i16, i16)>) {
        if let Some(mut p) = self.as_mut() {
            p.glyph = glyph;
        }
    }

    pub(crate) fn begin_presentation_text_run(&mut self, opaque: bool) {
        if let Some(mut p) = self.as_mut() {
            p.run_ink.clear();
            p.offscreen_run_ink.clear();
            p.in_text_run = opaque;
        }
        self.begin_detail_run();
    }

    pub(crate) fn end_presentation_text_run(&mut self) {
        if let Some(mut p) = self.as_mut() {
            p.run_ink.clear();
            p.offscreen_run_ink.clear();
            p.in_text_run = false;
        }
        self.end_detail_run(0);
    }

    /// Start a new text run: offscreen detail cells drawn until
    /// `end_detail_run` share its identity, and a guest store that changes
    /// any one of their pixels drops them all. Returns the run to restore.
    pub(crate) fn begin_detail_run(&self) -> u32 {
        self.as_mut()
            .map(|mut p| p.offscreen.begin_run())
            .unwrap_or(0)
    }

    /// End the current text run, restoring `previous`. The run's cells
    /// that show only their own byte go: they look like the plain pixel.
    pub(crate) fn end_detail_run(&self, previous: u32) {
        if let Some(mut p) = self.as_mut() {
            p.offscreen.drop_blank_run_cells();
            p.offscreen.set_run(previous);
        }
    }

    pub(crate) fn begin_outline_glyph(
        &mut self,
        glyph: &Glyph,
        data: &[u8],
        x: i16,
        y: i16,
        bold: bool,
        italic_descent: Option<i16>,
        underline: Option<(i16, i16)>,
    ) {
        let Some(mut p) = self.as_mut() else {
            return;
        };
        if let Some(mut outline) = outline::presentation_glyph(glyph, data, p.scale) {
            if let Some(descent) = italic_descent {
                // Apply the shared QuickDraw shear on the physical grid rather
                // than enlarging the already sheared one-bit strike.
                let bottom = (i32::from(descent) - 1) * p.scale as i32;
                let shift = |row: i32| (bottom - outline.top - row).max(0) / 2;
                let width = outline.width + shift(0);
                let mut pixels = vec![0; (width * outline.height) as usize];
                for row in 0..outline.height {
                    let src = (row * outline.width) as usize;
                    let dst = (row * width + shift(row)) as usize;
                    pixels[dst..dst + outline.width as usize]
                        .copy_from_slice(&outline.pixels[src..src + outline.width as usize]);
                }
                outline.width = width;
                outline.pixels = pixels.into();
            }
            if bold && outline.width > 0 {
                let width = outline.width + p.scale as i32;
                let mut pixels = vec![0; (width * outline.height) as usize];
                for y in 0..outline.height {
                    for x in 0..outline.width {
                        let alpha = outline.pixels[(y * outline.width + x) as usize];
                        for shift in 0..=p.scale as i32 {
                            let dst = &mut pixels[(y * width + x + shift) as usize];
                            *dst = (*dst).max(alpha);
                        }
                    }
                }
                outline.width = width;
                outline.pixels = pixels.into();
            }
            if let Some((advance, thickness)) = underline {
                let scale = p.scale as i32;
                let left = outline.left.min(0);
                let top = outline.top.min(scale);
                let right = (outline.left + outline.width).max(i32::from(advance) * scale);
                let bottom = (outline.top + outline.height).max((1 + i32::from(thickness)) * scale);
                let width = right - left;
                let height = bottom - top;
                let mut pixels = vec![0; (width * height) as usize];
                // Underlines break around descenders. Measure their coverage at
                // the physical resolution, keeping a one-guest-pixel clearance.
                let mut descenders = vec![false; width as usize];
                for row in 0..outline.height {
                    for col in 0..outline.width {
                        let alpha = outline.pixels[(row * outline.width + col) as usize];
                        let px = outline.left + col - left;
                        let py = outline.top + row - top;
                        pixels[(py * width + px) as usize] = alpha;
                        if outline.top + row >= 0 && alpha >= 128 {
                            for nearby in (px - scale).max(0)..=(px + scale).min(width - 1) {
                                descenders[nearby as usize] = true;
                            }
                        }
                    }
                }
                for px in -left..i32::from(advance) * scale - left {
                    if !descenders[px as usize] {
                        for py in scale - top..(1 + i32::from(thickness)) * scale - top {
                            pixels[(py * width + px) as usize] = 255;
                        }
                    }
                }
                outline = OutlineGlyph {
                    pixels: pixels.into(),
                    width,
                    height,
                    left,
                    top,
                };
            }
            p.glyph = Some((outline, x, y));
            super::note_store_filter_event();
            p.glyph_count += 1;
        }
    }

    /// Synthesize hollow outline/shadow masks on the physical grid using the
    /// same smear-and-remove rule as the logical QuickDraw renderer.
    pub(crate) fn style_outline_glyph(
        &mut self,
        style: crate::quickdraw::text::QuickDrawTextStyle,
    ) {
        let Some(mut p) = self.as_mut() else {
            return;
        };
        let p = &mut *p;
        let Some((glyph, _, _)) = &mut p.glyph else {
            return;
        };
        let Some(radius) = style.smear_max() else {
            return;
        };
        let scale = p.scale as i32;
        let pad = scale;
        let width = glyph.width + pad + radius * scale;
        let height = glyph.height + pad + radius * scale;
        let mut pixels = vec![0u8; (width * height) as usize];
        for y in 0..height {
            for x in 0..width {
                let mut alpha = 0;
                for dy in -scale..=radius * scale {
                    for dx in -scale..=radius * scale {
                        let gx = x - pad - dx;
                        let gy = y - pad - dy;
                        if gx >= 0 && gy >= 0 && gx < glyph.width && gy < glyph.height {
                            alpha = alpha.max(glyph.pixels[(gy * glyph.width + gx) as usize]);
                        }
                    }
                }
                let gx = x - pad;
                let gy = y - pad;
                if gx >= 0 && gy >= 0 && gx < glyph.width && gy < glyph.height {
                    alpha = alpha.saturating_sub(glyph.pixels[(gy * glyph.width + gx) as usize]);
                }
                pixels[(y * width + x) as usize] = alpha;
            }
        }
        glyph.left -= pad;
        glyph.top += style.glyph_y_offset() * scale - pad;
        glyph.width = width;
        glyph.height = height;
        glyph.pixels = pixels.into();
    }

    pub(crate) fn end_outline_glyph(&mut self) {
        if let Some(mut p) = self.as_mut() {
            p.glyph = None;
            super::note_store_filter_event();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn bus() -> MacMemoryBus {
        let mut bus = MacMemoryBus::new(1024 * 1024);
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        bus.fill_bytes(0x1000, 64, 255);
        bus.enable_outline_presentation((0x1000, 8, 8, 8, 8), palette, 2);
        bus
    }

    pub(super) fn paint_detail(bus: &mut MacMemoryBus, address: u32) {
        bus.presentation.as_mut().unwrap().glyph = Some((
            OutlineGlyph {
                pixels: vec![64, 255, 0, 128].into(),
                width: 2,
                height: 2,
                left: 0,
                top: 0,
            },
            0,
            0,
        ));
        bus.outline_glyph_pixel(address, 0, 0, 0);
        bus.write_byte(address, 0);
        bus.end_outline_glyph();
    }

    #[test]
    fn write_bytes_on_screen_matches_per_byte_write_across_plain_text_and_padding() {
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        // 1. Wide single-row (>= PLAIN_RUN_MIN) and multi-row contiguous writes (row_bytes == width).
        let (base, width, height) = (0x2000u32, 64u32, 4u32);
        let mut fast = MacMemoryBus::new(1024 * 1024);
        let mut ref_bus = MacMemoryBus::new(1024 * 1024);
        for b in [&mut fast, &mut ref_bus] {
            b.fill_bytes(base, width * height, 0x11);
            b.enable_outline_presentation((base, width, width as u16, height as u16, 8), palette, 2);
            paint_detail(b, base + 10);
            paint_detail(b, base + width + 30);
        }

        // Unchanged plain row (row 2) must not bump revision on either path.
        let rev_before = fast.presentation.as_ref().unwrap().revision;
        let unchanged = vec![0x11u8; width as usize];
        fast.presentation.write_bytes(base + width * 2, &unchanged);
        {
            let mut p = ref_bus.presentation.as_mut().unwrap();
            for (i, &v) in unchanged.iter().enumerate() {
                p.write(base + width * 2 + i as u32, v);
            }
        }
        assert_eq!(fast.presentation.as_ref().unwrap().revision, rev_before);
        assert_eq!(
            fast.presentation.as_ref().unwrap().revision,
            ref_bus.presentation.as_ref().unwrap().revision
        );

        // Single-row write on row 0 clears text cell at col 10 and updates plain pixels.
        let row0: Vec<u8> = (0..width as usize)
            .map(|i| {
                if i < 6 || i > 58 {
                    0x11
                } else {
                    (i as u8).wrapping_mul(3)
                }
            })
            .collect();
        fast.presentation.write_bytes(base, &row0);
        {
            let mut p = ref_bus.presentation.as_mut().unwrap();
            for (i, &v) in row0.iter().enumerate() {
                p.write(base + i as u32, v);
            }
        }

        // Multi-row contiguous write across rows 1..3 (starting mid-row 1).
        let multi: Vec<u8> = (0..(width as usize * 2 - 12))
            .map(|i| (i as u8).wrapping_add(0x40))
            .collect();
        fast.presentation.write_bytes(base + width + 12, &multi);
        {
            let mut p = ref_bus.presentation.as_mut().unwrap();
            for (i, &v) in multi.iter().enumerate() {
                p.write(base + width + 12 + i as u32, v);
            }
        }

        let pf = fast.presentation.as_ref().unwrap();
        let pr = ref_bus.presentation.as_ref().unwrap();
        assert_eq!(pf.guest_values, pr.guest_values);
        assert_eq!(pf.text_cells, pr.text_cells);
        assert_eq!(pf.text_cell_count, pr.text_cell_count);
        assert_eq!(pf.text_row_counts, pr.text_row_counts);
        assert_eq!(pf.text_cell_count, 0);

        // 2. Multi-row write with row padding (row_bytes > width) must fall back cleanly
        //    so offscreen detail stored in padding bytes is still invalidated.
        let (pbase, prow, pwidth, pheight) = (0x4000u32, 16u32, 8u16, 3u16);
        let mut padded_fast = MacMemoryBus::new(1024 * 1024);
        let mut padded_ref = MacMemoryBus::new(1024 * 1024);
        for b in [&mut padded_fast, &mut padded_ref] {
            b.fill_bytes(pbase, prow * u32::from(pheight), 0x22);
            b.enable_outline_presentation((pbase, prow, pwidth, pheight, 8), palette, 2);
            paint_detail(b, pbase + 10); // inside row 0 padding (offscreen)
            paint_detail(b, pbase + prow + 2); // inside row 1 visible screen
        }
        let span = vec![0x77u8; (prow * 2) as usize];
        padded_fast.presentation.write_bytes(pbase, &span);
        {
            let mut p = padded_ref.presentation.as_mut().unwrap();
            for (i, &v) in span.iter().enumerate() {
                p.write(pbase + i as u32, v);
            }
        }
        let pf = padded_fast.presentation.as_ref().unwrap();
        let pr = padded_ref.presentation.as_ref().unwrap();
        assert_eq!(pf.guest_values, pr.guest_values);
        assert_eq!(pf.text_cells, pr.text_cells);
        assert_eq!(pf.offscreen.get(pbase + 10), pr.offscreen.get(pbase + 10));
        assert!(pf.offscreen.get(pbase + 10).is_none());
    }

    #[test]
    fn write_bytes_preserves_cpu_recolor_and_superseded_write_semantics() {
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        let base = 0x1000u32;

        // Pending cpu_recolor must be flushed once before bulk on-screen write.
        let mut fast = bus();
        let mut ref_bus = bus();
        for b in [&mut fast, &mut ref_bus] {
            paint_detail(b, base + 2);
            b.begin_cpu_drawing();
            // Recolor both background (255 -> 250) and foreground (0 -> 5) so
            // the recolor map is complete when `finish_cpu_recolor` runs.
            b.write_byte(base + 1, 250);
            b.write_byte(base + 2, 5);
            // Leave `cpu_recolor` pending while exiting cpu_drawing so the next
            // non-CPU write must flush it.
            b.presentation.as_mut().unwrap().cpu_drawing = false;
        }
        // Writing row 1 (unrelated to base + 2) flushes the pending recolor on row 0.
        let row1 = [0x33u8; 8];
        fast.presentation.write_bytes(base + 8, &row1);
        {
            let mut p = ref_bus.presentation.as_mut().unwrap();
            for (i, &v) in row1.iter().enumerate() {
                p.write(base + 8 + i as u32, v);
            }
        }
        assert!(fast.has_visible_outline_detail());
        assert_eq!(
            fast.presentation.as_ref().unwrap().guest_values,
            ref_bus.presentation.as_ref().unwrap().guest_values
        );
        assert_eq!(
            fast.presentation.as_ref().unwrap().text_cells,
            ref_bus.presentation.as_ref().unwrap().text_cells
        );

        // Superseded write must still be honored by falling back to byte-by-byte write.
        let mut sup_fast = MacMemoryBus::new(1024 * 1024);
        let mut sup_ref = MacMemoryBus::new(1024 * 1024);
        for b in [&mut sup_fast, &mut sup_ref] {
            b.fill_bytes(base, 64, 0xaa);
            b.enable_outline_presentation((base, 8, 8, 8, 8), palette, 2);
            b.presentation.as_mut().unwrap().superseded_write = Some(base);
        }
        let row0 = [0x55u8; 8];
        sup_fast.presentation.write_bytes(base, &row0);
        {
            let mut p = sup_ref.presentation.as_mut().unwrap();
            for (i, &v) in row0.iter().enumerate() {
                p.write(base + i as u32, v);
            }
        }
        assert_eq!(
            sup_fast.presentation.as_ref().unwrap().guest_values,
            sup_ref.presentation.as_ref().unwrap().guest_values
        );
        assert_eq!(sup_fast.presentation.as_ref().unwrap().guest_values[0], 0xaa);
        assert_eq!(sup_fast.presentation.as_ref().unwrap().guest_values[1], 0x55);
    }

    #[test]
    fn guest_address_space_write_bytes_uses_screen_span_path_and_clears_text() {
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        let (base, width_px, height) = (0x1000u32, 32u16, 4u16);
        let row_bytes = u32::from(width_px) * 2;
        let mut host_bus = MacMemoryBus::new(1024 * 1024);
        host_bus.fill_bytes(base, row_bytes * u32::from(height), 0);
        host_bus.enable_outline_presentation((base, row_bytes, width_px, height, 16), palette, 2);
        // Mark one text cell on guest row 1 so we verify write_bytes clears it.
        paint_detail(&mut host_bus, base + row_bytes + 4);
        assert!(host_bus.has_visible_outline_detail());

        let mut memory = crate::memory::GuestAddressSpace::new();
        memory.add_region(base, vec![0u8; (row_bytes * u32::from(height)) as usize]);
        memory
            .shared_view()
            .set_presentation(host_bus.presentation.clone());

        // Write row 0 (64 plain changed bytes, no text cells) through GuestAddressSpace::write_bytes,
        // matching ClassicGlFramebuffer::present_rgb555's row-by-row call pattern.
        // The bulk screen-span path must revise Presentation once (not 64 times).
        let red_row: Vec<u8> = (0..width_px).flat_map(|_| 0x7c00u16.to_be_bytes()).collect();
        let rev_before_row0 = host_bus.presentation.as_ref().unwrap().revision;
        assert!(memory.write_bytes(base, &red_row).is_some());
        assert_eq!(
            host_bus.presentation.as_ref().unwrap().revision,
            rev_before_row0 + 1,
            "plain on-screen write_bytes row must update Presentation in a single bulk revision"
        );
        for y in 1..u32::from(height) {
            assert!(memory.write_bytes(base + y * row_bytes, &red_row).is_some());
        }
        {
            let p = host_bus.presentation.as_ref().unwrap();
            assert_eq!(p.text_cell_count, 0);
            assert_eq!(p.guest_values[0], 0x7c);
            assert_eq!(p.guest_values[1], 0x00);
        }
        let rev_after_first = host_bus.presentation.as_ref().unwrap().revision;
        // Re-writing identical rows must leave Presentation revision untouched.
        for y in 0..u32::from(height) {
            assert!(memory.write_bytes(base + y * row_bytes, &red_row).is_some());
        }
        assert_eq!(
            host_bus.presentation.as_ref().unwrap().revision,
            rev_after_first
        );
    }

    #[test]
    fn gpu_rectangle_writeback_preserves_frame_interior_text_and_same_value_paint() {
        use crate::quickdraw::gpu::{
            try_rectangle, QuickDrawGpuCommand, RasterTarget, ReferenceRenderer,
        };
        let mut bus = bus();
        paint_detail(&mut bus, 0x101b);
        bus.quickdraw_gpu_renderer =
            crate::quickdraw::gpu::QuickDrawGpuSlot::new(Box::new(ReferenceRenderer {
                calls: Default::default(),
                failure: 0,
            }));
        let mut command = QuickDrawGpuCommand {
            mask: None,
            polygon_edges: None,
            clip_rows: None,
            area: [0, 0, 8, 8],
            rect: [0, 0, 8, 8],
            border: Some([1, 1]),
            pattern: [0xff; 8],
            transfer: [[0, 255], [0, 0]],
        };
        assert!(try_rectangle(
            &mut bus,
            RasterTarget {
                base: 0x1000,
                row_bytes: 8,
                depth: 8,
                origin: [0, 0]
            },
            command.clone()
        ));
        assert!(
            bus.has_visible_outline_detail(),
            "frame interior must not lose text detail"
        );
        command.border = None;
        command.clip_rows = Some(
            (0..8)
                .map(|y| if y == 3 { vec![0, 3, 4, 8] } else { vec![0, 8] })
                .collect(),
        );
        assert!(try_rectangle(
            &mut bus,
            RasterTarget {
                base: 0x1000,
                row_bytes: 8,
                depth: 8,
                origin: [0, 0]
            },
            command.clone()
        ));
        assert!(
            bus.has_visible_outline_detail(),
            "clip holes must preserve text detail"
        );
        command.clip_rows = None;

        assert!(try_rectangle(
            &mut bus,
            RasterTarget {
                base: 0x1000,
                row_bytes: 8,
                depth: 8,
                origin: [0, 0]
            },
            command
        ));
        assert!(
            !bus.has_visible_outline_detail(),
            "same-value paint must invalidate text detail"
        );
    }

    #[test]
    fn gpu_copybits_palette_transfers_preserve_retained_source_detail() {
        use crate::copy_bits::{BytePixmap, RowCopy, RowCopyOutcome};
        for mapped in [false, true] {
            let mut expected = None;
            for gpu in [false, true] {
                let mut bus = bus();
                paint_detail(&mut bus, 0x1002);
                let calls = std::rc::Rc::new(std::cell::Cell::new(0));
                if gpu {
                    bus.quickdraw_gpu_renderer = crate::quickdraw::gpu::QuickDrawGpuSlot::new(
                        Box::new(crate::quickdraw::gpu::ReferenceRenderer {
                            calls: calls.clone(),
                            failure: 0,
                        }),
                    );
                }
                let bitmap = BytePixmap {
                    base: 0x1000,
                    row_bytes: 8,
                    depth: 8,
                    bounds: [0, 0, 8, 8],
                };
                let palette = std::array::from_fn(|i| 255 - i as u8);
                let result = RowCopy {
                    mode: 0,
                    source: bitmap,
                    destination: bitmap,
                    source_rect: [0, 0, 4, 8],
                    destination_rect: [4, 0, 8, 8],
                    clip: [0, 0, 8, 8],
                    palette: mapped.then_some(&palette),
                }
                .execute(&mut bus);
                assert_eq!(result, RowCopyOutcome::Completed);
                assert_eq!(calls.get(), usize::from(gpu));
                assert!(bus.save_pixel_bytes(0x1022, 1).has_detail_at(0));
                let result = (
                    bus.read_bytes(0x1000, 64),
                    bus.outline_presentation_rgb().unwrap(),
                );
                if let Some(expected) = &expected {
                    assert_eq!(&result, expected);
                } else {
                    expected = Some(result);
                }
            }
        }
    }

    #[test]
    fn gpu_readback_preserves_untouched_retained_text() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1002);
        assert!(bus.has_visible_outline_detail());
        let original: Vec<u8> = (0..64)
            .map(|offset| bus.read_byte(0x1000 + offset))
            .collect();
        let mut memory = crate::memory::GuestAddressSpace::new();
        memory.add_region(0x1000, original);
        memory
            .shared_view()
            .set_presentation(bus.presentation.clone());
        let front = crate::loader::ppc::PpcFrontBuffer {
            base_addr: 0x1000,
            row_bytes: 8,
            width: 8,
            height: 8,
            depth: 8,
        };
        let mut pixels = vec![0x8000; 64];
        assert!(crate::loader::ppc::qd3d_gpu::commit_indexed_pixels(
            &mut memory,
            front,
            &pixels
        ));
        assert!(
            bus.has_visible_outline_detail(),
            "untouched readback cleared text coverage"
        );
        pixels[9] = 0;
        assert!(crate::loader::ppc::qd3d_gpu::commit_indexed_pixels(
            &mut memory,
            front,
            &pixels
        ));
        assert!(
            bus.has_visible_outline_detail(),
            "painting elsewhere cleared text coverage"
        );
        pixels[9] = 0x8000;
        pixels[2] = 0;
        assert!(crate::loader::ppc::qd3d_gpu::commit_indexed_pixels(
            &mut memory,
            front,
            &pixels
        ));
        assert!(
            !bus.has_visible_outline_detail(),
            "painting over text must invalidate its coverage"
        );
    }

    #[test]
    fn plain_bytes_check_sees_text_under_matching_bytes() {
        let mut bus = bus();
        assert!(bus.span_holds_plain_bytes(0x1000, &[255; 8]));
        assert!(!bus.span_holds_plain_bytes(0x1000, &[255, 255, 255, 255, 255, 255, 255, 0]));
        paint_detail(&mut bus, 0x1002);
        let row = bus.read_bytes(0x1000, 8);
        assert!(
            !bus.span_holds_plain_bytes(0x1000, &row),
            "equal bytes over retained text are not plain"
        );
        assert!(bus.span_holds_plain_bytes(0x1003, &row[3..]));
    }

    #[test]
    fn glyph_spans_match_the_per_pixel_calls() {
        let glyph = OutlineGlyph {
            pixels: (0..40 * 6)
                .map(|i| [0, 255, 64, 128, 0, 200, 255][i % 7])
                .collect(),
            width: 40,
            height: 6,
            left: -1,
            top: 0,
        };
        let setup = |start: u32, opaque: bool| {
            let mut bus = MacMemoryBus::new(1024 * 1024);
            let palette = std::array::from_fn(|i| [i as u8; 3]);
            bus.enable_outline_presentation((0x1000, 8, 8, 8, 8), palette, 4);
            for i in 0..96u32 {
                bus.write_byte(start + i, (i * 7) as u8);
            }
            let mut p = bus.presentation.as_mut().unwrap();
            p.glyph = Some((glyph.clone(), 0, 0));
            p.in_text_run = opaque;
            drop(p);
            bus
        };
        let snapshot = |bus: &MacMemoryBus| {
            let p = bus.presentation.as_ref().unwrap();
            let cells: Vec<(u32, DetailCell)> = p
                .offscreen
                .addresses()
                .into_iter()
                .map(|address| (address, (*p.offscreen.get(address).unwrap()).clone()))
                .collect();
            (
                cells,
                p.revision,
                p.offscreen_bounds,
                p.store_filter_new_pages.clone(),
                p.offscreen_run_ink.clone(),
            )
        };
        for lanes in [1usize, 2, 4] {
            for opaque in [false, true] {
                // Within a chunk, across a 256-byte chunk and across a page.
                for start in [0x4_0010u32, 0x4_00F8, 0x4_0FF0] {
                    let mut per_pixel = setup(start, opaque);
                    let mut span = setup(start, opaque);
                    let count = 20;
                    for (y, foreground) in
                        [(1i16, 0x0A0B_0C0Du32), (1, 0x1112_1314), (2, 0x0A0B_0C0D)]
                    {
                        for i in 0..count * lanes {
                            let lane = i % lanes;
                            per_pixel.outline_glyph_pixel(
                                start + i as u32,
                                3 + (i / lanes) as i16,
                                y,
                                (foreground >> ((lanes - 1 - lane) * 8)) as u8,
                            );
                        }
                        span.outline_glyph_span(
                            start,
                            (3, y),
                            count,
                            lanes,
                            foreground,
                            &[255; 20],
                        );
                        assert_eq!(
                            snapshot(&span),
                            snapshot(&per_pixel),
                            "lanes {lanes} opaque {opaque} start {start:#x} y {y}"
                        );
                    }
                }
            }
        }
    }

    /// A glyph span makes no cell for a pixel the glyph leaves uncovered and
    /// the bitmap glyph does not store to, where the per-pixel path makes a
    /// blank one: once the bitmap glyph's stores land and the rows reach the
    /// screen, both look the same.
    #[test]
    fn glyph_spans_skip_blank_cells_that_nothing_stores_to() {
        // Coverage in glyph pixels 0, 3 and 6 of each row; the rest blank.
        let glyph = OutlineGlyph {
            pixels: (0..32 * 8)
                .map(|i| if (i % 32 / 4) % 3 == 0 { 200 } else { 0 })
                .collect(),
            width: 32,
            height: 8,
            left: 0,
            top: 0,
        };
        let start = 0x4_0010u32;
        // Bitmap stores at a covered pixel (0) and two uncovered ones (1, 4).
        let stored = [255u8, 255, 0, 0, 255, 0, 0, 0];
        let foreground = 0x2A;
        for opaque in [false, true] {
            let setup = || {
                let mut bus = MacMemoryBus::new(1024 * 1024);
                let palette = std::array::from_fn(|i| [i as u8, (i * 3) as u8, 255 - i as u8]);
                bus.enable_outline_presentation((0x1000, 8, 8, 8, 8), palette, 4);
                for i in 0..16u32 {
                    bus.write_byte(start + i, 0x10 + i as u8);
                }
                let mut p = bus.presentation.as_mut().unwrap();
                p.glyph = Some((glyph.clone(), 0, 0));
                p.in_text_run = opaque;
                drop(p);
                bus
            };
            let mut per_pixel = setup();
            let mut span = setup();
            for y in 0..2i16 {
                let row = start + y as u32 * 8;
                for x in 0..8u32 {
                    per_pixel.outline_glyph_pixel(row + x, x as i16, y, foreground);
                }
                span.outline_glyph_span(row, (0, y), 8, 1, u32::from(foreground), &stored);
                for bus in [&mut per_pixel, &mut span] {
                    for (x, &alpha) in stored.iter().enumerate() {
                        if alpha != 0 {
                            bus.write_byte(row + x as u32, foreground);
                        }
                    }
                }
            }
            let cells = |bus: &MacMemoryBus| {
                bus.presentation
                    .as_ref()
                    .unwrap()
                    .offscreen
                    .addresses()
                    .len()
            };
            assert!(
                cells(&span) < cells(&per_pixel),
                "opaque {opaque}: blank cells skipped"
            );
            for bus in [&mut per_pixel, &mut span] {
                bus.end_outline_glyph();
                let pixels = bus.read_bytes(start, 16);
                assert!(bus.copy_detail_rows(
                    &[(start, 0x1000), (start + 8, 0x1008)],
                    &pixels,
                    8,
                    None
                ));
            }
            assert_eq!(
                span.read_bytes(0x1000, 16),
                per_pixel.read_bytes(0x1000, 16),
                "opaque {opaque}: RAM"
            );
            assert_eq!(
                span.outline_presentation_rgb(),
                per_pixel.outline_presentation_rgb(),
                "opaque {opaque}: rendered"
            );
        }
    }

    /// A row's sampler reads every pixel's coverage exactly as sampling the
    /// glyph one sample at a time does, at every scale, over and around
    /// glyphs whose edges fall inside cells.
    #[test]
    fn glyph_row_samples_match_per_sample_coverage() {
        let per_sample =
            |glyph: &OutlineGlyph, (h, v): (i16, i16), scale: i32, (x, y): (i16, i16)| {
                let gx0 = (i32::from(x) - i32::from(h)) * scale - glyph.left;
                let gy0 = (i32::from(y) - i32::from(v)) * scale - glyph.top;
                let mut alphas = [0u8; TILE_SAMPLES];
                let mut any = false;
                for sy in 0..scale {
                    for sx in 0..scale {
                        let (gx, gy) = (gx0 + sx, gy0 + sy);
                        if gx >= 0 && gx < glyph.width && gy >= 0 && gy < glyph.height {
                            let alpha = glyph.pixels[(gy * glyph.width + gx) as usize];
                            alphas[(sy * scale + sx) as usize] = alpha;
                            any |= alpha != 0;
                        }
                    }
                }
                any.then_some(alphas)
            };
        for scale in 1..=4i32 {
            for (width, height, left, top) in [(9, 7, -3, 2), (13, 11, 1, -5), (4, 4, 0, 0)] {
                let glyph = OutlineGlyph {
                    pixels: (0..width * height)
                        .map(|i| [0, 255, 0, 90, 0, 0, 17][(i * 5 % 7) as usize])
                        .collect(),
                    width,
                    height,
                    left,
                    top,
                };
                let (h, v) = (2i16, -1i16);
                for y in -8..8i16 {
                    let rows = GlyphRowSamples::new((&glyph, h, v), scale as u32, y);
                    for x in -8..12i16 {
                        assert_eq!(
                            rows.cell(x),
                            per_sample(&glyph, (h, v), scale, (x, y)),
                            "scale {scale} glyph {width}x{height} at ({left},{top}) pixel ({x},{y})"
                        );
                    }
                }
            }
        }
    }

    /// JIT store filter bytes: [0] global, [1 + page] per 4 KiB page.
    fn page_byte(bus: &MacMemoryBus, address: u32) -> u8 {
        bus.store_filter_byte(1 + (address >> STORE_FILTER_PAGE_SHIFT) as usize)
            .unwrap()
    }

    #[test]
    fn store_filter_learns_plain_and_observed_pages() {
        let mut bus = bus();
        assert!(!bus.store_filter_for_batch().is_null());
        assert_eq!(page_byte(&bus, 0x2_0000), 1, "unknown until written");
        bus.write_long(0x2_0000, 7);
        assert_eq!(page_byte(&bus, 0x2_0000), 0, "plain RAM page");
        bus.write_byte(0x1004, 3);
        assert_eq!(page_byte(&bus, 0x1004), 2, "the screen page is observed");
        bus.write_word(0x2_0ffe, 1);
        assert_eq!(bus.store_filter_byte(0), Some(0), "no probe, no glyph");
    }

    #[test]
    fn new_offscreen_detail_withdraws_a_plain_proof() {
        let mut bus = bus();
        bus.store_filter_for_batch();
        bus.write_long(0x3_0000, 1);
        assert_eq!(page_byte(&bus, 0x3_0000), 0);
        paint_detail(&mut bus, 0x3_0010);
        bus.store_filter_for_batch();
        assert_ne!(
            page_byte(&bus, 0x3_0000),
            0,
            "offscreen detail now lives here"
        );
        // Other proven pages are untouched by an incremental change.
        bus.write_long(0x4_0000, 1);
        paint_detail(&mut bus, 0x3_0020);
        bus.store_filter_for_batch();
        assert_eq!(page_byte(&bus, 0x4_0000), 0);
    }

    #[test]
    fn replacing_the_presentation_resets_every_proof() {
        let mut bus = bus();
        bus.store_filter_for_batch();
        bus.write_long(0x2_0000, 1);
        assert_eq!(page_byte(&bus, 0x2_0000), 0);
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        bus.enable_outline_presentation((0x1000, 8, 8, 8, 8), palette, 2);
        bus.store_filter_for_batch();
        assert_eq!(page_byte(&bus, 0x2_0000), 1);
    }

    #[test]
    fn protected_code_resets_proofs_and_is_never_plain() {
        let mut bus = bus();
        bus.store_filter_for_batch();
        bus.write_long(0x5_0000, 1);
        assert_eq!(page_byte(&bus, 0x5_0000), 0);
        bus.protect_readonly_code(0x5_0100, 16);
        bus.store_filter_for_batch();
        assert_eq!(page_byte(&bus, 0x5_0000), 1);
        bus.write_long(0x5_0000, 2);
        assert_eq!(
            page_byte(&bus, 0x5_0000),
            2,
            "the page holds protected code"
        );
    }

    #[test]
    fn an_overlapping_copy_is_the_same_with_a_write_probe_armed() {
        // A destination above an overlapping source, away from the screen.
        let copy = |probe: bool| {
            let mut bus = bus();
            for i in 0..16u32 {
                bus.write_byte(0x8_0000 + i, i as u8 + 1);
            }
            if probe {
                bus.begin_write_probe();
            }
            assert!(bus.copy_ram_bytes(0x8_0000, 0x8_0004, 12));
            if probe {
                bus.cancel_write_probe();
            }
            bus.read_bytes(0x8_0000, 16)
        };
        let plain = copy(false);
        assert_eq!(plain, [1, 2, 3, 4, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        assert_eq!(copy(true), plain);
    }

    #[test]
    fn an_active_write_probe_sets_the_global_byte() {
        let mut bus = bus();
        bus.store_filter_for_batch();
        bus.begin_write_probe();
        bus.store_filter_for_batch();
        assert_eq!(bus.store_filter_byte(0), Some(1));
        let suspended = bus.suspend_write_probe().unwrap();
        bus.store_filter_for_batch();
        assert_eq!(
            bus.store_filter_byte(0),
            Some(0),
            "suspended probes record nothing"
        );
        bus.resume_write_probe(suspended);
        bus.store_filter_for_batch();
        assert_eq!(bus.store_filter_byte(0), Some(1));
        bus.finish_write_probe_unchanged();
        bus.store_filter_for_batch();
        assert_eq!(bus.store_filter_byte(0), Some(0));
    }

    #[test]
    fn unobserved_wide_writes_stay_on_probe_fast_path_with_presentation() {
        let mut bus = bus();
        // Store count on unobserved RAM with a presentation installed must
        // count one store per `write_long` (matching the non-presentation
        // path), not four split byte writes.
        bus.begin_write_probe();
        for _ in 0..(super::super::bus::WRITE_PROBE_MAX_STORES - 1) as usize {
            bus.write_long(0x8_0000, 0x1234_5678);
        }
        bus.write_long(0x8_0000, 0);
        assert!(
            !bus.take_write_probe_overflow(),
            "wide stores to unobserved RAM must not split into per-byte stores"
        );
        assert!(bus.finish_write_probe_unchanged());

        // Bulk unobserved operations remain observed by the write probe.
        bus.begin_write_probe();
        bus.write_word(0x8_0010, 0xABCD);
        bus.write_bytes(0x8_0020, &[1, 2, 3, 4]);
        bus.fill_bytes(0x8_0030, 4, 0x55);
        bus.fill_zeros(0x8_0030, 4);
        assert!(bus.copy_ram_bytes(0x8_0020, 0x8_0040, 4));
        let mut identity = [0u8; 256];
        for (i, slot) in identity.iter_mut().enumerate() {
            *slot = i as u8;
        }
        assert!(bus.copy_mapped_ram_bytes(0x8_0020, 0x8_0050, 4, &identity));
        assert!(!bus.finish_write_probe_unchanged());

        // An observed framebuffer write while a probe is armed must still
        // pass through presentation and invalidate retained outline detail.
        paint_detail(&mut bus, 0x1002);
        assert!(bus.has_visible_outline_detail());
        bus.begin_write_probe();
        bus.write_long(0x1000, 0x1122_3344);
        assert!(
            !bus.has_visible_outline_detail(),
            "observed screen writes must still reach presentation under a write probe"
        );
        assert!(!bus.finish_write_probe_unchanged());
    }

    #[test]
    fn write_probe_overflow_clears_store_filter_global_byte_immediately() {
        let mut bus = bus();
        bus.store_filter_for_batch();

        // Distinct-word overflow via wide stores clears filter[0] immediately
        // without waiting for a new batch or a byte write.
        bus.begin_write_probe();
        bus.store_filter_for_batch();
        assert_eq!(bus.store_filter_byte(0), Some(1));
        for word in 0..=super::super::bus::WRITE_PROBE_MAX_ENTRIES as u32 {
            bus.write_long(0x8_0000 + word * 4, 0xA5A5_5A5A);
        }
        assert!(bus.take_write_probe_overflow());
        assert_eq!(
            bus.store_filter_byte(0),
            Some(0),
            "distinct-word overflow must clear the JIT store filter global byte immediately"
        );

        // Store-count overflow via repeated wide stores to one word.
        bus.begin_write_probe();
        bus.store_filter_for_batch();
        assert_eq!(bus.store_filter_byte(0), Some(1));
        for _ in 0..=super::super::bus::WRITE_PROBE_MAX_STORES {
            bus.write_long(0x8_0000, 0x1111_2222);
        }
        assert!(bus.take_write_probe_overflow());
        assert_eq!(
            bus.store_filter_byte(0),
            Some(0),
            "store-count overflow must clear the JIT store filter global byte immediately"
        );

        // Single oversized bulk write overflows in O(1) and clears filter[0].
        bus.begin_write_probe();
        bus.store_filter_for_batch();
        assert_eq!(bus.store_filter_byte(0), Some(1));
        bus.fill_zeros(
            0x8_0000,
            (super::super::bus::WRITE_PROBE_MAX_ENTRIES as u32 + 1) * 4,
        );
        assert!(bus.take_write_probe_overflow());
        assert_eq!(
            bus.store_filter_byte(0),
            Some(0),
            "oversized range overflow must clear the JIT store filter global byte immediately"
        );
    }

    /// A screen whose rows may be wider than their visible pixels, so spans
    /// can start in padding, cross a row, or leave the framebuffer entirely.
    fn padded_bus(row_bytes: u16, width: u16, height: u16, scale: u32) -> MacMemoryBus {
        let mut bus = MacMemoryBus::new(1024 * 1024);
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        bus.fill_bytes(0x1000, u32::from(row_bytes) * u32::from(height), 255);
        bus.enable_outline_presentation(
            (0x1000, u32::from(row_bytes), width, height, 8),
            palette,
            scale,
        );
        bus
    }

    #[test]
    fn range_capture_agrees_with_the_per_byte_oracle() {
        // Screen text, text in row padding (x >= width), and retained glyphs
        // before, after and between screen rows, captured over every span
        // that starts and ends around them.
        let mut bus = padded_bus(12, 8, 8, 2);
        for address in [
            0x1000, 0x1003, 0x1009, 0x100b, 0x1025, 0x105f, 0x0ffd, 0x1060, 0x1063,
        ] {
            paint_detail(&mut bus, address);
        }
        let points = [
            0x0ff8u32, 0x0ffd, 0x0ffe, 0x1000, 0x1004, 0x1008, 0x100b, 0x100c, 0x1024, 0x1026,
            0x105f, 0x1060, 0x1064,
        ];
        let mut compared = 0;
        for &start in &points {
            for &end in &points {
                if end <= start {
                    continue;
                }
                let len = (end - start) as usize;
                let mut oracle = SavedPixels::from(bus.read_bytes(start, len));
                bus.capture_pixel_detail(&mut oracle, 0, start, len);
                let fast = bus.save_pixel_bytes(start, len);
                assert_eq!(fast.values, oracle.values, "{start:#x}+{len}");
                let keys = |p: &SavedPixels| {
                    let mut k: Vec<_> = p.detail.iter().map(|(&i, c)| (i, (**c).clone())).collect();
                    k.sort_by_key(|(i, _)| *i);
                    k
                };
                assert_eq!(keys(&fast), keys(&oracle), "{start:#x}+{len}");
                compared += 1;
            }
        }
        assert!(compared > 50);
    }

    #[test]
    fn ink_mask_tracks_the_ink_map_through_draws_overwrites_and_restores() {
        for scale in [2u32, 4] {
            let mut bus = padded_bus(10, 8, 6, scale);
            let check = |bus: &MacMemoryBus, step: &str| {
                assert!(
                    bus.presentation.as_ref().unwrap().ink_mask_matches_ink(),
                    "scale={scale} {step}"
                );
            };
            // Antialiased glyphs (partial and full alpha) across two rows.
            for address in [0x1000u32, 0x1001, 0x1003, 0x1000 + 10, 0x1000 + 12] {
                paint_detail(&mut bus, address);
                check(&bus, "after glyph");
            }
            let saved = bus.save_pixel_bytes(0x1000, 16);
            // Plain overwrites of text cells, including one to the same value.
            for (address, value) in [(0x1001u32, 7u8), (0x1000 + 10, 9), (0x1003, 0)] {
                bus.write_byte(address, value);
                check(&bus, "after overwrite");
            }
            // Restoring the snapshot puts retained detail back.
            bus.restore_saved_pixels(0x1000, &saved, 0, saved.len());
            check(&bus, "after restore");
            // Redraw over existing ink, then erase everything plainly.
            paint_detail(&mut bus, 0x1000);
            check(&bus, "after redraw");
            for address in 0x1000u32..0x1000 + 20 {
                bus.write_byte(address, 3);
            }
            check(&bus, "after erase");
        }
    }

    #[test]
    fn divide_row_matches_hardware_division() {
        for row_bytes in [
            1u32, 2, 3, 7, 8, 10, 63, 64, 640, 641, 832, 1024, 1920, 4095, 65535,
        ] {
            let reciprocal = (1u64 << 32) / u64::from(row_bytes);
            let offsets = (0u32..5000)
                .chain((0..64).map(|k| u32::MAX - k))
                .chain((1..4096u32).map(|k| k.wrapping_mul(0x9E37_79B9)))
                .chain((0..2000).map(|k| k * row_bytes))
                .chain((1..2000).map(|k| k * row_bytes - 1));
            for offset in offsets {
                assert_eq!(
                    divide_row(offset, row_bytes, reciprocal),
                    (offset % row_bytes, offset / row_bytes),
                    "{offset} / {row_bytes}"
                );
            }
        }
    }

    /// The bulk CopyBits row path must leave RAM, the rendered presentation
    /// and any later snapshot exactly as the per-pixel copy does, whether it
    /// takes the fast path (plain rows, plain offscreen RAM) or declines
    /// (source text detail, rows crossing the padding).
    #[test]
    fn plain_copy_rows_match_the_per_pixel_copy() {
        use crate::copy_bits::CopyBitsMemory;
        let inverted: [u8; 256] = std::array::from_fn(|i| (255 - i) as u8);
        let source = 0x3_0000u32;
        let setup = || {
            let mut bus = padded_bus(10, 8, 6, 2);
            // Unrelated retained text elsewhere on screen and offscreen.
            paint_detail(&mut bus, 0x1000 + 10 * 3 + 1);
            paint_detail(&mut bus, 0x4_0000);
            bus
        };
        // (destination, length, source detail offsets, fast path expected)
        for (destination, len, detail, bulk) in [
            (0x1000u32, 8usize, vec![], true),
            (0x1000 + 10 + 3, 3, vec![], true),
            // Crosses the row padding into the next row: declines.
            (0x1000 + 10 * 2 + 6, 6, vec![], false),
            (0x2_0000, 16, vec![], true),
            (0x1000 + 10 * 4, 8, vec![2usize], false),
            (0x2_0100, 8, vec![0usize, 7], false),
            // Overwrites the retained offscreen glyph: declines.
            (0x4_0000 - 2, 4, vec![], false),
            // The screen row that already holds unrelated text: cleared
            // cell by cell in one pass.
            (0x1000 + 10 * 3, 8, vec![], true),
            // Source text onto that row: not a plain span.
            (0x1000 + 10 * 3, 8, vec![4usize], false),
        ] {
            for palette in [None, Some(&inverted)] {
                let mut fast = setup();
                let mut slow = setup();
                for bus in [&mut fast, &mut slow] {
                    for i in 0..len as u32 {
                        bus.write_byte(source + i, (i * 37 + 5) as u8);
                    }
                    for &offset in &detail {
                        paint_detail(bus, source + offset as u32);
                    }
                }
                let pixels = fast.save_pixel_bytes(source, len);
                let context = format!(
                    "{destination:#x}+{len} detail={detail:?} palette={}",
                    palette.is_some()
                );
                let mut probe = setup();
                for i in 0..len as u32 {
                    probe.write_byte(source + i, (i * 37 + 5) as u8);
                }
                for &offset in &detail {
                    paint_detail(&mut probe, source + offset as u32);
                }
                assert_eq!(
                    !pixels.has_detail_in(0..len)
                        && probe.write_plain_copy_span(destination, &pixels, 0, len, palette),
                    bulk,
                    "{context}: fast path taken"
                );
                fast.write_copy_pixels(destination, &pixels, 0, len, palette)
                    .expect("writable destination");
                for i in 0..len {
                    slow.copy_saved_pixel(destination + i as u32, &pixels, i, |index| {
                        palette.map_or(index, |table| table[index as usize])
                    });
                }
                assert_eq!(
                    fast.read_bytes(destination, len),
                    slow.read_bytes(destination, len),
                    "{context}: RAM"
                );
                assert_eq!(
                    fast.outline_presentation_rgb(),
                    slow.outline_presentation_rgb(),
                    "{context}: rendered"
                );
                let after_fast = fast.save_pixel_bytes(destination - 2, len + 4);
                let after_slow = slow.save_pixel_bytes(destination - 2, len + 4);
                assert_eq!(
                    after_fast.values, after_slow.values,
                    "{context}: snapshot values"
                );
                let keys = |p: &SavedPixels| {
                    let mut k: Vec<_> = p.detail.iter().map(|(&i, c)| (i, (**c).clone())).collect();
                    k.sort_by_key(|(i, _)| *i);
                    k
                };
                assert_eq!(
                    keys(&after_fast),
                    keys(&after_slow),
                    "{context}: snapshot detail"
                );
            }
        }
    }

    /// Copying text skips the store's own presentation update, which only
    /// clears the destination before `put_detail` replaces the cell. The
    /// result must equal doing both, whatever the destination held: the same
    /// text (a HUD redrawn every frame), other text, or plain pixels.
    #[test]
    fn copying_text_matches_the_full_store_and_detail() {
        let source = 0x3_0000u32;
        let inverted: [u8; 256] = std::array::from_fn(|i| (255 - i) as u8);
        for destination in [0x1000u32 + 10 * 2 + 1, 0x4_0000] {
            for prior in ["same text", "other text", "plain"] {
                for palette in [None, Some(&inverted)] {
                    let map = |index: u8| {
                        palette.map_or(index, |table: &[u8; 256]| table[index as usize])
                    };
                    let setup = || {
                        let mut bus = padded_bus(10, 8, 6, 2);
                        paint_detail(&mut bus, source);
                        paint_detail(&mut bus, source + 1);
                        bus.write_byte(source + 2, 9);
                        let pixels = bus.save_pixel_bytes(source, 3);
                        for i in 0..3 {
                            let address = destination + i as u32;
                            match prior {
                                "same text" => bus.copy_saved_pixel(address, &pixels, i, map),
                                "other text" => paint_detail(&mut bus, address),
                                _ => bus.write_byte(address, 3),
                            }
                        }
                        bus
                    };
                    let mut fast = setup();
                    let mut full = setup();
                    let pixels = fast.save_pixel_bytes(source, 3);
                    assert!(pixels.has_detail_at(0) && pixels.has_detail_in(0..2));
                    let revision = |bus: &MacMemoryBus| bus.presentation.as_ref().unwrap().revision;
                    let (fast_before, full_before) = (revision(&fast), revision(&full));
                    for i in 0..3 {
                        let address = destination + i as u32;
                        fast.copy_saved_pixel(address, &pixels, i, map);
                        // The full store, as copies worked before: the byte,
                        // then the mapped cell.
                        full.write_byte(address, map(pixels[i]));
                        if let Some(cell) = pixels.detail.get(&i) {
                            let mut cell = cell.clone();
                            let mapped = Arc::make_mut(&mut cell);
                            mapped.value = map(mapped.value);
                            for index in &mut mapped.indices {
                                *index = map(*index);
                            }
                            for ink in mapped.ink.values_mut() {
                                ink.foreground = map(ink.foreground);
                                ink.background.map(&mut |index| map(index));
                            }
                            full.presentation
                                .as_mut()
                                .unwrap()
                                .put_detail(address, &cell);
                        }
                    }
                    let context = format!("{destination:#x} {prior} palette={}", palette.is_some());
                    if prior == "same text" {
                        assert_eq!(
                            revision(&fast),
                            fast_before,
                            "{context}: presentation untouched"
                        );
                        assert_ne!(
                            revision(&full),
                            full_before,
                            "{context}: full store rebuilt"
                        );
                    }
                    assert_eq!(
                        fast.read_bytes(destination, 3),
                        full.read_bytes(destination, 3),
                        "{context}: RAM"
                    );
                    assert_eq!(
                        fast.outline_presentation_rgb(),
                        full.outline_presentation_rgb(),
                        "{context}: rendered"
                    );
                    let after_fast = fast.save_pixel_bytes(destination - 1, 5);
                    let after_full = full.save_pixel_bytes(destination - 1, 5);
                    assert_eq!(after_fast, after_full, "{context}: snapshot");
                    assert!(
                        after_fast.has_detail_at(1) && after_fast.has_detail_at(2),
                        "{context}: text kept"
                    );
                    // A later plain store must still clear the copied text.
                    fast.write_byte(destination, 7);
                    full.write_byte(destination, 7);
                    assert_eq!(
                        fast.save_pixel_bytes(destination, 1),
                        full.save_pixel_bytes(destination, 1)
                    );
                    assert!(
                        !fast.save_pixel_bytes(destination, 1).has_detail_at(0),
                        "{context}: cleared"
                    );
                    assert_eq!(
                        fast.outline_presentation_rgb(),
                        full.outline_presentation_rgb(),
                        "{context}: cleared render"
                    );
                }
            }
        }
    }

    /// CopyBits through a colour table shares one mapped cell among equal
    /// source cells, starts over when the table changes, and always leaves
    /// the same result as mapping each pixel afresh.
    #[test]
    fn copying_text_through_a_table_shares_mapped_cells() {
        use crate::copy_bits::CopyBitsMemory;
        let inverted: [u8; 256] = std::array::from_fn(|i| (255 - i) as u8);
        let rotated: [u8; 256] = std::array::from_fn(|i| (i as u8).wrapping_add(1));
        let source = 0x3_0000u32;
        let setup = || {
            let mut bus = padded_bus(10, 8, 6, 2);
            // Two equal glyph cells and a plain byte between them.
            paint_detail(&mut bus, source);
            bus.write_byte(source + 1, 9);
            paint_detail(&mut bus, source + 2);
            bus
        };
        let mut fast = setup();
        let mut slow = setup();
        let pixels = fast.save_pixel_bytes(source, 3);
        assert_eq!(
            **pixels.detail.get(&0).unwrap(),
            **pixels.detail.get(&2).unwrap()
        );
        for (row, table) in [(1u32, &inverted), (2, &inverted), (3, &rotated)] {
            let destination = 0x1000 + 10 * row + 1;
            fast.write_copy_pixels(destination, &pixels, 0, 3, Some(table))
                .expect("writable");
            for i in 0..3 {
                slow.copy_saved_pixel(destination + i as u32, &pixels, i, |index| {
                    table[index as usize]
                });
            }
            let context = format!("row {row}");
            assert_eq!(
                fast.read_bytes(destination, 3),
                slow.read_bytes(destination, 3),
                "{context}: RAM"
            );
            assert_eq!(
                fast.outline_presentation_rgb(),
                slow.outline_presentation_rgb(),
                "{context}: rendered"
            );
            assert_eq!(
                fast.save_pixel_bytes(destination, 3),
                slow.save_pixel_bytes(destination, 3),
                "{context}: snapshot"
            );
            // Equal source cells share one entry; a new table starts over.
            assert_eq!(fast.copy_map_cache.len, 1, "{context}: cache entries");
        }
        let mapped = |bus: &MacMemoryBus, address| {
            bus.save_pixel_bytes(address, 1)
                .detail
                .get(&0)
                .cloned()
                .unwrap()
        };
        assert!(Arc::ptr_eq(
            &mapped(&fast, 0x1000 + 10 + 1),
            &mapped(&fast, 0x1000 + 10 + 3)
        ));
    }

    /// Copying rows of offscreen text to the screen straight from the chunk
    /// store leaves exactly what capturing each source row and copying it a
    /// pixel at a time leaves, whatever the destination held and with or
    /// without a colour table.
    #[test]
    fn plain_row_paste_marks_only_changed_rows() {
        let mut bus = bus();
        let source = 0x8000;
        bus.write_bytes(source, &[1, 2, 3, 4, 5, 6, 7, 8]);
        let pixels = bus.read_bytes(source, 8);
        let before = bus.screen_mark().expect("presented screen");
        assert!(bus.copy_detail_rows(&[(source, 0x1000 + 8)], &pixels, 8, None));
        assert_eq!(bus.read_bytes(0x1000 + 8, 8), pixels);
        assert!(
            !bus.screen_rect_unchanged_since(before, (1, 0, 8, 1)),
            "the pasted row reports a change"
        );
        assert!(
            bus.screen_rect_unchanged_since(before, (0, 0, 8, 1)),
            "the row above does not"
        );
        let again = bus.screen_mark().expect("presented screen");
        assert!(bus.copy_detail_rows(&[(source, 0x1000 + 8)], &pixels, 8, None));
        assert!(
            bus.screen_rect_unchanged_since(again, (1, 0, 8, 1)),
            "pasting the same bytes changes nothing"
        );
    }

    /// A plain row written through the host sync marks exactly the tiles it
    /// covers, stores every byte, and counts as one change; the same bytes
    /// again change nothing.
    #[test]
    fn plain_row_sync_marks_its_tiles_and_records_every_byte() {
        const BASE: u32 = 0x1000;
        let mut bus = MacMemoryBus::new(1024 * 1024);
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        // Four 16-pixel tiles per row.
        bus.fill_bytes(BASE, 64 * 4, 255);
        bus.enable_outline_presentation((BASE, 64, 64, 4, 8), palette, 2);
        let row: Vec<u8> = (0..24u8).map(|n| n.wrapping_mul(7) + 1).collect();
        let address = BASE + 64 + 20;
        let before = bus.screen_mark().expect("presented screen");
        let revision = bus.presentation_epoch().unwrap();

        assert!(bus.write_plain_presented_bytes(address, &row));

        assert_eq!(bus.read_bytes(address, 24), row);
        assert_eq!(bus.presentation_epoch(), Some(revision + 1));
        // The mirror holds the whole row and nothing beside it.
        let mirrored =
            bus.presentation.as_ref().unwrap().guest_values[64 + 19..64 + 45].to_vec();
        let expected: Vec<u8> = std::iter::once(255)
            .chain(row.iter().copied())
            .chain(std::iter::once(255))
            .collect();
        assert_eq!(mirrored, expected);
        // Columns 20..44 of row 1 lie in tiles 1 and 2.
        for (tile, changed) in [(0, false), (1, true), (2, true), (3, false)] {
            assert_eq!(
                !bus.screen_rect_unchanged_since(before, (1, tile * 16, 16, 1)),
                changed,
                "tile {tile}"
            );
        }
        assert!(bus.screen_rect_unchanged_since(before, (0, 0, 64, 1)));
        assert!(bus.screen_rect_unchanged_since(before, (2, 0, 64, 1)));

        // The same row again is no change at all.
        let again = bus.screen_mark().expect("presented screen");
        assert!(bus.write_plain_presented_bytes(address, &row));
        assert_eq!(bus.presentation_epoch(), Some(revision + 1));
        assert!(bus.screen_rect_unchanged_since(again, (1, 0, 64, 1)));

        // A change in the last byte alone is still seen.
        let mut other = row.clone();
        *other.last_mut().unwrap() ^= 0x40;
        assert!(bus.write_plain_presented_bytes(address, &other));
        assert_eq!(bus.presentation_epoch(), Some(revision + 2));
        assert!(!bus.screen_rect_unchanged_since(again, (1, 32, 16, 1)));
    }

    #[test]
    fn long_plain_runs_copy_to_the_screen_like_the_per_pixel_copy() {
        use crate::copy_bits::{BytePixmap, CopyBitsMemory, RowCopy, RowCopyOutcome};
        let inverted: [u8; 256] = std::array::from_fn(|i| (255 - i) as u8);
        let source = 0x3_0000u32;
        let (row_len, rows) = (32usize, 2u32);
        let destination = |row: u32| 0x1000 + (1 + row) * 40 + 4;
        // Source text at columns 10 and 25 splits each row into plain runs of
        // 10, 14 and 6 bytes: two take the bulk path, one the byte path.
        for prior in ["plain", "text in a long run", "same bytes", "same bytes, then text"] {
            for palette in [None, Some(&inverted)] {
                let setup = || {
                    let mut bus = padded_bus(40, 40, 4, 2);
                    for row in 0..rows {
                        for i in 0..row_len as u32 {
                            bus.write_byte(source + row * 40 + i, (row * 11 + i * 5) as u8);
                        }
                        paint_detail(&mut bus, source + row * 40 + 10);
                        paint_detail(&mut bus, source + row * 40 + 25);
                    }
                    match prior {
                        "text in a long run" => paint_detail(&mut bus, destination(0) + 17),
                        "same bytes" | "same bytes, then text" => {
                            if prior == "same bytes, then text" {
                                // The text cell below keeps the byte the copy
                                // stores, so only its text marks it for work.
                                let zero = palette.map_or(0, |_| 255);
                                bus.write_byte(source + 20, zero);
                            }
                            for row in 0..rows {
                                let pixels = bus.read_bytes(source + row * 40, row_len);
                                let mapped: Vec<u8> = pixels
                                    .iter()
                                    .map(|&v| palette.map_or(v, |table| table[v as usize]))
                                    .collect();
                                bus.write_bytes(destination(row), &mapped);
                            }
                            if prior == "same bytes, then text" {
                                // Text partway along the 14-byte run, after
                                // bytes that already match.
                                paint_detail(&mut bus, destination(0) + 20);
                            }
                        }
                        _ => {}
                    }
                    bus
                };
                let mut direct = setup();
                let mut oracle = setup();
                let context = format!("{prior} palette={}", palette.is_some());
                let copy = RowCopy {
                    mode: 0,
                    source: BytePixmap {
                        base: source,
                        row_bytes: 40,
                        depth: 8,
                        bounds: [0, 0, 3, 40],
                    },
                    destination: BytePixmap {
                        base: 0x1000,
                        row_bytes: 40,
                        depth: 8,
                        bounds: [0, 0, 4, 40],
                    },
                    source_rect: [0, 0, 2, 32],
                    destination_rect: [1, 4, 3, 36],
                    clip: [0, 0, 4, 40],
                    palette,
                };
                assert_eq!(
                    copy.execute(&mut direct),
                    RowCopyOutcome::Completed,
                    "{context}"
                );
                let mut pixels = vec![0u8; row_len * rows as usize];
                for row in 0..rows as usize {
                    oracle
                        .read_copy_row(
                            source + row as u32 * 40,
                            &mut pixels[row * row_len..][..row_len],
                        )
                        .unwrap();
                }
                let mut pixels: SavedPixels = pixels.into();
                for row in 0..rows as usize {
                    oracle.capture_copy_detail(
                        source + row as u32 * 40,
                        &mut pixels,
                        row * row_len,
                        row_len,
                    );
                }
                for row in 0..rows {
                    oracle
                        .write_copy_pixels(
                            destination(row),
                            &pixels,
                            row as usize * row_len,
                            row_len,
                            palette,
                        )
                        .expect("writable");
                }
                assert_eq!(
                    direct.read_bytes(0x1000, 160),
                    oracle.read_bytes(0x1000, 160),
                    "{context}: RAM"
                );
                assert_eq!(
                    direct.outline_presentation_rgb(),
                    oracle.outline_presentation_rgb(),
                    "{context}: rendered"
                );
                for row in 0..4 {
                    assert_eq!(
                        direct.save_pixel_bytes(0x1000 + row * 40, 40),
                        oracle.save_pixel_bytes(0x1000 + row * 40, 40),
                        "{context}: snapshot row {row}"
                    );
                }
            }
        }
    }

    #[test]
    fn offscreen_rows_copy_to_the_screen_like_the_per_pixel_copy() {
        use crate::copy_bits::{BytePixmap, CopyBitsMemory, RowCopy, RowCopyOutcome};
        let inverted: [u8; 256] = std::array::from_fn(|i| (255 - i) as u8);
        let source = 0x3_0000u32;
        let (row_len, rows) = (6usize, 2u32);
        let destination = |row: u32| 0x1000 + (1 + row) * 10 + 1;
        for prior in ["plain", "other text", "same text"] {
            for palette in [None, Some(&inverted)] {
                let setup = || {
                    let mut bus = padded_bus(10, 8, 6, 2);
                    for row in 0..rows {
                        for i in 0..row_len as u32 {
                            bus.write_byte(source + row * 10 + i, (row * 7 + i * 3) as u8);
                        }
                        // Text in some columns of each source row.
                        paint_detail(&mut bus, source + row * 10 + 1);
                        paint_detail(&mut bus, source + row * 10 + 4 - row);
                    }
                    match prior {
                        "other text" => paint_detail(&mut bus, destination(0) + 2),
                        "same text" => {
                            let pixels = bus.save_pixel_bytes(source, row_len);
                            bus.write_copy_pixels(destination(0), &pixels, 0, row_len, palette)
                                .expect("writable");
                        }
                        _ => bus.write_byte(destination(1) + 3, 77),
                    }
                    bus
                };
                let mut direct = setup();
                let mut oracle = setup();
                let context = format!("{prior} palette={}", palette.is_some());
                assert!(
                    (0..rows).all(
                        |row| direct.presentation.as_ref().unwrap().can_copy_detail_row(
                            source + row * 10,
                            destination(row),
                            row_len,
                        )
                    ),
                    "{context}: the direct path applies"
                );
                let copy = RowCopy {
                    mode: 0,
                    source: BytePixmap {
                        base: source,
                        row_bytes: 10,
                        depth: 8,
                        bounds: [0, 0, 3, 8],
                    },
                    destination: BytePixmap {
                        base: 0x1000,
                        row_bytes: 10,
                        depth: 8,
                        bounds: [0, 0, 6, 8],
                    },
                    source_rect: [0, 0, 2, 6],
                    destination_rect: [1, 1, 3, 7],
                    clip: [0, 0, 6, 8],
                    palette,
                };
                assert_eq!(
                    copy.execute(&mut direct),
                    RowCopyOutcome::Completed,
                    "{context}"
                );
                // The per-pixel sequence `execute` used before the direct path.
                let mut pixels = vec![0u8; row_len * rows as usize];
                for row in 0..rows as usize {
                    oracle
                        .read_copy_row(
                            source + row as u32 * 10,
                            &mut pixels[row * row_len..][..row_len],
                        )
                        .unwrap();
                }
                let mut pixels: SavedPixels = pixels.into();
                for row in 0..rows as usize {
                    oracle.capture_copy_detail(
                        source + row as u32 * 10,
                        &mut pixels,
                        row * row_len,
                        row_len,
                    );
                }
                for row in 0..rows {
                    oracle
                        .write_copy_pixels(
                            destination(row),
                            &pixels,
                            row as usize * row_len,
                            row_len,
                            palette,
                        )
                        .expect("writable");
                }
                assert_eq!(
                    direct.read_bytes(0x1000, 60),
                    oracle.read_bytes(0x1000, 60),
                    "{context}: RAM"
                );
                assert_eq!(
                    direct.outline_presentation_rgb(),
                    oracle.outline_presentation_rgb(),
                    "{context}: rendered"
                );
                for row in 0..6 {
                    assert_eq!(
                        direct.save_pixel_bytes(0x1000 + row * 10, 10),
                        oracle.save_pixel_bytes(0x1000 + row * 10, 10),
                        "{context}: snapshot row {row}"
                    );
                }
                // A later plain store still clears copied text on both.
                direct.write_byte(destination(0) + 1, 5);
                oracle.write_byte(destination(0) + 1, 5);
                assert_eq!(
                    direct.outline_presentation_rgb(),
                    oracle.outline_presentation_rgb(),
                    "{context}: after store"
                );
            }
        }
    }

    #[test]
    fn detail_rows_copy_between_screen_and_offscreen_like_the_per_pixel_copy() {
        use crate::copy_bits::CopyBitsMemory;
        let inverted: [u8; 256] = std::array::from_fn(|i| (255 - i) as u8);
        let (row_len, rows) = (6usize, 3u32);
        let screen = |row: u32, x: u32| 0x1000 + row * 10 + x;
        let off = |row: u32, x: u32| 0x3_0000 + row * 10 + x;
        // (name, source row address, destination row address)
        type Row = fn(u32) -> u32;
        let cases: [(&str, Row, Row); 6] = [
            (
                "offscreen to screen",
                |r| 0x3_0000 + r * 10,
                |r| 0x1000 + (2 + r) * 10 + 1,
            ),
            (
                "screen down (overlap)",
                |r| 0x1000 + r * 10 + 1,
                |r| 0x1000 + (1 + r) * 10 + 2,
            ),
            (
                "screen up (overlap)",
                |r| 0x1000 + (2 + r) * 10,
                |r| 0x1000 + (1 + r) * 10,
            ),
            ("screen left", |r| 0x1000 + r * 10 + 2, |r| 0x1000 + r * 10),
            (
                "offscreen to offscreen (overlap)",
                |r| 0x3_0000 + r * 10,
                |r| 0x3_0000 + (1 + r) * 10 + 1,
            ),
            (
                "screen to offscreen",
                |r| 0x1000 + r * 10 + 1,
                |r| 0x3_0100 + r * 10,
            ),
        ];
        for (name, source, destination) in cases {
            for prior in ["plain", "text"] {
                for palette in [None, Some(&inverted)] {
                    let setup = || {
                        let mut bus = padded_bus(10, 8, 6, 2);
                        for row in 0..6 {
                            for x in 0..10 {
                                bus.write_byte(off(row, x), (row * 7 + x * 3) as u8);
                                bus.write_byte(0x3_0100 + row * 10 + x, (row + x) as u8);
                            }
                            for x in 0..8 {
                                bus.write_byte(screen(row, x), (row * 5 + x) as u8);
                            }
                        }
                        for row in 0..rows {
                            paint_detail(&mut bus, source(row) + 1);
                            paint_detail(&mut bus, source(row) + 4 - row.min(2));
                        }
                        // Text over text of another colour: blended ink.
                        bus.presentation.as_mut().unwrap().glyph = Some((
                            OutlineGlyph {
                                pixels: vec![64, 255, 0, 128].into(),
                                width: 2,
                                height: 2,
                                left: 0,
                                top: 0,
                            },
                            0,
                            0,
                        ));
                        bus.outline_glyph_pixel(source(0) + 1, 0, 0, 9);
                        bus.end_outline_glyph();
                        if prior == "text" {
                            paint_detail(&mut bus, destination(0) + 2);
                            paint_detail(&mut bus, destination(2) + 5);
                            paint_detail(&mut bus, off(5, 3));
                        }
                        bus
                    };
                    let context = format!("{name}, prior {prior}, palette {}", palette.is_some());
                    let mut direct = setup();
                    let mut oracle = setup();
                    let pairs: Vec<(u32, u32)> = (0..rows)
                        .map(|row| (source(row), destination(row)))
                        .collect();
                    let mut pixels = vec![0u8; row_len * rows as usize];
                    for (row, &(from, _)) in pairs.iter().enumerate() {
                        oracle
                            .read_copy_row(from, &mut pixels[row * row_len..][..row_len])
                            .unwrap();
                    }
                    assert!(
                        direct.copy_detail_rows(&pairs, &pixels, row_len, palette),
                        "{context}: applies"
                    );
                    // The per-pixel sequence `RowCopy::execute` falls back to.
                    let mut saved: SavedPixels = pixels.into();
                    for (row, &(from, _)) in pairs.iter().enumerate() {
                        oracle.capture_copy_detail(from, &mut saved, row * row_len, row_len);
                    }
                    for (row, &(_, to)) in pairs.iter().enumerate() {
                        oracle
                            .write_copy_pixels(to, &saved, row * row_len, row_len, palette)
                            .expect("writable");
                    }
                    for base in [0x1000u32, 0x3_0000, 0x3_0100] {
                        assert_eq!(
                            direct.read_bytes(base, 60),
                            oracle.read_bytes(base, 60),
                            "{context}: RAM {base:#x}"
                        );
                        for row in 0..6 {
                            assert_eq!(
                                direct.save_pixel_bytes(base + row * 10, 10),
                                oracle.save_pixel_bytes(base + row * 10, 10),
                                "{context}: detail {base:#x} row {row}"
                            );
                        }
                    }
                    assert_eq!(
                        direct.outline_presentation_rgb(),
                        oracle.outline_presentation_rgb(),
                        "{context}: rendered"
                    );
                    assert!(
                        direct.presentation.as_ref().unwrap().ink_mask_matches_ink(),
                        "{context}: ink mask"
                    );
                    // Later stores still clear copied text on both.
                    for to in [destination(0) + 1, destination(1) + 1] {
                        direct.write_byte(to, 5);
                        oracle.write_byte(to, 5);
                    }
                    assert_eq!(
                        direct.outline_presentation_rgb(),
                        oracle.outline_presentation_rgb(),
                        "{context}: after store"
                    );
                    assert_eq!(
                        direct.save_pixel_bytes(destination(0), 6),
                        oracle.save_pixel_bytes(destination(0), 6),
                        "{context}: after store detail"
                    );
                }
            }
        }
    }

    #[test]
    fn bulk_stores_over_text_match_byte_stores() {
        let setup = || {
            let mut bus = padded_bus(10, 8, 6, 2);
            for row in 0..6u32 {
                for x in 0..10 {
                    bus.write_byte(0x3_0000 + row * 10 + x, (row + x) as u8);
                }
            }
            for address in [
                0x1000 + 12,
                0x1000 + 15,
                0x1000 + 31,
                0x3_0000 + 2,
                0x3_0000 + 13,
            ] {
                paint_detail(&mut bus, address);
            }
            bus
        };
        // (store kind, address, length): screen rows with and without text,
        // a span past a row's visible width, offscreen spans with text.
        let spans = [
            (0x1000u32 + 10, 8usize),
            (0x1000 + 40, 8),
            (0x1000 + 14, 6),
            (0x1000 + 30, 3),
            (0x3_0000, 20),
            (0x3_0000 + 12, 3),
        ];
        for kind in ["write_bytes", "fill_bytes", "fill_zeros"] {
            for (address, len) in spans {
                let mut bulk = setup();
                let mut bytes = setup();
                let data: Vec<u8> = match kind {
                    "write_bytes" => (0..len).map(|i| (i * 11 + 3) as u8).collect(),
                    "fill_bytes" => vec![9; len],
                    _ => vec![0; len],
                };
                match kind {
                    "write_bytes" => bulk.write_bytes(address, &data),
                    "fill_bytes" => bulk.fill_bytes(address, len as u32, 9),
                    _ => bulk.fill_zeros(address, len as u32),
                }
                for (i, &value) in data.iter().enumerate() {
                    bytes.write_byte(address + i as u32, value);
                }
                let context = format!("{kind} at {address:#x} len {len}");
                for base in [0x1000u32, 0x3_0000] {
                    assert_eq!(
                        bulk.read_bytes(base, 60),
                        bytes.read_bytes(base, 60),
                        "{context}: RAM"
                    );
                    for row in 0..6 {
                        assert_eq!(
                            bulk.save_pixel_bytes(base + row * 10, 10),
                            bytes.save_pixel_bytes(base + row * 10, 10),
                            "{context}: detail {base:#x} row {row}"
                        );
                    }
                }
                assert_eq!(
                    bulk.outline_presentation_rgb(),
                    bytes.outline_presentation_rgb(),
                    "{context}: rendered"
                );
                assert!(
                    bulk.presentation.as_ref().unwrap().ink_mask_matches_ink(),
                    "{context}: ink mask"
                );
            }
        }
    }

    #[test]
    fn span_restores_match_byte_restores() {
        let setup = || {
            let mut bus = padded_bus(10, 8, 6, 2);
            for row in 0..6u32 {
                for x in 0..10 {
                    bus.write_byte(0x3_0000 + row * 10 + x, (row * 3 + x) as u8);
                }
            }
            for address in [0x1000 + 11, 0x1000 + 14, 0x3_0000 + 3, 0x3_0000 + 4] {
                paint_detail(&mut bus, address);
            }
            bus
        };
        for (address, len) in [(0x1000u32 + 10, 8usize), (0x3_0000, 10)] {
            let saver = setup();
            let saved = saver.save_pixel_bytes(address, len);
            // Change the span: new plain bytes, new text, cleared text.
            let disturb = |bus: &mut MacMemoryBus| {
                bus.write_bytes(address, &[7, 7, 7]);
                paint_detail(bus, address + 5);
                bus.write_byte(address + 4, 1);
            };
            let mut span = setup();
            let mut bytes = setup();
            disturb(&mut span);
            disturb(&mut bytes);
            span.restore_saved_pixels(address, &saved, 0, len);
            for i in 0..len {
                bytes.restore_saved_pixels(address + i as u32, &saved, i, 1);
            }
            let context = format!("at {address:#x}");
            assert_eq!(
                span.read_bytes(address, len),
                bytes.read_bytes(address, len),
                "{context}: RAM"
            );
            assert_eq!(
                span.save_pixel_bytes(address, len),
                bytes.save_pixel_bytes(address, len),
                "{context}: detail"
            );
            assert_eq!(
                span.save_pixel_bytes(address, len),
                saved,
                "{context}: restored"
            );
            assert_eq!(
                span.outline_presentation_rgb(),
                bytes.outline_presentation_rgb(),
                "{context}: rendered"
            );
        }
    }

    #[test]
    fn observed_block_moves_match_byte_copies() {
        let inverted: [u8; 256] = std::array::from_fn(|i| (255 - i) as u8);
        let setup = || {
            let mut bus = padded_bus(10, 8, 6, 2);
            for row in 0..6u32 {
                for x in 0..10 {
                    bus.write_byte(0x3_0000 + row * 10 + x, (row * 3 + x) as u8);
                }
            }
            for address in [
                0x1000 + 11,
                0x1000 + 13,
                0x3_0000 + 2,
                0x3_0000 + 5,
                0x3_0000 + 12,
            ] {
                paint_detail(&mut bus, address);
            }
            bus
        };
        // (source, destination, length): same screen row overlapping, an
        // offscreen overlap, offscreen to a screen row, and a span over two
        // screen rows (the byte copy).
        for (src, dst, len) in [
            (0x1000u32 + 10, 0x1000 + 12, 6u32),
            (0x3_0000, 0x3_0003, 12),
            (0x3_0001, 0x1000 + 31, 6),
            (0x1000 + 5, 0x1000 + 25, 12),
        ] {
            for map in [None, Some(&inverted)] {
                let mut moved = setup();
                let mut bytes = setup();
                match map {
                    None => assert!(moved.copy_ram_bytes(src, dst, len)),
                    Some(map) => assert!(moved.copy_mapped_ram_bytes(src, dst, len, map)),
                }
                let pixels = bytes.save_pixel_bytes(src, len as usize);
                for offset in 0..len {
                    bytes.copy_saved_pixel(dst + offset, &pixels, offset as usize, |index| {
                        map.map_or(index, |map| map[index as usize])
                    });
                }
                let context = format!("{src:#x} to {dst:#x} len {len} mapped {}", map.is_some());
                for base in [0x1000u32, 0x3_0000] {
                    assert_eq!(
                        moved.read_bytes(base, 60),
                        bytes.read_bytes(base, 60),
                        "{context}: RAM"
                    );
                    for row in 0..6 {
                        assert_eq!(
                            moved.save_pixel_bytes(base + row * 10, 10),
                            bytes.save_pixel_bytes(base + row * 10, 10),
                            "{context}: detail {base:#x} row {row}"
                        );
                    }
                }
                assert_eq!(
                    moved.outline_presentation_rgb(),
                    bytes.outline_presentation_rgb(),
                    "{context}: rendered"
                );
            }
        }
    }

    #[test]
    fn powerpc_rows_copy_like_the_per_pixel_copy() {
        use crate::copy_bits::CopyBitsMemory;
        use crate::memory::GuestAddressSpace;
        let inverted: [u8; 256] = std::array::from_fn(|i| (255 - i) as u8);
        let (row_len, rows) = (6usize, 3u32);
        // (source row, destination row): offscreen to screen, and a screen
        // scroll that overlaps itself.
        type Row = fn(u32) -> u32;
        let cases: [(&str, Row, Row); 2] = [
            (
                "offscreen to screen",
                |r| 0x3_0000 + r * 10,
                |r| 0x1000 + (2 + r) * 10 + 1,
            ),
            (
                "screen up (overlap)",
                |r| 0x1000 + (1 + r) * 10,
                |r| 0x1000 + r * 10,
            ),
        ];
        for (name, source, destination) in cases {
            for palette in [None, Some(&inverted)] {
                let setup = || {
                    let mut bus = padded_bus(10, 8, 6, 2);
                    for row in 0..rows {
                        paint_detail(&mut bus, source(row) + 1);
                        paint_detail(&mut bus, source(row) + 4 - row);
                    }
                    paint_detail(&mut bus, destination(0) + 3);
                    // The PowerPC memory holds the bytes the text was drawn on,
                    // as it would had the program drawn it there.
                    let mut memory = GuestAddressSpace::new();
                    memory.add_region(0x1000, bus.read_bytes(0x1000, 60));
                    memory.add_region(0x3_0000, bus.read_bytes(0x3_0000, 60));
                    memory
                        .shared_view()
                        .set_presentation(bus.presentation.clone());
                    (bus, memory)
                };
                let context = format!("{name}, palette {}", palette.is_some());
                let (direct_bus, mut direct) = setup();
                let (oracle_bus, mut oracle) = setup();
                let pairs: Vec<(u32, u32)> = (0..rows)
                    .map(|row| (source(row), destination(row)))
                    .collect();
                let mut pixels = vec![0u8; row_len * rows as usize];
                for (row, &(from, _)) in pairs.iter().enumerate() {
                    direct
                        .read_copy_row(from, &mut pixels[row * row_len..][..row_len])
                        .unwrap();
                }
                assert!(
                    direct.copy_rows_with_detail(&pairs, &pixels, row_len, palette),
                    "{context}: applies"
                );
                // The PowerPC fallback: capture every row, then write each.
                let mut saved: SavedPixels = pixels.clone().into();
                for (row, &(from, _)) in pairs.iter().enumerate() {
                    oracle.capture_copy_detail(from, &mut saved, row * row_len, row_len);
                }
                for (row, &(_, to)) in pairs.iter().enumerate() {
                    oracle
                        .write_copy_pixels(to, &saved, row * row_len, row_len, palette)
                        .expect("writable");
                }
                for base in [0x1000u32, 0x3_0000] {
                    let (mut a, mut b) = (vec![0u8; 60], vec![0u8; 60]);
                    direct.read_bytes_into(base, &mut a).unwrap();
                    oracle.read_bytes_into(base, &mut b).unwrap();
                    assert_eq!(a, b, "{context}: memory {base:#x}");
                    for row in 0..6 {
                        assert_eq!(
                            direct_bus.save_pixel_bytes(base + row * 10, 10).detail,
                            oracle_bus.save_pixel_bytes(base + row * 10, 10).detail,
                            "{context}: detail {base:#x} row {row}"
                        );
                    }
                }
                assert_eq!(
                    direct_bus.outline_presentation_rgb(),
                    oracle_bus.outline_presentation_rgb(),
                    "{context}: rendered"
                );
            }
        }
    }

    /// The proof `restore_saved_pixels` used before the range walk existed,
    /// written out independently so it can judge the range walk's answer.
    fn per_byte_coverage_proof(
        bus: &MacMemoryBus,
        address: u32,
        len: usize,
        pixels: &SavedPixels,
        offset: usize,
    ) -> bool {
        let p = bus.presentation.as_ref().unwrap();
        (offset..offset + len).all(|i| {
            let value = pixels[i];
            let detail = pixels.detail.get(&i).filter(|cell| cell.value == value);
            p.matches_detail(address + (i - offset) as u32, detail)
        })
    }

    /// Every configuration the range walk accepts must reach the same verdict
    /// as asking about each byte in turn.
    #[test]
    fn coverage_proof_agrees_with_the_per_byte_oracle() {
        // Unpadded, padded, and a row too short to reach its own padding.
        for (row_bytes, width, height, scale) in
            [(8u16, 8u16, 8u16, 2u32), (10, 8, 6, 2), (12, 4, 4, 4)]
        {
            let stride = u32::from(row_bytes);
            let base = 0x1000u32;
            let screen_bytes = stride * u32::from(height);
            for painted in [
                vec![],
                vec![0u32],
                vec![1, 2],
                vec![0, stride, stride + 3],
                vec![stride * 2 + 1],
                // A glyph in the row padding, which is retained off-screen.
                vec![u32::from(width)],
            ] {
                for &(start, len) in &[
                    (0u32, 1usize),
                    (0, u32::from(width) as usize),
                    (1, 3),
                    (u32::from(width) as u32, 2),
                    (stride - 1, 3),
                    (0, (stride * 2) as usize),
                    (stride * u32::from(height) - 2, 4),
                    (0, screen_bytes as usize),
                ] {
                    let address = base + start;
                    // Judge the snapshot as taken, then after each way the
                    // screen can drift from it. The fixture is rebuilt for
                    // every case so one disturbance cannot leak into the next.
                    for disturb in 0..5 {
                        let mut bus = padded_bus(row_bytes, width, height, scale);
                        for &offset in &painted {
                            if offset < screen_bytes {
                                paint_detail(&mut bus, base + offset);
                            }
                        }
                        let saved = bus.save_pixel_bytes(address, len);
                        match disturb {
                            0 => {}
                            // A same-value store erases retained coverage.
                            1 => bus.write_byte(address, bus.read_byte(address)),
                            // A different value changes bytes and coverage.
                            2 => bus.write_byte(address, 7),
                            // New coverage where the snapshot had none.
                            3 => paint_detail(&mut bus, address),
                            // Coverage elsewhere in the same row.
                            _ => {
                                if len > 1 {
                                    paint_detail(&mut bus, address + 1);
                                }
                            }
                        }
                        let expected = per_byte_coverage_proof(&bus, address, len, &saved, 0);
                        let actual = bus
                            .presentation
                            .as_ref()
                            .unwrap()
                            .coverage_matches(address, len, &saved, 0);
                        if let Some(actual) = actual {
                            assert_eq!(
                                actual, expected,
                                "row_bytes={row_bytes} width={width} scale={scale} \
                                 painted={painted:?} start={start} len={len} disturb={disturb}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// The same verdicts through a non-zero snapshot offset, which is how the
    /// dialog and window restores address a snapshot row by row.
    #[test]
    fn coverage_proof_agrees_when_restoring_part_of_a_snapshot() {
        for (offset, len) in [(0usize, 8usize), (3, 5), (8, 4), (10, 8), (20, 10), (0, 30)] {
            for disturb in 0..3 {
                let mut bus = padded_bus(10, 8, 6, 2);
                paint_detail(&mut bus, 0x1000 + 3);
                paint_detail(&mut bus, 0x1000 + 10);
                let saved = bus.save_pixel_bytes(0x1000, 30);
                let address = 0x1000 + offset as u32;
                match disturb {
                    0 => {}
                    1 => bus.write_byte(address, bus.read_byte(address)),
                    _ => paint_detail(&mut bus, address),
                }
                let expected = per_byte_coverage_proof(&bus, address, len, &saved, offset);
                let verdict = {
                    let p = bus.presentation.as_ref().unwrap();
                    p.coverage_matches(address, len, &saved, offset)
                };
                if let Some(actual) = verdict {
                    assert_eq!(
                        actual, expected,
                        "offset={offset} len={len} disturb={disturb}"
                    );
                }
            }
        }
    }

    /// Equal guest bytes do not prove equal retained coverage: a same-value
    /// store erases a glyph, and restoring the snapshot must bring it back.
    #[test]
    fn restore_returns_coverage_erased_by_a_same_value_store() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1000);
        let saved = bus.save_pixel_bytes(0x1000, 8);
        assert!(!saved.detail.is_empty(), "the snapshot retained a glyph");
        let before = bus.presentation_visible_epoch();

        let value = bus.read_byte(0x1000);
        bus.write_byte(0x1000, value);
        assert_eq!(bus.read_byte(0x1000), value, "the bytes never changed");
        assert_ne!(
            bus.presentation_visible_epoch(),
            before,
            "the glyph was erased"
        );

        bus.restore_saved_pixels(0x1000, &saved, 0, 8);
        assert_eq!(bus.read_bytes(0x1000, 8), *saved, "bytes restored");
        assert!(
            per_byte_coverage_proof(&bus, 0x1000, 8, &saved, 0),
            "the erased glyph is retained again"
        );
    }

    /// The bounded scan accepts short rows inside larger snapshots but still
    /// declines tiny spans in a comparatively large table.
    #[test]
    fn the_range_walk_declines_by_buckets_and_accepts_a_sparse_table() {
        // Dense: every byte of a short snapshot carries a glyph, so the table
        // has at least as many buckets as the range has bytes.
        {
            let mut dense_bus = bus();
            for offset in 0..8 {
                paint_detail(&mut dense_bus, 0x1000 + offset);
            }
            let dense = dense_bus.save_pixel_bytes(0x1000, 8);
            assert_eq!(dense.detail.len(), 8);
            assert!(
                dense.detail.capacity() > 8,
                "a dense table outgrows its range"
            );
            let p = dense_bus.presentation.as_ref().unwrap();
            assert_eq!(p.coverage_matches(0x1000, 1, &dense, 0), None);
            for len in [4, 8] {
                assert_eq!(
                    p.coverage_matches(0x1000, len, &dense, 0),
                    Some(per_byte_coverage_proof(&dense_bus, 0x1000, len, &dense, 0)),
                );
            }
        }

        // Sparse: one glyph in a 64-byte row, the shape that matters.
        let mut sparse_bus = bus();
        paint_detail(&mut sparse_bus, 0x1000 + 3);
        let sparse = sparse_bus.save_pixel_bytes(0x1000, 64);
        assert_eq!(sparse.detail.len(), 1);
        assert!(
            sparse.detail.capacity() <= 64,
            "a sparse table stays inside its range"
        );
        let expected = per_byte_coverage_proof(&sparse_bus, 0x1000, 64, &sparse, 0);
        let p = sparse_bus.presentation.as_ref().unwrap();
        assert_eq!(
            p.coverage_matches(0x1000, 64, &sparse, 0),
            Some(expected),
            "walks a range it can enumerate, and agrees"
        );
        assert!(expected, "an untouched snapshot still matches");
    }

    /// Emptying a table does not return its buckets, and walking one costs a
    /// pass over those. A snapshot that once held glyphs must keep declining
    /// after `replace_range` removes them, or the bound would not bound
    /// anything.
    #[test]
    fn an_emptied_but_still_large_table_keeps_declining() {
        let mut bus = bus();
        for offset in 0..8 {
            paint_detail(&mut bus, 0x1000 + offset);
        }
        let mut saved = bus.save_pixel_bytes(0x1000, 8);
        let buckets = saved.detail.capacity();
        assert!(buckets >= 8);

        saved.replace_range(0, &[0u8; 8]);
        assert!(saved.detail.is_empty(), "every cell was dropped");
        assert_eq!(saved.detail.capacity(), buckets, "the buckets stayed");

        let p = bus.presentation.as_ref().unwrap();
        for len in 1..=buckets.min(8) {
            let verdict = p.coverage_matches(0x1000, len, &saved, 0);
            if len.saturating_mul(8) < buckets {
                assert_eq!(
                    verdict, None,
                    "len={len} exceeds the bounded table-scan cost"
                );
            }
            // Whatever it answers, it must not contradict the per-byte proof.
            if let Some(verdict) = verdict {
                assert_eq!(
                    verdict,
                    per_byte_coverage_proof(&bus, 0x1000, len, &saved, 0)
                );
            }
        }
    }

    #[test]
    fn snapshot_range_replacement_preserves_detail_outside_narrow_and_wide_draws() {
        let mut bus = bus();
        for offset in 0..16u32 {
            paint_detail(&mut bus, 0x1000 + offset);
        }
        paint_detail(&mut bus, 0x1000 + 127);
        let mut saved = bus.save_pixel_bytes(0x1000, 128);
        let capacity = saved.detail.capacity();
        assert!(capacity > 1 && capacity < 127);

        saved.replace_range(3, &[0x55]);
        assert_eq!(saved[3], 0x55);
        assert!(!saved.has_detail_at(3));
        for key in [0, 2, 4, 15, 127] {
            assert!(saved.has_detail_at(key), "narrow draw lost detail at {key}");
        }

        saved.replace_range(0, &vec![0x77; capacity]);
        assert!(saved.detail.keys().all(|&key| key >= capacity));
        assert!(saved.has_detail_at(127), "wide draw lost outside detail");
        assert_eq!(saved[0], 0x77);
    }

    /// A span reaching the last address has an exclusive end no `u32` holds.
    /// The proof must stay exact there rather than read a failed conversion as
    /// success.
    ///
    /// Reaching that conversion needs retained coverage outside the screen, so
    /// the range query actually runs: an empty offscreen table short-circuits
    /// before it. Treating a failed exclusive `u32::try_from(to)` conversion
    /// as success would wrongly prove equality in the missing-coverage case.
    #[test]
    fn a_span_reaching_the_last_address_is_still_proved_exactly() {
        // A cell painted on screen, then retained at the very top address so
        // the offscreen bounds and pages cover it.
        fn bus_with_glyph_at_the_top() -> (MacMemoryBus, Arc<DetailCell>) {
            let mut bus = bus();
            paint_detail(&mut bus, 0x1000);
            let cell = bus
                .presentation
                .as_ref()
                .unwrap()
                .detail(0x1000)
                .expect("the painted glyph is retained");
            {
                let mut p = bus.presentation.as_mut().unwrap();
                p.put_detail(u32::MAX, &cell);
            }
            assert!(
                bus.presentation
                    .as_ref()
                    .unwrap()
                    .may_have_offscreen_detail(u32::MAX, u64::from(u32::MAX) + 1),
                "the range query must be reached, not short-circuited"
            );
            (bus, cell)
        }

        // A snapshot long enough that the capacity guard accepts it, ending
        // exactly at 2^32.
        const LEN: usize = 64;
        let address = u32::MAX - (LEN as u32 - 1);

        for saved_coverage in ["matching", "missing", "changed"] {
            let (bus, cell) = bus_with_glyph_at_the_top();
            let mut saved = SavedPixels::from(vec![cell.value; LEN]);
            match saved_coverage {
                "matching" => {
                    saved.detail.insert(LEN - 1, cell.clone());
                }
                "missing" => {}
                _ => {
                    let mut different = (*cell).clone();
                    different.indices = different.indices.iter().map(|i| i ^ 1).collect();
                    saved.detail.insert(LEN - 1, Arc::new(different));
                }
            }
            assert!(
                saved.detail.capacity() <= LEN,
                "the capacity guard must accept this range"
            );

            let expected = per_byte_coverage_proof(&bus, address, LEN, &saved, 0);
            let p = bus.presentation.as_ref().unwrap();
            assert_eq!(
                p.coverage_matches(address, LEN, &saved, 0),
                Some(expected),
                "coverage={saved_coverage} at a span ending one past {:#x}",
                u32::MAX
            );
        }
    }

    #[test]
    fn key_count_proof_keeps_stale_source_entries_and_empty_ranges_exact() {
        for stale in [vec![], vec![0usize], vec![0, 3], vec![0, 3, 8, 16]] {
            for disturbance in 0..3 {
                let mut bus = bus();
                for offset in [0, 3, 8, 16] {
                    paint_detail(&mut bus, 0x1000 + offset);
                }
                let saved = bus.save_pixel_bytes(0x1000, 64);
                let mut index = 0usize;
                let saved = saved.map(|value| {
                    let changed = stale.contains(&index);
                    index += 1;
                    if changed {
                        value ^ 1
                    } else {
                        value
                    }
                });
                assert_eq!(saved.detail.len(), 4, "map keeps the source entries");
                for &offset in &stale {
                    bus.write_byte(0x1000 + offset as u32, saved[offset]);
                }
                match disturbance {
                    0 => {}
                    1 => bus.write_byte(0x1003, saved[3]),
                    _ => paint_detail(&mut bus, 0x1007),
                }
                // Full snapshot, shifted rows, a range without source keys,
                // and the zero-length case all retain the original verdict.
                for (offset, len) in [(0, 64), (0, 8), (3, 6), (8, 9), (24, 8), (24, 0)] {
                    let address = 0x1000 + offset as u32;
                    let expected = per_byte_coverage_proof(&bus, address, len, &saved, offset);
                    let actual = bus
                        .presentation
                        .as_ref()
                        .unwrap()
                        .coverage_matches(address, len, &saved, offset);
                    if len > 0 {
                        assert_eq!(actual, Some(expected), "stale={stale:?}, disturbance={disturbance}, offset={offset}, len={len}");
                    } else if let Some(actual) = actual {
                        assert_eq!(actual, expected);
                    }
                }
            }
        }
    }

    #[test]
    fn saved_coverage_survives_tile_reuse_and_palette_changes() {
        for scale in [2, 3, 4] {
            let mut bus = bus();
            let screen = (0x1000, 8, 8, 8, 8);
            let palette = std::array::from_fn(|i| [i as u8; 3]);
            bus.enable_outline_presentation(screen, palette, scale);
            paint_detail(&mut bus, 0x1000);
            let saved = bus.save_pixel_bytes(0x1000, 1);
            let guest = [0; 64];
            let expected = bus.presented_argb(&guest, &guest).unwrap();
            let slot = {
                let p = bus.presentation.as_ref().unwrap();
                p.samples.get(0) as *const samples::SampleTile
            };

            // Erase the source, then reuse its storage for different coverage
            // in another row. The saved snapshot must remain independent.
            bus.write_byte(0x1000, 255);
            bus.write_byte(0x1008, 64);
            paint_detail(&mut bus, 0x1008);
            assert_eq!(
                bus.presentation.as_ref().unwrap().samples.get(8) as *const samples::SampleTile,
                slot
            );
            bus.restore_saved_pixels(0x1000, &saved, 0, 1);
            bus.write_byte(0x1008, 255);
            assert_eq!(bus.presented_argb(&guest, &guest).unwrap(), expected);

            if scale == 4 {
                let mut changed = palette;
                changed[0] = [20, 40, 80];
                bus.prepare_outline_presentation(screen, changed);
                assert_ne!(bus.presented_argb(&guest, &guest).unwrap(), expected);
                bus.prepare_outline_presentation(screen, palette);
                assert_eq!(bus.presented_argb(&guest, &guest).unwrap(), expected);
            }
        }
    }

    #[test]
    fn framebuffer_sync_preserves_plain_rows_and_updates_changed_bytes() {
        let mut bus = bus();
        let epoch = bus.presentation_epoch();
        bus.sync_presented_bytes(0x1000, 0x8000, &[255; 8]);
        assert_eq!(bus.presentation_epoch(), epoch);
        bus.sync_presented_bytes(0x1000, 0x8000, &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(bus.read_bytes(0x1000, 8), [1, 2, 3, 4, 5, 6, 7, 8]);
        assert!(bus
            .presentation
            .as_ref()
            .unwrap()
            .plain_screen_row(0x1000, 8));
        assert!(!bus
            .presentation
            .as_ref()
            .unwrap()
            .plain_screen_row(0x1007, 2));
    }

    #[test]
    fn framebuffer_sync_plain_row_bulk_path_translates_addresses_and_revises_once() {
        let mut bus = bus();
        bus.set_addressing_32_bit(false);
        let epoch = bus.presentation_epoch().unwrap();
        bus.sync_presented_bytes(0x0100_1000, 0x8000, &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(bus.read_bytes(0x1000, 8), [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(bus.presentation_epoch(), Some(epoch + 1));
    }

    #[test]
    fn framebuffer_sync_plain_row_falls_back_while_cpu_drawing() {
        let mut bus = bus();
        bus.begin_cpu_drawing();
        let epoch = bus.presentation_epoch().unwrap();
        bus.sync_presented_bytes(0x1000, 0x8000, &[1, 2, 3, 4, 5, 6, 7, 8]);
        bus.end_cpu_drawing(false);
        assert_eq!(bus.read_bytes(0x1000, 8), [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(bus.presentation_epoch(), Some(epoch + 8));
    }

    #[test]
    fn framebuffer_sync_plain_row_finishes_pending_cpu_recolor_before_writing() {
        let mut bus = bus();
        bus.begin_cpu_drawing();
        bus.write_byte(0x1000, 254);
        bus.end_cpu_drawing(false);
        let epoch = bus.presentation_epoch().unwrap();
        bus.sync_presented_bytes(0x1000, 0x8000, &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(bus.read_bytes(0x1000, 8), [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(bus.presentation_epoch(), Some(epoch + 8));
    }

    #[test]
    fn framebuffer_sync_plain_row_respects_readonly_and_write_probes() {
        let mut readonly_bus = bus();
        readonly_bus.protect_readonly_code(0x1000, 8);
        let epoch = readonly_bus.presentation_epoch();
        readonly_bus.sync_presented_bytes(0x1000, 0x8000, &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(readonly_bus.read_bytes(0x1000, 8), [255; 8]);
        assert_eq!(readonly_bus.presentation_epoch(), epoch);

        let mut probe_bus = bus();
        probe_bus.begin_uncapped_write_probe();
        probe_bus.sync_presented_bytes(0x1000, 0x8000, &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(probe_bus.read_bytes(0x1000, 8), [1, 2, 3, 4, 5, 6, 7, 8]);
        assert!(!probe_bus.finish_write_probe_unchanged());
    }

    #[test]
    fn plain_screen_row_rejects_framebuffer_padding() {
        let mut bus = MacMemoryBus::new(1024 * 1024);
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        bus.enable_outline_presentation((0x1000, 12, 8, 2, 8), palette, 2);
        assert!(bus
            .presentation
            .as_ref()
            .unwrap()
            .plain_screen_row(0x1000, 8));
        assert!(!bus
            .presentation
            .as_ref()
            .unwrap()
            .plain_screen_row(0x1007, 2));
    }

    #[test]
    fn framebuffer_sync_updates_coverage_even_when_guest_bytes_match() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1000);
        let same_bytes = bus.read_bytes(0x1000, 8);
        assert!(bus.presentation.as_ref().unwrap().detail(0x1000).is_some());
        bus.sync_presented_bytes(0x1000, 0x8000, &same_bytes);
        assert!(bus.presentation.as_ref().unwrap().detail(0x1000).is_none());

        paint_detail(&mut bus, 0x8000);
        let source_detail = bus.presentation.as_ref().unwrap().detail(0x8000).unwrap();
        let flat = bus.can_write_plain_presented_span(0x1000, 8).unwrap();
        assert!(!bus.try_sync_plain_presented_bytes(0x1000, flat, 0x8000, &same_bytes));
        assert!(bus.presentation.as_ref().unwrap().detail(0x1000).is_none());
        bus.sync_presented_bytes(0x1000, 0x8000, &same_bytes);
        assert_eq!(
            bus.presentation.as_ref().unwrap().detail(0x1000),
            Some(source_detail)
        );
        let epoch = bus.presentation_epoch();
        bus.sync_presented_bytes(0x1000, 0x8000, &same_bytes);
        assert_eq!(bus.presentation_epoch(), epoch);
    }

    #[test]
    fn an_identical_row_is_synced_again_after_either_side_changes() {
        // A row synced with source detail is skipped while nothing changed;
        // new source detail, or a screen cell changed in between, must reach
        // the screen even though the row's bytes are the same.
        let mut bus = bus();
        paint_detail(&mut bus, 0x8004);
        let bytes = [0u8; 8];
        bus.sync_presented_bytes(0x1000, 0x8000, &bytes);
        let detail = |bus: &MacMemoryBus, address| bus.presentation.as_ref().unwrap().detail(address);
        let source = detail(&bus, 0x8004).unwrap();
        assert_eq!(detail(&bus, 0x1004), Some(source.clone()));
        let epoch = bus.presentation_epoch();
        bus.sync_presented_bytes(0x1000, 0x8000, &bytes);
        assert_eq!(bus.presentation_epoch(), epoch, "an unchanged row is skipped");

        paint_detail(&mut bus, 0x8002);
        bus.sync_presented_bytes(0x1000, 0x8000, &bytes);
        assert!(detail(&bus, 0x1002).is_some());
        assert_eq!(detail(&bus, 0x1002), detail(&bus, 0x8002));

        let mut other = (*source).clone();
        other.indices[0] ^= 1;
        bus.presentation
            .as_mut()
            .unwrap()
            .put_detail(0x1004, &Arc::new(other));
        assert_ne!(detail(&bus, 0x1004), Some(source.clone()));
        bus.sync_presented_bytes(0x1000, 0x8000, &bytes);
        assert_eq!(detail(&bus, 0x1004), Some(source));
    }

    #[test]
    fn plain_mismatch_scan_matches_the_per_byte_test() {
        // Rows of 12 bytes with 8 visible, so ranges cross row padding.
        let mut bus = MacMemoryBus::new(1024 * 1024);
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        bus.fill_bytes(0x1000, 48, 255);
        bus.enable_outline_presentation((0x1000, 12, 8, 4, 8), palette, 2);
        for address in [0x1001, 0x1002, 0x1007, 0x100c, 0x1015, 0x1024, 0x8003] {
            paint_detail(&mut bus, address);
        }
        let p = bus.presentation.as_ref().unwrap();
        let (mut screen, mut offscreen) = (0, 0);
        for (start, len) in [
            (0x0ff8u32, 0x40usize),
            (0x1000, 8),
            (0x1005, 20),
            (0x1009, 3),
            (0x1030, 4),
            (0x8000, 8),
        ] {
            let expected: Vec<usize> = (0..len)
                .filter(|&i| !p.matches_detail(start + i as u32, None))
                .collect();
            let mut found = Vec::new();
            p.for_each_plain_mismatch(start, len, |i| found.push(i));
            assert_eq!(found, expected, "{start:#x}+{len}");
            for i in expected {
                match p.position(start + i as u32) {
                    Some(_) => screen += 1,
                    None => offscreen += 1,
                }
            }
        }
        assert!(
            screen > 0 && offscreen > 0,
            "{screen} screen, {offscreen} offscreen"
        );
    }

    #[test]
    fn framebuffer_sync_clears_coverage_before_and_after_a_source_detail_cell() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1001);
        paint_detail(&mut bus, 0x1006);
        paint_detail(&mut bus, 0x8004);
        let source_detail = bus.presentation.as_ref().unwrap().detail(0x8004).unwrap();
        let bytes = bus.read_bytes(0x1000, 8);
        bus.sync_presented_bytes(0x1000, 0x8000, &bytes);
        let p = bus.presentation.as_ref().unwrap();
        assert!(p.detail(0x1001).is_none(), "stale text before the source cell");
        assert_eq!(p.detail(0x1004), Some(source_detail));
        assert!(p.detail(0x1006).is_none(), "stale text after the source cell");
    }

    #[test]
    fn framebuffer_sync_clears_coverage_across_rows_and_after_source_erasure() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1008);
        let bytes = bus.read_bytes(0x1007, 2);
        bus.sync_presented_bytes(0x1007, 0x8000, &bytes);
        assert!(bus.presentation.as_ref().unwrap().detail(0x1008).is_none());
        paint_detail(&mut bus, 0x8000);
        bus.sync_presented_bytes(0x1000, 0x8000, &[0; 8]);
        bus.write_byte(0x8000, 0); // same byte erases retained source coverage
        bus.sync_presented_bytes(0x1000, 0x8000, &[0; 8]);
        assert!(bus.presentation.as_ref().unwrap().detail(0x1000).is_none());
    }

    #[test]
    fn offscreen_detail_bounds_preserve_insertions_and_partial_ranges() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x8000);
        let detail = bus.presentation.as_ref().unwrap().detail(0x8000).unwrap();
        let mut p = bus.presentation.as_mut().unwrap();
        assert!(!p.observes_range(0x7000, 0x1000));
        assert!(p.observes_range(0x7fff, 2));
        assert!(!p.observes_range(0x8001, 1));
        p.put_detail(0x9000, &detail);
        p.put_detail(0x6000, &detail);
        assert_eq!(p.detail(0x6000), Some(detail.clone()));
        assert!(p.observes_range(0x8fff, 2));
        assert!(!p.observes_range(0x6001, 0x1fff));
        // Bounds can stay conservative after erasure: the map remains the
        // authority for ranges inside them, including a removed endpoint.
        p.write(0x6000, detail.value);
        assert!(p.detail(0x6000).is_none());
        assert!(!p.observes_range(0x6000, 1));
        assert_eq!(p.detail(0x9000), Some(detail.clone()));
        p.put_detail(u32::MAX, &detail);
        assert!(p.observes_range(u32::MAX, 1));
        assert!(!p.observes_range(u32::MAX, 0));
        assert!(p.observes_range(u32::MAX - 1, 3));
        p.write(u32::MAX, detail.value);
        assert!(p.detail(u32::MAX).is_none());
        drop(p);
        // Changing the screen mapping can retain offscreen glyphs; their
        // bounds must survive that transfer into a new presentation surface.
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        bus.enable_outline_presentation((0x2000, 8, 8, 8, 8), palette, 2);
        assert!(bus.presentation.as_ref().unwrap().observes_range(0x9000, 1));
        assert_eq!(
            bus.presentation.as_ref().unwrap().detail(0x9000),
            Some(detail)
        );
        bus.write_byte(0x9000, 0);
        assert!(bus.presentation.as_ref().unwrap().detail(0x9000).is_none());
    }

    #[test]
    fn guest_cpu_recolor_preserves_coverage_across_execution_budgets() {
        use crate::cpu::{M68kCpu, Register, StepResult};

        for budget in [0, 1, 7, 1000] {
            let mut bus = bus();
            paint_detail(&mut bus, 0x1001);
            let mut expected = bus.presentation.as_ref().unwrap().detail(0x1001).unwrap();
            let map = |index| if index == 0 { 0 } else { index ^ 1 };
            let cell = Arc::make_mut(&mut expected);
            for index in &mut cell.indices {
                *index = map(*index);
            }
            for ink in cell.ink.values_mut() {
                ink.foreground = map(ink.foreground);
                ink.background.map(&mut |index| map(index));
            }
            // MOVE.B (A0),D0; TST.B D0; BEQ store; EORI.B #1,D0;
            // store: MOVE.B D0,(A0)+; DBRA D1,loop; SwapMMUMode.
            // Like a direct indexed highlight, this rewrites unchanged black
            // letters as well as changing their background color.
            for (i, word) in [
                0x1010, 0x4a00, 0x6704, 0x0a00, 1, 0x10c0, 0x51c9, 0xfff2, 0xa05d,
            ]
            .into_iter()
            .enumerate()
            {
                bus.write_word(0x200 + i as u32 * 2, word);
            }
            let mut cpu = M68kCpu::new();
            cpu.write_reg(Register::PC, 0x200);
            cpu.write_reg(Register::A0, 0x1000);
            cpu.write_reg(Register::D1, 15);
            for _ in 0..200 {
                let finished = if budget == 0 {
                    matches!(cpu.step(&mut bus), StepResult::Aline(0xa05d))
                } else {
                    matches!(
                        cpu.run_batch(&mut bus, budget, &[]).exit,
                        m68k::BatchExit::AlineTrap { opcode: 0xa05d }
                    )
                };
                if finished {
                    break;
                }
            }
            assert_eq!(cpu.read_reg(Register::PC), 0x212);
            assert_eq!(
                bus.read_bytes(0x1000, 16),
                [vec![254], vec![0], vec![254; 14]].concat()
            );
            assert_eq!(
                bus.presentation.as_ref().unwrap().detail(0x1001),
                Some(expected)
            );
            // A subsequent native erase must remove all retained coverage.
            bus.write_byte(0x1001, 0);
            assert!(bus.presentation.as_ref().unwrap().detail(0x1001).is_none());
        }
    }

    #[test]
    fn cpu_recolor_rejects_erases_conflicts_missing_colors_and_repeated_stores() {
        for writes in [
            vec![(0x1000, 0), (0x1001, 0)], // fill collapses background and ink
            vec![(0x1000, 254), (0x1001, 0), (0x1002, 253)], // conflicting background map
            vec![(0x1001, 1)],              // no evidence for the antialiased background color
            vec![(0x1000, 255), (0x1001, 0)], // ordinary same-value rewrite
            vec![(0x1000, 254), (0x1001, 0), (0x1001, 0)], // overlapping passes
        ] {
            let mut bus = bus();
            paint_detail(&mut bus, 0x1001);
            bus.begin_cpu_drawing();
            for (address, value) in writes {
                bus.write_byte(address, value);
            }
            bus.end_cpu_drawing(true);
            assert!(bus.presentation.as_ref().unwrap().detail(0x1001).is_none());
        }
    }

    #[test]
    fn native_drawing_finishes_pending_cpu_recolor_before_overwriting_it() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1001);
        bus.begin_cpu_drawing();
        bus.write_byte(0x1000, 254);
        bus.write_byte(0x1001, 0);
        bus.end_cpu_drawing(false);
        // The frontend can draw between CPU slices. Its later pixel wins.
        bus.write_byte(0x1001, 42);
        bus.end_cpu_drawing(true);
        assert_eq!(bus.read_byte(0x1001), 42);
        let p = bus.presentation.as_ref().unwrap();
        assert_eq!(p.guest_values[1], 42);
        assert!(p.detail(0x1001).is_none());
    }

    #[test]
    fn cpu_pixel_save_restore_keeps_coverage_and_real_erases_remove_it() {
        for (opcode, bytes) in [(0x12d8, 1), (0x32d8, 2), (0x22d8, 4)] {
            for cpu_type in [m68k::CpuType::M68000, m68k::CpuType::M68020] {
                let mut bus = bus();
                paint_detail(&mut bus, 0x1000);
                let original = bus.presentation.as_ref().unwrap().detail(0x1000).unwrap();
                let mut cpu = m68k::CpuCore::new();
                cpu.set_cpu_type(cpu_type);
                bus.write_word(0x200, opcode);
                bus.write_word(0x202, opcode);
                bus.write_word(0x204, 0x4e71);
                cpu.pc = 0x200;
                cpu.set_a(0, 0x1000);
                cpu.set_a(1, 0x8000);
                assert_eq!(cpu.run_batch(&mut bus, 1, &[]).instructions, 1);
                assert_eq!(
                    bus.presentation.as_ref().unwrap().detail(0x8000),
                    Some(original.clone())
                );

                // A sprite overwrites the screen, then restores its saved background.
                bus.fill_bytes(0x1000, bytes, 255);
                assert!(bus.presentation.as_ref().unwrap().detail(0x1000).is_none());
                cpu.set_a(0, 0x8000);
                cpu.set_a(1, 0x1000);
                assert_eq!(cpu.run_batch(&mut bus, 1, &[]).instructions, 1);
                assert_eq!(
                    bus.presentation.as_ref().unwrap().detail(0x1000),
                    Some(original)
                );

                // An ordinary store of the same logical byte is still an erase.
                let value = bus.read_byte(0x1000);
                bus.write_byte(0x1000, value);
                assert!(bus.presentation.as_ref().unwrap().detail(0x1000).is_none());
            }
        }
    }

    #[test]
    fn hot_cpu_copy_loops_preserve_detail_and_hot_stores_erase_it() {
        use m68k::{AddressBus, CpuCore, CpuType};
        let mut bus = bus();
        paint_detail(&mut bus, 0x1000);
        let original = bus.presentation.as_ref().unwrap().detail(0x1000).unwrap();
        assert!(AddressBus::fast_mem(&mut bus).is_none());
        assert!(AddressBus::tracked_mem(&mut bus).is_some());
        // MOVE.L (A0),(A1); DBRA D0,loop. Repeat enough to compile the copy.
        for (i, word) in [0x2290, 0x51c8, 0xfffc].into_iter().enumerate() {
            MemoryBus::write_word(&mut bus, 0x200 + i as u32 * 2, word);
        }
        let mut cpu = CpuCore::new();
        cpu.set_cpu_type(CpuType::M68040);
        cpu.set_a(0, 0x1000);
        cpu.set_a(1, 0x8000);
        cpu.set_d(0, 1023);
        cpu.pc = 0x200;
        assert_eq!(cpu.run_batch(&mut bus, 2048, &[0x206]).instructions, 2048);
        assert_eq!(
            bus.presentation.as_ref().unwrap().detail(0x8000),
            Some(original.clone())
        );
        bus.fill_bytes(0x1000, 4, 255);
        cpu.set_a(0, 0x8000);
        cpu.set_a(1, 0x1000);
        cpu.set_d(0, 1023);
        cpu.pc = 0x200;
        assert_eq!(cpu.run_batch(&mut bus, 2048, &[0x206]).instructions, 2048);
        assert_eq!(
            bus.presentation.as_ref().unwrap().detail(0x1000),
            Some(original)
        );
        // Replacing the recorded copy with a register store must invalidate
        // the old trace and erase coverage even when its logical bytes match.
        MemoryBus::write_word(&mut bus, 0x200, 0x2281); // MOVE.L D1,(A1)
        cpu.set_d(1, MemoryBus::read_long(&bus, 0x1000));
        cpu.set_d(0, 1023);
        cpu.pc = 0x200;
        assert_eq!(cpu.run_batch(&mut bus, 2048, &[0x206]).instructions, 2048);
        assert!(bus.presentation.as_ref().unwrap().detail(0x1000).is_none());
    }

    #[test]
    fn cpu_copy_does_not_resurrect_detail_invalidated_in_the_saved_background() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1000);
        bus.begin_cpu_pixel_copy(0x1000, 4);
        let value = bus.read_long(0x1000);
        bus.write_long(0x8000, value);
        bus.end_cpu_pixel_copy(Some(0x8000));
        bus.write_byte(0x8000, bus.read_byte(0x8000));
        bus.begin_cpu_pixel_copy(0x8000, 4);
        bus.write_long(0x1000, value);
        bus.end_cpu_pixel_copy(Some(0x1000));
        assert!(bus.presentation.as_ref().unwrap().detail(0x1000).is_none());
    }

    #[test]
    fn output_scales_match_full_coverage_resampling_for_both_pixel_orders() {
        for (depth, retained) in [8u16, 16, 32]
            .into_iter()
            .flat_map(|depth| (2..=4).map(move |retained| (depth, retained)))
        {
            let mut bus = bus();
            let lanes = u32::from(depth / 8);
            bus.enable_outline_presentation(
                (0x1000, 8 * lanes, 8, 8, depth),
                std::array::from_fn(|i| [i as u8; 3]),
                retained,
            );
            paint_detail(&mut bus, 0x1000);
            let guest = vec![0xff123456; 64];
            let mut overlay = guest.clone();
            overlay[7] = 0xffabcdef;
            let (w, h, full) = bus.presented_argb(&guest, &overlay).unwrap();
            let rgba = |pixels: &[u32]| {
                pixels
                    .iter()
                    .flat_map(|p| {
                        [
                            (*p >> 16) as u8,
                            (*p >> 8) as u8,
                            *p as u8,
                            (*p >> 24) as u8,
                        ]
                    })
                    .collect::<Vec<_>>()
            };
            let rgba_guest = rgba(&guest);
            for scale in 1..=4 {
                let mut expected = Vec::new();
                crate::display::resize_argb_coverage(
                    &full,
                    (w, h),
                    (8 * scale, 8 * scale),
                    &mut expected,
                );
                let mut actual = Vec::new();
                assert_eq!(
                    bus.presented_argb_scaled(&guest, &overlay, scale, &mut actual),
                    Some((8 * scale, 8 * scale))
                );
                assert_eq!(actual, expected, "depth={depth} scale={scale}");
                let mut actual_rgba = Vec::new();
                let rgba_overlay = rgba(&overlay);
                bus.presented_rgba_scaled(&rgba_guest, &rgba_overlay, scale, &mut actual_rgba)
                    .unwrap();
                assert_eq!(actual_rgba, rgba(&expected));

                // The browser passes the same logical buffer when there are
                // no host overlays. Keep that path pixel-identical while it
                // skips the redundant guest/overlay comparison.
                let mut expected_no_overlay = Vec::new();
                bus.presented_argb_scaled(&guest, &guest, scale, &mut expected_no_overlay)
                    .unwrap();
                let mut actual_no_overlay = Vec::new();
                bus.presented_rgba_scaled(&rgba_guest, &rgba_guest, scale, &mut actual_no_overlay)
                    .unwrap();
                assert_eq!(actual_no_overlay, rgba(&expected_no_overlay));
            }
        }
    }

    #[test]
    fn cached_rgba_rows_match_full_resampling_after_screen_changes() {
        for scale in 1..=4 {
            let mut bus = bus();
            let screen = (0x1000, 8, 8, 8, 8);
            let palette = std::array::from_fn(|i| [i as u8; 3]);
            bus.enable_outline_presentation(screen, palette, 4);
            paint_detail(&mut bus, 0x1000);
            let saved = bus.save_pixel_bytes(0x1000, 64);
            let guest = [0; 64];
            let rgba_guest = [0; 64 * 4];
            let mut actual = Vec::new();
            for frame in 0..7 {
                match frame {
                    1 => bus.write_byte(0x1021, 37),
                    2 => bus.write_byte(0x1000, bus.read_byte(0x1000)),
                    3 => bus.restore_saved_pixels(0x1000, &saved, 0, 64),
                    4 => bus.prepare_outline_presentation(screen,
                        std::array::from_fn(|i| [255 - i as u8, 0, i as u8])),
                    5 => bus.enable_outline_presentation(screen, palette, 4),
                    6 => paint_detail(&mut bus, 0x1010),
                    _ => {},
                }
                // The full retained image and coverage resampler do not use
                // the incremental RGBA cache being checked here.
                let (w, h, full) = bus.presented_argb(&guest, &guest).unwrap();
                let mut expected = Vec::new();
                crate::display::resize_argb_coverage(&full, (w, h),
                    (8 * scale, 8 * scale), &mut expected);
                let expected: Vec<u8> = expected.iter().flat_map(|p|
                    [(*p >> 16) as u8, (*p >> 8) as u8, *p as u8, (*p >> 24) as u8]
                ).collect();
                bus.presented_rgba_scaled(&rgba_guest, &rgba_guest, scale, &mut actual).unwrap();
                assert_eq!(actual, expected, "scale={scale} frame={frame}");
            }
        }
    }

    #[test]
    fn resolved_output_cache_tracks_writes_restores_palette_and_overlay_removal() {
        let mut bus = bus();
        let screen = (0x1000, 8, 8, 8, 8);
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        bus.prepare_outline_presentation(screen, palette);
        paint_detail(&mut bus, 0x1000);
        let saved = bus.save_pixel_bytes(0x1000, 64);
        let guest = [0; 64];
        let mut output = Vec::new();
        bus.presented_argb_scaled(&guest, &guest, 2, &mut output)
            .unwrap();
        let expected = output.clone();
        let (cached_ptr, cached_capacity) = {
            let presentation = bus.presentation.as_ref().unwrap();
            let cache = presentation.output_cache.borrow();
            match &cache.as_ref().unwrap().pixels {
                ResolvedOutput::Argb(pixels) => (pixels.as_ptr(), pixels.capacity()),
                ResolvedOutput::Rgba(_) => unreachable!(),
            }
        };
        let mut overlay = guest;
        overlay[0] = 0xffabcdef;
        bus.presented_argb_scaled(&guest, &overlay, 2, &mut output)
            .unwrap();
        assert_ne!(output, expected);
        output.clear();
        bus.presented_argb_scaled(&guest, &guest, 2, &mut output)
            .unwrap();
        assert_eq!(output, expected);
        bus.write_byte(0x1000, bus.read_byte(0x1000));
        bus.presented_argb_scaled(&guest, &guest, 2, &mut output)
            .unwrap();
        assert_ne!(output, expected);
        let (reused_ptr, reused_capacity) = {
            let presentation = bus.presentation.as_ref().unwrap();
            let cache = presentation.output_cache.borrow();
            match &cache.as_ref().unwrap().pixels {
                ResolvedOutput::Argb(pixels) => (pixels.as_ptr(), pixels.capacity()),
                ResolvedOutput::Rgba(_) => unreachable!(),
            }
        };
        assert_eq!(reused_ptr, cached_ptr);
        assert_eq!(reused_capacity, cached_capacity);
        bus.restore_saved_pixels(0x1000, &saved, 0, 64);
        bus.presented_argb_scaled(&guest, &guest, 2, &mut output)
            .unwrap();
        assert_eq!(output, expected);
        let mut changed_palette = palette;
        changed_palette[0] = [255, 0, 0];
        bus.prepare_outline_presentation(screen, changed_palette);
        bus.presented_argb_scaled(&guest, &guest, 2, &mut output)
            .unwrap();
        assert_ne!(output, expected);
    }

    /// The borrowed outline image must be byte-identical to what the copying
    /// presenter produces, in every state a frame can present.
    #[test]
    fn borrowed_outline_matches_copied_presentation() {
        let mut bus = bus();
        let screen = (0x1000, 8, 8, 8, 8);
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        bus.prepare_outline_presentation(screen, palette);
        paint_detail(&mut bus, 0x1000);
        let guest = [0; 64];
        for scale in 1..=4 {
            let mut copied = Vec::new();
            bus.presented_argb_scaled(&guest, &guest, scale, &mut copied)
                .unwrap();
            let outline = bus.presented_argb_cached(scale).unwrap();
            assert_eq!(outline.size(), (8 * scale, 8 * scale));
            let pixels = outline.pixels();
            assert_eq!(pixels.len(), copied.len());
            assert_eq!(&pixels[..], &copied[..]);
        }
        assert!(bus.presented_argb_cached(0).is_none());
        assert!(bus.presented_argb_cached(5).is_none());

        // A guest write must be visible through both, and the overlay-aware
        // presenter must still differ once an overlay actually changes a pixel.
        bus.write_byte(0x1000, 7);
        let mut copied = Vec::new();
        bus.presented_argb_scaled(&guest, &guest, 2, &mut copied)
            .unwrap();
        let outline = bus.presented_argb_cached(2).unwrap();
        assert_eq!(&outline.pixels()[..], &copied[..]);
        let cached = outline.pixels().to_vec();
        drop(outline);
        let mut overlay = guest;
        overlay[0] = 0xffabcdef;
        let mut patched = Vec::new();
        bus.presented_argb_scaled(&guest, &overlay, 2, &mut patched)
            .unwrap();
        assert_ne!(patched, cached);
    }

    #[test]
    fn cached_visible_rgba_composes_moving_cursor_and_removes_overlays() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1000);
        let token = bus.presentation_visible_epoch();
        let guest = vec![0; 64 * 4];
        let mut output = Vec::new();
        bus.presented_rgba_scaled(&guest, &guest, 2, &mut output)
            .unwrap();
        let clean = output.clone();
        let cursor = crate::display::CursorImage::mono([255; 32], [255; 32], 0, 0);
        let mut previous = clean.clone();
        for position in [(0, 0), (3, 4)] {
            let mut overlay = guest.clone();
            crate::display::render_cursor(&mut overlay, 8, 8, &cursor, position);
            bus.presented_rgba_scaled(&guest, &overlay, 2, &mut output)
                .unwrap();
            assert_ne!(output, previous);
            previous = output.clone();
            assert_eq!(bus.presentation_visible_epoch(), token);
        }
        bus.presented_rgba_scaled(&guest, &guest, 2, &mut output)
            .unwrap();
        assert_eq!(output, clean);
        assert_eq!(bus.presentation_visible_epoch(), token);
    }

    #[test]
    fn visible_epoch_tracks_surface_palette_coverage_and_offscreen_drawing() {
        let mut bus = bus();
        let initial = bus.presentation_visible_epoch();
        paint_detail(&mut bus, 0x2000);
        assert_eq!(bus.presentation_visible_epoch(), initial);
        let saved = bus.save_pixel_bytes(0x2000, 2);
        bus.restore_saved_pixels(0x1000, &saved, 0, 2);
        let retained = bus.presentation_visible_epoch();
        assert_ne!(retained, initial);
        bus.write_byte(0x1000, bus.read_byte(0x1000));
        let erased = bus.presentation_visible_epoch();
        assert_ne!(erased, retained);
        bus.write_byte(0x1000, 77);
        let written = bus.presentation_visible_epoch();
        assert_ne!(written, erased);
        let mut palette = std::array::from_fn(|i| [i as u8; 3]);
        palette[77] = [255, 0, 0];
        let screen = (0x1000, 8, 8, 8, 8);
        bus.prepare_outline_presentation(screen, palette);
        let recolored = bus.presentation_visible_epoch();
        assert_ne!(recolored, written);
        bus.enable_outline_presentation(screen, palette, 4);
        let replaced = bus.presentation_visible_epoch();
        assert_ne!(replaced, recolored);
        bus.enable_outline_presentation(screen, palette, 4);
        assert_ne!(bus.presentation_visible_epoch(), replaced);
    }

    #[test]
    fn resolved_outputs_ignore_offscreen_drawing_and_reject_wrapped_revisions() {
        for format in 0..3 {
            let mut bus = bus();
            // Force a cache at revision zero, then mutate through a wrap to zero.
            bus.presentation.as_mut().unwrap().visible_image.revision = 0;
            let resolve = |bus: &MacMemoryBus| -> Vec<u8> {
                let p = bus.presentation.as_ref().unwrap();
                match format {
                    0 => p.resolved_rgba(2).to_vec(),
                    1 => p
                        .resolved_argb(2)
                        .iter()
                        .flat_map(|p| p.to_le_bytes())
                        .collect(),
                    _ => {
                        let guest = [0; 64];
                        let mut output = Vec::new();
                        bus.presented_argb_resized(&guest, &guest, (13, 11), &mut output)
                            .unwrap();
                        output.iter().flat_map(|p| p.to_le_bytes()).collect()
                    }
                }
            };
            let before = resolve(&bus);
            let token = bus.presentation_visible_epoch();
            paint_detail(&mut bus, 0x2000);
            assert_eq!(bus.presentation_visible_epoch(), token);
            assert_eq!(resolve(&bus), before);
            assert_eq!(
                bus.presentation
                    .as_ref()
                    .unwrap()
                    .output_cache
                    .borrow()
                    .as_ref()
                    .unwrap()
                    .source,
                token.clone().unwrap()
            );
            bus.presentation.as_mut().unwrap().revision = u64::MAX;
            bus.write_byte(0x1000, 77);
            assert_eq!(bus.presentation.as_ref().unwrap().visible_image.revision, 0);
            assert_ne!(bus.presentation_visible_epoch(), token);
            assert_ne!(resolve(&bus), before);
        }
    }

    #[test]
    fn resolved_output_cache_switches_argb_rgba_without_stale_pixels() {
        let mut bus = bus();
        let screen = (0x1000, 8, 8, 8, 8);
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        bus.prepare_outline_presentation(screen, palette);
        paint_detail(&mut bus, 0x1000);

        let guest_argb = [0; 64];
        let guest_rgba = [0; 64 * 4];
        let mut argb = Vec::new();
        let mut rgba = Vec::new();
        bus.presented_argb_scaled(&guest_argb, &guest_argb, 2, &mut argb)
            .unwrap();
        bus.presented_rgba_scaled(&guest_rgba, &guest_rgba, 2, &mut rgba)
            .unwrap();
        let expected_rgba = argb
            .iter()
            .flat_map(|pixel| {
                [
                    (*pixel >> 16) as u8,
                    (*pixel >> 8) as u8,
                    *pixel as u8,
                    (*pixel >> 24) as u8,
                ]
            })
            .collect::<Vec<_>>();
        assert_eq!(rgba, expected_rgba);

        bus.write_byte(0x1000, bus.read_byte(0x1000));
        bus.presented_rgba_scaled(&guest_rgba, &guest_rgba, 2, &mut rgba)
            .unwrap();
        assert_ne!(rgba, expected_rgba);
    }

    #[test]
    fn unchanged_palette_and_snapshot_preserve_modal_filter_epoch() {
        let mut bus = bus();
        let screen = (0x1000, 8, 8, 8, 8);
        let mut palette = std::array::from_fn(|i| [i as u8; 3]);
        bus.prepare_outline_presentation(screen, palette);
        paint_detail(&mut bus, 0x1000);
        let epoch = bus.presentation_epoch();
        for _ in 0..10 {
            bus.prepare_outline_presentation(screen, palette);
            let saved = bus.save_pixel_bytes(0x1000, 2);
            bus.remember_dialog_snapshot(&saved, (0, 0, 1, 2), false);
            assert_eq!(bus.presentation_epoch(), epoch);
        }
        palette[0] = [200, 0, 0];
        bus.prepare_outline_presentation(screen, palette);
        assert_ne!(bus.presentation_epoch(), epoch);
    }

    #[test]
    fn dialog_snapshot_reuse_observes_drawing_and_snapshot_mutation() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1000);
        let saved = bus.save_pixel_bytes(0x1000, 2);
        let rect = (0, 0, 1, 2);
        bus.remember_dialog_snapshot(&saved, rect, false);
        assert!(bus.dialog_snapshot_is_current(&saved.clone(), rect, false));
        assert!(!bus.dialog_snapshot_is_current(&saved, rect, true));
        bus.remember_dialog_snapshot(&saved, rect, true);
        assert!(bus.dialog_snapshot_is_current(&saved, rect, true));
        assert!(!bus.dialog_snapshot_is_current(&saved, rect, false));
        bus.remember_dialog_snapshot(&saved, rect, false);
        assert!(!bus.dialog_snapshot_is_current(&saved, (1, 0, 2, 2), false));
        let _ = bus.save_pixel_bytes(0x1000, 2);
        bus.write_byte(0x1001, 255);
        assert!(bus.dialog_snapshot_is_current(&saved, rect, false));
        let mut changed = saved.clone();
        changed[0] = 1;
        assert!(!bus.dialog_snapshot_is_current(&changed, rect, false));
        // Even a same-byte write over a glyph discards its subpixel coverage.
        bus.write_byte(0x1000, bus.read_byte(0x1000));
        assert!(!bus.dialog_snapshot_is_current(&saved, rect, false));
        bus.restore_saved_pixels(0x1000, &saved, 0, 2);
        bus.remember_dialog_snapshot(&saved, rect, false);
        paint_detail(&mut bus, 0x1000);
        assert!(!bus.dialog_snapshot_is_current(&saved, rect, false));
    }

    #[test]
    fn equal_native_redraw_reuses_the_new_cell_identity() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1000);
        let original = bus.save_pixel_bytes(0x1000, 2);
        let replacement = Arc::new((*original.detail[&0]).clone());
        let p = bus.presentation.as_ref().unwrap();
        assert!(p.matches_detail(0x1000, Some(&replacement)));
        assert!(Arc::ptr_eq(
            p.detail_cache.borrow()[0].as_ref().unwrap(),
            &replacement
        ));
    }

    #[test]
    fn bulk_native_erase_discards_only_touched_outline_cells() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x2000);
        paint_detail(&mut bus, 0x2010);
        let before = bus.save_pixel_bytes(0x2010, 2);
        bus.presentation.write_bytes(0x2000, &[255; 16]);
        assert!(bus.save_pixel_bytes(0x2000, 2).detail.is_empty());
        assert_eq!(bus.save_pixel_bytes(0x2010, 2).detail, before.detail);
        let revision = bus.presentation_epoch();
        bus.presentation.write_bytes(0x2000, &[255; 16]);
        assert_eq!(bus.presentation_epoch(), revision);
    }

    #[test]
    fn snapshots_share_detail_until_drawing_changes_the_cell() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1000);
        let before = bus.save_pixel_bytes(0x1000, 2);
        let repeated = bus.save_pixel_bytes(0x1000, 2);
        assert!(Arc::ptr_eq(&before.detail[&0], &repeated.detail[&0]));
        bus.restore_saved_pixels(0x1000, &before, 0, 2);
        let restored = bus.save_pixel_bytes(0x1000, 2);
        assert!(Arc::ptr_eq(&before.detail[&0], &restored.detail[&0]));
        bus.write_byte(0x1000, 255);
        assert!(bus.save_pixel_bytes(0x1000, 2).detail.get(&0).is_none());
        paint_detail(&mut bus, 0x1000);
        let repainted = bus.save_pixel_bytes(0x1000, 2);
        assert!(!Arc::ptr_eq(&before.detail[&0], &repainted.detail[&0]));
        assert_eq!(before.detail[&0], repeated.detail[&0]);
    }

    #[test]
    fn shared_row_copy_retains_native_detail_in_indexed_and_direct_formats() {
        use crate::copy_bits::{BytePixmap, RowCopy, RowCopyOutcome};
        for depth in [8u32, 16, 32] {
            let mut bus = bus();
            let lanes = depth / 8;
            bus.enable_outline_presentation(
                (0x1000, 8 * lanes, 8, 8, depth as u16),
                std::array::from_fn(|i| [i as u8; 3]),
                2,
            );
            let mut memory = crate::memory::GuestAddressSpace::new();
            let source = 0x0100_0000;
            let destination = source + 32;
            memory.add_region(source, vec![255; 64]);
            bus.attach_guest_address_space(memory.shared_view());
            paint_detail(&mut bus, source);
            let mut expected = bus.save_pixel_bytes(source, (2 * lanes) as usize);
            let palette: [u8; 256] = std::array::from_fn(|i| 255 - i as u8);
            let translation = (depth == 8).then_some(&palette);
            if let Some(palette) = translation {
                expected.transform_detail(|_, byte| palette[byte as usize]);
            }
            let pixmap = |base| BytePixmap {
                base,
                row_bytes: 2 * lanes,
                depth,
                bounds: [0, 0, 1, 2],
            };
            assert_eq!(
                RowCopy {
                    mode: 0,
                    source: pixmap(source),
                    destination: pixmap(destination),
                    source_rect: [0, 0, 1, 2],
                    destination_rect: [0, 0, 1, 2],
                    clip: [0, 0, 1, 2],
                    palette: translation
                }
                .execute(&mut memory),
                RowCopyOutcome::Completed
            );
            assert_eq!(
                bus.presentation
                    .as_ref()
                    .unwrap()
                    .detail(destination)
                    .as_ref(),
                expected.detail.get(&0)
            );
            // Guest code storing the byte already there leaves the pixel, and
            // its detail, as it was. A Toolbox call Systemless performs is
            // drawing when it stores, so the same store drops the detail.
            let mut held = [0u8];
            memory.read_bytes_into(destination, &mut held).unwrap();
            let held = held[0];
            memory.presentation().set_guest_stores(true);
            memory.write_bytes(destination, &[held]).unwrap();
            assert!(bus
                .presentation
                .as_ref()
                .unwrap()
                .detail(destination)
                .is_some());
            memory.presentation().set_guest_stores(false);
            memory.write_bytes(destination, &[held]).unwrap();
            assert!(bus
                .presentation
                .as_ref()
                .unwrap()
                .detail(destination)
                .is_none());
        }
    }

    #[test]
    fn guest_stores_reach_pages_that_become_observed_after_being_seen_unobserved() {
        use ppc::PpcMemory;
        let mut bus = bus();
        bus.enable_outline_presentation(
            (0x1000, 8, 8, 8, 8),
            std::array::from_fn(|i| [i as u8; 3]),
            2,
        );
        let mut memory = crate::memory::GuestAddressSpace::new();
        let page = 0x0100_0000;
        memory.add_region(page, vec![255; 64]);
        bus.attach_guest_address_space(memory.shared_view());
        let detail = |bus: &MacMemoryBus| bus.presentation.as_ref().unwrap().detail(page).is_some();

        // Stores to a page with nothing to present need not reach the
        // presentation, until offscreen detail lands on that page.
        memory.write_u8(page + 8, 255).unwrap();
        memory.write_u8(page + 9, 255).unwrap();
        paint_detail(&mut bus, page);
        assert!(detail(&bus));
        memory.write_u8(page, 7).unwrap();
        assert!(!detail(&bus), "a store over offscreen detail removes it");
    }

    /// A guest address space holding one offscreen text run: a background
    /// cell (5, ink 9 in its samples) followed by two ink cells (9, background
    /// 5 in theirs), one per row as a label's last rows are.
    fn offscreen_text_run() -> (MacMemoryBus, crate::memory::GuestAddressSpace, [u32; 3]) {
        let mut bus = bus();
        let mut memory = crate::memory::GuestAddressSpace::new();
        let base = 0x0100_0000;
        let cells = [base, base + 0x100, base + 0x200];
        let mut bytes = vec![0u8; 0x300];
        bytes[0] = 5;
        bytes[0x100] = 9;
        bytes[0x200] = 9;
        memory.add_region(base, bytes);
        bus.attach_guest_address_space(memory.shared_view());
        let mut p = bus.presentation.as_mut().unwrap();
        p.offscreen.set_run(1);
        for (&address, (value, indices)) in
            cells
                .iter()
                .zip([(5, [5, 9, 5, 5]), (9, [9, 9, 9, 5]), (9, [9, 9, 9, 5])])
        {
            let cell = Arc::new(DetailCell {
                value,
                indices: indices.to_vec(),
                ink: Default::default(),
                dimmed: false,
            });
            p.put_detail(address, &cell);
        }
        p.offscreen.set_run(0);
        drop(p);
        (bus, memory, cells)
    }

    #[test]
    fn guest_recolor_of_offscreen_text_keeps_cells_run_damage_removed_first() {
        use ppc::PpcMemory;
        let (bus, mut memory, cells) = offscreen_text_run();
        // A pressed button's colour map, applied a byte at a time: the
        // background 5 becomes 7, and the ink 9 is stored unchanged. The first
        // store changes the run's only background cell, so the two ink cells
        // left no longer show text and run damage removes them, before the
        // guest has rewritten either.
        memory.presentation().set_guest_stores(true);
        memory.write_u8(cells[0], 7).unwrap();
        assert!(bus
            .presentation
            .as_ref()
            .unwrap()
            .detail(cells[1])
            .is_none());
        memory.write_u8(cells[1], 9).unwrap();
        memory.write_u8(cells[2], 9).unwrap();
        // The next Toolbox call ends the guest's stores.
        memory.presentation().set_guest_stores(false);
        let p = bus.presentation.as_ref().unwrap();
        for (address, value, indices) in [
            (cells[0], 7, [7, 9, 7, 7]),
            (cells[1], 9, [9, 9, 9, 7]),
            (cells[2], 9, [9, 9, 9, 7]),
        ] {
            let cell = p.detail(address).unwrap_or_else(|| panic!("{address:#x}"));
            assert_eq!((cell.value, cell.indices.as_slice()), (value, &indices[..]));
        }
    }

    #[test]
    fn guest_stores_that_are_not_a_recolor_still_drop_offscreen_text() {
        use ppc::PpcMemory;
        // A fill: the background and the ink both become 7.
        // An overdraw that stops after its first store: the ink cells run
        // damage removed are never rewritten, so nothing recolors them.
        // An inconsistent last store consumes the final kept cell just as
        // the mapping becomes invalid. Its empty page must be forgotten.
        for stores in [&[7u8, 7, 7][..], &[7], &[7, 9, 7]] {
            let (bus, mut memory, cells) = offscreen_text_run();
            memory.presentation().set_guest_stores(true);
            for (&address, &value) in cells.iter().zip(stores) {
                memory.write_u8(address, value).unwrap();
            }
            memory.presentation().set_guest_stores(false);
            let p = bus.presentation.as_ref().unwrap();
            for address in cells {
                assert!(p.detail(address).is_none(), "{stores:?}: {address:#x}");
            }
            // Nothing is left on the page, so stores there need not reach
            // the presentation any more.
            assert!(!p.page_may_be_observed(cells[0]), "{stores:?}");
        }
    }

    #[test]
    fn offscreen_pages_stop_being_observed_once_guest_stores_erase_their_cells() {
        use ppc::PpcMemory;
        let mut bus = bus();
        bus.enable_outline_presentation(
            (0x1000, 8, 8, 8, 8),
            std::array::from_fn(|i| [i as u8; 3]),
            2,
        );
        let mut memory = crate::memory::GuestAddressSpace::new();
        let page = 0x0100_0000;
        memory.add_region(page, vec![255; 0x2000]);
        bus.attach_guest_address_space(memory.shared_view());
        let observed = |bus: &MacMemoryBus, address: u32| {
            bus.presentation.as_ref().unwrap().page_may_be_observed(address)
        };
        assert!(!observed(&bus, page));

        // Two cells on the first page, one on the second.
        paint_detail(&mut bus, page);
        paint_detail(&mut bus, page + 0x10);
        paint_detail(&mut bus, page + 0x1000);
        assert!(observed(&bus, page) && observed(&bus, page + 0x1000));

        // A store over one of two cells leaves the page observed.
        memory.write_u8(page, 7).unwrap();
        assert!(observed(&bus, page));
        assert!(observed(&bus, page + 0x1000));
        // Erasing the last cell on a page ends it; the other page keeps its.
        memory.write_u8(page + 0x10, 7).unwrap();
        assert!(!observed(&bus, page));
        assert!(observed(&bus, page + 0x1000));
        // Text drawn there again marks the page and reports it.
        let events = crate::memory::store_filter_events();
        paint_detail(&mut bus, page + 0x20);
        assert!(observed(&bus, page));
        assert_ne!(crate::memory::store_filter_events(), events);
        assert!(bus.presentation.as_ref().unwrap().detail(page + 0x20).is_some());
    }

    #[test]
    fn newly_marked_offscreen_pages_give_way_to_a_filter_reset_past_a_bound() {
        let mut bus = bus();
        bus.enable_outline_presentation(
            (0x1000, 8, 8, 8, 8),
            std::array::from_fn(|i| [i as u8; 3]),
            2,
        );
        let mut p = bus.presentation.as_mut().unwrap();
        let identity = p.store_filter_identity();
        // Marking, forgetting and marking the same page again, as a guest
        // that erases and redraws text does, keeps adding to the list.
        for _ in 0..STORE_FILTER_NEW_PAGES_LIMIT {
            p.include_offscreen_address(0x0100_0000);
            p.offscreen_pages.unmark_page(0x0100_0000);
        }
        assert_eq!(p.store_filter_new_pages.len(), STORE_FILTER_NEW_PAGES_LIMIT);
        assert_eq!(p.store_filter_identity(), identity);
        p.include_offscreen_address(0x0100_0000);
        assert!(p.store_filter_new_pages.is_empty());
        assert_ne!(p.store_filter_identity(), identity);
        assert!(p.page_may_be_observed(0x0100_0000));
    }

    #[test]
    fn pages_showing_offscreen_detail_are_withdrawn_from_direct_writes() {
        use ppc::PpcMemory;
        let mut bus = bus();
        bus.enable_outline_presentation(
            (0x1000, 8, 8, 8, 8),
            std::array::from_fn(|i| [i as u8; 3]),
            2,
        );
        let mut memory = crate::memory::GuestAddressSpace::new();
        let page = 0x0100_0000;
        memory.add_region(page, vec![255; 0x1000]);
        bus.attach_guest_address_space(memory.shared_view());
        assert!(memory.direct_write_page(page >> 12).is_some());
        let epoch = memory.direct_write_epoch();
        paint_detail(&mut bus, page);
        assert_ne!(memory.direct_write_epoch(), epoch);
        assert!(memory.direct_write_page(page >> 12).is_none());
        // Reads have no observer; the page stays readable directly.
        assert!(memory.direct_read_page(page >> 12).is_some());
    }

    #[test]
    fn ordinary_pixels_expand_at_presentation_and_seed_new_glyphs() {
        let mut bus = bus();
        bus.write_long(0x1000, 0x20202020);
        let before = bus.outline_presentation_rgb().unwrap().2;
        assert_eq!(&before[..24], &[32; 24]);
        paint_detail(&mut bus, 0x1000);
        bus.presentation.as_mut().unwrap().glyph = Some((
            OutlineGlyph {
                pixels: vec![255].into(),
                width: 1,
                height: 1,
                left: 0,
                top: 0,
            },
            0,
            0,
        ));
        bus.write_byte(0x1001, 0);
        bus.end_outline_glyph();
        let first = bus.outline_presentation_rgb().unwrap().2;
        assert_eq!(
            &first[6..12],
            &[32; 6],
            "logical-only ink must retain its background"
        );
        assert_eq!(
            &first[..3],
            &[24; 3],
            "25% black over the latest image pixel"
        );
        bus.write_word(0x1000, 0x4040);
        let cleared = bus.outline_presentation_rgb().unwrap().2;
        assert_eq!(&cleared[..12], &[64; 12]);
        paint_detail(&mut bus, 0x1000);
        assert_eq!(&bus.outline_presentation_rgb().unwrap().2[..3], &[48; 3]);
        // Ordinary writes must not replace neighboring retained glyph samples.
        let glyph = bus.presentation.as_ref().unwrap().detail(0x1000);
        bus.write_byte(0x1001, 99);
        assert_eq!(bus.presentation.as_ref().unwrap().detail(0x1000), glyph);
    }

    #[test]
    fn bulk_memory_paths_invalidate_only_overlapping_offscreen_detail() {
        let mut bus = bus();
        for write in [
            |b: &mut MacMemoryBus| b.write_word(0x2000, 0),
            |b: &mut MacMemoryBus| b.write_long(0x1ffe, 0),
            |b: &mut MacMemoryBus| b.write_bytes(0x1fff, &[0; 4]),
            |b: &mut MacMemoryBus| b.fill_zeros(0x2000, 4),
            |b: &mut MacMemoryBus| b.fill_bytes(0x1fff, 4, 0),
            |b: &mut MacMemoryBus| {
                assert!(b.copy_ram_bytes(0x3000, 0x2000, 4));
            },
        ] {
            paint_detail(&mut bus, 0x2000);
            let p = bus.presentation.as_ref().unwrap();
            assert!(!p.observes_range(0x3000, 0x1000));
            assert!(p.observes_range(0x1fff, 2));
            assert!(!p.observes_range(0x2000, 0));
            drop(p);
            bus.fill_bytes(0x3000, 0x1000, 0);
            assert!(bus.presentation.as_ref().unwrap().detail(0x2000).is_some());
            write(&mut bus);
            assert!(bus.presentation.as_ref().unwrap().detail(0x2000).is_none());
        }
        paint_detail(&mut bus, 0x2000);
        paint_detail(&mut bus, 0x1000);
        let snapshot = bus.save_pixel_bytes(0x0fff, 0x1002);
        assert_eq!(snapshot.detail.len(), 2);
        assert!(snapshot.detail.contains_key(&1));
        assert!(snapshot.detail.contains_key(&0x1001));
    }

    #[test]
    fn screen_snapshot_ignores_detail_from_an_old_offscreen_mapping() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x2000);
        let stale = bus.presentation.as_ref().unwrap().detail(0x2000).unwrap();
        bus.presentation
            .as_mut()
            .unwrap()
            .offscreen
            .insert(0x1000, &stale);
        let original = bus.outline_presentation_rgb().unwrap().2;
        let saved = bus.save_pixel_bytes(0x1000, 8);
        assert!(saved.detail.is_empty());
        bus.fill_bytes(0x1000, 8, 42);
        bus.restore_saved_pixels(0x1000, &saved, 0, 8);
        assert_eq!(bus.outline_presentation_rgb().unwrap().2, original);
    }

    #[test]
    fn snapshots_restore_covered_ink_and_clear_ink_absent_from_snapshot() {
        let mut bus = bus();
        let blank = bus.save_pixel_bytes(0x1000, 8);
        paint_detail(&mut bus, 0x1000);
        let expected = bus.outline_presentation_rgb().unwrap().2;
        let saved = bus.save_pixel_bytes(0x1000, 8).clone();
        bus.fill_bytes(0x1000, 8, 42);
        bus.restore_saved_pixels(0x1000, &saved, 0, 8);
        assert_eq!(bus.outline_presentation_rgb().unwrap().2, expected);
        // Restore blank pixels even where their guest byte matches a glyph's
        // empty logical cell: no stale subpixel ink may remain behind.
        bus.restore_saved_pixels(0x1000, &blank, 0, 8);
        assert!(bus
            .presentation
            .as_ref()
            .unwrap()
            .ink_mask
            .iter()
            .all(|&mask| mask == 0));
        assert!(bus.presentation.as_ref().unwrap().ink_mask_matches_ink());
        assert!(bus
            .outline_presentation_rgb()
            .unwrap()
            .2
            .iter()
            .all(|&v| v == 255));
    }

    #[test]
    fn snapshot_restore_checks_the_whole_span_and_same_byte_ink_changes() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x101d);
        let saved = bus.save_pixel_bytes(0x1000, 32);
        let expected = bus.outline_presentation_rgb().unwrap().2;
        let epoch = bus.presentation_epoch();
        bus.begin_uncapped_write_probe();
        bus.restore_saved_pixels(0x1003, &saved, 3, usize::MAX);
        assert!(bus.finish_write_probe_ranges().is_empty());
        assert_eq!(bus.presentation_epoch(), epoch);

        // An equal framebuffer byte can have lost its retained outline.
        bus.write_byte(0x101d, bus.read_byte(0x101d));
        assert_ne!(bus.outline_presentation_rgb().unwrap().2, expected);
        bus.restore_saved_pixels(0x1003, &saved, 3, usize::MAX);
        assert_eq!(bus.outline_presentation_rgb().unwrap().2, expected);

        // A long matching prefix must not hide a changed final byte, and a
        // subrange restoration must leave the preceding bytes alone.
        bus.write_byte(0x1002, 17);
        bus.write_byte(0x101f, 42);
        bus.restore_saved_pixels(0x1003, &saved, 3, usize::MAX);
        assert_eq!(bus.read_byte(0x1002), 17);
        assert_eq!(bus.read_bytes(0x1003, 29), saved[3..32]);
        bus.write_byte(0x1002, saved[2]);
        assert_eq!(bus.outline_presentation_rgb().unwrap().2, expected);
    }

    #[test]
    fn offscreen_round_trip_overlap_and_palette_translation_preserve_detail() {
        let mut bus = bus();
        bus.write_byte(0x2000, 255);
        paint_detail(&mut bus, 0x2000);
        assert!(bus.presentation.as_ref().unwrap().detail(0x2000).is_some());
        bus.block_move(0x2000, 0x1000, 1);
        let original = bus.presentation.as_ref().unwrap().detail(0x1000).unwrap();
        assert!(bus.copy_ram_bytes(0x1000, 0x1001, 7));
        assert_eq!(
            bus.presentation.as_ref().unwrap().detail(0x1001),
            Some(original.clone())
        );
        let table = std::array::from_fn(|i| 255 - i as u8);
        assert!(bus.copy_mapped_ram_bytes(0x1001, 0x2001, 1, &table));
        assert!(bus.copy_mapped_ram_bytes(0x2001, 0x1002, 1, &table));
        assert_eq!(
            bus.presentation.as_ref().unwrap().detail(0x1002),
            Some(original)
        );
        bus.write_byte(0x2002, 255);
        bus.presentation.as_mut().unwrap().glyph = Some((
            OutlineGlyph {
                pixels: vec![0; 4].into(),
                width: 2,
                height: 2,
                left: 0,
                top: 0,
            },
            0,
            0,
        ));
        bus.outline_glyph_pixel(0x2002, 0, 0, 0);
        bus.write_byte(0x2002, 0);
        bus.end_outline_glyph();
        bus.block_move(0x2002, 0x1003, 1);
        assert_eq!(
            &bus.outline_presentation_rgb().unwrap().2[18..24],
            &[255; 6],
            "a logical ink pixel with zero physical coverage must stay clear after copying"
        );
        // Guest overwrites must invalidate offscreen metadata, including equal bytes.
        bus.write_byte(0x2000, 0);
        assert!(bus.presentation.as_ref().unwrap().detail(0x2000).is_none());
    }

    #[test]
    fn indexed_transfers_keep_edges_and_identical_xor_clears_them() {
        let mut bus = bus();
        paint_detail(&mut bus, 0x1000);
        let expected = bus.outline_presentation_rgb().unwrap().2;
        let saved = bus.save_pixel_bytes(0x1000, 1);
        assert!(bus.transfer_saved_pixel(0x1000, &saved, 0, |_, s, d| s | d));
        assert_eq!(bus.outline_presentation_rgb().unwrap().2, expected);
        assert!(bus.transfer_saved_pixel(0x1000, &saved, 0, |_, s, d| s ^ d));
        assert_eq!(&bus.outline_presentation_rgb().unwrap().2[..6], &[0; 6]);
        // Transparent source background reveals destination coverage.
        bus.restore_saved_pixels(0x1000, &saved, 0, 1);
        let transparent = vec![255].into();
        assert!(
            bus.transfer_saved_pixel(0x1000, &transparent, 0, |_, s, d| if s == 255 {
                d
            } else {
                s
            })
        );
        assert_eq!(bus.outline_presentation_rgb().unwrap().2, expected);
    }

    #[test]
    fn palette_changes_preserve_coverage_and_distinct_indexes_with_equal_colors() {
        let mut bus = bus();
        let mut palette = [[0; 3]; 256];
        palette[255] = [255; 3];
        let screen = (0x1000, 8, 8, 8, 8);
        bus.prepare_outline_presentation(screen, palette);
        let mut p = bus.presentation.as_mut().unwrap();
        p.glyph = Some((
            OutlineGlyph {
                pixels: vec![128, 255, 0, 0].into(),
                width: 4,
                height: 1,
                left: 0,
                top: 0,
            },
            0,
            0,
        ));
        p.glyph_pixel(0x1000, 0, 0, 0, 255);
        let glyph = &mut p.glyph.as_mut().unwrap().0;
        let mut pixels = glyph.pixels.to_vec();
        pixels[1] = 0;
        glyph.pixels = pixels.into();
        p.glyph_pixel(0x1000, 0, 0, 2, 255);
        p.glyph = None;
        drop(p);
        // Both foreground indexes were black when drawn. Retaining only RGB
        // cannot distinguish them after the CLUT assigns different colors.
        palette[0] = [255, 0, 0];
        palette[2] = [0, 0, 255];
        palette[255] = [0, 255, 0];
        bus.prepare_outline_presentation(screen, palette);
        let (_, _, rgb, _) = bus.outline_presentation_rgb().unwrap();
        assert_eq!(&rgb[..9], &[64, 63, 128, 255, 0, 0, 0, 255, 0]);
        let original_byte = bus.read_byte(0x1000);
        bus.invert_screen_byte(0x1000);
        assert_eq!(bus.read_byte(0x1000), !original_byte);
        assert_ne!(bus.outline_presentation_rgb().unwrap().2, rgb);
        bus.invert_screen_byte(0x1000);
        assert_eq!(bus.read_byte(0x1000), original_byte);
        assert_eq!(bus.outline_presentation_rgb().unwrap().2, rgb);
        // A same-value guest erase still discards coverage after recoloring.
        bus.write_byte(0x1000, 255);
        palette[255] = [255; 3];
        bus.prepare_outline_presentation(screen, palette);
        assert_eq!(&bus.outline_presentation_rgb().unwrap().2[..12], &[255; 12]);
    }

    #[test]
    fn default_surface_preserves_overlay_coordinates_and_invalidates_changed_modes() {
        let mut bus = bus();
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        bus.prepare_outline_presentation((0x1000, 8, 8, 8, 8), palette);
        // The default path replaces an explicitly configured 2x surface.
        let guest = vec![0xffffffff; 64];
        let mut overlay = guest.clone();
        overlay[10] = 0xff123456;
        let (width, height, pixels) = bus.presented_argb(&guest, &overlay).unwrap();
        assert_eq!((width, height), (32, 32));
        assert_eq!(pixels[4 * 32 + 8], 0xff123456);
        assert_eq!(pixels[7 * 32 + 11], 0xff123456);
        assert_eq!(pixels[4 * 32 + 12], 0xffffffff);
        bus.prepare_outline_presentation((0x1000, 8, 8, 8, 1), palette);
        assert!(!bus.has_outline_presentation());
        bus.prepare_outline_presentation((0x1000, 8, 8, 8, 8), palette);
        assert_eq!(bus.outline_presentation_rgb().unwrap().0, 32);
    }

    #[test]
    fn clipped_coverage_blends_over_background_and_later_writes_erase_it() {
        let mut bus = bus();
        let mut p = bus.presentation.as_mut().unwrap();
        p.glyph = Some((
            OutlineGlyph {
                pixels: vec![128; 8].into(),
                width: 4,
                height: 2,
                left: 0,
                top: 0,
            },
            0,
            0,
        ));
        assert_eq!(p.glyph_bounds(), Some((0, 0, 1, 2)));
        // Only the first logical cell survives the caller's clipping region.
        p.glyph_pixel(0x1000, 0, 0, 0, 255);
        p.glyph_pixel(0x1000, 0, 0, 0, 255); // Repainting must not darken the edge.
        drop(p);
        bus.write_byte(0x1000, 0); // Guest ink must not replace the blended plane.
        bus.end_outline_glyph();
        let (_, _, rgb, _) = bus.outline_presentation_rgb().unwrap();
        assert_eq!(&rgb[0..6], &[127; 6]);
        assert_eq!(&rgb[6..12], &[255; 6]);
        assert_eq!(bus.read_byte(0x1000), 0);
        bus.write_byte(0x1000, 0); // Even a same-value later write invalidates ink.
        assert_eq!(&bus.outline_presentation_rgb().unwrap().2[0..6], &[0; 6]);
    }

    #[test]
    fn text_run_overhang_survives_adjacent_erase_but_not_a_new_run() {
        let mut bus = bus();
        bus.begin_presentation_text_run(true);
        let mut p = bus.presentation.as_mut().unwrap();
        p.glyph = Some((
            OutlineGlyph {
                pixels: vec![128; 4].into(),
                width: 2,
                height: 2,
                left: 2,
                top: 0,
            },
            0,
            0,
        ));
        p.glyph_pixel(0x1001, 1, 0, 0, 255);
        drop(p);
        bus.end_outline_glyph();
        bus.presentation.as_mut().unwrap().erasing_text = true;
        bus.write_byte(0x1001, 255);
        assert_eq!(&bus.outline_presentation_rgb().unwrap().2[6..12], &[127; 6]);
        assert_eq!(bus.read_byte(0x1001), 255);
        bus.end_presentation_text_run();
        bus.begin_presentation_text_run(true);
        bus.write_byte(0x1001, 255);
        assert_eq!(&bus.outline_presentation_rgb().unwrap().2[6..12], &[255; 6]);
    }

    #[test]
    fn rgba_and_argb_frontends_present_identical_pixels_and_overlay_positions() {
        let mut bus = bus();
        for depth in [8, 16, 32] {
            let lanes = u32::from(depth / 8);
            bus.enable_outline_presentation((0x1000, 8 * lanes, 8, 8, depth), [[255; 3]; 256], 4);
            let guest = vec![0xffffffff; 64];
            let mut overlay = guest.clone();
            overlay[19] = 0xff12ab34;
            let rgba = |pixels: &[u32]| {
                pixels
                    .iter()
                    .flat_map(|p| {
                        let [a, r, g, b] = p.to_be_bytes();
                        [r, g, b, a]
                    })
                    .collect::<Vec<_>>()
            };
            let (w, h, argb) = bus.presented_argb(&guest, &overlay).unwrap();
            let presented = bus.presented_rgba(&rgba(&guest), &rgba(&overlay)).unwrap();
            assert_eq!(presented, (w, h, rgba(&argb)));
            assert_eq!(argb[(2 * 4 * w + 3 * 4) as usize], 0xff12ab34);
        }
    }

    #[test]
    fn direct_color_planes_decode_guest_bytes_and_preserve_owned_detail() {
        for depth in [16, 32] {
            let mut bus = bus();
            let lanes = u32::from(depth / 8);
            bus.enable_outline_presentation((0x1000, 8 * lanes, 8, 8, depth), [[0; 3]; 256], 4);
            let white = if depth == 16 {
                vec![0x7f, 0xff]
            } else {
                vec![0, 255, 255, 255]
            };
            bus.write_bytes(0x1000, &white);
            assert_eq!(&bus.outline_presentation_rgb().unwrap().2[..12], &[255; 12]);
            {
                let mut p = bus.presentation.as_mut().unwrap();
                p.glyph = Some((
                    OutlineGlyph {
                        pixels: vec![128; 16].into(),
                        width: 4,
                        height: 4,
                        left: 0,
                        top: 0,
                    },
                    0,
                    0,
                ));
                for lane in 0..lanes {
                    p.glyph_pixel(0x1000 + lane, 0, 0, 0, white[lane as usize]);
                }
            }
            bus.write_bytes(0x1000, &vec![0; lanes as usize]);
            bus.end_outline_glyph();
            let capture = bus.outline_presentation_rgb().unwrap().2;
            assert!(capture[..12].iter().all(|&v| (126..=128).contains(&v)));
            let saved = bus.save_pixel_bytes(0x1000, lanes as usize);
            bus.write_bytes(0x1000, &vec![0; lanes as usize]);
            assert_eq!(&bus.outline_presentation_rgb().unwrap().2[..12], &[0; 12]);
            bus.restore_saved_pixels(0x1000, &saved, 0, lanes as usize);
            assert_eq!(bus.outline_presentation_rgb().unwrap().2, capture);
        }
    }

    #[test]
    fn four_times_capture_has_four_times_the_linear_resolution() {
        let mut bus = bus();
        bus.enable_outline_presentation((0x1000, 8, 8, 8, 8), [[255; 3]; 256], 4);
        let (w, h, pixels, _) = bus.outline_presentation_rgb().unwrap();
        assert_eq!((w, h, pixels.len()), (32, 32, 32 * 32 * 3));
    }

    #[test]
    fn bulk_writes_and_overlapping_copies_update_both_planes() {
        let mut bus = bus();
        bus.write_word(0x1000, 0x1020);
        bus.write_long(0x1002, 0x30405060);
        bus.write_bytes(0x1006, &[0x70, 0x80]);
        assert!(bus.copy_ram_bytes(0x1000, 0x1001, 7));
        let expected = [0x10, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70];
        assert_eq!(bus.read_bytes(0x1000, 8), expected);
        let rgb = bus.outline_presentation_rgb().unwrap().2;
        for (i, value) in expected.iter().enumerate() {
            assert_eq!(&rgb[i * 6..i * 6 + 6], &[*value; 6]);
        }
        bus.fill_bytes_strided(0x1000, 2, 4, 42);
        bus.fill_zeros(0x1008, 8);
        bus.fill_bytes(0x1010, 8, 99);
        let rgb = bus.outline_presentation_rgb().unwrap().2;
        assert_eq!(&rgb[..6], &[42; 6]);
        assert_eq!(&rgb[16 * 2 * 3..16 * 3 * 3], &[0; 48]);
        assert_eq!(&rgb[16 * 4 * 3..16 * 5 * 3], &[99; 48]);
        assert!(bus.fast_mem_window().is_none());
    }

    #[test]
    fn native_outline_capture_preserves_logical_font_metrics() {
        use crate::quickdraw::{fonts::FONT_GENEVA, text::get_glyph};
        let mut bus = bus();
        let (glyph, data) = get_glyph(FONT_GENEVA, 9, 'a').unwrap();
        let advance = glyph.advance;
        bus.begin_outline_glyph(glyph, data, 0, 7, false, None, None);
        let p = bus.presentation.as_ref().unwrap();
        let native = &p.glyph.as_ref().unwrap().0;
        assert!(native.pixels.iter().any(|&a| a > 0 && a < 255));
        assert!(native.height > i32::from(glyph.height));
        let plain_width = native.width;
        drop(p);
        bus.begin_outline_glyph(glyph, data, 0, 7, false, Some(2), Some((advance as i16, 1)));
        let p = bus.presentation.as_ref().unwrap();
        let styled = &p.glyph.as_ref().unwrap().0;
        assert!(styled.width > plain_width);
        assert!(styled.top + styled.height >= 4);
        assert!(styled.pixels.iter().any(|&a| a > 0 && a < 255));
        assert_eq!(get_glyph(FONT_GENEVA, 9, 'a').unwrap().0.advance, advance);
    }

    #[test]
    fn first_and_last_plain_diff_match_scalar_across_chunk_boundaries() {
        for len in (1..=40usize).chain([63, 64, 65, 127, 128, 129, 140]) {
            let held = vec![0x2Au8; len];
            let same = vec![0x2Au8; len];
            assert_eq!(first_plain_diff(&held, &same), None);
            let positions: Vec<usize> = if len <= 40 {
                (0..len).collect()
            } else {
                let mut pts = vec![0, 1, 62, 63, 64, 65, len - 2, len - 1];
                if len > 128 {
                    pts.extend([126, 127, 128, 129]);
                }
                pts.retain(|&p| p < len);
                pts.sort_unstable();
                pts.dedup();
                pts
            };
            for &first in &positions {
                for &last in &positions {
                    if last < first {
                        continue;
                    }
                    let mut values = same.clone();
                    values[first] = 0x7F;
                    values[last] = 0x80;
                    assert_eq!(first_plain_diff(&held, &values), Some(first));
                    let tail_held = &held[first..];
                    let tail_vals = &values[first..];
                    assert_eq!(last_plain_diff(tail_held, tail_vals), last - first);
                }
            }
        }
    }

    #[test]
    fn copy_detail_spans_identity_and_remap_palettes_match_pixel_writes() {
        let mut bus = MacMemoryBus::new(0x10000);
        let mut palette = [[0u8; 3]; 256];
        for (i, rgb) in palette.iter_mut().enumerate() {
            *rgb = [i as u8, i as u8, i as u8];
        }
        bus.enable_outline_presentation((0x1000, 48, 48, 4, 8), palette, 2);
        let initial: Vec<u8> = (0..48u8).collect();
        for y in 0..4u32 {
            bus.write_bytes(0x1000 + y * 48, &initial);
        }
        let mark_before = bus.screen_mark().unwrap();

        // Identity palette over identical bytes must leave screen unchanged.
        let identity: [u8; 256] = std::array::from_fn(|i| i as u8);
        let spans = [(0x4000, 0x1000, 48), (0x4030, 0x1030, 48)];
        let mut pixels = Vec::with_capacity(96);
        pixels.extend_from_slice(&initial);
        pixels.extend_from_slice(&initial);
        assert!(bus.copy_detail_spans(&spans, &pixels, Some(&identity)));
        assert!(bus.screen_rect_unchanged_since(mark_before, (0, 0, 48, 2)));

        // Non-identity palette remaps bytes and updates only the changed span.
        let remap: [u8; 256] = std::array::from_fn(|i| (i as u8) ^ 0x55);
        assert!(bus.copy_detail_spans(&[(0x4000, 0x1000, 48)], &initial, Some(&remap)));
        assert!(!bus.screen_rect_unchanged_since(mark_before, (0, 0, 48, 1)));
        assert!(bus.screen_rect_unchanged_since(mark_before, (1, 0, 48, 1)));
        let expected: Vec<u8> = initial.iter().map(|&b| b ^ 0x55).collect();
        assert_eq!(bus.read_bytes(0x1000, 48), expected);
    }

    #[test]
    fn write_bytes_offscreen_glyph_matches_per_byte_write_and_honors_superseded_write() {
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        let setup = |start: u32, superseded: Option<u32>| {
            let mut bus = MacMemoryBus::new(1024 * 1024);
            bus.enable_outline_presentation((0x1000, 64, 64, 8, 8), palette, 2);
            bus.fill_bytes(start, 32, 0x11);
            let glyph = OutlineGlyph {
                pixels: std::sync::Arc::from(vec![0, 128, 255, 64, 0, 200, 255, 0]),
                width: 4,
                height: 2,
                left: 0,
                top: 0,
            };
            {
                let mut p = bus.presentation.as_mut().unwrap();
                p.glyph = Some((glyph, 0, 0));
            }
            // Populate some offscreen cells across a 256-byte chunk boundary (leaving gaps).
            let stored = [1u8, 0, 1, 1, 0, 1, 0, 1];
            bus.outline_glyph_span(start, (0, 0), 8, 2, 0x0000_2233, &stored);
            bus.presentation.as_mut().unwrap().superseded_write = superseded;
            bus
        };

        // Test both within-chunk and crossing a 256-byte chunk boundary, with and without superseded_write.
        for start in [0x4_0010u32, 0x4_00F8] {
            for superseded in [None, Some(start + 2)] {
                let fast = setup(start, superseded);
                let reference = setup(start, superseded);
                let payload: Vec<u8> = (0..16u8).map(|i| 0xA0 + i).collect();
                fast.presentation.write_bytes(start, &payload);
                {
                    let mut p = reference.presentation.as_mut().unwrap();
                    for (i, &b) in payload.iter().enumerate() {
                        p.write(start + i as u32, b);
                    }
                }
                let pf = fast.presentation.as_ref().unwrap();
                let pr = reference.presentation.as_ref().unwrap();
                assert_eq!(pf.offscreen.addresses(), pr.offscreen.addresses());
                for addr in pf.offscreen.addresses() {
                    assert_eq!(
                        pf.offscreen.get(addr),
                        pr.offscreen.get(addr),
                        "mismatch at {addr:#x} (start={start:#x}, superseded={superseded:?})"
                    );
                }
                assert_eq!(pf.superseded_write, pr.superseded_write);
            }
        }
    }

    #[test]
    fn offscreen_run_ink_bitmask_preserves_overhang_during_erase() {
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        let mut bus = MacMemoryBus::new(1024 * 1024);
        bus.enable_outline_presentation((0x1000, 64, 32, 8, 16), palette, 2);
        let addr = 0x4_0100u32;
        bus.fill_bytes(addr, 16, 0x10);
        bus.presentation.begin_presentation_text_run(true);
        // Partial coverage on samples 0 and 2 only (leaving samples 1 and 3 uninked).
        let glyph = OutlineGlyph {
            pixels: std::sync::Arc::from(vec![128, 0, 255, 0]),
            width: 2,
            height: 2,
            left: 0,
            top: 0,
        };
        bus.presentation.as_mut().unwrap().glyph = Some((glyph, 0, 0));
        bus.outline_glyph_span(addr, (0, 0), 2, 2, 0x0000_55AA, &[1, 1]);
        bus.presentation.as_mut().unwrap().glyph = None;

        // Adjacent character's opaque erase overwrites the cell's guest byte:
        // inked samples (0 and 2) must keep their overhang, uninked samples (1 and 3)
        // must be cleared to the erase value 0x77.
        bus.presentation.as_mut().unwrap().erasing_text = true;
        bus.presentation.as_mut().unwrap().write(addr, 0x77);
        bus.presentation.as_mut().unwrap().write(addr + 1, 0x88);
        bus.presentation.as_mut().unwrap().erasing_text = false;

        {
            let p = bus.presentation.as_ref().unwrap();
            let hi = p.offscreen.get(addr).expect("lane 0 cell preserved");
            assert_eq!(hi.value, 0x77);
            assert!(hi.ink.contains_key(&0), "sample 0 ink preserved");
            assert_eq!(hi.indices[1], 0x77, "uninked sample 1 erased");
            assert_eq!(hi.indices[2], 0x55, "inked full-alpha sample 2 preserved");
            assert_eq!(hi.indices[3], 0x77, "uninked sample 3 erased");

            let lo = p.offscreen.get(addr + 1).expect("lane 1 cell preserved");
            assert_eq!(lo.value, 0x88);
            assert!(lo.ink.contains_key(&0), "lane 1 sample 0 ink preserved");
            assert_eq!(lo.indices[1], 0x88, "lane 1 uninked sample 1 erased");
            assert_eq!(lo.indices[2], 0xAA, "lane 1 inked sample 2 preserved");
            assert_eq!(lo.indices[3], 0x88, "lane 1 uninked sample 3 erased");
        }
        bus.presentation.end_presentation_text_run();
        assert!(bus.presentation.as_ref().unwrap().offscreen_run_ink.is_empty());
    }

    #[test]
    fn short_plain_screen_writes_preserve_exact_tile_dirtying_and_guest_values() {
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        let mut bus = MacMemoryBus::new(1024 * 1024);
        let base = 0x1000u32;
        bus.enable_outline_presentation((base, 64, 64, 8, 8), palette, 2);

        // 1. Unchanged 4-byte write does not bump revision or screen_epoch.
        let (rev0, epoch0) = {
            let p = bus.presentation.as_ref().unwrap();
            (p.revision, p.screen_epoch)
        };
        bus.presentation.write_bytes(base + 4, &[0, 0, 0, 0]);
        {
            let p = bus.presentation.as_ref().unwrap();
            assert_eq!(p.revision, rev0);
            assert_eq!(p.screen_epoch, epoch0);
        }

        // 2. Changed 4-byte write within tile 0 updates guest_values and touches only tile 0.
        let mark1 = bus.presentation.as_ref().unwrap().screen_mark();
        bus.presentation.write_bytes(base + 4, &[1, 2, 3, 4]);
        {
            let p = bus.presentation.as_ref().unwrap();
            assert_eq!(&p.guest_values[4..8], &[1, 2, 3, 4]);
            assert!(!p.screen_rect_unchanged_since(mark1, (0, 0, 16, 1)));
            assert!(p.screen_rect_unchanged_since(mark1, (0, 16, 16, 1)));
        }

        // 3. Tile-straddling 4-byte write at x=14..18 where only x=14..15 change must not dirty tile 1.
        let mark2 = bus.presentation.as_ref().unwrap().screen_mark();
        bus.presentation.write_bytes(base + 14, &[9, 8, 0, 0]);
        {
            let p = bus.presentation.as_ref().unwrap();
            assert_eq!(&p.guest_values[14..18], &[9, 8, 0, 0]);
            assert!(!p.screen_rect_unchanged_since(mark2, (0, 0, 16, 1)));
            assert!(p.screen_rect_unchanged_since(mark2, (0, 16, 16, 1)));
        }

        // 4. Tile-straddling 4-byte write at x=14..18 where both sides change dirties tiles 0 and 1, not tile 2.
        let mark3 = bus.presentation.as_ref().unwrap().screen_mark();
        bus.presentation.write_bytes(base + 14, &[7, 8, 0, 5]);
        {
            let p = bus.presentation.as_ref().unwrap();
            assert_eq!(&p.guest_values[14..18], &[7, 8, 0, 5]);
            assert!(!p.screen_rect_unchanged_since(mark3, (0, 0, 16, 1)));
            assert!(!p.screen_rect_unchanged_since(mark3, (0, 16, 16, 1)));
            assert!(p.screen_rect_unchanged_since(mark3, (0, 32, 16, 1)));
        }
    }

    #[test]
    fn guest_address_space_scalar_writes_match_write_bytes_across_screen_tiles_text_and_offscreen() {
        use crate::memory::GuestAddressSpace;
        use ppc::PpcMemory;

        let palette = std::array::from_fn(|i| [i as u8; 3]);
        let mut bus = MacMemoryBus::new(1024 * 1024);
        let base = 0x1000u32;
        // row_bytes=72 > width=64 so row-padding fallback is also exercised.
        bus.enable_outline_presentation((base, 72, 64, 8, 8), palette, 2);

        let shared = bus.shared_ram_region(base, 0x4000).expect("shared screen");
        let mut mem = GuestAddressSpace::new();
        // SAFETY: serialized within this test.
        unsafe {
            mem.add_shared_region(base, shared);
        }
        mem.add_region(0x0010_0000, vec![0u8; 0x1000]);
        mem.shared_view().set_presentation(bus.presentation.clone());

        // 1. Unchanged u32 and u64 stores must not bump revision or screen_epoch.
        let (rev0, epoch0) = {
            let p = bus.presentation.as_ref().unwrap();
            (p.revision, p.screen_epoch)
        };
        assert!(mem.write_u32_be(base + 4, 0).is_some());
        assert!(mem.write_u64_be(base + 8, 0).is_some());
        {
            let p = bus.presentation.as_ref().unwrap();
            assert_eq!(p.revision, rev0);
            assert_eq!(p.screen_epoch, epoch0);
        }

        // 2. Same-tile u32 and u64 stores update guest_values and dirty only tile 0.
        let mark1 = bus.presentation.as_ref().unwrap().screen_mark();
        assert!(mem.write_u32_be(base + 4, 0x0102_0304).is_some());
        assert!(mem.write_u64_be(base + 8, 0x0506_0708_090A_0B0C).is_some());
        {
            let p = bus.presentation.as_ref().unwrap();
            assert_eq!(
                &p.guest_values[4..16],
                &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
            );
            assert!(!p.screen_rect_unchanged_since(mark1, (0, 0, 16, 1)));
            assert!(p.screen_rect_unchanged_since(mark1, (0, 16, 16, 1)));
        }

        // 3. Tile-straddling u32 store where only left bytes change must not dirty tile 1.
        let mark2 = bus.presentation.as_ref().unwrap().screen_mark();
        assert!(mem.write_u32_be(base + 14, 0x1112_0000).is_some());
        {
            let p = bus.presentation.as_ref().unwrap();
            assert_eq!(&p.guest_values[14..18], &[0x11, 0x12, 0, 0]);
            assert!(!p.screen_rect_unchanged_since(mark2, (0, 0, 16, 1)));
            assert!(p.screen_rect_unchanged_since(mark2, (0, 16, 16, 1)));
        }

        // 4. u32 store straddling visible width into row padding (x=62..66) falls back cleanly.
        assert!(mem.write_u32_be(base + 62, 0xAABB_CCDD).is_some());
        {
            let p = bus.presentation.as_ref().unwrap();
            assert_eq!(&p.guest_values[62..64], &[0xAA, 0xBB]);
            // Row 1 start (offset 72) must remain untouched.
            assert_eq!(&p.guest_values[64..68], &[0, 0, 0, 0]);
        }

        // 5. u32 store over a text cell on row 1 clears the text cell cleanly.
        paint_detail(&mut bus, base + 72 + 4);
        assert!(bus.presentation.as_ref().unwrap().text_cells[68]);
        assert_eq!(bus.presentation.as_ref().unwrap().text_row_counts[1], 1);
        assert!(mem.write_u32_be(base + 72 + 4, 0x2122_2324).is_some());
        {
            let p = bus.presentation.as_ref().unwrap();
            assert_eq!(&p.guest_values[68..72], &[0x21, 0x22, 0x23, 0x24]);
            assert!(!p.text_cells[68]);
            assert_eq!(p.text_row_counts[1], 0);
        }

        // 6. Offscreen u8/u16/u32/u64 stores into sparse RAM leave screen state untouched.
        let (rev_before, epoch_before) = {
            let p = bus.presentation.as_ref().unwrap();
            (p.revision, p.screen_epoch)
        };
        assert!(mem.write_u8(0x0010_0000, 0x55).is_some());
        assert!(mem.write_u16_be(0x0010_0002, 0x6677).is_some());
        assert!(mem.write_u32_be(0x0010_0004, 0x8899_AABB).is_some());
        assert!(mem.write_u64_be(0x0010_0008, 0x0102_0304_0506_0708).is_some());
        {
            let p = bus.presentation.as_ref().unwrap();
            assert_eq!(p.revision, rev_before);
            assert_eq!(p.screen_epoch, epoch_before);
        }

        // 7. Side-by-side parity between GuestAddressSpace scalar writes
        // (u8/u16/u32/u64, including an 8-byte write whose leading byte is
        // unchanged) and PresentationSlot::write_bytes on guest_values,
        // revision, and screen_epoch.
        let mut bus_fast = MacMemoryBus::new(1024 * 1024);
        let mut bus_ref = MacMemoryBus::new(1024 * 1024);
        bus_fast.enable_outline_presentation((base, 64, 64, 8, 8), palette, 2);
        bus_ref.enable_outline_presentation((base, 64, 64, 8, 8), palette, 2);
        let shared_fast = bus_fast.shared_ram_region(base, 0x1000).unwrap();
        let mut mem_fast = GuestAddressSpace::new();
        // SAFETY: serialized within this test.
        unsafe {
            mem_fast.add_shared_region(base, shared_fast);
        }
        mem_fast
            .shared_view()
            .set_presentation(bus_fast.presentation.clone());

        assert!(mem_fast.write_u8(base + 1, 0x33).is_some());
        bus_ref.presentation.write_bytes(base + 1, &[0x33]);
        assert!(mem_fast.write_u16_be(base + 2, 0x4455).is_some());
        bus_ref.presentation.write_bytes(base + 2, &[0x44, 0x55]);
        assert!(mem_fast.write_u32_be(base + 4, 0x6677_8899).is_some());
        bus_ref
            .presentation
            .write_bytes(base + 4, &[0x66, 0x77, 0x88, 0x99]);
        // 8-byte same-tile store with leading byte unchanged (0x00) and multiple trailing bytes changed.
        assert!(mem_fast.write_u64_be(base + 64 + 8, 0x0011_2233_4455_6677).is_some());
        bus_ref
            .presentation
            .write_bytes(base + 64 + 8, &[0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77]);

        let pf = bus_fast.presentation.as_ref().unwrap();
        let pr = bus_ref.presentation.as_ref().unwrap();
        assert_eq!(pf.guest_values, pr.guest_values);
        assert_eq!(pf.revision, pr.revision);
        assert_eq!(pf.screen_epoch, pr.screen_epoch);
    }

    #[test]
    fn glyph_row_samples_covered_pixel_range_matches_per_pixel() {
        for scale in 1..=4u32 {
            for (width, height, left, top) in [(9, 7, -3, 2), (13, 11, 1, -5), (4, 4, 0, 0), (1, 1, 5, 0)] {
                let glyph = OutlineGlyph {
                    pixels: vec![255u8; (width * height) as usize].into(),
                    width,
                    height,
                    left,
                    top,
                };
                for h in [-4i16, 0, 7] {
                    for y in -6..8i16 {
                        let rows = GlyphRowSamples::new((&glyph, h, -1), scale, y);
                        for x0 in [-10i16, -2, 0, 5, i16::MAX - 3] {
                            let count = 24usize;
                            let range = rows.covered_pixel_range(x0, count);
                            assert!(range.start <= range.end && range.end <= count);
                            for pixel in 0..count {
                                let x = x0.wrapping_add(pixel as i16);
                                if rows.cell(x).is_some() {
                                    assert!(
                                        range.contains(&pixel),
                                        "covered pixel {pixel} (x={x}) missed by range {range:?} at scale={scale}"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn write_offscreen_glyph_span_via_bus_write_bytes_matches_per_byte() {
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        let setup = || {
            let mut bus = MacMemoryBus::new(1024 * 1024);
            bus.enable_outline_presentation((0x1000, 64, 64, 8, 8), palette, 4);
            let addr = 0x2_0000u32;
            for i in 0..12u32 {
                bus.write_byte(addr + i, 0x10 + i as u8);
            }
            let glyph = OutlineGlyph {
                pixels: (0..16 * 4)
                    .map(|i| match i % 5 {
                        0 => 0,
                        1 => 255,
                        2 => 120,
                        3 => 255,
                        _ => 40,
                    })
                    .collect::<Vec<_>>()
                    .into(),
                width: 16,
                height: 4,
                left: 0,
                top: 0,
            };
            bus.presentation.begin_presentation_text_run(true);
            bus.presentation.as_mut().unwrap().glyph = Some((glyph, 0, 0));
            bus.outline_glyph_span(addr, (0, 0), 8, 1, 0xCC, &[255, 0, 255, 255, 0, 255, 255, 0]);
            (bus, addr)
        };

        let (mut fast, addr) = setup();
        let (mut slow, _) = setup();
        let payload = [0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6];
        fast.write_bytes(addr + 1, &payload);
        for (i, &b) in payload.iter().enumerate() {
            slow.write_byte(addr + 1 + i as u32, b);
        }
        assert_eq!(fast.read_bytes(addr, 12), slow.read_bytes(addr, 12));
        for i in 0..12u32 {
            assert_eq!(
                fast.presentation.as_ref().unwrap().offscreen.get(addr + i),
                slow.presentation.as_ref().unwrap().offscreen.get(addr + i),
                "offscreen cell mismatch at +{i}"
            );
        }
        assert_eq!(
            fast.presentation.as_ref().unwrap().revision,
            slow.presentation.as_ref().unwrap().revision
        );

        // Superseded write must force fallback and skip only the superseded byte.
        let (mut sup_fast, addr) = setup();
        let (mut sup_slow, _) = setup();
        sup_fast.set_idle_test_superseded_store(Some(addr + 2));
        sup_slow.set_idle_test_superseded_store(Some(addr + 2));
        sup_fast.write_bytes(addr + 1, &payload);
        for (i, &b) in payload.iter().enumerate() {
            sup_slow.write_byte(addr + 1 + i as u32, b);
        }
        for i in 0..12u32 {
            assert_eq!(
                sup_fast.presentation.as_ref().unwrap().offscreen.get(addr + i),
                sup_slow.presentation.as_ref().unwrap().offscreen.get(addr + i),
                "superseded offscreen cell mismatch at +{i}"
            );
        }
    }

    #[test]
    fn fused_offscreen_glyph_span_matches_separate_span_and_writes() {
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        let make_glyph = |pattern: &[u8]| OutlineGlyph {
            pixels: pattern.to_vec().into(),
            width: 16,
            height: 4,
            left: 0,
            top: 0,
        };
        // Mix of fully opaque 4x4 cell, partial antialiased cell, empty cell, and mixed cell.
        let mut g1_px = vec![0u8; 64];
        let mut g2_px = vec![0u8; 64];
        for r in 0..4 {
            for c in 0..4 {
                g1_px[r * 16 + c] = 255; // pixel 0: full=0xFFFF
                g1_px[r * 16 + 4 + c] = if c < 2 { 100 } else { 0 }; // pixel 1: partial
                g1_px[r * 16 + 8 + c] = 0; // pixel 2: uncovered
                g1_px[r * 16 + 12 + c] = if r == 0 { 255 } else { 64 }; // pixel 3: full + partial
                // Second overlapping glyph: pixel 1 becomes full=0xFFFF (must clear prior ink!),
                // pixel 3 gets overlapping partial ink.
                g2_px[r * 16 + 4 + c] = 255;
                g2_px[r * 16 + 12 + c] = if c == 3 { 180 } else { 0 };
            }
        }
        let g1 = make_glyph(&g1_px);
        let g2 = make_glyph(&g2_px);
        let stored = [255u8, 60, 255, 255, 0, 255];

        for &(constant_write, invert_write) in &[(Some(0xCC), false), (None, true), (None, false)] {
            let mut fast = MacMemoryBus::new(1024 * 1024);
            let mut slow = MacMemoryBus::new(1024 * 1024);
            fast.enable_outline_presentation((0x1000, 64, 64, 8, 8), palette, 4);
            slow.enable_outline_presentation((0x1000, 64, 64, 8, 8), palette, 4);
            let addr = 0x2_0000u32;
            for i in 0..8u32 {
                fast.write_byte(addr + i, 0x20 + i as u8);
                slow.write_byte(addr + i, 0x20 + i as u8);
            }
            fast.presentation.begin_presentation_text_run(true);
            slow.presentation.begin_presentation_text_run(true);

            for (glyph, fg) in [(&g1, 0xAAu8), (&g2, 0xBBu8)] {
                fast.presentation.as_mut().unwrap().glyph = Some((glyph.clone(), 0, 0));
                slow.presentation.as_mut().unwrap().glyph = Some((glyph.clone(), 0, 0));

                assert!(fast.try_outline_glyph_span_and_write_8bpp(
                    addr,
                    (0, 0),
                    fg,
                    &stored,
                    128,
                    constant_write,
                    invert_write,
                ));

                slow.outline_glyph_span(addr, (0, 0), stored.len(), 1, u32::from(fg), &stored);
                for (i, &s) in stored.iter().enumerate() {
                    if s >= 128 {
                        let old = slow.read_byte(addr + i as u32);
                        let next = if let Some(px) = constant_write {
                            px
                        } else if invert_write {
                            !old
                        } else {
                            old
                        };
                        slow.write_byte(addr + i as u32, next);
                    }
                }
            }

            fast.presentation.as_mut().unwrap().glyph = None;
            slow.presentation.as_mut().unwrap().glyph = None;
            fast.presentation.end_presentation_text_run();
            slow.presentation.end_presentation_text_run();

            assert_eq!(fast.read_bytes(addr, 8), slow.read_bytes(addr, 8));
            for i in 0..8u32 {
                assert_eq!(
                    fast.presentation.as_ref().unwrap().offscreen.get(addr + i),
                    slow.presentation.as_ref().unwrap().offscreen.get(addr + i),
                    "fused vs separate mismatch at +{i} (const={constant_write:?}, inv={invert_write})"
                );
            }
            assert_eq!(
                fast.presentation.as_ref().unwrap().revision,
                slow.presentation.as_ref().unwrap().revision
            );
        }

        // Write probe or access watch must decline the fused path without mutating RAM.
        let mut bus = MacMemoryBus::new(1024 * 1024);
        bus.enable_outline_presentation((0x1000, 64, 64, 8, 8), palette, 4);
        let addr = 0x2_0000u32;
        bus.write_byte(addr, 0x42);
        bus.presentation.as_mut().unwrap().glyph = Some((g1, 0, 0));
        bus.arm_access_watch(addr, addr + 8);
        assert!(!bus.try_outline_glyph_span_and_write_8bpp(
            addr,
            (0, 0),
            0xAA,
            &stored,
            128,
            Some(0xCC),
            false,
        ));
        assert_eq!(bus.read_byte(addr), 0x42);
        let _ = bus.take_access_watch();
    }
}
