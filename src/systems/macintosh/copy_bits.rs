//! Shared byte-aligned and packed srcCopy transfers.
//! Imaging With QuickDraw (1994), pp. 3-112–3-117 and 4-27–4-28.
//! ABI decoding, port/mask resolution and picture recording stay at the callers
//! until their corresponding operation families migrate.

use std::ops::Range;

use crate::memory::{GuestAddressSpace, MacMemoryBus, MemoryBus, SavedPixels};

#[cfg(all(test, not(target_arch = "wasm32")))]
mod benchmarks;

#[cfg(not(target_arch = "wasm32"))]
mod parallel;

const INDEXED_8_GUARD_BYTES: usize = 4;
const INDEXED_8_MAP_ENTRIES: usize = 256;
const ROW_COPY_SCRATCH_MAX_RETAINED: usize = 4 * 1024 * 1024;

thread_local! {
    static ROW_COPY_PIXELS: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

struct RowCopyScratch {
    buf: Vec<u8>,
    len: usize,
}

impl RowCopyScratch {
    fn take(len: usize) -> Self {
        let mut buf = ROW_COPY_PIXELS.with(|cell| cell.take());
        if buf.len() < len {
            buf.resize(len, 0);
        }
        Self { buf, len }
    }

    fn as_slice(&self) -> &[u8] {
        &self.buf[..self.len]
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        &mut self.buf[..self.len]
    }

    fn into_vec(mut self) -> Vec<u8> {
        let mut buf = std::mem::take(&mut self.buf);
        buf.truncate(self.len);
        buf
    }
}

impl Drop for RowCopyScratch {
    fn drop(&mut self) {
        if self.buf.capacity() <= ROW_COPY_SCRATCH_MAX_RETAINED && !self.buf.is_empty() {
            let buf = std::mem::take(&mut self.buf);
            ROW_COPY_PIXELS.with(|cell| {
                let mut slot = cell.borrow_mut();
                if buf.capacity() > slot.capacity() {
                    *slot = buf;
                }
            });
        }
    }
}

/// Pure horizontal plan for the indexed 8-bit identity-palette shrink path.
/// Destination indices are relative to the complete, unclipped destination
/// rectangle. `source_range` is relative to the submitted source pixel.
///
/// Imaging With QuickDraw defines rectangle scaling, but not the indexed
/// reducer. The truncated fixed-point carry and rounded source/guard/map
/// prefix are measured compatibility behavior; the finite-prefix saturation
/// follows from unsigned-byte maximum and the complete identity map.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Indexed8HorizontalShrink {
    groups: Vec<Range<usize>>,
    source_range: Range<usize>,
    staged_len: usize,
}

impl Indexed8HorizontalShrink {
    pub(crate) fn new(
        source_width: usize,
        destination_width: usize,
        visible: Range<usize>,
    ) -> Option<Self> {
        if !(1..=i16::MAX as usize).contains(&source_width)
            || destination_width == 0
            || destination_width >= source_width
            || visible.start > visible.end
            || visible.end > destination_width
        {
            return None;
        }

        let source = i64::try_from(source_width).ok()?;
        let destination = i64::try_from(destination_width).ok()?;
        let step = destination.checked_mul(1 << 16)?.checked_div(source)?;
        if step <= 0 {
            return None;
        }
        let phase = step / 2;
        let boundary = |index: usize| {
            let numerator = i64::try_from(index)
                .ok()?
                .checked_mul(1 << 16)?
                .checked_sub(phase)?;
            let quotient = numerator.div_euclid(step);
            let rounded = quotient.checked_add(i64::from(numerator.rem_euclid(step) != 0))?;
            usize::try_from(rounded).ok()
        };

        let endpoint_count = visible.end.checked_sub(visible.start)?.checked_add(1)?;
        let mut endpoints = Vec::new();
        endpoints.try_reserve_exact(endpoint_count).ok()?;
        for index in visible.start..=visible.end {
            endpoints.push(boundary(index)?);
        }
        let mut groups = Vec::new();
        groups
            .try_reserve_exact(endpoint_count.saturating_sub(1))
            .ok()?;
        groups.extend(endpoints.windows(2).map(|pair| pair[0]..pair[1]));
        if groups.iter().any(|group| group.is_empty()) {
            return None;
        }

        let staged_len = source_width.checked_add(3)? & !3;
        let source_range = match (groups.first(), groups.last()) {
            (Some(first), Some(last)) => first.start.min(staged_len)..last.end.min(staged_len),
            (None, None) => 0..0,
            _ => return None,
        };
        Some(Self {
            groups,
            source_range,
            staged_len,
        })
    }

    #[cfg(test)]
    pub(crate) fn groups(&self) -> &[Range<usize>] {
        &self.groups
    }

    pub(crate) fn source_range(&self) -> Range<usize> {
        self.source_range.clone()
    }

    /// Reduces an exact snapshot of `source_range`. The remaining arena is the
    /// operation-owned zero guard followed by big-endian identity-map entries.
    pub(crate) fn reduce(&self, staged_source: &[u8]) -> Option<Vec<u8>> {
        if staged_source.len() != self.source_range.len() {
            return None;
        }
        let map_start = self.staged_len.checked_add(INDEXED_8_GUARD_BYTES)?;
        let prefix_end = map_start.checked_add(INDEXED_8_MAP_ENTRIES.checked_mul(4)?)?;
        let mut output = Vec::new();
        output.try_reserve_exact(self.groups.len()).ok()?;

        for group in &self.groups {
            let mut maximum = None;
            for index in group.start..group.end.min(prefix_end) {
                let value = if index < self.staged_len {
                    let source_index = index.checked_sub(self.source_range.start)?;
                    *staged_source.get(source_index)?
                } else if index < map_start {
                    0
                } else {
                    let map_offset = index - map_start;
                    let entry = u32::try_from(map_offset / 4).ok()?;
                    entry.to_be_bytes()[map_offset % 4]
                };
                maximum = Some(maximum.map_or(value, |current: u8| current.max(value)));
            }
            let maximum = maximum?;
            if group.end > prefix_end && maximum != u8::MAX {
                return None;
            }
            output.push(maximum);
        }
        Some(output)
    }

    fn reduce_rows(&self, snapshots: &[u8], row_count: usize) -> Option<Vec<u8>> {
        let row_len = self.source_range.len();
        if snapshots.len() != row_count.checked_mul(row_len)? {
            return None;
        }
        let output_len = row_count.checked_mul(self.groups.len())?;
        let mut output = Vec::new();
        output.try_reserve_exact(output_len).ok()?;
        for row_index in 0..row_count {
            let start = row_index.checked_mul(row_len)?;
            let end = start.checked_add(row_len)?;
            output.extend_from_slice(&self.reduce(snapshots.get(start..end)?)?);
        }
        Some(output)
    }
}

/// Pure vertical plan for indexed 8-bit identity-palette scaling. Destination
/// indices are relative to the complete, unclipped destination rectangle, so
/// slicing `visible` preserves the original vertical phase.
///
/// Imaging With QuickDraw defines rectangle scaling. The source-row carry,
/// exact-integral reduction branch, and maximum-index reduction are measured
/// Mac OS 8.1 compatibility behavior.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Indexed8VerticalScale {
    groups: Vec<Range<usize>>,
    source_range: Range<usize>,
}

impl Indexed8VerticalScale {
    pub(crate) fn new(
        source_height: usize,
        destination_height: usize,
        visible: Range<usize>,
    ) -> Option<Self> {
        if !(1..=i16::MAX as usize).contains(&source_height)
            || !(1..=i16::MAX as usize).contains(&destination_height)
            || visible.start > visible.end
            || visible.end > destination_height
        {
            return None;
        }

        let mut all_groups = Vec::new();
        all_groups.try_reserve_exact(destination_height).ok()?;
        if source_height == destination_height {
            for index in 0..destination_height {
                all_groups.push(index..index.checked_add(1)?);
            }
        } else if source_height > destination_height && source_height % destination_height == 0 {
            let group_height = source_height / destination_height;
            for destination in 0..destination_height {
                let start = destination.checked_mul(group_height)?;
                all_groups.push(start..start.checked_add(group_height)?);
            }
        } else {
            let source_height = i64::try_from(source_height).ok()?;
            let destination_height = i64::try_from(destination_height).ok()?;
            let mut error = -(source_height / 2);
            let mut source = -1i64;
            let mut endpoints = Vec::new();
            endpoints
                .try_reserve_exact(usize::try_from(destination_height).ok()?)
                .ok()?;
            while endpoints.len() < usize::try_from(destination_height).ok()? {
                source = source.checked_add(1)?;
                error = error.checked_add(destination_height)?;
                while error <= 0 && source.checked_add(1)? < source_height {
                    source = source.checked_add(1)?;
                    error = error.checked_add(destination_height)?;
                }
                loop {
                    endpoints.push(usize::try_from(source).ok()?);
                    error = error.checked_sub(source_height)?;
                    if error < 0 || endpoints.len() == usize::try_from(destination_height).ok()? {
                        break;
                    }
                }
            }

            if source_height > destination_height {
                let mut start = 0usize;
                for endpoint in endpoints {
                    let end = endpoint.checked_add(1)?;
                    all_groups.push(start..end);
                    start = end;
                }
            } else {
                for source in endpoints {
                    all_groups.push(source..source.checked_add(1)?);
                }
            }
        }
        if all_groups
            .iter()
            .any(|group| group.is_empty() || group.end > source_height)
        {
            return None;
        }

        let visible_groups = all_groups.get(visible.clone())?;
        let mut groups = Vec::new();
        groups.try_reserve_exact(visible_groups.len()).ok()?;
        groups.extend(visible_groups.iter().cloned());
        let source_range = match (groups.first(), groups.last()) {
            (Some(first), Some(last)) => first.start..last.end,
            (None, None) => 0..0,
            _ => return None,
        };
        Some(Self {
            groups,
            source_range,
        })
    }

    pub(crate) fn groups(&self) -> &[Range<usize>] {
        &self.groups
    }

    pub(crate) fn source_range(&self) -> Range<usize> {
        self.source_range.clone()
    }
}

pub(crate) trait CopyBitsMemory {
    fn render_gpu_packed_blit(
        &mut self,
        _command: &crate::quickdraw::gpu::QuickDrawGpuPackedCopy,
    ) -> Option<Vec<u8>> {
        None
    }

    fn gpu_blits_enabled(&self) -> bool {
        false
    }
    fn prefers_gpu_blit(&self, _destination_pixels: usize, _expensive: bool) -> bool {
        self.gpu_blits_enabled()
    }
    fn render_gpu_blit(
        &mut self,
        _command: &crate::quickdraw::gpu::QuickDrawGpuBlit,
    ) -> Option<Vec<u32>> {
        None
    }
    fn write_gpu_copy_pixels(
        &mut self,
        address: u32,
        row: &[u8],
        _source: &SavedPixels,
        _offset: usize,
        _palette: Option<&[u8; 256]>,
    ) -> Option<()> {
        self.write_copy_row(address, row)
    }

    fn read_copy_row(&mut self, address: u32, bytes: &mut [u8]) -> Option<()>;
    fn write_copy_row(&mut self, address: u32, bytes: &[u8]) -> Option<()>;

    /// Store one opaque CopyMask run using the adapter's write semantics.
    fn write_masked_run(&mut self, address: u32, bytes: &[u8]) -> Option<()> {
        self.write_copy_row(address, bytes)
    }

    fn capture_copy_detail(
        &self,
        _address: u32,
        _pixels: &mut SavedPixels,
        _offset: usize,
        _len: usize,
    ) {
    }
    fn write_copy_pixels(
        &mut self,
        address: u32,
        pixels: &SavedPixels,
        offset: usize,
        len: usize,
        palette: Option<&[u8; 256]>,
    ) -> Option<()> {
        let mut row = pixels[offset..offset + len].to_vec();
        if let Some(palette) = palette {
            for pixel in &mut row {
                *pixel = palette[*pixel as usize];
            }
        }
        self.write_copy_row(address, &row)
    }
    /// Copy whole rows `(source, destination)` of `row_len` bytes, whose
    /// source pixels were read into `pixels`, carrying retained text straight
    /// from the source, when the memory can do so without the per-pixel
    /// detail snapshot. Returns false, having written nothing, otherwise.
    fn copy_rows_with_detail(
        &mut self,
        _rows: &[(u32, u32)],
        _pixels: &[u8],
        _row_len: usize,
        _palette: Option<&[u8; 256]>,
    ) -> bool {
        false
    }
    fn copy_spans_with_detail(
        &mut self,
        _spans: &[(u32, u32, usize)],
        _pixels: &[u8],
        _palette: Option<&[u8; 256]>,
    ) -> bool {
        false
    }
}

impl CopyBitsMemory for GuestAddressSpace {
    fn prefers_gpu_blit(&self, destination_pixels: usize, expensive: bool) -> bool {
        self.quickdraw_gpu_renderer().prefers_blit(destination_pixels, expensive)
    }
    fn render_gpu_packed_blit(
        &mut self,
        command: &crate::quickdraw::gpu::QuickDrawGpuPackedCopy,
    ) -> Option<Vec<u8>> {
        if !self.prefers_gpu_blit(command.width as usize * command.height as usize, false) {
            return None;
        }
        self.quickdraw_gpu_renderer()
            .render_packed_blit(command)
            .ok()
    }

    fn gpu_blits_enabled(&self) -> bool {
        self.quickdraw_gpu_renderer().is_some()
    }
    fn render_gpu_blit(
        &mut self,
        command: &crate::quickdraw::gpu::QuickDrawGpuBlit,
    ) -> Option<Vec<u32>> {
        self.quickdraw_gpu_renderer().render_blit(command).ok()
    }
    fn write_gpu_copy_pixels(
        &mut self,
        address: u32,
        row: &[u8],
        source: &SavedPixels,
        offset: usize,
        palette: Option<&[u8; 256]>,
    ) -> Option<()> {
        self.write_copy_row(address, row)?;
        self.presentation()
            .restore_copy_detail(source, offset, address, row.len(), palette);
        Some(())
    }

    fn copy_rows_with_detail(
        &mut self,
        rows: &[(u32, u32)],
        pixels: &[u8],
        row_len: usize,
        palette: Option<&[u8; 256]>,
    ) -> bool {
        self.copy_detail_rows(rows, pixels, row_len, palette)
    }
    fn copy_spans_with_detail(
        &mut self,
        spans: &[(u32, u32, usize)],
        pixels: &[u8],
        palette: Option<&[u8; 256]>,
    ) -> bool {
        self.copy_detail_spans(spans, pixels, palette)
    }
    fn capture_copy_detail(
        &self,
        address: u32,
        pixels: &mut SavedPixels,
        offset: usize,
        len: usize,
    ) {
        self.presentation()
            .capture_detail(pixels, offset, address, len);
    }
    fn write_copy_pixels(
        &mut self,
        address: u32,
        pixels: &SavedPixels,
        offset: usize,
        len: usize,
        palette: Option<&[u8; 256]>,
    ) -> Option<()> {
        let mut row = pixels[offset..offset + len].to_vec();
        if let Some(palette) = palette {
            for pixel in &mut row {
                *pixel = palette[*pixel as usize];
            }
        }
        self.write_bytes(address, &row)?;
        self.presentation()
            .restore_copy_detail(pixels, offset, address, len, palette);
        Some(())
    }

    fn read_copy_row(&mut self, address: u32, bytes: &mut [u8]) -> Option<()> {
        self.read_bytes_into(address, bytes)
    }

    fn write_copy_row(&mut self, address: u32, bytes: &[u8]) -> Option<()> {
        self.write_bytes(address, bytes)
    }
}

impl CopyBitsMemory for MacMemoryBus {
    fn prefers_gpu_blit(&self, destination_pixels: usize, expensive: bool) -> bool {
        self.quickdraw_gpu_renderer.prefers_blit(destination_pixels, expensive)
    }
    fn render_gpu_packed_blit(
        &mut self,
        command: &crate::quickdraw::gpu::QuickDrawGpuPackedCopy,
    ) -> Option<Vec<u8>> {
        if !self.prefers_gpu_blit(command.width as usize * command.height as usize, false) {
            return None;
        }
        self.quickdraw_gpu_renderer.render_packed_blit(command).ok()
    }

    fn gpu_blits_enabled(&self) -> bool {
        self.quickdraw_gpu_renderer.is_some()
    }
    fn render_gpu_blit(
        &mut self,
        command: &crate::quickdraw::gpu::QuickDrawGpuBlit,
    ) -> Option<Vec<u32>> {
        self.quickdraw_gpu_renderer.render_blit(command).ok()
    }
    fn write_gpu_copy_pixels(
        &mut self,
        address: u32,
        row: &[u8],
        source: &SavedPixels,
        offset: usize,
        palette: Option<&[u8; 256]>,
    ) -> Option<()> {
        self.write_copy_row(address, row)?;
        if source.has_detail_in(offset..offset + row.len()) {
            if let Some(translated) = self.range_translates_contiguously(address, row.len()) {
                self.presentation.restore_copy_detail(
                    source,
                    offset,
                    translated,
                    row.len(),
                    palette,
                );
            } else {
                for i in 0..row.len() {
                    if source.has_detail_at(offset + i) {
                        self.presentation.restore_copy_detail(
                            source,
                            offset + i,
                            self.translate_guest_address(address + i as u32),
                            1,
                            palette,
                        );
                    }
                }
            }
        }
        Some(())
    }

    fn copy_rows_with_detail(
        &mut self,
        rows: &[(u32, u32)],
        pixels: &[u8],
        row_len: usize,
        palette: Option<&[u8; 256]>,
    ) -> bool {
        self.copy_detail_rows(rows, pixels, row_len, palette)
    }
    fn copy_spans_with_detail(
        &mut self,
        spans: &[(u32, u32, usize)],
        pixels: &[u8],
        palette: Option<&[u8; 256]>,
    ) -> bool {
        self.copy_detail_spans(spans, pixels, palette)
    }
    fn capture_copy_detail(
        &self,
        address: u32,
        pixels: &mut SavedPixels,
        offset: usize,
        len: usize,
    ) {
        self.capture_pixel_detail(pixels, offset, address, len);
    }
    fn write_copy_pixels(
        &mut self,
        address: u32,
        pixels: &SavedPixels,
        offset: usize,
        len: usize,
        palette: Option<&[u8; 256]>,
    ) -> Option<()> {
        if !self.is_guest_address_writable(address, len) {
            return None;
        }
        if !self.has_outline_presentation() {
            let mut row = pixels[offset..offset + len].to_vec();
            if let Some(palette) = palette {
                for pixel in &mut row {
                    *pixel = palette[*pixel as usize];
                }
            }
            return self.write_copy_row(address, &row);
        }
        let map = |index: u8| palette.map_or(index, |table| table[index as usize]);
        if !pixels.has_detail_in(offset..offset + len) {
            if !self.write_plain_copy_span(address, pixels, offset, len, palette) {
                for i in 0..len {
                    self.copy_saved_pixel(address + i as u32, pixels, offset + i, map);
                }
            }
            return Some(());
        }
        // A row with some retained text: bulk-copy each run of bytes without
        // source detail, and copy only the rest a pixel at a time.
        let mut i = 0;
        while i < len {
            if pixels.has_detail_at(offset + i) {
                self.copy_saved_pixel_through(address + i as u32, pixels, offset + i, palette);
                i += 1;
                continue;
            }
            let start = i;
            while i < len && !pixels.has_detail_at(offset + i) {
                i += 1;
            }
            if !self.write_plain_copy_span(
                address + start as u32,
                pixels,
                offset + start,
                i - start,
                palette,
            ) {
                for j in start..i {
                    self.copy_saved_pixel(address + j as u32, pixels, offset + j, map);
                }
            }
        }
        Some(())
    }

    fn read_copy_row(&mut self, address: u32, bytes: &mut [u8]) -> Option<()> {
        if !self.is_guest_address_mapped(address, bytes.len()) {
            return None;
        }
        self.read_bytes_into(address, bytes);
        Some(())
    }

    fn write_masked_run(&mut self, address: u32, bytes: &[u8]) -> Option<()> {
        // The classic 8-bit trap delegates the whole run to the bus, which
        // can ignore a read-only overlay and continue into writable memory.
        self.write_bytes(address, bytes);
        Some(())
    }

    fn write_copy_row(&mut self, address: u32, bytes: &[u8]) -> Option<()> {
        if !self.is_guest_address_writable(address, bytes.len()) {
            return None;
        }
        // The exclusive view remains held; no guest execution or mapping
        // mutation intervenes between the range check and the bulk write.
        self.write_bytes(address, bytes);
        Some(())
    }
}

/// Bounds and rectangles are [top, left, bottom, right] in guest coordinates.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BytePixmap {
    pub(crate) base: u32,
    pub(crate) row_bytes: u32,
    pub(crate) depth: u32,
    pub(crate) bounds: [i32; 4],
}

impl BytePixmap {
    fn row_address(self, x: i32, y: i32, len: usize) -> Option<u32> {
        let [top, left, bottom, right] = self.bounds;
        if x < left || x >= right || y < top || y >= bottom {
            return None;
        }
        let x_bytes = u32::try_from(x.checked_sub(left)?)
            .ok()?
            .checked_mul(self.depth / 8)?;
        let len = u32::try_from(len).ok()?;
        if x_bytes.checked_add(len)? > self.row_bytes {
            return None;
        }
        let y_bytes = u32::try_from(y.checked_sub(top)?)
            .ok()?
            .checked_mul(self.row_bytes)?;
        let address = self.base.checked_add(y_bytes)?.checked_add(x_bytes)?;
        if u64::from(address) + u64::from(len) > 1u64 << 32 {
            return None;
        }
        Some(address)
    }

    fn packed_row_span(self, x: i32, y: i32, width: i32) -> Option<(u32, usize, u32)> {
        let [top, left, bottom, right] = self.bounds;
        let end = x.checked_add(width)?;
        if x < left || end > right || width <= 0 || y < top || y >= bottom {
            return None;
        }
        let first_pixel = u32::try_from(x.checked_sub(left)?).ok()?;
        let end_pixel = u32::try_from(end.checked_sub(left)?).ok()?;
        let first_bit = first_pixel.checked_mul(self.depth)?;
        let end_bit = end_pixel.checked_mul(self.depth)?;
        let first_byte = first_bit / 8;
        let end_byte = end_bit.checked_add(7)? / 8;
        if end_byte > self.row_bytes {
            return None;
        }
        let len = usize::try_from(end_byte.checked_sub(first_byte)?).ok()?;
        let y_bytes = u32::try_from(y.checked_sub(top)?)
            .ok()?
            .checked_mul(self.row_bytes)?;
        let address = self.base.checked_add(y_bytes)?.checked_add(first_byte)?;
        if u64::from(address) + len as u64 > 1u64 << 32 {
            return None;
        }
        Some((address, len, first_bit % 8))
    }
}

/// Decode storage words without color conversion; the GPU owns sampling,
/// reductions and palette lookup. Reject malformed host results before stores.
fn gpu_blit_bytes(
    memory: &mut impl CopyBitsMemory,
    source: &[u8],
    depth: u32,
    width: u32,
    columns: Vec<[u32; 2]>,
    rows: Vec<[u32; 2]>,
    palette: Option<&[u8; 256]>,
) -> Option<Vec<u8>> {
    if !memory.gpu_blits_enabled() || !matches!(depth, 8 | 16 | 24 | 32) || width == 0 {
        return None;
    }
    let lanes = (depth / 8) as usize;
    let row_len = (width as usize).checked_mul(lanes)?;
    if source.len() % row_len != 0 || source.len() / lanes > 4_194_304 {
        return None;
    }
    let output_len = columns.len().checked_mul(rows.len())?;
    if !memory.prefers_gpu_blit(output_len, source.len() / lanes > output_len.saturating_mul(4)) {
        return None;
    }
    let command = crate::quickdraw::gpu::QuickDrawGpuBlit {
        width,
        height: u32::try_from(source.len() / row_len).ok()?,
        pixels: source
            .chunks_exact(lanes)
            .map(|p| p.iter().fold(0u32, |v, b| (v << 8) | u32::from(*b)))
            .collect(),
        columns,
        rows,
        palette: palette.map(|p| p.map(u32::from)),
        direct: None,
        clip: None,
        arithmetic: None,
        deep_mask: None,
    };
    if !command.valid() {
        return None;
    }
    let output = memory.render_gpu_blit(&command)?;
    let limit = if depth == 32 {
        u32::MAX
    } else {
        (1u32 << depth) - 1
    };
    if output.len() != output_len || output.iter().any(|p| *p > limit) {
        return None;
    }
    Some(
        output
            .iter()
            .flat_map(|p| p.to_be_bytes()[4 - lanes..].to_vec())
            .collect(),
    )
}

/// One synchronous transfer, consumed before any guest callback can run.
pub(crate) struct RowCopy<'a> {
    pub(crate) mode: u16,
    pub(crate) source: BytePixmap,
    pub(crate) destination: BytePixmap,
    pub(crate) source_rect: [i32; 4],
    pub(crate) destination_rect: [i32; 4],
    pub(crate) clip: [i32; 4],
    pub(crate) palette: Option<&'a [u8; 256]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use = "only Declined permits a caller to try another raster path"]
pub(crate) enum RowCopyOutcome {
    Completed,
    NoOp,
    Declined,
    ReadOrGeometryFailure,
    WriteFailure { rows_written: usize },
}

/// Adapter facts which are not retained in [`RowCopy`]. Callers must keep
/// using their existing path unless the request had no mask, its source bounds
/// are original guest bounds rather than sanitized substitutes, its destination
/// bounds are authoritative, its missing palette map means known index identity,
/// and its raw mode is exactly `srcCopy` without the separately defined dither
/// flag.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Indexed8ScalingSelection(());

impl Indexed8ScalingSelection {
    pub(crate) fn from_adapter_facts(
        mask_free: bool,
        source_bounds_are_original: bool,
        destination_bounds_are_authoritative: bool,
        indexed_palette_identity_known: bool,
        raw_mode: u16,
    ) -> Option<Self> {
        (mask_free
            && source_bounds_are_original
            && destination_bounds_are_authoritative
            && indexed_palette_identity_known
            && raw_mode == 0)
            .then_some(Self(()))
    }
}

impl RowCopy<'_> {
    /// Adds the shared indexed scaling families ahead of the existing paths.
    /// Adapters receive one final outcome, so only a decline before memory is
    /// touched reaches the legacy implementation.
    pub(crate) fn execute_with_indexed8_scaling(
        self,
        memory: &mut impl CopyBitsMemory,
        selection: Option<Indexed8ScalingSelection>,
    ) -> RowCopyOutcome {
        if let Some(selection) = selection {
            let horizontal = self.execute_indexed8_horizontal(memory, selection);
            if horizontal != RowCopyOutcome::Declined {
                return horizontal;
            }
            let vertical = self.execute_indexed8_vertical(memory, selection);
            if vertical != RowCopyOutcome::Declined {
                return vertical;
            }
        }
        self.execute(memory)
    }

    /// Executes the measured indexed 8-bit horizontal shrink family.
    ///
    /// Only [`RowCopyOutcome::Declined`] permits the adapter to try its old
    /// path. Once this method selects the family, address/read failures and
    /// partial writes remain terminal. Source spans for every visible row are
    /// snapshotted before the first destination write, including physical
    /// bytes beyond the declared source bounds and row stride.
    fn execute_indexed8_horizontal(
        &self,
        memory: &mut impl CopyBitsMemory,
        _selection: Indexed8ScalingSelection,
    ) -> RowCopyOutcome {
        if self.mode != 0
            || self.source.depth != 8
            || self.destination.depth != 8
            || self.palette.is_some()
        {
            return RowCopyOutcome::Declined;
        }

        if self
            .source_rect
            .iter()
            .chain(self.destination_rect.iter())
            .chain(self.source.bounds.iter())
            .chain(self.destination.bounds.iter())
            .chain(self.clip.iter())
            .any(|&coordinate| i16::try_from(coordinate).is_err())
        {
            return RowCopyOutcome::Declined;
        }

        let [st, sl, sb, sr] = self.source_rect;
        let [dt, dl, db, dr] = self.destination_rect;
        let Some(source_width) = sr.checked_sub(sl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(source_height) = sb.checked_sub(st) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(destination_width) = dr.checked_sub(dl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(destination_height) = db.checked_sub(dt) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        if source_width <= 0
            || source_height <= 0
            || destination_width <= 0
            || destination_height <= 0
        {
            return RowCopyOutcome::NoOp;
        }
        if destination_width >= source_width || destination_height != source_height {
            return RowCopyOutcome::Declined;
        }
        if source_width > i32::from(i16::MAX) || source_height > i32::from(i16::MAX) {
            return RowCopyOutcome::Declined;
        }

        let [sbt, sbl, sbb, _] = self.source.bounds;
        let Some(source_bounds_height) = sbb.checked_sub(sbt) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        if source_bounds_height <= 0 {
            return RowCopyOutcome::ReadOrGeometryFailure;
        }
        if st < sbt || sb > sbb {
            return RowCopyOutcome::Declined;
        }
        let Some(source_x_delta) = sl.checked_sub(sbl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        if i16::try_from(source_x_delta).is_err() {
            return RowCopyOutcome::Declined;
        }
        // Classic QuickDraw's signed source-bounds-height gate is observed at
        // 32767/32768 for this otherwise-selected family.
        if source_bounds_height > i32::from(i16::MAX) {
            return RowCopyOutcome::NoOp;
        }

        let [dbt, dbl, dbb, dbr] = self.destination.bounds;
        let [ct, cl, cb, cr] = self.clip;
        let top = dt.max(dbt).max(ct);
        let left = dl.max(dbl).max(cl);
        let bottom = db.min(dbb).min(cb);
        let right = dr.min(dbr).min(cr);
        if top >= bottom || left >= right {
            return RowCopyOutcome::NoOp;
        }

        let Some(visible_start) = left
            .checked_sub(dl)
            .and_then(|value| usize::try_from(value).ok())
        else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(visible_end) = right
            .checked_sub(dl)
            .and_then(|value| usize::try_from(value).ok())
        else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(plan) = Indexed8HorizontalShrink::new(
            source_width as usize,
            destination_width as usize,
            visible_start..visible_end,
        ) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let source_range = plan.source_range();
        let Some(row_count) = bottom
            .checked_sub(top)
            .and_then(|value| usize::try_from(value).ok())
        else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(output_len) = right
            .checked_sub(left)
            .and_then(|value| usize::try_from(value).ok())
        else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };

        let mut addresses = Vec::new();
        if addresses.try_reserve_exact(row_count).is_err() {
            return RowCopyOutcome::ReadOrGeometryFailure;
        }
        for destination_y in top..bottom {
            let Some(source_y) = destination_y
                .checked_sub(dt)
                .and_then(|offset| st.checked_add(offset))
            else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            let source_address = if source_range.is_empty() {
                None
            } else {
                let Some(row_delta) = source_y.checked_sub(sbt).map(i64::from) else {
                    return RowCopyOutcome::ReadOrGeometryFailure;
                };
                let Some(submitted_origin) = row_delta
                    .checked_mul(i64::from(self.source.row_bytes))
                    .and_then(|offset| i64::from(self.source.base).checked_add(offset))
                    .and_then(|address| address.checked_add(i64::from(source_x_delta)))
                else {
                    return RowCopyOutcome::ReadOrGeometryFailure;
                };
                let Some(source_start) = i64::try_from(source_range.start)
                    .ok()
                    .and_then(|offset| submitted_origin.checked_add(offset))
                else {
                    return RowCopyOutcome::ReadOrGeometryFailure;
                };
                let Some(source_end) = i64::try_from(source_range.end)
                    .ok()
                    .and_then(|offset| submitted_origin.checked_add(offset))
                else {
                    return RowCopyOutcome::ReadOrGeometryFailure;
                };
                if source_start < 0 || source_end < source_start || source_end > (1i64 << 32) {
                    return RowCopyOutcome::ReadOrGeometryFailure;
                }
                Some(source_start as u32)
            };
            let Some(destination_address) =
                self.destination
                    .row_address(left, destination_y, output_len)
            else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            addresses.push((source_address, destination_address));
        }

        let Some(snapshot_len) = row_count.checked_mul(source_range.len()) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let mut snapshots = Vec::new();
        if snapshots.try_reserve_exact(snapshot_len).is_err() {
            return RowCopyOutcome::ReadOrGeometryFailure;
        }
        snapshots.resize(snapshot_len, 0);
        for (row_index, (source, _)) in addresses.iter().enumerate() {
            let Some(start) = row_index.checked_mul(source_range.len()) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            let Some(end) = start.checked_add(source_range.len()) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            if let Some(source) = source {
                if memory
                    .read_copy_row(*source, &mut snapshots[start..end])
                    .is_none()
                {
                    return RowCopyOutcome::ReadOrGeometryFailure;
                }
            }
        }

        let gpu_output = if memory.gpu_blits_enabled() {
            (|| {
                let prefix_end = plan
                    .staged_len
                    .checked_add(INDEXED_8_GUARD_BYTES + INDEXED_8_MAP_ENTRIES * 4)?;
                let len = prefix_end.checked_mul(row_count)?;
                if len > 4_194_304 {
                    return None;
                }
                let mut staged = vec![0; len];
                for y in 0..row_count {
                    staged[y * prefix_end + source_range.start..y * prefix_end + source_range.end]
                        .copy_from_slice(
                            &snapshots[y * source_range.len()..(y + 1) * source_range.len()],
                        );
                    for entry in 0..256u32 {
                        let at = y * prefix_end
                            + plan.staged_len
                            + INDEXED_8_GUARD_BYTES
                            + entry as usize * 4;
                        staged[at..at + 4].copy_from_slice(&entry.to_be_bytes());
                    }
                }
                let columns = plan
                    .groups
                    .iter()
                    .map(|g| [g.start as u32, g.end.min(prefix_end) as u32])
                    .collect();
                let rows = (0..row_count as u32).map(|y| [y, y + 1]).collect();
                let output =
                    gpu_blit_bytes(memory, &staged, 8, prefix_end as u32, columns, rows, None)?;
                for row in output.chunks_exact(output_len) {
                    if row
                        .iter()
                        .zip(&plan.groups)
                        .any(|(value, g)| g.end > prefix_end && *value != 255)
                    {
                        return None;
                    }
                }
                Some(output)
            })()
        } else {
            None
        };
        let output = if let Some(output) = gpu_output {
            Some(output)
        } else {
            #[cfg(not(target_arch = "wasm32"))]
            {
                parallel::reduce(plan, snapshots, row_count)
            }
            #[cfg(target_arch = "wasm32")]
            {
                plan.reduce_rows(&snapshots, row_count)
            }
        };
        let Some(output) = output else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        for (rows_written, ((_, destination), row)) in addresses
            .iter()
            .zip(output.chunks_exact(output_len))
            .enumerate()
        {
            if memory.write_copy_row(*destination, row).is_none() {
                return RowCopyOutcome::WriteFailure { rows_written };
            }
        }
        RowCopyOutcome::Completed
    }

    /// Executes the measured indexed 8-bit vertical scale family. Required
    /// source rows are snapshotted before the first write. Rows belonging only
    /// to clipped-away destination groups are never addressed.
    fn execute_indexed8_vertical(
        &self,
        memory: &mut impl CopyBitsMemory,
        _selection: Indexed8ScalingSelection,
    ) -> RowCopyOutcome {
        if self.mode != 0
            || self.source.depth != 8
            || self.destination.depth != 8
            || self.palette.is_some()
        {
            return RowCopyOutcome::Declined;
        }

        if self
            .source_rect
            .iter()
            .chain(self.destination_rect.iter())
            .chain(self.source.bounds.iter())
            .chain(self.destination.bounds.iter())
            .chain(self.clip.iter())
            .any(|&coordinate| i16::try_from(coordinate).is_err())
        {
            return RowCopyOutcome::Declined;
        }

        let [st, sl, sb, sr] = self.source_rect;
        let [dt, dl, db, dr] = self.destination_rect;
        let Some(source_width) = sr.checked_sub(sl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(source_height) = sb.checked_sub(st) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(destination_width) = dr.checked_sub(dl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(destination_height) = db.checked_sub(dt) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        if source_width <= 0
            || source_height <= 0
            || destination_width <= 0
            || destination_height <= 0
        {
            return RowCopyOutcome::NoOp;
        }
        if destination_width != source_width || destination_height == source_height {
            return RowCopyOutcome::Declined;
        }
        if source_width > i32::from(i16::MAX)
            || source_height > i32::from(i16::MAX)
            || destination_height > i32::from(i16::MAX)
        {
            return RowCopyOutcome::Declined;
        }

        let [sbt, sbl, sbb, sbr] = self.source.bounds;
        let Some(source_bounds_height) = sbb.checked_sub(sbt) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        if source_bounds_height <= 0 {
            return RowCopyOutcome::ReadOrGeometryFailure;
        }
        if st < sbt || sl < sbl || sb > sbb || sr > sbr {
            return RowCopyOutcome::Declined;
        }
        let Some(source_y_delta) = st.checked_sub(sbt) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(source_x_delta) = sl.checked_sub(sbl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        if i16::try_from(source_y_delta).is_err() || i16::try_from(source_x_delta).is_err() {
            return RowCopyOutcome::Declined;
        }
        // Classic QuickDraw's signed source-bounds-height gate is observed at
        // 32767/32768 for otherwise-identical contained vertical transfers.
        if source_bounds_height > i32::from(i16::MAX) {
            return RowCopyOutcome::NoOp;
        }

        let [dbt, dbl, dbb, dbr] = self.destination.bounds;
        let [ct, cl, cb, cr] = self.clip;
        let top = dt.max(dbt).max(ct);
        let left = dl.max(dbl).max(cl);
        let bottom = db.min(dbb).min(cb);
        let right = dr.min(dbr).min(cr);
        if top >= bottom || left >= right {
            return RowCopyOutcome::NoOp;
        }

        let Some(visible_start) = top
            .checked_sub(dt)
            .and_then(|value| usize::try_from(value).ok())
        else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(visible_end) = bottom
            .checked_sub(dt)
            .and_then(|value| usize::try_from(value).ok())
        else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(plan) = Indexed8VerticalScale::new(
            source_height as usize,
            destination_height as usize,
            visible_start..visible_end,
        ) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let source_range = plan.source_range();
        let Some(output_width) = right
            .checked_sub(left)
            .and_then(|value| usize::try_from(value).ok())
        else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };

        let Some(source_x) = left
            .checked_sub(dl)
            .and_then(|offset| sl.checked_add(offset))
        else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let mut source_addresses = Vec::new();
        if source_addresses
            .try_reserve_exact(source_range.len())
            .is_err()
        {
            return RowCopyOutcome::ReadOrGeometryFailure;
        }
        for source_index in source_range.clone() {
            let Some(source_y) = i32::try_from(source_index)
                .ok()
                .and_then(|offset| st.checked_add(offset))
            else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            let Some(address) = self.source.row_address(source_x, source_y, output_width) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            source_addresses.push(address);
        }

        let mut destination_addresses = Vec::new();
        if destination_addresses
            .try_reserve_exact(plan.groups().len())
            .is_err()
        {
            return RowCopyOutcome::ReadOrGeometryFailure;
        }
        for destination_y in top..bottom {
            let Some(address) = self
                .destination
                .row_address(left, destination_y, output_width)
            else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            destination_addresses.push(address);
        }

        let Some(snapshot_len) = source_range.len().checked_mul(output_width) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let mut snapshots = Vec::new();
        if snapshots.try_reserve_exact(snapshot_len).is_err() {
            return RowCopyOutcome::ReadOrGeometryFailure;
        }
        snapshots.resize(snapshot_len, 0);
        for (row, address) in source_addresses.iter().copied().enumerate() {
            let Some(start) = row.checked_mul(output_width) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            let Some(end) = start.checked_add(output_width) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            if memory
                .read_copy_row(address, &mut snapshots[start..end])
                .is_none()
            {
                return RowCopyOutcome::ReadOrGeometryFailure;
            }
        }

        let Some(output_len) = plan.groups().len().checked_mul(output_width) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let gpu_output = if memory.gpu_blits_enabled() {
            let columns = (0..output_width as u32).map(|x| [x, x + 1]).collect();
            let rows = plan
                .groups()
                .iter()
                .map(|g| {
                    [
                        (g.start - source_range.start) as u32,
                        (g.end - source_range.start) as u32,
                    ]
                })
                .collect();
            gpu_blit_bytes(
                memory,
                &snapshots,
                8,
                output_width as u32,
                columns,
                rows,
                None,
            )
        } else {
            None
        };
        let output = if let Some(output) = gpu_output {
            output
        } else {
            let mut output = Vec::new();
            if output.try_reserve_exact(output_len).is_err() {
                return RowCopyOutcome::ReadOrGeometryFailure;
            }
            for group in plan.groups() {
                for x in 0..output_width {
                    let mut maximum = None;
                    for source_index in group.clone() {
                        let Some(row) = source_index.checked_sub(source_range.start) else {
                            return RowCopyOutcome::ReadOrGeometryFailure;
                        };
                        let Some(index) = row
                            .checked_mul(output_width)
                            .and_then(|start| start.checked_add(x))
                        else {
                            return RowCopyOutcome::ReadOrGeometryFailure;
                        };
                        let Some(value) = snapshots.get(index).copied() else {
                            return RowCopyOutcome::ReadOrGeometryFailure;
                        };
                        maximum = Some(maximum.map_or(value, |current: u8| current.max(value)));
                    }
                    let Some(maximum) = maximum else {
                        return RowCopyOutcome::ReadOrGeometryFailure;
                    };
                    output.push(maximum);
                }
            }

            output
        };

        for (rows_written, (address, row)) in destination_addresses
            .iter()
            .copied()
            .zip(output.chunks_exact(output_width))
            .enumerate()
        {
            if memory.write_copy_row(address, row).is_none() {
                return RowCopyOutcome::WriteFailure { rows_written };
            }
        }
        RowCopyOutcome::Completed
    }

    /// Snapshot all source rows before writing, including across different
    /// addresses that alias the same backing. Geometry/read failures write
    /// nothing. A destination failure preserves that row but may follow rows
    /// already committed; this does not promise rectangle-wide atomicity.
    pub(crate) fn execute(self, memory: &mut impl CopyBitsMemory) -> RowCopyOutcome {
        let depth = self.source.depth;
        let packed = matches!(depth, 2 | 4) && self.palette.is_none();
        let byte_aligned =
            matches!(depth, 8 | 16 | 24 | 32) && (self.palette.is_none() || depth == 8);
        if self.mode != 0 || depth != self.destination.depth || (!packed && !byte_aligned) {
            return RowCopyOutcome::Declined;
        }
        let [st, sl, sb, sr] = self.source_rect;
        let [dt, dl, db, dr] = self.destination_rect;
        let Some(width) = sr.checked_sub(sl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(height) = sb.checked_sub(st) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(destination_width) = dr.checked_sub(dl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(destination_height) = db.checked_sub(dt) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        if width <= 0 || height <= 0 || destination_width <= 0 || destination_height <= 0 {
            return RowCopyOutcome::NoOp;
        }
        if destination_width != width || destination_height != height {
            return RowCopyOutcome::Declined;
        }
        let Some(x_delta) = sl.checked_sub(dl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(y_delta) = st.checked_sub(dt) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let [sbt, sbl, sbb, sbr] = self.source.bounds;
        let [dbt, dbl, dbb, dbr] = self.destination.bounds;
        let [ct, cl, cb, cr] = self.clip;
        let Some(source_top) = sbt.checked_sub(y_delta) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(source_left) = sbl.checked_sub(x_delta) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(source_bottom) = sbb.checked_sub(y_delta) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(source_right) = sbr.checked_sub(x_delta) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let top = dt.max(dbt).max(ct).max(source_top);
        let left = dl.max(dbl).max(cl).max(source_left);
        let bottom = db.min(dbb).min(cb).min(source_bottom);
        let right = dr.min(dbr).min(cr).min(source_right);
        if top >= bottom || left >= right {
            return RowCopyOutcome::NoOp;
        }
        let Some(pixel_width) = right.checked_sub(left) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(row_len) = usize::try_from(pixel_width)
            .ok()
            .and_then(|width| width.checked_mul((depth / 8) as usize))
        else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(count) = bottom
            .checked_sub(top)
            .and_then(|count| usize::try_from(count).ok())
        else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        if packed {
            return self.execute_packed(
                memory,
                [top, left, bottom, right],
                [y_delta, x_delta],
                count,
            );
        }
        let mut addresses = Vec::with_capacity(count);
        // Check every row's arithmetic before allocating or reading pixels.
        for y in top..bottom {
            let Some(source_x) = left.checked_add(x_delta) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            let Some(source_y) = y.checked_add(y_delta) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            let Some(source_address) = self.source.row_address(source_x, source_y, row_len) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            let Some(destination_address) = self.destination.row_address(left, y, row_len) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            addresses.push((source_address, destination_address));
        }
        let Some(pixel_count) = count.checked_mul(row_len) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let mut pixels = RowCopyScratch::take(pixel_count);
        for ((source, _), row) in addresses.iter().zip(pixels.as_mut_slice().chunks_exact_mut(row_len)) {
            if memory.read_copy_row(*source, row).is_none() {
                return RowCopyOutcome::ReadOrGeometryFailure;
            }
        }
        if memory.gpu_blits_enabled() {
            let columns = (0..pixel_width as u32).map(|x| [x, x + 1]).collect();
            let groups = (0..count as u32).map(|y| [y, y + 1]).collect();
            if let Some(output) = gpu_blit_bytes(
                memory,
                pixels.as_slice(),
                depth,
                pixel_width as u32,
                columns,
                groups,
                self.palette,
            ) {
                let mut source: SavedPixels = pixels.into_vec().into();
                if matches!(depth, 8 | 16 | 32) {
                    for (row, (address, _)) in addresses.iter().enumerate() {
                        memory.capture_copy_detail(*address, &mut source, row * row_len, row_len);
                    }
                }
                for (rows_written, ((_, destination), row)) in addresses
                    .iter()
                    .zip(output.chunks_exact(row_len))
                    .enumerate()
                {
                    if memory
                        .write_gpu_copy_pixels(
                            *destination,
                            row,
                            &source,
                            rows_written * row_len,
                            self.palette,
                        )
                        .is_none()
                    {
                        return RowCopyOutcome::WriteFailure { rows_written };
                    }
                }
                return RowCopyOutcome::Completed;
            }
        }
        if matches!(depth, 8 | 16 | 32)
            && memory.copy_rows_with_detail(&addresses, pixels.as_slice(), row_len, self.palette)
        {
            return RowCopyOutcome::Completed;
        }
        let mut pixels: SavedPixels = pixels.into_vec().into();
        if matches!(depth, 8 | 16 | 32) {
            for (row, (source, _)) in addresses.iter().enumerate() {
                memory.capture_copy_detail(*source, &mut pixels, row * row_len, row_len);
            }
        }
        for (rows_written, (_, destination)) in addresses.iter().enumerate() {
            if memory
                .write_copy_pixels(
                    *destination,
                    &pixels,
                    rows_written * row_len,
                    row_len,
                    self.palette,
                )
                .is_none()
            {
                return RowCopyOutcome::WriteFailure { rows_written };
            }
        }
        RowCopyOutcome::Completed
    }

    fn execute_packed(
        self,
        memory: &mut impl CopyBitsMemory,
        rectangle: [i32; 4],
        delta: [i32; 2],
        count: usize,
    ) -> RowCopyOutcome {
        let [top, left, bottom, right] = rectangle;
        let [y_delta, x_delta] = delta;
        let depth = self.source.depth;
        let Some(width) = right
            .checked_sub(left)
            .and_then(|width| usize::try_from(width).ok())
        else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(pixel_count) = count.checked_mul(width) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let mut spans = Vec::with_capacity(count);
        for y in top..bottom {
            let Some(source_x) = left.checked_add(x_delta) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            let Some(source_y) = y.checked_add(y_delta) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            let Some(source) = self
                .source
                .packed_row_span(source_x, source_y, right - left)
            else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            let Some(destination) = self.destination.packed_row_span(left, y, right - left) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            spans.push((source, destination));
        }

        if memory.gpu_blits_enabled() {
            if let Some(((_, source_len, source_bit), (_, destination_len, destination_bit))) =
                spans.first().copied()
            {
                let source_size = source_len.checked_mul(count);
                let destination_size = destination_len.checked_mul(count);
                if source_size.is_some_and(|n| n <= 4_194_304)
                    && destination_size.is_some_and(|n| n <= 4_194_304)
                    && spans.iter().all(|(s, d)| {
                        s.1 == source_len
                            && s.2 == source_bit
                            && d.1 == destination_len
                            && d.2 == destination_bit
                    })
                {
                    let mut source = vec![0; source_size.unwrap()];
                    let mut background = vec![0; destination_size.unwrap()];
                    for (row, ((address, _, _), _)) in spans.iter().enumerate() {
                        if memory
                            .read_copy_row(
                                *address,
                                &mut source[row * source_len..(row + 1) * source_len],
                            )
                            .is_none()
                        {
                            return RowCopyOutcome::ReadOrGeometryFailure;
                        }
                    }
                    for (row, (_, (address, _, _))) in spans.iter().enumerate() {
                        if memory
                            .read_copy_row(
                                *address,
                                &mut background[row * destination_len..(row + 1) * destination_len],
                            )
                            .is_none()
                        {
                            return RowCopyOutcome::ReadOrGeometryFailure;
                        }
                    }
                    let command = crate::quickdraw::gpu::QuickDrawGpuPackedCopy {
                        depth,
                        width: width as u32,
                        height: count as u32,
                        source_stride: source_len as u32,
                        source_bit,
                        source,
                        destination_stride: destination_len as u32,
                        destination_bit,
                        background,
                        palette: None,
                    };
                    if command.valid() {
                        if let Some(output) = memory
                            .render_gpu_packed_blit(&command)
                            .filter(|p| p.len() == destination_size.unwrap())
                        {
                            for (rows_written, ((_, (address, _, _)), row)) in spans
                                .iter()
                                .zip(output.chunks_exact(destination_len))
                                .enumerate()
                            {
                                if memory.write_copy_row(*address, row).is_none() {
                                    return RowCopyOutcome::WriteFailure { rows_written };
                                }
                            }
                            return RowCopyOutcome::Completed;
                        }
                    }
                }
            }
        }
        let mut pixels = vec![0; pixel_count];
        for (((source_address, source_len, source_bit), _), row) in
            spans.iter().zip(pixels.chunks_exact_mut(width))
        {
            let mut source = vec![0; *source_len];
            if memory.read_copy_row(*source_address, &mut source).is_none() {
                return RowCopyOutcome::ReadOrGeometryFailure;
            }
            for (x, pixel) in row.iter_mut().enumerate() {
                let bit = *source_bit as usize + x * depth as usize;
                let shift = 8 - depth as usize - bit % 8;
                *pixel = (source[bit / 8] >> shift) & ((1 << depth) - 1) as u8;
            }
        }

        let mut destinations = Vec::with_capacity(count);
        for (_, (address, len, _)) in &spans {
            let mut row = vec![0; *len];
            if memory.read_copy_row(*address, &mut row).is_none() {
                return RowCopyOutcome::ReadOrGeometryFailure;
            }
            destinations.push(row);
        }
        for (((_, (_, _, destination_bit)), pixels), destination) in spans
            .iter()
            .zip(pixels.chunks_exact(width))
            .zip(destinations.iter_mut())
        {
            for (x, pixel) in pixels.iter().copied().enumerate() {
                let bit = *destination_bit as usize + x * depth as usize;
                let shift = 8 - depth as usize - bit % 8;
                let mask = (((1 << depth) - 1) as u8) << shift;
                destination[bit / 8] = (destination[bit / 8] & !mask) | (pixel << shift);
            }
        }
        for (rows_written, ((_, (address, _, _)), row)) in
            spans.iter().zip(destinations.iter()).enumerate()
        {
            if memory.write_copy_row(*address, row).is_none() {
                return RowCopyOutcome::WriteFailure { rows_written };
            }
        }
        RowCopyOutcome::Completed
    }

    /// Snapshot all region-clipped horizontal spans before writing so aliased
    /// source/destination buffers observe pre-write pixels across every band.
    /// `clip_rows[i]` lists sorted `[left, right)` endpoint pairs for scanline
    /// `band_top + i`. For rectangular clips the adapter has already narrowed
    /// `self.clip` to the region bounds and can omit the band.
    pub(crate) fn execute_clipped_rows(
        self,
        memory: &mut impl CopyBitsMemory,
        band: Option<(i32, &[Vec<i16>])>,
    ) -> RowCopyOutcome {
        let depth = self.source.depth;
        let byte_aligned =
            matches!(depth, 8 | 16 | 24 | 32) && (self.palette.is_none() || depth == 8);
        if memory.gpu_blits_enabled()
            || self.mode != 0
            || depth != self.destination.depth
            || !byte_aligned
        {
            return RowCopyOutcome::Declined;
        }
        let [st, sl, sb, sr] = self.source_rect;
        let [dt, dl, db, dr] = self.destination_rect;
        let Some(width) = sr.checked_sub(sl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(height) = sb.checked_sub(st) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(destination_width) = dr.checked_sub(dl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(destination_height) = db.checked_sub(dt) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        if width <= 0 || height <= 0 || destination_width <= 0 || destination_height <= 0 {
            return RowCopyOutcome::NoOp;
        }
        if destination_width != width || destination_height != height {
            return RowCopyOutcome::Declined;
        }
        let Some(x_delta) = sl.checked_sub(dl) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(y_delta) = st.checked_sub(dt) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let [sbt, sbl, sbb, sbr] = self.source.bounds;
        let [dbt, dbl, dbb, dbr] = self.destination.bounds;
        let [ct, cl, cb, cr] = self.clip;
        let Some(source_top) = sbt.checked_sub(y_delta) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(source_left) = sbl.checked_sub(x_delta) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(source_bottom) = sbb.checked_sub(y_delta) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let Some(source_right) = sbr.checked_sub(x_delta) else {
            return RowCopyOutcome::ReadOrGeometryFailure;
        };
        let top = dt.max(dbt).max(ct).max(source_top);
        let left = dl.max(dbl).max(cl).max(source_left);
        let bottom = db.min(dbb).min(cb).min(source_bottom);
        let right = dr.min(dbr).min(cr).min(source_right);
        if top >= bottom || left >= right {
            return RowCopyOutcome::NoOp;
        }
        let lanes = (depth / 8) as usize;
        let mut spans: Vec<(u32, u32, usize)> = Vec::new();
        let mut span_rows: Vec<usize> = Vec::new();
        let mut total_bytes = 0usize;

        for (row_offset, y) in (top..bottom).enumerate() {
            let intervals: &[i16] = if let Some((band_top, clip_rows)) = band {
                let Some(intervals) = y
                    .checked_sub(band_top)
                    .and_then(|offset| usize::try_from(offset).ok())
                    .and_then(|index| clip_rows.get(index))
                else {
                    return RowCopyOutcome::Declined;
                };
                intervals
            } else {
                &[i16::MIN, i16::MAX]
            };
            if intervals.len() % 2 != 0 || intervals.windows(2).any(|pair| pair[0] > pair[1]) {
                return RowCopyOutcome::Declined;
            }
            let Some(source_y) = y.checked_add(y_delta) else {
                return RowCopyOutcome::ReadOrGeometryFailure;
            };
            for pair in intervals.chunks_exact(2) {
                let span_left = i32::from(pair[0]).max(left);
                let span_right = i32::from(pair[1]).min(right);
                if span_left >= span_right {
                    continue;
                }
                let Some(span_len) = span_right
                    .checked_sub(span_left)
                    .and_then(|px| usize::try_from(px).ok())
                    .and_then(|px| px.checked_mul(lanes))
                else {
                    return RowCopyOutcome::ReadOrGeometryFailure;
                };
                let Some(source_x) = span_left.checked_add(x_delta) else {
                    return RowCopyOutcome::ReadOrGeometryFailure;
                };
                let Some(source_address) = self.source.row_address(source_x, source_y, span_len)
                else {
                    return RowCopyOutcome::ReadOrGeometryFailure;
                };
                let Some(destination_address) =
                    self.destination.row_address(span_left, y, span_len)
                else {
                    return RowCopyOutcome::ReadOrGeometryFailure;
                };
                let Some(next_total) = total_bytes.checked_add(span_len) else {
                    return RowCopyOutcome::ReadOrGeometryFailure;
                };
                total_bytes = next_total;
                spans.push((source_address, destination_address, span_len));
                span_rows.push(row_offset);
            }
        }
        if spans.is_empty() {
            return RowCopyOutcome::NoOp;
        }
        let mut pixels = Vec::new();
        if pixels.try_reserve_exact(total_bytes).is_err() {
            return RowCopyOutcome::ReadOrGeometryFailure;
        }
        pixels.resize(total_bytes, 0);
        let mut offset = 0usize;
        for &(source, _, len) in &spans {
            if memory
                .read_copy_row(source, &mut pixels[offset..offset + len])
                .is_none()
            {
                // The scalar masked path skips individual unreadable pixels.
                // All spans are still snapshots and no write has started.
                return RowCopyOutcome::Declined;
            }
            offset += len;
        }
        if matches!(depth, 8 | 16 | 32)
            && memory.copy_spans_with_detail(&spans, &pixels, self.palette)
        {
            return RowCopyOutcome::Completed;
        }
        let mut pixels: SavedPixels = pixels.into();
        if matches!(depth, 8 | 16 | 32) {
            let mut detail_offset = 0usize;
            for &(source, _, len) in &spans {
                memory.capture_copy_detail(source, &mut pixels, detail_offset, len);
                detail_offset += len;
            }
        }
        let mut write_offset = 0usize;
        for (&(_, destination, len), &rows_written) in spans.iter().zip(&span_rows) {
            if memory
                .write_copy_pixels(destination, &pixels, write_offset, len, self.palette)
                .is_none()
            {
                return RowCopyOutcome::WriteFailure { rows_written };
            }
            write_offset += len;
        }
        RowCopyOutcome::Completed
    }
}

/// Unscaled 1-bit-masked byte-aligned transfer (`CopyMask`), consumed before
/// any guest callback can run.
pub(crate) struct MaskedRowCopy<'a> {
    pub(crate) source: BytePixmap,
    pub(crate) mask: BytePixmap,
    pub(crate) destination: BytePixmap,
    pub(crate) source_rect: [i32; 4],
    pub(crate) mask_rect: [i32; 4],
    pub(crate) destination_rect: [i32; 4],
    pub(crate) clip: [i32; 4],
    pub(crate) palette: Option<&'a [u8; 256]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use = "only Declined permits a caller to try another raster path"]
pub(crate) enum MaskedRowCopyOutcome {
    Completed { wrote_any: bool },
    NoOp,
    Declined,
    WriteFailure { rows_completed: usize },
}

impl MaskedRowCopy<'_> {
    /// Executes an unscaled 8- or 16-bit `CopyMask` gated by a 1-bit mask.
    ///
    /// Source and mask spans are verified in-bounds, disjoint from the
    /// destination, and readable across every clipped row before any
    /// destination byte is written, so a decline leaves destination memory
    /// untouched for the caller's per-pixel fallback.
    pub(crate) fn execute(self, memory: &mut impl CopyBitsMemory) -> MaskedRowCopyOutcome {
        let depth = self.source.depth;
        if self.mask.depth != 1
            || self.destination.depth != depth
            || !matches!(depth, 8 | 16)
            || (depth != 8 && self.palette.is_some())
        {
            return MaskedRowCopyOutcome::Declined;
        }
        let [st, sl, sb, sr] = self.source_rect;
        let [mt, ml, mb, mr] = self.mask_rect;
        let [dt, dl, db, dr] = self.destination_rect;
        let (Some(sw), Some(sh), Some(mw), Some(mh), Some(dw), Some(dh)) = (
            sr.checked_sub(sl),
            sb.checked_sub(st),
            mr.checked_sub(ml),
            mb.checked_sub(mt),
            dr.checked_sub(dl),
            db.checked_sub(dt),
        ) else {
            return MaskedRowCopyOutcome::Declined;
        };
        if sw <= 0 || sh <= 0 || mw <= 0 || mh <= 0 || dw <= 0 || dh <= 0 {
            return MaskedRowCopyOutcome::NoOp;
        }
        if sw != dw || sh != dh || mw != dw || mh != dh {
            return MaskedRowCopyOutcome::Declined;
        }

        let [dbt, dbl, dbb, dbr] = self.destination.bounds;
        let [ct, cl, cb, cr] = self.clip;
        let top = dt.max(dbt).max(ct);
        let left = dl.max(dbl).max(cl);
        let bottom = db.min(dbb).min(cb);
        let right = dr.min(dbr).min(cr);
        if top >= bottom || left >= right {
            return MaskedRowCopyOutcome::NoOp;
        }

        let (Some(width_i32), Some(height_i32)) =
            (right.checked_sub(left), bottom.checked_sub(top))
        else {
            return MaskedRowCopyOutcome::Declined;
        };
        let (Ok(width), Ok(height)) = (usize::try_from(width_i32), usize::try_from(height_i32))
        else {
            return MaskedRowCopyOutcome::Declined;
        };
        let lanes = (depth / 8) as usize;
        let Some(row_len) = width.checked_mul(lanes) else {
            return MaskedRowCopyOutcome::Declined;
        };
        let (Some(dx_off), Some(dy_off)) = (left.checked_sub(dl), top.checked_sub(dt)) else {
            return MaskedRowCopyOutcome::Declined;
        };
        let (Some(src_top), Some(src_left), Some(mask_top), Some(mask_left)) = (
            st.checked_add(dy_off),
            sl.checked_add(dx_off),
            mt.checked_add(dy_off),
            ml.checked_add(dx_off),
        ) else {
            return MaskedRowCopyOutcome::Declined;
        };
        let (Some(src_bottom), Some(src_right), Some(mask_bottom), Some(mask_right)) = (
            src_top.checked_add(height_i32),
            src_left.checked_add(width_i32),
            mask_top.checked_add(height_i32),
            mask_left.checked_add(width_i32),
        ) else {
            return MaskedRowCopyOutcome::Declined;
        };

        let [sbt, sbl, sbb, sbr] = self.source.bounds;
        let [mbt, mbl, mbb, mbr] = self.mask.bounds;
        if src_top < sbt
            || src_left < sbl
            || src_bottom > sbb
            || src_right > sbr
            || mask_top < mbt
            || mask_left < mbl
            || mask_bottom > mbb
            || mask_right > mbr
        {
            return MaskedRowCopyOutcome::Declined;
        }

        let src_row0 = (src_top - sbt) as u32;
        let src_col_bytes = match u32::try_from(src_left - sbl)
            .ok()
            .and_then(|col| col.checked_mul(lanes as u32))
        {
            Some(bytes) => bytes,
            None => return MaskedRowCopyOutcome::Declined,
        };
        let mask_row0 = (mask_top - mbt) as u32;
        let mask_col_bits = (mask_left - mbl) as u32;
        let mask_first_byte = mask_col_bits / 8;
        let mask_first_bit = (mask_col_bits % 8) as usize;
        let Some(mask_row_len) = mask_first_bit
            .checked_add(width)
            .map(|bits| bits.div_ceil(8))
        else {
            return MaskedRowCopyOutcome::Declined;
        };
        let dst_row0 = (top - dbt) as u32;
        let dst_col_bytes = match u32::try_from(left - dbl)
            .ok()
            .and_then(|col| col.checked_mul(lanes as u32))
        {
            Some(bytes) => bytes,
            None => return MaskedRowCopyOutcome::Declined,
        };
        let (Ok(row_len_u32), Ok(mask_len_u32), Ok(rows_u32)) = (
            u32::try_from(row_len),
            u32::try_from(mask_row_len),
            u32::try_from(height),
        ) else {
            return MaskedRowCopyOutcome::Declined;
        };

        let accessed_span = |base: u32,
                             row_bytes: u32,
                             first_row: u32,
                             first_col: u32,
                             rows: u32,
                             bytes: u32|
         -> Option<(u64, u64)> {
            if rows == 0 || bytes == 0 || first_col.checked_add(bytes)? > row_bytes {
                return None;
            }
            let start =
                u64::from(base) + u64::from(first_row) * u64::from(row_bytes) + u64::from(first_col);
            let end = u64::from(base)
                + u64::from(first_row.checked_add(rows - 1)?) * u64::from(row_bytes)
                + u64::from(first_col)
                + u64::from(bytes);
            (end <= 1u64 << 32).then_some((start, end))
        };
        let (Some(src_span), Some(mask_span), Some(dst_span)) = (
            accessed_span(
                self.source.base,
                self.source.row_bytes,
                src_row0,
                src_col_bytes,
                rows_u32,
                row_len_u32,
            ),
            accessed_span(
                self.mask.base,
                self.mask.row_bytes,
                mask_row0,
                mask_first_byte,
                rows_u32,
                mask_len_u32,
            ),
            accessed_span(
                self.destination.base,
                self.destination.row_bytes,
                dst_row0,
                dst_col_bytes,
                rows_u32,
                row_len_u32,
            ),
        ) else {
            return MaskedRowCopyOutcome::Declined;
        };
        let disjoint = |a: (u64, u64), b: (u64, u64)| a.1 <= b.0 || b.1 <= a.0;
        if !disjoint(src_span, dst_span) || !disjoint(mask_span, dst_span) {
            return MaskedRowCopyOutcome::Declined;
        }

        let (Some(total_src_bytes), Some(total_mask_bytes)) =
            (height.checked_mul(row_len), height.checked_mul(mask_row_len))
        else {
            return MaskedRowCopyOutcome::Declined;
        };
        if total_src_bytes > 4_194_304 || total_mask_bytes > 524_288 {
            return MaskedRowCopyOutcome::Declined;
        }

        const INLINE_SRC_CAP: usize = 4096;
        const INLINE_MASK_CAP: usize = 512;
        let mut inline_src = [0u8; INLINE_SRC_CAP];
        let mut heap_src = Vec::new();
        let src_buf: &mut [u8] = if total_src_bytes <= INLINE_SRC_CAP {
            &mut inline_src[..total_src_bytes]
        } else {
            if heap_src.try_reserve_exact(total_src_bytes).is_err() {
                return MaskedRowCopyOutcome::Declined;
            }
            heap_src.resize(total_src_bytes, 0);
            &mut heap_src
        };

        let mut inline_mask = [0u8; INLINE_MASK_CAP];
        let mut heap_mask = Vec::new();
        let mask_buf: &mut [u8] = if total_mask_bytes <= INLINE_MASK_CAP {
            &mut inline_mask[..total_mask_bytes]
        } else {
            if heap_mask.try_reserve_exact(total_mask_bytes).is_err() {
                return MaskedRowCopyOutcome::Declined;
            }
            heap_mask.resize(total_mask_bytes, 0);
            &mut heap_mask
        };

        let src_row0_addr = src_span.0 as u32;
        let mask_row0_addr = mask_span.0 as u32;
        let dst_row0_addr = dst_span.0 as u32;
        for row in 0..height {
            let r = row as u32;
            let src_addr = src_row0_addr + r * self.source.row_bytes;
            let mask_addr = mask_row0_addr + r * self.mask.row_bytes;
            if memory
                .read_copy_row(src_addr, &mut src_buf[row * row_len..(row + 1) * row_len])
                .is_none()
                || memory
                    .read_copy_row(
                        mask_addr,
                        &mut mask_buf[row * mask_row_len..(row + 1) * mask_row_len],
                    )
                    .is_none()
            {
                return MaskedRowCopyOutcome::Declined;
            }
        }

        let mut wrote_any = false;
        for row in 0..height {
            let source_row = &mut src_buf[row * row_len..(row + 1) * row_len];
            let mask_row = &mask_buf[row * mask_row_len..(row + 1) * mask_row_len];
            let dst_row_base = dst_row0_addr + (row as u32) * self.destination.row_bytes;
            let opaque = |column: usize| {
                let bit = mask_first_bit + column;
                mask_row[bit / 8] & (0x80 >> (bit & 7)) != 0
            };
            let mut column = 0usize;
            while column < width {
                while column + 8 <= width
                    && ((mask_first_bit + column) & 7) == 0
                    && mask_row[(mask_first_bit + column) / 8] == 0
                {
                    column += 8;
                }
                if column >= width {
                    break;
                }
                if !opaque(column) {
                    column += 1;
                    continue;
                }
                let start = column;
                column += 1;
                while column + 8 <= width
                    && ((mask_first_bit + column) & 7) == 0
                    && mask_row[(mask_first_bit + column) / 8] == 0xff
                {
                    column += 8;
                }
                while column < width && opaque(column) {
                    column += 1;
                }

                let byte_start = start * lanes;
                let byte_end = column * lanes;
                if let Some(palette) = self.palette {
                    for pixel in &mut source_row[byte_start..byte_end] {
                        *pixel = palette[*pixel as usize];
                    }
                }
                wrote_any = true;
                let dst_addr = dst_row_base + byte_start as u32;
                if memory
                    .write_masked_run(dst_addr, &source_row[byte_start..byte_end])
                    .is_none()
                {
                    for px in start..column {
                        let px_start = px * lanes;
                        let px_addr = dst_row_base + px_start as u32;
                        if memory
                            .write_copy_row(px_addr, &source_row[px_start..px_start + lanes])
                            .is_none()
                        {
                            return MaskedRowCopyOutcome::WriteFailure {
                                rows_completed: row,
                            };
                        }
                    }
                }
            }
        }
        MaskedRowCopyOutcome::Completed { wrote_any }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_packed_copies_preserve_neighbors_aliases_padding_and_failures() {
        for depth in [2, 4] {
            for sx in [0, 1, 2, 3, 5] {
                for dx in [0, 1, 2, 3] {
                    for alias in [false, true] {
                        for readonly in [false, true] {
                            let source_stride = 32 * depth / 8 + 3;
                            let destination_stride = if alias {
                                source_stride
                            } else {
                                source_stride + 2
                            };
                            let mut expected = None;
                            for backend in [None, Some(0), Some(1), Some(2)] {
                                let mut memory = GuestAddressSpace::new();
                                memory.add_region(
                                    0x1000,
                                    (0..source_stride * 8)
                                        .map(|i| (i * 73 + 165) as u8)
                                        .collect(),
                                );
                                let destination = if alias { 0x1000 } else { 0x3000 };
                                if !alias {
                                    memory.add_region(
                                        destination,
                                        vec![0xcc; (destination_stride * 8) as usize],
                                    );
                                }
                                if readonly {
                                    memory.add_readonly_region(
                                        destination + 3 * destination_stride,
                                        vec![0x5a; destination_stride as usize],
                                    );
                                }
                                let calls = std::rc::Rc::new(std::cell::Cell::new(0));
                                if let Some(failure) = backend {
                                    memory.shared_view().set_quickdraw_gpu_renderer(
                                        crate::quickdraw::gpu::QuickDrawGpuSlot::new(Box::new(
                                            crate::quickdraw::gpu::ReferenceRenderer {
                                                calls: calls.clone(),
                                                failure,
                                            },
                                        )),
                                    );
                                }
                                let outcome = RowCopy {
                                    mode: 0,
                                    source: BytePixmap {
                                        base: 0x1000,
                                        row_bytes: source_stride,
                                        depth,
                                        bounds: [0, 0, 8, 32],
                                    },
                                    destination: BytePixmap {
                                        base: destination,
                                        row_bytes: destination_stride,
                                        depth,
                                        bounds: [0, 0, 8, 32],
                                    },
                                    source_rect: [0, sx, 4, sx + 17],
                                    destination_rect: [1, dx, 5, dx + 17],
                                    clip: [1, dx + 1, 5, dx + 15],
                                    palette: None,
                                }
                                .execute(&mut memory);
                                if backend.is_some() {
                                    assert_eq!(calls.get(), 1);
                                }
                                let mut bytes = vec![0; (destination_stride * 8) as usize];
                                memory.read_bytes_into(destination, &mut bytes).unwrap();
                                let result = (outcome, bytes);
                                if let Some(expected) = &expected {
                                    assert_eq!(&result,expected,"depth={depth},sx={sx},dx={dx},alias={alias},readonly={readonly},backend={backend:?}");
                                } else {
                                    expected = Some(result);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn gpu_byte_copies_match_software_aliases_palettes_padding_and_failures() {
        for depth in [8, 16, 24, 32] {
            for alias in [false, true] {
                for readonly in [false, true] {
                    let lanes = depth / 8;
                    let source_stride = 20 * lanes + 3;
                    let destination_stride = if alias { source_stride } else { 20 * lanes + 5 };
                    let palette = std::array::from_fn(|i| 255 - i as u8);
                    for mapped in [false, true] {
                        if mapped && depth != 8 {
                            continue;
                        }
                        let mut expected = None;
                        for backend in [None, Some(0), Some(1), Some(2)] {
                            let mut memory = GuestAddressSpace::new();
                            let source: Vec<u8> = (0..source_stride * 10)
                                .map(|i| (i * 73 + 165) as u8)
                                .collect();
                            memory.add_region(0x1000, source);
                            let destination = if alias { 0x1000 } else { 0x3000 };
                            if !alias {
                                memory.add_region(
                                    destination,
                                    vec![0xcc; (destination_stride * 10) as usize],
                                );
                            }
                            if readonly {
                                memory.add_readonly_region(
                                    destination + 4 * destination_stride,
                                    vec![0x5a; destination_stride as usize],
                                );
                            }
                            let calls = std::rc::Rc::new(std::cell::Cell::new(0));
                            if let Some(failure) = backend {
                                memory.shared_view().set_quickdraw_gpu_renderer(
                                    crate::quickdraw::gpu::QuickDrawGpuSlot::new(Box::new(
                                        crate::quickdraw::gpu::ReferenceRenderer {
                                            calls: calls.clone(),
                                            failure,
                                        },
                                    )),
                                );
                            }
                            let outcome = RowCopy {
                                mode: 0,
                                source: BytePixmap {
                                    base: 0x1000,
                                    row_bytes: source_stride,
                                    depth,
                                    bounds: [0, 0, 8, 20],
                                },
                                destination: BytePixmap {
                                    base: destination,
                                    row_bytes: destination_stride,
                                    depth,
                                    bounds: [0, 0, 8, 20],
                                },
                                source_rect: [1, 2, 6, 14],
                                destination_rect: [2, 3, 7, 15],
                                clip: [2, 4, 6, 14],
                                palette: mapped.then_some(&palette),
                            }
                            .execute(&mut memory);
                            if backend.is_some() {
                                assert_eq!(calls.get(), 1);
                            }
                            let mut bytes = vec![0; (destination_stride * 10) as usize];
                            memory.read_bytes_into(destination, &mut bytes).unwrap();
                            let result = (outcome, bytes);
                            if let Some(expected) = &expected {
                                assert_eq!(&result,expected,"depth={depth},alias={alias},readonly={readonly},mapped={mapped},backend={backend:?}");
                            } else {
                                expected = Some(result);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn gpu_indexed_scaling_matches_measured_guards_phase_and_reductions() {
        for (sw, sh, dw, dh) in [
            (17, 5, 7, 5),
            (5, 4, 3, 4),
            (190, 2, 1, 2),
            (256, 2, 1, 2),
            (4097, 2, 1, 2),
            (30000, 1, 1, 1),
            (7, 9, 7, 3),
            (7, 7, 7, 3),
            (7, 3, 7, 8),
        ] {
            for clipped in [false, true] {
                let mut expected = None;
                for backend in [None, Some(0), Some(1), Some(2)] {
                    let mut memory = GuestAddressSpace::new();
                    let stride = sw + 4;
                    let destination_stride = dw + 5;
                    memory.add_region(
                        0x1000,
                        (0..stride * (sh + 2))
                            .map(|i| {
                                if sw >= 4097 {
                                    0
                                } else {
                                    ((i * 73 + 19) % 256) as u8
                                }
                            })
                            .collect(),
                    );
                    memory.add_region(0x5000, vec![0xa5; (destination_stride * (dh + 2)) as usize]);
                    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
                    if let Some(failure) = backend {
                        memory.shared_view().set_quickdraw_gpu_renderer(
                            crate::quickdraw::gpu::QuickDrawGpuSlot::new(Box::new(
                                crate::quickdraw::gpu::ReferenceRenderer {
                                    calls: calls.clone(),
                                    failure,
                                },
                            )),
                        );
                    }
                    let request = RowCopy {
                        mode: 0,
                        source: BytePixmap {
                            base: 0x1000,
                            row_bytes: stride as u32,
                            depth: 8,
                            bounds: [0, 0, sh, sw],
                        },
                        destination: BytePixmap {
                            base: 0x5000,
                            row_bytes: destination_stride as u32,
                            depth: 8,
                            bounds: [0, 0, dh, dw],
                        },
                        source_rect: [0, 0, sh, sw],
                        destination_rect: [0, 0, dh, dw],
                        clip: if clipped {
                            [1, if dw > 2 { 1 } else { 0 }, dh, dw - 1]
                        } else {
                            [0, 0, dh, dw]
                        },
                        palette: None,
                    };
                    let result = request.execute_with_indexed8_scaling(
                        &mut memory,
                        Indexed8ScalingSelection::from_adapter_facts(true, true, true, true, 0),
                    );
                    if backend.is_some() && result == RowCopyOutcome::Completed {
                        assert_eq!(calls.get(), 1);
                    }
                    let mut bytes = vec![0; (destination_stride * (dh + 2)) as usize];
                    memory.read_bytes_into(0x5000, &mut bytes).unwrap();
                    let result = (result, bytes);
                    if let Some(expected) = &expected {
                        assert_eq!(
                            &result, expected,
                            "{sw}x{sh}->{dw}x{dh},clipped={clipped},backend={backend:?}"
                        );
                    } else {
                        expected = Some(result);
                    }
                }
            }
        }
    }
    const SOURCE: u32 = 0x0100_0000;
    const DESTINATION: u32 = 0x0200_0000;

    #[test]
    fn indexed_horizontal_groups_match_independent_oracle_boundaries() {
        for (source, destination, expected) in [
            (3, 2, &[0..2, 2..3][..]),
            (5, 3, &[0..2, 2..3, 3..5][..]),
            (
                17,
                7,
                &[0..2, 2..5, 5..7, 7..10, 10..12, 12..15, 15..17][..],
            ),
            (
                17,
                16,
                &[
                    0..1,
                    1..2,
                    2..3,
                    3..4,
                    4..5,
                    5..6,
                    6..7,
                    7..9,
                    9..10,
                    10..11,
                    11..12,
                    12..13,
                    13..14,
                    14..15,
                    15..16,
                    16..17,
                ][..],
            ),
        ] {
            let plan = Indexed8HorizontalShrink::new(source, destination, 0..destination)
                .expect("oracle geometry is supported");
            assert_eq!(plan.groups(), expected);
        }
    }

    #[test]
    fn indexed_horizontal_boundaries_match_independent_carry_loop() {
        for source in 2usize..=32 {
            for destination in 1usize..source {
                let step = (destination * (1 << 16) / source) as u16;
                let mut error = step / 2;
                let mut source_index = 0;
                let mut expected = Vec::with_capacity(destination);
                for _ in 0..destination {
                    let start = source_index;
                    loop {
                        source_index += 1;
                        let (next, carry) = error.overflowing_add(step);
                        error = next;
                        if carry {
                            break;
                        }
                    }
                    expected.push(start..source_index);
                }
                let plan = Indexed8HorizontalShrink::new(source, destination, 0..destination)
                    .expect("small positive shrink is supported");
                assert_eq!(
                    plan.groups(),
                    expected,
                    "source={source}, destination={destination}"
                );
            }
        }
    }

    #[test]
    fn indexed_horizontal_plan_uses_signed_zero_boundary_and_visible_groups() {
        let first = Indexed8HorizontalShrink::new(285, 2, 0..1).unwrap();
        assert_eq!(first.groups(), &[0..143]);
        assert_eq!(first.source_range(), 0..143);

        let last = Indexed8HorizontalShrink::new(285, 2, 1..2).unwrap();
        assert_eq!(last.groups(), &[143..286]);
        assert_eq!(last.source_range(), 143..286);

        let clipped_away = Indexed8HorizontalShrink::new(190, 1, 0..0).unwrap();
        assert!(clipped_away.groups().is_empty());
        assert_eq!(clipped_away.source_range(), 0..0);
        assert_eq!(clipped_away.reduce(&[]), Some(vec![]));
    }

    #[test]
    fn indexed_horizontal_origin_residues_use_only_submitted_pixels() {
        for residue in 0..4 {
            let mut row = vec![0x11; 256];
            row[..residue].fill(250);
            row[residue..residue + 190].fill(20);
            row[residue + 189] = 30;
            row[residue + 190..residue + 193].copy_from_slice(&[200, 150, 140]);
            let plan = Indexed8HorizontalShrink::new(190, 1, 0..1).unwrap();
            assert_eq!(plan.groups(), &[0..191]);
            assert_eq!(plan.source_range(), 0..191);
            let range = plan.source_range();
            assert_eq!(
                plan.reduce(&row[residue + range.start..residue + range.end]),
                Some(vec![200])
            );

            row.fill(0x11);
            row[..residue].fill(250);
            row[residue..residue + 191].fill(20);
            row[residue + 190] = 30;
            row[residue + 191..residue + 194].copy_from_slice(&[240, 150, 140]);
            let plan = Indexed8HorizontalShrink::new(191, 1, 0..1).unwrap();
            assert_eq!(plan.groups(), &[0..191]);
            assert_eq!(plan.source_range(), 0..191);
            let range = plan.source_range();
            assert_eq!(
                plan.reduce(&row[residue + range.start..residue + range.end]),
                Some(vec![30])
            );
        }
    }

    #[test]
    fn indexed_horizontal_owned_map_matches_large_trace_pixels() {
        for (source_width, endpoint, expected) in [
            (4_097, 4_369, 65),
            (5_000, 5_041, 8),
            (5_001, 5_041, 7),
            (10_924, 13_107, u8::MAX),
        ] {
            let plan = Indexed8HorizontalShrink::new(source_width, 1, 0..1).unwrap();
            assert_eq!(plan.groups(), &[0..endpoint]);
            let range = plan.source_range();
            assert_eq!(range.start, 0);
            assert_eq!(
                plan.reduce(&vec![0; range.len()]),
                Some(vec![expected]),
                "source_width={source_width}"
            );
        }
    }

    #[test]
    fn indexed_horizontal_final_column_stays_bounded_near_signed_limit() {
        let guarded = Indexed8HorizontalShrink::new(32_761, 2, 1..2).unwrap();
        assert_eq!(guarded.groups(), &[16_384..32_768]);
        assert_eq!(guarded.source_range(), 16_384..32_764);
        let mut guarded_source = vec![0; guarded.source_range().len()];
        *guarded_source.last_mut().unwrap() = 77;
        assert_eq!(guarded.reduce(&guarded_source), Some(vec![77]));

        let unrounded = Indexed8HorizontalShrink::new(32_767, 2, 1..2).unwrap();
        assert_eq!(unrounded.groups(), &[16_384..32_768]);
        assert_eq!(unrounded.source_range(), 16_384..32_768);
        let mut unrounded_source = vec![0; unrounded.source_range().len()];
        *unrounded_source.last_mut().unwrap() = 88;
        assert_eq!(unrounded.reduce(&unrounded_source), Some(vec![88]));

        let saturated = Indexed8HorizontalShrink::new(31_736, 2, 1..2).unwrap();
        assert_eq!(saturated.groups(), &[16_384..32_768]);
        assert_eq!(saturated.source_range(), 16_384..31_736);
        assert_eq!(
            saturated.reduce(&vec![0; saturated.source_range().len()]),
            Some(vec![u8::MAX])
        );
    }

    #[test]
    fn indexed_horizontal_plan_rejects_unproved_domains_and_wrong_snapshot() {
        for (source, destination, visible) in [
            (0, 1, 0..1),
            (1, 1, 0..1),
            (1, 2, 0..2),
            (i16::MAX as usize + 1, 1, 0..1),
            (5, 3, std::ops::Range { start: 2, end: 1 }),
            (5, 3, 0..4),
        ] {
            assert!(Indexed8HorizontalShrink::new(source, destination, visible).is_none());
        }
        let plan = Indexed8HorizontalShrink::new(190, 1, 0..1).unwrap();
        assert_eq!(plan.reduce(&vec![0; 190]), None);
        assert_eq!(plan.reduce(&vec![0; 192]), None);
    }

    // Monotonic source-row indices captured through CopyBits on Mac OS 8.1
    // for every source/destination height pair in 1..=16.
    const VERTICAL_GRID_SOURCE_ROWS: &[u8] = &[
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 1,
        1, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1, 1, 1,
        1, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1,
        1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1,
        1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1,
        1, 1, 2, 0, 2, 0, 1, 2, 0, 0, 1, 2, 0, 0, 1, 1, 2, 0, 0, 1, 1, 2, 2, 0, 0, 0, 1, 1, 2, 2,
        0, 0, 0, 1, 1, 1, 2, 2, 0, 0, 0, 1, 1, 1, 2, 2, 2, 0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 0, 0, 0,
        0, 1, 1, 1, 1, 2, 2, 2, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2,
        2, 2, 2, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 2, 2, 2,
        2, 2, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 3, 1, 3, 0, 2, 3, 0, 1, 2, 3, 0, 1,
        1, 2, 3, 0, 0, 1, 2, 2, 3, 0, 0, 1, 1, 2, 3, 3, 0, 0, 1, 1, 2, 2, 3, 3, 0, 0, 1, 1, 1, 2,
        2, 3, 3, 0, 0, 0, 1, 1, 2, 2, 2, 3, 3, 0, 0, 0, 1, 1, 1, 2, 2, 3, 3, 3, 0, 0, 0, 1, 1, 1,
        2, 2, 2, 3, 3, 3, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 2,
        3, 3, 3, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2,
        3, 3, 3, 3, 4, 1, 3, 0, 2, 4, 0, 1, 3, 4, 0, 1, 2, 3, 4, 0, 1, 1, 2, 3, 4, 0, 0, 1, 2, 3,
        3, 4, 0, 0, 1, 2, 2, 3, 3, 4, 0, 0, 1, 1, 2, 2, 3, 4, 4, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 0,
        0, 1, 1, 1, 2, 2, 3, 3, 4, 4, 0, 0, 0, 1, 1, 2, 2, 3, 3, 3, 4, 4, 0, 0, 0, 1, 1, 2, 2, 2,
        3, 3, 3, 4, 4, 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 4, 4, 4, 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3,
        3, 4, 4, 4, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5, 2, 5, 1, 3, 5, 0, 2, 3, 5,
        0, 1, 3, 4, 5, 0, 1, 2, 3, 4, 5, 0, 1, 2, 2, 3, 4, 5, 0, 1, 1, 2, 3, 4, 4, 5, 0, 0, 1, 2,
        2, 3, 4, 4, 5, 0, 0, 1, 2, 2, 3, 3, 4, 5, 5, 0, 0, 1, 1, 2, 2, 3, 4, 4, 5, 5, 0, 0, 1, 1,
        2, 2, 3, 3, 4, 4, 5, 5, 0, 0, 1, 1, 2, 2, 2, 3, 3, 4, 4, 5, 5, 0, 0, 1, 1, 1, 2, 2, 3, 3,
        4, 4, 4, 5, 5, 0, 0, 0, 1, 1, 2, 2, 2, 3, 3, 4, 4, 4, 5, 5, 0, 0, 0, 1, 1, 2, 2, 2, 3, 3,
        3, 4, 4, 5, 5, 5, 6, 1, 5, 1, 3, 5, 0, 2, 4, 6, 0, 2, 3, 4, 6, 0, 1, 2, 4, 5, 6, 0, 1, 2,
        3, 4, 5, 6, 0, 1, 2, 2, 3, 4, 5, 6, 0, 1, 1, 2, 3, 4, 4, 5, 6, 0, 0, 1, 2, 3, 3, 4, 5, 5,
        6, 0, 0, 1, 2, 2, 3, 4, 4, 5, 5, 6, 0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 6, 6, 0, 0, 1, 1, 2, 2,
        3, 3, 4, 5, 5, 6, 6, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 0, 0, 1, 1, 2, 2, 2, 3, 3,
        4, 4, 5, 5, 6, 6, 0, 0, 1, 1, 1, 2, 2, 3, 3, 4, 4, 4, 5, 5, 6, 6, 7, 3, 7, 1, 4, 6, 1, 3,
        5, 7, 0, 2, 4, 5, 7, 0, 2, 3, 4, 6, 7, 0, 1, 2, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1,
        2, 3, 3, 4, 5, 6, 7, 0, 1, 1, 2, 3, 4, 5, 5, 6, 7, 0, 1, 1, 2, 3, 3, 4, 5, 6, 6, 7, 0, 0,
        1, 2, 2, 3, 4, 4, 5, 6, 6, 7, 0, 0, 1, 2, 2, 3, 3, 4, 5, 5, 6, 7, 7, 0, 0, 1, 1, 2, 3, 3,
        4, 4, 5, 5, 6, 7, 7, 0, 0, 1, 1, 2, 2, 3, 3, 4, 5, 5, 6, 6, 7, 7, 0, 0, 1, 1, 2, 2, 3, 3,
        4, 4, 5, 5, 6, 6, 7, 7, 8, 2, 6, 2, 5, 8, 1, 3, 5, 7, 0, 2, 4, 6, 8, 0, 2, 3, 5, 6, 8, 0,
        1, 3, 4, 5, 7, 8, 0, 1, 2, 3, 5, 6, 7, 8, 0, 1, 2, 3, 4, 5, 6, 7, 8, 0, 1, 2, 3, 3, 4, 5,
        6, 7, 8, 0, 1, 1, 2, 3, 4, 5, 6, 6, 7, 8, 0, 1, 1, 2, 3, 4, 4, 5, 6, 7, 7, 8, 0, 0, 1, 2,
        3, 3, 4, 5, 5, 6, 7, 7, 8, 0, 0, 1, 2, 2, 3, 4, 4, 5, 6, 6, 7, 7, 8, 0, 0, 1, 2, 2, 3, 3,
        4, 5, 5, 6, 6, 7, 8, 8, 0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 8, 8, 9, 4, 9, 1, 5, 8,
        1, 3, 6, 8, 1, 3, 5, 7, 9, 0, 2, 4, 5, 7, 9, 0, 2, 3, 5, 6, 7, 9, 0, 1, 3, 4, 5, 6, 8, 9,
        0, 1, 2, 3, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4, 4, 5, 6, 7, 8, 9,
        0, 1, 2, 2, 3, 4, 5, 6, 7, 7, 8, 9, 0, 1, 1, 2, 3, 4, 4, 5, 6, 7, 8, 8, 9, 0, 1, 1, 2, 3,
        3, 4, 5, 6, 6, 7, 8, 8, 9, 0, 0, 1, 2, 2, 3, 4, 4, 5, 6, 6, 7, 8, 8, 9, 0, 0, 1, 2, 2, 3,
        4, 4, 5, 5, 6, 7, 7, 8, 9, 9, 10, 2, 8, 1, 5, 9, 1, 4, 6, 9, 1, 3, 5, 7, 9, 0, 2, 4, 6, 8,
        10, 0, 2, 3, 5, 7, 8, 10, 0, 2, 3, 4, 6, 7, 8, 10, 0, 1, 3, 4, 5, 6, 7, 9, 10, 0, 1, 2, 3,
        4, 6, 7, 8, 9, 10, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0, 1, 2, 3, 4, 4, 5, 6, 7, 8, 9, 10,
        0, 1, 2, 2, 3, 4, 5, 6, 7, 7, 8, 9, 10, 0, 1, 1, 2, 3, 4, 5, 5, 6, 7, 8, 8, 9, 10, 0, 1, 1,
        2, 3, 3, 4, 5, 6, 6, 7, 8, 9, 9, 10, 0, 0, 1, 2, 3, 3, 4, 5, 5, 6, 7, 7, 8, 9, 9, 10, 11,
        5, 11, 3, 7, 11, 2, 5, 8, 11, 1, 3, 6, 8, 10, 1, 3, 5, 7, 9, 11, 0, 2, 4, 6, 7, 9, 11, 0,
        2, 3, 5, 6, 8, 9, 11, 0, 2, 3, 4, 6, 7, 8, 10, 11, 0, 1, 3, 4, 5, 6, 7, 9, 10, 11, 0, 1, 2,
        3, 4, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0, 1, 2, 3, 4, 5, 5, 6, 7,
        8, 9, 10, 11, 0, 1, 2, 2, 3, 4, 5, 6, 7, 8, 8, 9, 10, 11, 0, 1, 1, 2, 3, 4, 5, 5, 6, 7, 8,
        9, 9, 10, 11, 0, 1, 1, 2, 3, 4, 4, 5, 6, 7, 7, 8, 9, 10, 10, 11, 12, 3, 9, 2, 6, 10, 1, 4,
        8, 11, 1, 3, 6, 9, 11, 1, 3, 5, 7, 9, 11, 0, 2, 4, 6, 8, 10, 12, 0, 2, 4, 5, 7, 8, 10, 12,
        0, 2, 3, 5, 6, 7, 9, 10, 12, 0, 1, 3, 4, 5, 7, 8, 9, 11, 12, 0, 1, 2, 4, 5, 6, 7, 8, 10,
        11, 12, 0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 12, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 0,
        1, 2, 3, 4, 5, 5, 6, 7, 8, 9, 10, 11, 12, 0, 1, 2, 2, 3, 4, 5, 6, 7, 8, 9, 9, 10, 11, 12,
        0, 1, 1, 2, 3, 4, 5, 6, 6, 7, 8, 9, 10, 10, 11, 12, 13, 6, 13, 2, 7, 11, 1, 5, 8, 12, 1, 4,
        7, 9, 12, 1, 3, 5, 8, 10, 12, 1, 3, 5, 7, 9, 11, 13, 0, 2, 4, 6, 7, 9, 11, 13, 0, 2, 3, 5,
        7, 8, 10, 11, 13, 0, 2, 3, 4, 6, 7, 9, 10, 11, 13, 0, 1, 3, 4, 5, 7, 8, 9, 10, 12, 13, 0,
        1, 2, 4, 5, 6, 7, 8, 9, 11, 12, 13, 0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 11, 12, 13, 0, 1, 2, 3,
        4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 0, 1, 2, 3, 4, 5, 6, 6, 7, 8, 9, 10, 11, 12, 13, 0, 1, 2,
        3, 3, 4, 5, 6, 7, 8, 9, 10, 10, 11, 12, 13, 14, 3, 11, 4, 9, 14, 1, 5, 9, 13, 2, 5, 8, 11,
        14, 1, 3, 6, 8, 11, 13, 1, 3, 5, 7, 9, 11, 13, 0, 2, 4, 6, 8, 10, 12, 14, 0, 2, 4, 5, 7, 9,
        10, 12, 14, 0, 2, 3, 5, 6, 8, 9, 11, 12, 14, 0, 2, 3, 4, 6, 7, 8, 10, 11, 12, 14, 0, 1, 3,
        4, 5, 6, 8, 9, 10, 11, 13, 14, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 0, 1, 2, 3, 4, 5,
        6, 8, 9, 10, 11, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 0, 1, 2, 3,
        4, 5, 6, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 7, 15, 2, 8, 13, 3, 7, 11, 15, 1, 4, 8, 11,
        14, 1, 4, 6, 9, 12, 14, 1, 3, 5, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15, 0, 2, 4, 6, 8,
        9, 11, 13, 15, 0, 2, 4, 5, 7, 8, 10, 12, 13, 15, 0, 2, 3, 5, 6, 8, 9, 10, 12, 13, 15, 0, 2,
        3, 4, 6, 7, 8, 10, 11, 12, 14, 15, 0, 1, 3, 4, 5, 6, 8, 9, 10, 11, 12, 14, 15, 0, 1, 2, 4,
        5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1,
        2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    ];

    #[test]
    fn indexed_vertical_groups_match_independent_oracle_boundaries() {
        for (source, destination, expected) in [
            (3, 2, &[0..1, 1..3][..]),
            (5, 3, &[0..1, 1..3, 3..5][..]),
            (17, 7, &[0..2, 2..4, 4..7, 7..9, 9..11, 11..14, 14..16][..]),
            (
                17,
                16,
                &[
                    0..1,
                    1..2,
                    2..3,
                    3..4,
                    4..5,
                    5..6,
                    6..7,
                    7..8,
                    8..10,
                    10..11,
                    11..12,
                    12..13,
                    13..14,
                    14..15,
                    15..16,
                    16..17,
                ][..],
            ),
            (
                17,
                18,
                &[
                    0..1,
                    1..2,
                    2..3,
                    3..4,
                    4..5,
                    5..6,
                    6..7,
                    7..8,
                    7..8,
                    8..9,
                    9..10,
                    10..11,
                    11..12,
                    12..13,
                    13..14,
                    14..15,
                    15..16,
                    16..17,
                ][..],
            ),
        ] {
            let plan = Indexed8VerticalScale::new(source, destination, 0..destination)
                .expect("captured vertical geometry is supported");
            assert_eq!(plan.groups(), expected);
        }

        for (source, destination, expected) in [
            (4, 1, &[0..4][..]),
            (8, 2, &[0..4, 4..8][..]),
            (6, 2, &[0..3, 3..6][..]),
        ] {
            let plan = Indexed8VerticalScale::new(source, destination, 0..destination).unwrap();
            assert_eq!(plan.groups(), expected);
        }
        for (source, factor) in [(34, 2), (51, 3)] {
            let expected: Vec<_> = (0..17)
                .map(|index| index * factor..index * factor + factor)
                .collect();
            let plan = Indexed8VerticalScale::new(source, 17, 0..17).unwrap();
            assert_eq!(plan.groups(), expected);
        }
    }

    #[test]
    fn indexed_vertical_groups_match_complete_captured_small_grid() {
        let mut cursor = 0;
        for source in 1..=16 {
            for destination in 1..=16 {
                let expected = &VERTICAL_GRID_SOURCE_ROWS[cursor..cursor + destination];
                cursor += destination;
                let plan = Indexed8VerticalScale::new(source, destination, 0..destination).unwrap();
                let selected: Vec<u8> = plan
                    .groups()
                    .iter()
                    .map(|group| u8::try_from(group.end - 1).unwrap())
                    .collect();
                assert_eq!(
                    selected, expected,
                    "source={source}, destination={destination}"
                );
            }
        }
        assert_eq!(cursor, VERTICAL_GRID_SOURCE_ROWS.len());
    }

    #[test]
    fn indexed_vertical_phase_holdouts_and_visible_slice_match_captures() {
        let shrink = Indexed8VerticalScale::new(257, 256, 0..256).unwrap();
        let shrink_rows: Vec<_> = shrink.groups().iter().map(|group| group.end - 1).collect();
        let expected_shrink: Vec<_> = (0..128).chain(129..257).collect();
        assert_eq!(shrink_rows, expected_shrink);
        let enlarge = Indexed8VerticalScale::new(256, 257, 0..257).unwrap();
        let enlarge_rows: Vec<_> = enlarge.groups().iter().map(|group| group.start).collect();
        let expected_enlarge: Vec<_> = (0..128).chain(127..256).collect();
        assert_eq!(enlarge_rows, expected_enlarge);

        let full = Indexed8VerticalScale::new(17, 7, 0..7).unwrap();
        let clipped = Indexed8VerticalScale::new(17, 7, 2..6).unwrap();
        assert_eq!(clipped.groups(), &full.groups()[2..6]);
        assert_eq!(clipped.source_range(), 4..14);
        for visible in [0..1, 3..4, 6..7] {
            let sliced = Indexed8VerticalScale::new(17, 7, visible.clone()).unwrap();
            assert_eq!(sliced.groups(), &full.groups()[visible]);
        }
        assert!(Indexed8VerticalScale::new(17, 7, 3..3)
            .unwrap()
            .source_range()
            .is_empty());
    }

    #[test]
    fn indexed_vertical_plan_has_checked_nonempty_groups_over_broad_domain() {
        for source in 1..=128 {
            for destination in 1..=128 {
                let plan = Indexed8VerticalScale::new(source, destination, 0..destination).unwrap();
                assert_eq!(plan.groups().len(), destination);
                assert!(plan.groups().iter().all(|group| !group.is_empty()));
                assert!(plan
                    .groups()
                    .windows(2)
                    .all(|pair| pair[0].start <= pair[1].start));
                assert!(plan.groups().iter().all(|group| group.end <= source));
            }
        }
        for (source, destination) in [
            (190, 1),
            (191, 1),
            (256, 257),
            (257, 256),
            (285, 2),
            (511, 3),
            (4097, 1),
            (5000, 3),
            (10_924, 1),
            (32_767, 2),
            (2, 32_767),
        ] {
            let plan = Indexed8VerticalScale::new(source, destination, 0..destination).unwrap();
            assert_eq!(plan.groups().len(), destination);
            assert!(plan
                .groups()
                .iter()
                .all(|group| !group.is_empty() && group.end <= source));
            assert!(plan.source_range().end <= source);
        }
        for (source, destination, visible) in [
            (0, 1, 0..1),
            (1, 0, 0..0),
            (i16::MAX as usize + 1, 1, 0..1),
            (1, i16::MAX as usize + 1, 0..1),
            (5, 3, std::ops::Range { start: 2, end: 1 }),
            (5, 3, 0..4),
        ] {
            assert!(Indexed8VerticalScale::new(source, destination, visible).is_none());
        }
    }

    #[test]
    fn indexed_vertical_groups_match_independent_source_row_walk() {
        for source in 1usize..=64 {
            for destination in 1usize..=64 {
                if source == destination {
                    continue;
                }
                let expected = if source > destination && source % destination == 0 {
                    let height = source / destination;
                    (0..destination)
                        .map(|index| index * height..(index + 1) * height)
                        .collect::<Vec<_>>()
                } else {
                    // This reference walks each source row once and emits all
                    // destination rows reached there, rather than advancing
                    // source rows on demand for each destination endpoint.
                    let mut error = -(i64::try_from(source).unwrap() / 2);
                    let mut endpoints = Vec::new();
                    for source_row in 0..source {
                        error += i64::try_from(destination).unwrap();
                        if error > 0 {
                            loop {
                                endpoints.push(source_row);
                                error -= i64::try_from(source).unwrap();
                                if error < 0 || endpoints.len() == destination {
                                    break;
                                }
                            }
                        }
                    }
                    if source > destination {
                        let mut start = 0;
                        endpoints
                            .into_iter()
                            .map(|endpoint| {
                                let group = start..endpoint + 1;
                                start = endpoint + 1;
                                group
                            })
                            .collect()
                    } else {
                        endpoints
                            .into_iter()
                            .map(|source_row| source_row..source_row + 1)
                            .collect()
                    }
                };
                let plan = Indexed8VerticalScale::new(source, destination, 0..destination).unwrap();
                assert_eq!(
                    plan.groups(),
                    expected,
                    "source={source}, destination={destination}"
                );
            }
        }
    }

    fn run(memory: &mut GuestAddressSpace, classic: bool, copy: RowCopy<'_>) -> RowCopyOutcome {
        if classic {
            let mut bus = MacMemoryBus::new(0x10000);
            bus.set_addressing_32_bit(true);
            bus.attach_guest_address_space(memory.shared_view());
            copy.execute(&mut bus)
        } else {
            copy.execute(memory)
        }
    }

    fn pixmap(base: u32, row_bytes: u32, depth: u32, bounds: [i32; 4]) -> BytePixmap {
        BytePixmap {
            base,
            row_bytes,
            depth,
            bounds,
        }
    }

    fn indexed_selection() -> Indexed8ScalingSelection {
        Indexed8ScalingSelection::from_adapter_facts(true, true, true, true, 0).unwrap()
    }

    #[derive(Default)]
    struct SparseMemory {
        bytes: std::collections::BTreeMap<u32, u8>,
        fail_read: Option<u32>,
        fail_write: Option<u32>,
        writes: Vec<u32>,
    }

    impl SparseMemory {
        fn insert(&mut self, address: u32, bytes: &[u8]) {
            for (offset, byte) in bytes.iter().copied().enumerate() {
                self.bytes.insert(address + offset as u32, byte);
            }
        }

        fn bytes(&self, address: u32, len: usize) -> Vec<u8> {
            (0..len)
                .map(|offset| self.bytes[&(address + offset as u32)])
                .collect()
        }
    }

    impl CopyBitsMemory for SparseMemory {
        fn read_copy_row(&mut self, address: u32, bytes: &mut [u8]) -> Option<()> {
            if self.fail_read == Some(address) {
                return None;
            }
            for (offset, byte) in bytes.iter_mut().enumerate() {
                *byte = *self.bytes.get(&address.checked_add(offset as u32)?)?;
            }
            Some(())
        }

        fn write_copy_row(&mut self, address: u32, bytes: &[u8]) -> Option<()> {
            if self.fail_write == Some(address) {
                return None;
            }
            self.writes.push(address);
            for (offset, byte) in bytes.iter().copied().enumerate() {
                self.bytes.insert(address.checked_add(offset as u32)?, byte);
            }
            Some(())
        }
    }

    #[test]
    fn indexed_vertical_executor_preserves_phase_and_avoids_discarded_rows_and_columns() {
        let mut memory = SparseMemory::default();
        // Only the source rows and columns needed by logical destination rows
        // 2..6 and columns 1..3 are mapped.
        for source_index in 4u32..14 {
            memory.insert(
                SOURCE + (source_index + 5) * 4 + 1,
                &[20 + source_index as u8, 40 + source_index as u8],
            );
        }
        memory.insert(DESTINATION, &[0xa5; 28]);
        let copy = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 4, 8, [0, 0, 30, 3]),
            destination: pixmap(DESTINATION, 4, 8, [0, 10, 7, 13]),
            source_rect: [5, 0, 22, 3],
            destination_rect: [0, 10, 7, 13],
            clip: [2, 11, 6, 13],
            palette: None,
        };
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut memory, Some(indexed_selection())),
            RowCopyOutcome::Completed
        );
        assert_eq!(
            memory.bytes(DESTINATION, 28),
            [
                0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 26, 46, 0xa5, 0xa5, 28, 48,
                0xa5, 0xa5, 30, 50, 0xa5, 0xa5, 33, 53, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5,
            ]
        );
    }

    #[test]
    fn indexed_vertical_executor_enlarges_by_repeating_captured_rows() {
        let mut memory = SparseMemory::default();
        memory.insert(SOURCE, &[10, 20, 30, 40, 50]);
        memory.insert(DESTINATION, &[0xa5; 14]);
        let copy = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 1, 8, [0, 0, 5, 1]),
            destination: pixmap(DESTINATION, 2, 8, [0, 0, 7, 1]),
            source_rect: [0, 0, 5, 1],
            destination_rect: [0, 0, 7, 1],
            clip: [0, 0, 7, 1],
            palette: None,
        };
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut memory, Some(indexed_selection())),
            RowCopyOutcome::Completed
        );
        assert_eq!(
            memory.bytes(DESTINATION, 14),
            [10, 0xa5, 10, 0xa5, 20, 0xa5, 30, 0xa5, 40, 0xa5, 40, 0xa5, 50, 0xa5]
        );
    }

    #[test]
    fn indexed_vertical_executor_snapshots_aliasing_rows_before_writes() {
        let mut memory = SparseMemory::default();
        memory.insert(SOURCE, &[1, 11, 4, 14, 3, 13, 8, 18, 2, 12]);
        let copy = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 2, 8, [0, 0, 5, 2]),
            destination: pixmap(SOURCE + 2, 2, 8, [0, 0, 3, 2]),
            source_rect: [0, 0, 5, 2],
            destination_rect: [0, 0, 3, 2],
            clip: [0, 0, 3, 2],
            palette: None,
        };
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut memory, Some(indexed_selection())),
            RowCopyOutcome::Completed
        );
        assert_eq!(memory.bytes(SOURCE + 2, 6), [1, 11, 4, 14, 8, 18]);

        let mut reverse = SparseMemory::default();
        reverse.insert(SOURCE, &[0xa5, 0xa5, 1, 11, 4, 14, 3, 13, 8, 18, 2, 12]);
        let copy = RowCopy {
            mode: 0,
            source: pixmap(SOURCE + 2, 2, 8, [0, 0, 5, 2]),
            destination: pixmap(SOURCE, 2, 8, [0, 0, 3, 2]),
            source_rect: [0, 0, 5, 2],
            destination_rect: [0, 0, 3, 2],
            clip: [0, 0, 3, 2],
            palette: None,
        };
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut reverse, Some(indexed_selection())),
            RowCopyOutcome::Completed
        );
        assert_eq!(reverse.bytes(SOURCE, 6), [1, 11, 4, 14, 8, 18]);

        let mut same_base = SparseMemory::default();
        same_base.insert(SOURCE, &[1, 11, 4, 14, 3, 13, 8, 18, 2, 12]);
        let reduction = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 2, 8, [0, 0, 5, 2]),
            destination: pixmap(SOURCE, 2, 8, [0, 0, 3, 2]),
            source_rect: [0, 0, 5, 2],
            destination_rect: [0, 0, 3, 2],
            clip: [0, 0, 3, 2],
            palette: None,
        };
        assert_eq!(
            reduction.execute_with_indexed8_scaling(&mut same_base, Some(indexed_selection())),
            RowCopyOutcome::Completed
        );
        assert_eq!(same_base.bytes(SOURCE, 6), [1, 11, 4, 14, 8, 18]);

        let mut same_base_enlarge = SparseMemory::default();
        same_base_enlarge.insert(
            SOURCE,
            &[
                10, 0xa5, 20, 0xa5, 30, 0xa5, 40, 0xa5, 50, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5,
            ],
        );
        let enlargement = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 2, 8, [0, 0, 5, 1]),
            destination: pixmap(SOURCE, 2, 8, [0, 0, 7, 1]),
            source_rect: [0, 0, 5, 1],
            destination_rect: [0, 0, 7, 1],
            clip: [0, 0, 7, 1],
            palette: None,
        };
        assert_eq!(
            enlargement
                .execute_with_indexed8_scaling(&mut same_base_enlarge, Some(indexed_selection()),),
            RowCopyOutcome::Completed
        );
        assert_eq!(
            same_base_enlarge.bytes(SOURCE, 14),
            [10, 0xa5, 10, 0xa5, 20, 0xa5, 30, 0xa5, 40, 0xa5, 40, 0xa5, 50, 0xa5]
        );
    }

    #[test]
    fn indexed_vertical_failures_preserve_prewrite_and_partial_row_contracts() {
        let request = || RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 2, 8, [0, 0, 5, 2]),
            destination: pixmap(DESTINATION, 2, 8, [0, 0, 3, 2]),
            source_rect: [0, 0, 5, 2],
            destination_rect: [0, 0, 3, 2],
            clip: [0, 0, 3, 2],
            palette: None,
        };

        let mut read_failure = SparseMemory::default();
        read_failure.insert(SOURCE, &[1, 11, 4, 14, 3, 13, 8, 18, 2, 12]);
        read_failure.insert(DESTINATION, &[0xa5; 6]);
        read_failure.fail_read = Some(SOURCE + 4);
        assert_eq!(
            request().execute_with_indexed8_scaling(&mut read_failure, Some(indexed_selection()),),
            RowCopyOutcome::ReadOrGeometryFailure
        );
        assert!(read_failure.writes.is_empty());
        assert_eq!(read_failure.bytes(DESTINATION, 6), [0xa5; 6]);

        let mut write_failure = SparseMemory::default();
        write_failure.insert(SOURCE, &[1, 11, 4, 14, 3, 13, 8, 18, 2, 12]);
        write_failure.insert(DESTINATION, &[0xa5; 6]);
        write_failure.fail_write = Some(DESTINATION + 2);
        assert_eq!(
            request().execute_with_indexed8_scaling(&mut write_failure, Some(indexed_selection()),),
            RowCopyOutcome::WriteFailure { rows_written: 1 }
        );
        assert_eq!(write_failure.writes, [DESTINATION]);
        assert_eq!(
            write_failure.bytes(DESTINATION, 6),
            [1, 11, 0xa5, 0xa5, 0xa5, 0xa5]
        );

        let mut first_write_failure = SparseMemory::default();
        first_write_failure.insert(SOURCE, &[1, 11, 4, 14, 3, 13, 8, 18, 2, 12]);
        first_write_failure.insert(DESTINATION, &[0xa5; 6]);
        first_write_failure.fail_write = Some(DESTINATION);
        assert_eq!(
            request().execute_with_indexed8_scaling(
                &mut first_write_failure,
                Some(indexed_selection()),
            ),
            RowCopyOutcome::WriteFailure { rows_written: 0 }
        );
        assert!(first_write_failure.writes.is_empty());
        assert_eq!(first_write_failure.bytes(DESTINATION, 6), [0xa5; 6]);
    }

    #[test]
    fn indexed_vertical_signed_source_height_noop_and_exclusions_do_not_access_memory() {
        struct NoAccess;
        impl CopyBitsMemory for NoAccess {
            fn read_copy_row(&mut self, _: u32, _: &mut [u8]) -> Option<()> {
                panic!("excluded vertical transfer reached source memory");
            }

            fn write_copy_row(&mut self, _: u32, _: &[u8]) -> Option<()> {
                panic!("excluded vertical transfer reached destination memory");
            }
        }

        let request = |source_bounds, source_rect, destination_rect, palette| RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 8, 8, source_bounds),
            destination: pixmap(DESTINATION, 8, 8, [0, 0, 8, 8]),
            source_rect,
            destination_rect,
            clip: [0, 0, 8, 8],
            palette,
        };
        assert_eq!(
            request([-1, 0, 32_767, 7], [-1, 0, 0, 7], [0, 0, 3, 7], None,)
                .execute_indexed8_vertical(&mut NoAccess, indexed_selection()),
            RowCopyOutcome::NoOp
        );
        assert_eq!(
            request([0, 0, 5, 7], [0, 0, 5, 7], [0, 0, 3, 6], None)
                .execute_indexed8_vertical(&mut NoAccess, indexed_selection()),
            RowCopyOutcome::Declined
        );
        assert_eq!(
            request([0, 0, 5, 7], [0, 0, 5, 7], [0, 0, 3, 7], Some(&[0; 256]))
                .execute_indexed8_vertical(&mut NoAccess, indexed_selection()),
            RowCopyOutcome::Declined
        );
        assert_eq!(
            request(
                [i16::MIN.into(), 0, i16::MAX.into(), 7],
                [0, 0, 5, 7],
                [0, 0, 3, 7],
                None,
            )
            .execute_indexed8_vertical(&mut NoAccess, indexed_selection()),
            RowCopyOutcome::Declined
        );
        assert_eq!(
            request(
                [i16::MIN.into(), 0, i16::MAX.into(), 7],
                [i16::MIN.into(), 0, 1, 7],
                [0, 0, 3, 7],
                None,
            )
            .execute_indexed8_vertical(&mut NoAccess, indexed_selection()),
            RowCopyOutcome::Declined
        );
    }

    #[test]
    fn indexed_vertical_signed_source_bounds_threshold_matches_capture() {
        let mut source = Vec::new();
        for row in 1..=17u8 {
            source.extend_from_slice(&[row * 10; 7]);
            source.push(0xa5);
        }
        let mut memory = SparseMemory::default();
        memory.insert(SOURCE, &source);
        memory.insert(DESTINATION, &[0xa5; 56]);
        let selected = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 8, 8, [-1, 0, 32_766, 7]),
            destination: pixmap(DESTINATION, 8, 8, [0, 0, 7, 7]),
            source_rect: [-1, 0, 16, 7],
            destination_rect: [0, 0, 7, 7],
            clip: [0, 0, 7, 7],
            palette: None,
        };
        assert_eq!(
            selected.execute_indexed8_vertical(&mut memory, indexed_selection()),
            RowCopyOutcome::Completed
        );
        let mut expected = Vec::new();
        for value in [20, 40, 70, 90, 110, 140, 160] {
            expected.extend_from_slice(&[value; 7]);
            expected.push(0xa5);
        }
        assert_eq!(memory.bytes(DESTINATION, 56), expected);

        struct NoAccess;
        impl CopyBitsMemory for NoAccess {
            fn read_copy_row(&mut self, _: u32, _: &mut [u8]) -> Option<()> {
                panic!("height-32768 no-op reached source memory");
            }

            fn write_copy_row(&mut self, _: u32, _: &[u8]) -> Option<()> {
                panic!("height-32768 no-op reached destination memory");
            }
        }
        let excluded = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 8, 8, [-1, 0, 32_767, 7]),
            destination: pixmap(DESTINATION, 8, 8, [0, 0, 7, 7]),
            source_rect: [-1, 0, 16, 7],
            destination_rect: [0, 0, 7, 7],
            clip: [0, 0, 7, 7],
            palette: None,
        };
        assert_eq!(
            excluded.execute_indexed8_vertical(&mut NoAccess, indexed_selection()),
            RowCopyOutcome::NoOp
        );
    }

    #[test]
    fn indexed_vertical_invalid_final_addresses_fail_before_memory_access() {
        struct NoAccess;
        impl CopyBitsMemory for NoAccess {
            fn read_copy_row(&mut self, _: u32, _: &mut [u8]) -> Option<()> {
                panic!("invalid vertical geometry reached source memory");
            }

            fn write_copy_row(&mut self, _: u32, _: &[u8]) -> Option<()> {
                panic!("invalid vertical geometry reached destination memory");
            }
        }

        let request = |source, destination| RowCopy {
            mode: 0,
            source: pixmap(source, 4, 8, [0, 0, 5, 4]),
            destination: pixmap(destination, 4, 8, [0, 0, 3, 4]),
            source_rect: [0, 0, 5, 4],
            destination_rect: [0, 0, 3, 4],
            clip: [0, 0, 3, 4],
            palette: None,
        };
        assert_eq!(
            request(u32::MAX - 3, DESTINATION)
                .execute_indexed8_vertical(&mut NoAccess, indexed_selection()),
            RowCopyOutcome::ReadOrGeometryFailure
        );
        assert_eq!(
            request(SOURCE, u32::MAX - 3)
                .execute_indexed8_vertical(&mut NoAccess, indexed_selection()),
            RowCopyOutcome::ReadOrGeometryFailure
        );
    }

    #[test]
    fn indexed_scaling_selection_requires_all_adapter_provenance() {
        assert!(Indexed8ScalingSelection::from_adapter_facts(true, true, true, true, 0).is_some());
        for facts in [
            (false, true, true, true, 0),
            (true, false, true, true, 0),
            (true, true, false, true, 0),
            (true, true, true, false, 0),
            (true, true, true, true, 0x40),
        ] {
            assert!(Indexed8ScalingSelection::from_adapter_facts(
                facts.0, facts.1, facts.2, facts.3, facts.4
            )
            .is_none());
        }
    }

    #[test]
    fn indexed_horizontal_raw_dither_flag_keeps_existing_unscaled_route() {
        let mut memory = SparseMemory::default();
        memory.insert(SOURCE, &[1, 2, 3, 0xaa]);
        memory.insert(DESTINATION, &[0xaa; 4]);
        let copy = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 4, 8, [0, 0, 1, 3]),
            destination: pixmap(DESTINATION, 4, 8, [0, 0, 1, 3]),
            source_rect: [0, 0, 1, 3],
            destination_rect: [0, 0, 1, 3],
            clip: [0, 0, 1, 3],
            palette: None,
        };
        let selection = Indexed8ScalingSelection::from_adapter_facts(true, true, true, true, 0x40);
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut memory, selection),
            RowCopyOutcome::Completed
        );
        assert_eq!(memory.bytes(DESTINATION, 4), [1, 2, 3, 0xaa]);
    }

    #[test]
    fn indexed_horizontal_global_clip_reads_only_final_physical_ranges() {
        let mut memory = SparseMemory::default();
        // The submitted row origins are -1 and 7. Clipping away destination
        // column zero makes the required physical starts 1 and 9, both valid.
        memory.insert(1, &[22, 23, 24, 25, 26]);
        memory.insert(9, &[32, 33, 34, 35, 36]);
        memory.insert(DESTINATION, &[0xaa; 8]);
        let copy = RowCopy {
            mode: 0,
            source: pixmap(1, 8, 8, [0, 8, 2, 13]),
            destination: pixmap(DESTINATION, 4, 8, [0, 20, 2, 23]),
            source_rect: [0, 6, 2, 13],
            destination_rect: [0, 20, 2, 23],
            clip: [0, 21, 2, 23],
            palette: None,
        };
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut memory, Some(indexed_selection())),
            RowCopyOutcome::Completed
        );
        assert_eq!(
            memory.bytes(DESTINATION, 8),
            [0xaa, 24, 26, 0xaa, 0xaa, 34, 36, 0xaa]
        );
    }

    #[test]
    fn indexed_horizontal_snapshots_all_aliasing_rows_before_writes() {
        let mut memory = SparseMemory::default();
        memory.insert(
            SOURCE,
            &[
                1, 9, 2, 3, 4, 0xaa, 0xaa, 0xaa, 5, 1, 6, 0, 7, 0xaa, 0xaa, 0xaa,
            ],
        );
        let copy = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 8, 8, [0, 0, 2, 5]),
            destination: pixmap(SOURCE + 8, 3, 8, [0, 0, 2, 3]),
            source_rect: [0, 0, 2, 5],
            destination_rect: [0, 0, 2, 3],
            clip: [0, 0, 2, 3],
            palette: None,
        };
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut memory, Some(indexed_selection())),
            RowCopyOutcome::Completed
        );
        assert_eq!(memory.bytes(SOURCE + 8, 6), [9, 2, 4, 5, 6, 7]);
    }

    #[test]
    fn indexed_horizontal_snapshots_declared_same_row_overlap() {
        let mut memory = SparseMemory::default();
        memory.insert(SOURCE, &[1, 9, 2, 3, 4, 0xaa, 0xaa, 0xaa]);
        let copy = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 8, 8, [0, 0, 1, 5]),
            destination: pixmap(SOURCE + 1, 3, 8, [0, 0, 1, 3]),
            source_rect: [0, 0, 1, 5],
            destination_rect: [0, 0, 1, 3],
            clip: [0, 0, 1, 3],
            palette: None,
        };
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut memory, Some(indexed_selection())),
            RowCopyOutcome::Completed
        );
        assert_eq!(memory.bytes(SOURCE, 5), [1, 9, 2, 4, 4]);
    }

    #[test]
    fn indexed_horizontal_snapshots_rounded_tail_overlap() {
        let mut memory = SparseMemory::default();
        let mut backing = vec![10; 381];
        backing[0] = 100;
        backing[190..380].fill(20);
        backing[190] = 80;
        backing[380] = 90;
        memory.insert(SOURCE, &backing);
        let copy = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 190, 8, [0, 0, 2, 190]),
            destination: pixmap(SOURCE + 190, 1, 8, [0, 0, 2, 1]),
            source_rect: [0, 0, 2, 190],
            destination_rect: [0, 0, 2, 1],
            clip: [0, 0, 2, 1],
            palette: None,
        };
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut memory, Some(indexed_selection())),
            RowCopyOutcome::Completed
        );
        assert_eq!(memory.bytes(SOURCE + 190, 2), [100, 90]);
    }

    #[test]
    fn indexed_horizontal_read_failure_is_prewrite_and_write_failure_is_partial() {
        let request = || RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 8, 8, [0, 0, 2, 5]),
            destination: pixmap(DESTINATION, 3, 8, [0, 0, 2, 3]),
            source_rect: [0, 0, 2, 5],
            destination_rect: [0, 0, 2, 3],
            clip: [0, 0, 2, 3],
            palette: None,
        };

        let mut read_failure = SparseMemory::default();
        read_failure.insert(SOURCE, &[1, 2, 3, 4, 5]);
        read_failure.insert(SOURCE + 8, &[6, 7, 8, 9, 10]);
        read_failure.insert(DESTINATION, &[0xaa; 6]);
        read_failure.fail_read = Some(SOURCE + 8);
        assert_eq!(
            request().execute_with_indexed8_scaling(&mut read_failure, Some(indexed_selection()),),
            RowCopyOutcome::ReadOrGeometryFailure
        );
        assert!(read_failure.writes.is_empty());
        assert_eq!(read_failure.bytes(DESTINATION, 6), [0xaa; 6]);

        let mut write_failure = SparseMemory::default();
        write_failure.insert(SOURCE, &[1, 2, 3, 4, 5]);
        write_failure.insert(SOURCE + 8, &[6, 7, 8, 9, 10]);
        write_failure.insert(DESTINATION, &[0xaa; 6]);
        write_failure.fail_write = Some(DESTINATION + 3);
        assert_eq!(
            request().execute_with_indexed8_scaling(&mut write_failure, Some(indexed_selection()),),
            RowCopyOutcome::WriteFailure { rows_written: 1 }
        );
        assert_eq!(write_failure.writes, [DESTINATION]);
        assert_eq!(
            write_failure.bytes(DESTINATION, 6),
            [2, 3, 5, 0xaa, 0xaa, 0xaa]
        );

        let mut first_write_failure = SparseMemory::default();
        first_write_failure.insert(SOURCE, &[1, 2, 3, 4, 5]);
        first_write_failure.insert(SOURCE + 8, &[6, 7, 8, 9, 10]);
        first_write_failure.insert(DESTINATION, &[0xaa; 6]);
        first_write_failure.fail_write = Some(DESTINATION);
        assert_eq!(
            request().execute_with_indexed8_scaling(
                &mut first_write_failure,
                Some(indexed_selection()),
            ),
            RowCopyOutcome::WriteFailure { rows_written: 0 }
        );
        assert!(first_write_failure.writes.is_empty());
        assert_eq!(first_write_failure.bytes(DESTINATION, 6), [0xaa; 6]);
    }

    #[test]
    fn indexed_horizontal_signed_source_height_is_noop_without_memory_access() {
        struct NoAccess;
        impl CopyBitsMemory for NoAccess {
            fn read_copy_row(&mut self, _: u32, _: &mut [u8]) -> Option<()> {
                panic!("signed-height no-op reached source memory");
            }

            fn write_copy_row(&mut self, _: u32, _: &[u8]) -> Option<()> {
                panic!("signed-height no-op reached destination memory");
            }
        }

        let copy = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 8, 8, [-1, 0, 32_767, 7]),
            destination: pixmap(DESTINATION, 3, 8, [0, 0, 1, 3]),
            source_rect: [-1, 0, 0, 7],
            destination_rect: [0, 0, 1, 3],
            clip: [0, 0, 1, 3],
            palette: None,
        };
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut NoAccess, Some(indexed_selection())),
            RowCopyOutcome::NoOp
        );
    }

    #[test]
    fn indexed_horizontal_wide_relative_origin_declines_without_memory_access() {
        struct NoAccess;
        impl CopyBitsMemory for NoAccess {
            fn read_copy_row(&mut self, _: u32, _: &mut [u8]) -> Option<()> {
                panic!("declined wide origin reached source memory");
            }

            fn write_copy_row(&mut self, _: u32, _: &[u8]) -> Option<()> {
                panic!("declined wide origin reached destination memory");
            }
        }

        let copy = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 8, 8, [0, i16::MIN.into(), 1, -32_760]),
            destination: pixmap(DESTINATION, 3, 8, [0, 0, 1, 3]),
            source_rect: [0, 1, 1, 6],
            destination_rect: [0, 0, 1, 3],
            clip: [0, 0, 1, 3],
            palette: None,
        };
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut NoAccess, Some(indexed_selection())),
            RowCopyOutcome::Declined
        );

        let tall_copy = RowCopy {
            mode: 0,
            source: pixmap(SOURCE, 8, 8, [-1, i16::MIN.into(), 32_767, -32_760]),
            destination: pixmap(DESTINATION, 3, 8, [0, 0, 1, 3]),
            source_rect: [-1, 1, 0, 6],
            destination_rect: [0, 0, 1, 3],
            clip: [0, 0, 1, 3],
            palette: None,
        };
        assert_eq!(
            tall_copy.execute_with_indexed8_scaling(&mut NoAccess, Some(indexed_selection())),
            RowCopyOutcome::Declined
        );
    }

    #[test]
    fn indexed_horizontal_invalid_final_range_fails_before_memory_access() {
        struct NoAccess;
        impl CopyBitsMemory for NoAccess {
            fn read_copy_row(&mut self, _: u32, _: &mut [u8]) -> Option<()> {
                panic!("invalid final range reached source memory");
            }

            fn write_copy_row(&mut self, _: u32, _: &[u8]) -> Option<()> {
                panic!("invalid final range reached destination memory");
            }
        }

        let copy = RowCopy {
            mode: 0,
            source: pixmap(u32::MAX - 1, 8, 8, [0, 0, 1, 5]),
            destination: pixmap(DESTINATION, 3, 8, [0, 0, 1, 3]),
            source_rect: [0, 0, 1, 5],
            destination_rect: [0, 0, 1, 3],
            clip: [0, 0, 1, 3],
            palette: None,
        };
        assert_eq!(
            copy.execute_with_indexed8_scaling(&mut NoAccess, Some(indexed_selection())),
            RowCopyOutcome::ReadOrGeometryFailure
        );
    }

    #[test]
    fn no_op_and_decline_are_distinct_prewrite_outcomes() {
        struct NoAccess;
        impl CopyBitsMemory for NoAccess {
            fn read_copy_row(&mut self, _: u32, _: &mut [u8]) -> Option<()> {
                panic!("prewrite outcome reached source memory");
            }

            fn write_copy_row(&mut self, _: u32, _: &[u8]) -> Option<()> {
                panic!("prewrite outcome reached destination memory");
            }
        }

        let request = |mode, source_rect, destination_rect, clip| RowCopy {
            mode,
            source: pixmap(SOURCE, 4, 8, [0, 0, 2, 4]),
            destination: pixmap(DESTINATION, 4, 8, [0, 0, 2, 4]),
            source_rect,
            destination_rect,
            clip,
            palette: None,
        };
        assert_eq!(
            request(0, [0, 0, 0, 4], [0, 0, 0, 4], [0, 0, 2, 4]).execute(&mut NoAccess),
            RowCopyOutcome::NoOp
        );
        assert_eq!(
            request(0, [0, 0, 2, 4], [0, 0, 2, 4], [3, 0, 4, 4]).execute(&mut NoAccess),
            RowCopyOutcome::NoOp
        );
        assert_eq!(
            request(1, [0, 0, 2, 4], [0, 0, 2, 4], [0, 0, 2, 4]).execute(&mut NoAccess),
            RowCopyOutcome::Declined
        );
        assert_eq!(
            request(0, [0, 0, 2, 4], [0, 0, 1, 4], [0, 0, 2, 4]).execute(&mut NoAccess),
            RowCopyOutcome::Declined
        );
    }

    #[test]
    fn clipped_offset_rows_preserve_padding_in_both_memory_views() {
        for classic in [false, true] {
            for depth in [8, 16, 24, 32] {
                let bytes = depth / 8;
                let stride = 4 * bytes + 3;
                let mut memory = GuestAddressSpace::new();
                let source: Vec<u8> = (0..stride * 3).map(|n| n as u8).collect();
                memory.add_region(SOURCE, source.clone());
                memory.add_region(DESTINATION, vec![0xAA; (stride * 3) as usize]);
                let copy = RowCopy {
                    mode: 0,
                    source: pixmap(SOURCE, stride, depth, [-2, -3, 1, 1]),
                    destination: pixmap(DESTINATION, stride, depth, [10, 20, 13, 24]),
                    source_rect: [-3, -4, 1, 1],
                    destination_rect: [9, 19, 13, 24],
                    clip: [11, 21, 13, 23],
                    palette: None,
                };
                assert_eq!(run(&mut memory, classic, copy), RowCopyOutcome::Completed);
                let mut expected = vec![0xAA; (stride * 3) as usize];
                for row in 1..3 {
                    let start = (row * stride + bytes) as usize;
                    let end = start + (2 * bytes) as usize;
                    expected[start..end].copy_from_slice(&source[start..end]);
                }
                let mut actual = vec![0; expected.len()];
                memory.read_bytes_into(DESTINATION, &mut actual).unwrap();
                assert_eq!(actual, expected, "classic={classic}, depth={depth}");
            }
        }
    }

    #[test]
    fn packed_rows_are_msb_first_and_preserve_edge_fields_and_padding() {
        for classic in [false, true] {
            for (depth, source_row, destination_row, expected_row, width) in [
                (
                    2,
                    &[0x1b, 0xe4, 0x91][..],
                    &[0x80, 0x01, 0x5a][..],
                    &[0x9b, 0xe5, 0x5a][..],
                    8,
                ),
                (
                    4,
                    &[0x01, 0x23, 0x45, 0x92][..],
                    &[0xa0, 0x00, 0x0b, 0x5a][..],
                    &[0xa1, 0x23, 0x4b, 0x5a][..],
                    6,
                ),
            ] {
                let stride = source_row.len() as u32;
                let mut memory = GuestAddressSpace::new();
                let mut source = source_row.repeat(2);
                *source.last_mut().unwrap() ^= 1;
                let mut destination = destination_row.repeat(2);
                *destination.last_mut().unwrap() ^= 1;
                memory.add_region(SOURCE, source);
                memory.add_region(DESTINATION, destination);
                assert_eq!(
                    run(
                        &mut memory,
                        classic,
                        RowCopy {
                            mode: 0,
                            source: pixmap(SOURCE, stride, depth, [-2, 10, 0, 10 + width]),
                            destination: pixmap(
                                DESTINATION,
                                stride,
                                depth,
                                [20, 30, 22, 30 + width],
                            ),
                            source_rect: [-2, 11, 0, 10 + width - 1],
                            destination_rect: [20, 31, 22, 30 + width - 1],
                            clip: [20, 31, 22, 30 + width - 1],
                            palette: None,
                        },
                    ),
                    RowCopyOutcome::Completed
                );
                let mut actual = vec![0; destination_row.len() * 2];
                memory.read_bytes_into(DESTINATION, &mut actual).unwrap();
                let mut expected = expected_row.repeat(2);
                *expected.last_mut().unwrap() ^= 1;
                assert_eq!(actual, expected, "classic={classic}, depth={depth}");
            }
        }
    }

    #[test]
    fn packed_rows_translate_unequal_source_and_destination_field_offsets() {
        for classic in [false, true] {
            for (depth, source, destination, expected, source_rect, destination_rect) in [
                (
                    2,
                    &[0x1b, 0xe4][..],
                    &[0x80, 0x01][..],
                    &[0x6f, 0x91][..],
                    [0, 1, 1, 7],
                    [0, 0, 1, 6],
                ),
                (
                    4,
                    &[0x01, 0x23, 0x45][..],
                    &[0xa0, 0x00, 0x0b][..],
                    &[0x12, 0x34, 0x0b][..],
                    [0, 1, 1, 5],
                    [0, 0, 1, 4],
                ),
            ] {
                let mut memory = GuestAddressSpace::new();
                memory.add_region(SOURCE, source.to_vec());
                memory.add_region(DESTINATION, destination.to_vec());
                assert_eq!(
                    run(
                        &mut memory,
                        classic,
                        RowCopy {
                            mode: 0,
                            source: pixmap(SOURCE, source.len() as u32, depth, [0, 0, 1, 8]),
                            destination: pixmap(
                                DESTINATION,
                                destination.len() as u32,
                                depth,
                                [0, 0, 1, 8],
                            ),
                            source_rect,
                            destination_rect,
                            clip: destination_rect,
                            palette: None,
                        },
                    ),
                    RowCopyOutcome::Completed
                );
                let mut actual = vec![0; destination.len()];
                memory.read_bytes_into(DESTINATION, &mut actual).unwrap();
                assert_eq!(actual, expected, "classic={classic}, depth={depth}");
            }
        }
    }

    #[test]
    fn packed_distinct_aliases_snapshot_later_source_rows() {
        for classic in [false, true] {
            let mut memory = GuestAddressSpace::new();
            let backing = crate::memory::bus::SharedRamRegion::from_owned_bytes(vec![
                0x1b, 0xe4, 0xaa, 0xe4, 0x1b, 0xbb, 0, 0, 0xcc,
            ]);
            // SAFETY: both aliases are accessed serially through one copy.
            unsafe {
                memory.add_shared_region(SOURCE, backing.clone());
                memory.add_shared_region(DESTINATION, backing);
            }
            assert_eq!(
                run(
                    &mut memory,
                    classic,
                    RowCopy {
                        mode: 0,
                        source: pixmap(SOURCE, 3, 2, [0, 0, 2, 8]),
                        destination: pixmap(DESTINATION + 3, 3, 2, [0, 0, 2, 8]),
                        source_rect: [0, 0, 2, 8],
                        destination_rect: [0, 0, 2, 8],
                        clip: [0, 0, 2, 8],
                        palette: None,
                    },
                ),
                RowCopyOutcome::Completed
            );
            let mut actual = [0; 9];
            memory.read_bytes_into(SOURCE, &mut actual).unwrap();
            assert_eq!(
                actual,
                [0x1b, 0xe4, 0xaa, 0x1b, 0xe4, 0xbb, 0xe4, 0x1b, 0xcc]
            );
        }
    }

    #[test]
    fn packed_source_failure_is_prewrite_and_later_refusal_is_row_atomic() {
        for classic in [false, true] {
            let request = || RowCopy {
                mode: 0,
                source: pixmap(SOURCE, 3, 2, [0, 0, 2, 8]),
                destination: pixmap(DESTINATION, 3, 2, [0, 0, 2, 8]),
                source_rect: [0, 1, 2, 7],
                destination_rect: [0, 1, 2, 7],
                clip: [0, 1, 2, 7],
                palette: None,
            };

            let mut missing_source = GuestAddressSpace::new();
            missing_source.add_region(SOURCE, vec![0x1b, 0xe4, 0xaa]);
            missing_source.add_region(DESTINATION, vec![0x80, 0x01, 0x5a, 0x81, 0x02, 0x5b]);
            assert_eq!(
                run(&mut missing_source, classic, request()),
                RowCopyOutcome::ReadOrGeometryFailure
            );
            let mut unchanged = [0; 6];
            missing_source
                .read_bytes_into(DESTINATION, &mut unchanged)
                .unwrap();
            assert_eq!(unchanged, [0x80, 0x01, 0x5a, 0x81, 0x02, 0x5b]);

            let mut protected_destination = GuestAddressSpace::new();
            protected_destination.add_region(SOURCE, vec![0x1b, 0xe4, 0xaa, 0xe4, 0x1b, 0xbb]);
            protected_destination.add_region(DESTINATION, vec![0x80, 0x01, 0x5a, 0x81, 0x02, 0x5b]);
            protected_destination.add_readonly_region(DESTINATION + 3, vec![0x81, 0x02]);
            assert_eq!(
                run(&mut protected_destination, classic, request()),
                RowCopyOutcome::WriteFailure { rows_written: 1 }
            );
            let mut actual = [0; 6];
            protected_destination
                .read_bytes_into(DESTINATION, &mut actual)
                .unwrap();
            assert_eq!(actual, [0x9b, 0xe5, 0x5a, 0x81, 0x02, 0x5b]);
        }
    }

    #[test]
    fn packed_destination_read_failure_precedes_all_publication() {
        for classic in [false, true] {
            let mut memory = GuestAddressSpace::new();
            memory.add_region(SOURCE, vec![0x1b, 0xe4, 0xaa, 0xe4, 0x1b, 0xbb]);
            memory.add_region(DESTINATION, vec![0x80, 0x01, 0x5a]);
            assert_eq!(
                run(
                    &mut memory,
                    classic,
                    RowCopy {
                        mode: 0,
                        source: pixmap(SOURCE, 3, 2, [0, 0, 2, 8]),
                        destination: pixmap(DESTINATION, 3, 2, [0, 0, 2, 8]),
                        source_rect: [0, 1, 2, 7],
                        destination_rect: [0, 1, 2, 7],
                        clip: [0, 1, 2, 7],
                        palette: None,
                    },
                ),
                RowCopyOutcome::ReadOrGeometryFailure
            );
            let mut actual = [0; 3];
            memory.read_bytes_into(DESTINATION, &mut actual).unwrap();
            assert_eq!(actual, [0x80, 0x01, 0x5a]);
        }
    }

    #[test]
    fn packed_stride_and_address_overflow_fail_before_memory_access() {
        struct NoAccess;
        impl CopyBitsMemory for NoAccess {
            fn read_copy_row(&mut self, _: u32, _: &mut [u8]) -> Option<()> {
                panic!("invalid packed geometry reached memory");
            }
            fn write_copy_row(&mut self, _: u32, _: &[u8]) -> Option<()> {
                panic!("invalid packed geometry reached memory");
            }
        }
        for source in [
            pixmap(SOURCE, 2, 4, [0, 0, 1, 6]),
            pixmap(u32::MAX, 3, 2, [0, 0, 1, 8]),
        ] {
            assert_eq!(
                RowCopy {
                    mode: 0,
                    source,
                    destination: pixmap(DESTINATION, 3, source.depth, source.bounds),
                    source_rect: source.bounds,
                    destination_rect: source.bounds,
                    clip: source.bounds,
                    palette: None,
                }
                .execute(&mut NoAccess),
                RowCopyOutcome::ReadOrGeometryFailure
            );
        }
    }

    #[test]
    fn packed_unmigrated_families_decline_before_memory_access() {
        struct NoAccess;
        impl CopyBitsMemory for NoAccess {
            fn read_copy_row(&mut self, _: u32, _: &mut [u8]) -> Option<()> {
                panic!("declined request reached memory");
            }
            fn write_copy_row(&mut self, _: u32, _: &[u8]) -> Option<()> {
                panic!("declined request reached memory");
            }
        }
        let palette = [0; 256];
        for (depth, destination_rect, palette) in [
            (1, [0, 0, 1, 8], None),
            (2, [0, 0, 1, 8], Some(&palette)),
            (4, [0, 0, 1, 4], None),
        ] {
            assert_eq!(
                RowCopy {
                    mode: 0,
                    source: pixmap(SOURCE, 2, depth, [0, 0, 1, 8]),
                    destination: pixmap(DESTINATION, 2, depth, [0, 0, 1, 8]),
                    source_rect: [0, 0, 1, 8],
                    destination_rect,
                    clip: [0, 0, 1, 8],
                    palette,
                }
                .execute(&mut NoAccess),
                RowCopyOutcome::Declined
            );
        }
    }

    #[test]
    fn overlapping_rows_snapshot_before_palette_mapping_and_writes() {
        for classic in [false, true] {
            for downward in [false, true] {
                let mut memory = GuestAddressSpace::new();
                memory.add_region(SOURCE, (0..16).collect());
                let palette = std::array::from_fn(|n| 255 - n as u8);
                let (source, destination) = if downward {
                    (SOURCE, SOURCE + 4)
                } else {
                    (SOURCE + 4, SOURCE)
                };
                assert_eq!(
                    run(
                        &mut memory,
                        classic,
                        RowCopy {
                            mode: 0,
                            source: pixmap(source, 4, 8, [0, 0, 3, 3]),
                            destination: pixmap(destination, 4, 8, [0, 0, 3, 3]),
                            source_rect: [0, 0, 3, 3],
                            destination_rect: [0, 0, 3, 3],
                            clip: [0, 0, 3, 3],
                            palette: Some(&palette),
                        }
                    ),
                    RowCopyOutcome::Completed
                );
                let mut expected: Vec<u8> = (0..16).collect();
                for row in 0..3 {
                    for x in 0..3 {
                        expected[(destination - SOURCE) as usize + row * 4 + x] =
                            255 - ((source - SOURCE) as usize + row * 4 + x) as u8;
                    }
                }
                let mut actual = vec![0; 16];
                memory.read_bytes_into(SOURCE, &mut actual).unwrap();
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn distinct_guest_aliases_snapshot_the_same_backing() {
        for classic in [false, true] {
            let mut memory = GuestAddressSpace::new();
            let backing = crate::memory::bus::SharedRamRegion::from_owned_bytes((0..16).collect());
            // SAFETY: this test accesses both aliases serially through one
            // operation; no borrowed byte slices survive a memory call.
            unsafe {
                memory.add_shared_region(SOURCE, backing.clone());
                memory.add_shared_region(DESTINATION, backing);
            }
            assert_eq!(
                run(
                    &mut memory,
                    classic,
                    RowCopy {
                        mode: 0,
                        source: pixmap(SOURCE, 4, 8, [0, 0, 3, 3]),
                        destination: pixmap(DESTINATION + 4, 4, 8, [0, 0, 3, 3]),
                        source_rect: [0, 0, 3, 3],
                        destination_rect: [0, 0, 3, 3],
                        clip: [0, 0, 3, 3],
                        palette: None,
                    }
                ),
                RowCopyOutcome::Completed
            );
            let mut actual = [0; 16];
            memory.read_bytes_into(SOURCE, &mut actual).unwrap();
            assert_eq!(actual, [0, 1, 2, 3, 0, 1, 2, 7, 4, 5, 6, 11, 8, 9, 10, 15]);
        }
    }

    #[test]
    fn overflowing_geometry_is_rejected_before_memory_access() {
        struct NoAccess;
        impl CopyBitsMemory for NoAccess {
            fn read_copy_row(&mut self, _: u32, _: &mut [u8]) -> Option<()> {
                panic!("invalid geometry reached source memory");
            }
            fn write_copy_row(&mut self, _: u32, _: &[u8]) -> Option<()> {
                panic!("invalid geometry reached destination memory");
            }
        }
        for (base, stride, bounds, rect) in [
            (u32::MAX - 1, 4, [0, 0, 2, 4], [0, 0, 2, 4]),
            (SOURCE, u32::MAX, [0, 0, 3, 4], [0, 0, 3, 4]),
            (
                SOURCE,
                4,
                [0, i32::MIN, 1, i32::MAX],
                [0, i32::MIN, 1, i32::MAX],
            ),
        ] {
            assert_eq!(
                RowCopy {
                    mode: 0,
                    source: pixmap(base, stride, 8, bounds),
                    destination: pixmap(DESTINATION, stride, 8, bounds),
                    source_rect: rect,
                    destination_rect: rect,
                    clip: rect,
                    palette: None,
                }
                .execute(&mut NoAccess),
                RowCopyOutcome::ReadOrGeometryFailure
            );
        }
    }

    #[test]
    fn source_hole_or_invalid_stride_never_writes_destination() {
        for classic in [false, true] {
            for bad_stride in [false, true] {
                let mut memory = GuestAddressSpace::new();
                memory.add_region(SOURCE, vec![7; if bad_stride { 8 } else { 4 }]);
                memory.add_region(DESTINATION, vec![0xAA; 8]);
                assert_eq!(
                    run(
                        &mut memory,
                        classic,
                        RowCopy {
                            mode: 0,
                            source: pixmap(SOURCE, if bad_stride { 3 } else { 4 }, 8, [0, 0, 2, 4]),
                            destination: pixmap(DESTINATION, 4, 8, [0, 0, 2, 4]),
                            source_rect: [0, 0, 2, 4],
                            destination_rect: [0, 0, 2, 4],
                            clip: [0, 0, 2, 4],
                            palette: None,
                        }
                    ),
                    RowCopyOutcome::ReadOrGeometryFailure
                );
                let mut actual = [0; 8];
                memory.read_bytes_into(DESTINATION, &mut actual).unwrap();
                assert_eq!(actual, [0xAA; 8]);
            }
        }
    }

    #[test]
    fn protected_later_row_preserves_that_row_after_prior_row_commits() {
        for classic in [false, true] {
            let mut memory = GuestAddressSpace::new();
            memory.add_region(SOURCE, vec![7; 8]);
            memory.add_region(DESTINATION, vec![0xAA; 8]);
            memory.add_readonly_region(DESTINATION + 6, vec![0xAA]);
            assert_eq!(
                run(
                    &mut memory,
                    classic,
                    RowCopy {
                        mode: 0,
                        source: pixmap(SOURCE, 4, 8, [0, 0, 2, 4]),
                        destination: pixmap(DESTINATION, 4, 8, [0, 0, 2, 4]),
                        source_rect: [0, 0, 2, 4],
                        destination_rect: [0, 0, 2, 4],
                        clip: [0, 0, 2, 4],
                        palette: None,
                    }
                ),
                RowCopyOutcome::WriteFailure { rows_written: 1 }
            );
            let mut actual = [0; 8];
            memory.read_bytes_into(DESTINATION, &mut actual).unwrap();
            assert_eq!(actual, [7, 7, 7, 7, 0xAA, 0xAA, 0xAA, 0xAA]);
        }
    }

    fn run_masked(
        memory: &mut GuestAddressSpace,
        classic: bool,
        copy: MaskedRowCopy<'_>,
    ) -> MaskedRowCopyOutcome {
        if classic {
            let mut bus = MacMemoryBus::new(0x10000);
            bus.set_addressing_32_bit(true);
            bus.attach_guest_address_space(memory.shared_view());
            copy.execute(&mut bus)
        } else {
            copy.execute(memory)
        }
    }

    #[test]
    fn masked_row_copy_matches_per_pixel_oracle_across_bit_phases_palettes_and_depths() {
        const MASK: u32 = 0x0300_0000;
        let palette = std::array::from_fn(|i| (255 - i) as u8);
        for classic in [false, true] {
            for depth in [8u32, 16] {
                for mapped in [false, true] {
                    if mapped && depth != 8 {
                        continue;
                    }
                    for mask_left_bit in [0i32, 1, 3, 7, 8, 11] {
                        let lanes = (depth / 8) as usize;
                        let width = 26i32;
                        let height = 4i32;
                        let src_stride = (width as usize + 5) * lanes;
                        let dst_stride = (width as usize + 7) * lanes;
                        let mask_stride = 8usize;

                        let src_init: Vec<u8> = (0..src_stride * (height as usize + 3))
                            .map(|i| (i * 53 + 17) as u8)
                            .collect();
                        let dst_init: Vec<u8> = (0..dst_stride * (height as usize + 3))
                            .map(|i| (i * 29 + 0x91) as u8)
                            .collect();
                        // Exercise all-zero bytes, all-one bytes, and mixed bit runs.
                        let mask_init: Vec<u8> = vec![
                            0x00, 0xff, 0b1011_0100, 0x00, 0xff, 0xaa, 0x55, 0x00,
                            0xff, 0x00, 0xff, 0b0110_1001, 0x00, 0x0f, 0xf0, 0x00,
                            0b1000_0001, 0x00, 0x00, 0xff, 0xff, 0b1100_0011, 0x00, 0x00,
                            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                            0xff, 0xaa, 0x00, 0xff, 0x55, 0x00, 0xff, 0x80,
                            0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0,
                        ];

                        let mut memory = GuestAddressSpace::new();
                        memory.add_region(SOURCE, src_init.clone());
                        memory.add_region(MASK, mask_init.clone());
                        memory.add_region(DESTINATION, dst_init.clone());

                        let src_bounds = [-2, -3, height + 1, width + 2];
                        let mask_bounds = [-1, -4, height + 2, 60];
                        let dst_bounds = [0, 0, height + 2, width + 4];
                        let src_rect = [-1, -2, height - 1, width - 2];
                        let mask_rect = [0, mask_left_bit - 4, height, mask_left_bit - 4 + width];
                        let dst_rect = [1, 2, height + 1, width + 2];
                        let clip = [1, 3, height, width + 1];

                        let outcome = run_masked(
                            &mut memory,
                            classic,
                            MaskedRowCopy {
                                source: pixmap(SOURCE, src_stride as u32, depth, src_bounds),
                                mask: pixmap(MASK, mask_stride as u32, 1, mask_bounds),
                                destination: pixmap(
                                    DESTINATION,
                                    dst_stride as u32,
                                    depth,
                                    dst_bounds,
                                ),
                                source_rect: src_rect,
                                mask_rect,
                                destination_rect: dst_rect,
                                clip,
                                palette: mapped.then_some(&palette),
                            },
                        );
                        assert_eq!(outcome, MaskedRowCopyOutcome::Completed { wrote_any: true });

                        let mut expected = dst_init.clone();
                        for dy in clip[0]..clip[2] {
                            let sy = src_rect[0] + (dy - dst_rect[0]);
                            let my = mask_rect[0] + (dy - dst_rect[0]);
                            for dx in clip[1]..clip[3] {
                                let sx = src_rect[1] + (dx - dst_rect[1]);
                                let mx = mask_rect[1] + (dx - dst_rect[1]);
                                let mbit = (mx - mask_bounds[1]) as usize;
                                let mbyte = (my - mask_bounds[0]) as usize * mask_stride + mbit / 8;
                                if mask_init[mbyte] & (0x80 >> (mbit & 7)) == 0 {
                                    continue;
                                }
                                let s_off = (sy - src_bounds[0]) as usize * src_stride
                                    + (sx - src_bounds[1]) as usize * lanes;
                                let d_off = (dy - dst_bounds[0]) as usize * dst_stride
                                    + (dx - dst_bounds[1]) as usize * lanes;
                                for lane in 0..lanes {
                                    let mut b = src_init[s_off + lane];
                                    if mapped {
                                        b = palette[b as usize];
                                    }
                                    expected[d_off + lane] = b;
                                }
                            }
                        }

                        let mut actual = vec![0; dst_init.len()];
                        memory.read_bytes_into(DESTINATION, &mut actual).unwrap();
                        assert_eq!(
                            actual, expected,
                            "classic={classic} depth={depth} mapped={mapped} bit={mask_left_bit}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn masked_row_copy_handles_empty_masks_declines_aliases_and_commits_partial_readonly_runs() {
        const MASK: u32 = 0x0300_0000;
        for classic in [false, true] {
            let mut memory = GuestAddressSpace::new();
            memory.add_region(SOURCE, vec![9; 16]);
            memory.add_region(MASK, vec![0; 8]);
            memory.add_region(DESTINATION, vec![0x5a; 16]);
            assert_eq!(
                run_masked(
                    &mut memory,
                    classic,
                    MaskedRowCopy {
                        source: pixmap(SOURCE, 4, 8, [0, 0, 4, 4]),
                        mask: pixmap(MASK, 2, 1, [0, 0, 4, 4]),
                        destination: pixmap(DESTINATION, 4, 8, [0, 0, 4, 4]),
                        source_rect: [0, 0, 4, 4],
                        mask_rect: [0, 0, 4, 4],
                        destination_rect: [0, 0, 4, 4],
                        clip: [0, 0, 4, 4],
                        palette: None,
                    },
                ),
                MaskedRowCopyOutcome::Completed { wrote_any: false }
            );

            // Aliasing source/destination or mask/destination declines without writing.
            for (src_base, mask_base) in [(DESTINATION, MASK), (SOURCE, DESTINATION)] {
                assert_eq!(
                    run_masked(
                        &mut memory,
                        classic,
                        MaskedRowCopy {
                            source: pixmap(src_base, 4, 8, [0, 0, 4, 4]),
                            mask: pixmap(mask_base, 2, 1, [0, 0, 4, 4]),
                            destination: pixmap(DESTINATION, 4, 8, [0, 0, 4, 4]),
                            source_rect: [0, 0, 4, 4],
                            mask_rect: [0, 0, 4, 4],
                            destination_rect: [0, 0, 4, 4],
                            clip: [0, 0, 4, 4],
                            palette: None,
                        },
                    ),
                    MaskedRowCopyOutcome::Declined
                );
            }

            // Unmapped second source row declines before touching row 0.
            let mut partial = GuestAddressSpace::new();
            partial.add_region(SOURCE, vec![7; 4]);
            partial.add_region(MASK, vec![0xff; 4]);
            partial.add_region(DESTINATION, vec![0xaa; 8]);
            assert_eq!(
                run_masked(
                    &mut partial,
                    classic,
                    MaskedRowCopy {
                        source: pixmap(SOURCE, 4, 8, [0, 0, 2, 4]),
                        mask: pixmap(MASK, 2, 1, [0, 0, 2, 4]),
                        destination: pixmap(DESTINATION, 4, 8, [0, 0, 2, 4]),
                        source_rect: [0, 0, 2, 4],
                        mask_rect: [0, 0, 2, 4],
                        destination_rect: [0, 0, 2, 4],
                        clip: [0, 0, 2, 4],
                        palette: None,
                    },
                ),
                MaskedRowCopyOutcome::Declined
            );
            let mut untouched = [0; 8];
            partial.read_bytes_into(DESTINATION, &mut untouched).unwrap();
            assert_eq!(untouched, [0xaa; 8]);

            // Read-only byte mid-run on row 1 commits row 0 and the writable prefix of row 1.
            let mut ro = GuestAddressSpace::new();
            ro.add_region(SOURCE, vec![1, 2, 3, 4, 5, 6, 7, 8]);
            ro.add_region(MASK, vec![0xf0, 0xf0]);
            ro.add_region(DESTINATION, vec![0xaa; 8]);
            ro.add_readonly_region(DESTINATION + 6, vec![0xaa]);
            assert_eq!(
                run_masked(
                    &mut ro,
                    classic,
                    MaskedRowCopy {
                        source: pixmap(SOURCE, 4, 8, [0, 0, 2, 4]),
                        mask: pixmap(MASK, 1, 1, [0, 0, 2, 4]),
                        destination: pixmap(DESTINATION, 4, 8, [0, 0, 2, 4]),
                        source_rect: [0, 0, 2, 4],
                        mask_rect: [0, 0, 2, 4],
                        destination_rect: [0, 0, 2, 4],
                        clip: [0, 0, 2, 4],
                        palette: None,
                    },
                ),
                if classic {
                    MaskedRowCopyOutcome::Completed { wrote_any: true }
                } else {
                    MaskedRowCopyOutcome::WriteFailure { rows_completed: 1 }
                }
            );
            let mut committed = [0; 8];
            ro.read_bytes_into(DESTINATION, &mut committed).unwrap();
            let last = if classic { 8 } else { 0xaa };
            assert_eq!(committed, [1, 2, 3, 4, 5, 6, 0xaa, last]);
        }
    }

    #[test]
    fn clipped_row_spans_match_per_pixel_oracle_across_holes_aliases_palettes_and_depths() {
        let clip_rows = vec![
            vec![0, 12],
            vec![0, 3, 7, 12],
            vec![2, 5, 8, 11],
            vec![],
            vec![1, 10],
        ];
        let palette: [u8; 256] = std::array::from_fn(|i| 255 - i as u8);
        for depth in [8u32, 16, 32] {
            let lanes = (depth / 8) as usize;
            let row_bytes = (14 * lanes + 4) as u32;
            let buf_len = row_bytes as usize * 8;
            for use_palette in [false, true] {
                if use_palette && depth != 8 {
                    continue;
                }
                for alias_shift in [None, Some((1i32, 2i32))] {
                    let initial: Vec<u8> =
                        (0..buf_len).map(|i| ((i * 53 + 19) & 0xff) as u8).collect();
                    let src_base = 0x10_0000u32;
                    let dst_base = if alias_shift.is_some() {
                        src_base
                    } else {
                        0x18_0000u32
                    };
                    let [dt, dl] = alias_shift.map_or([0, 0], |(dy, dx)| [dy, dx]);
                    let src_rect = [0, 0, 5, 12];
                    let dst_rect = [dt, dl, dt + 5, dl + 12];
                    let band_top = dt;
                    let shifted_rows: Vec<Vec<i16>> = clip_rows
                        .iter()
                        .map(|r| r.iter().map(|&x| x + dl as i16).collect())
                        .collect();

                    let mut expected = initial.clone();
                    let mut dst_init: Vec<u8> =
                        (0..buf_len).map(|i| ((i * 97 + 0x5a) & 0xff) as u8).collect();
                    let oracle_buf = if alias_shift.is_some() {
                        &mut expected
                    } else {
                        &mut dst_init
                    };
                    for row in 0..5i32 {
                        let dy = dt + row;
                        let intervals = &shifted_rows[row as usize];
                        for col in 0..12i32 {
                            let dx = dl + col;
                            let covered = intervals
                                .chunks_exact(2)
                                .any(|p| dx >= i32::from(p[0]) && dx < i32::from(p[1]));
                            if !covered {
                                continue;
                            }
                            let s_off = row as usize * row_bytes as usize + col as usize * lanes;
                            let d_off = dy as usize * row_bytes as usize + dx as usize * lanes;
                            for b in 0..lanes {
                                let mut byte = initial[s_off + b];
                                if use_palette {
                                    byte = palette[byte as usize];
                                }
                                oracle_buf[d_off + b] = byte;
                            }
                        }
                    }
                    let expected_bytes = oracle_buf.clone();

                    let mut ppc = GuestAddressSpace::new();
                    ppc.add_region(src_base, initial.clone());
                    if alias_shift.is_none() {
                        ppc.add_region(dst_base, (0..buf_len).map(|i| ((i * 97 + 0x5a) & 0xff) as u8).collect());
                    }
                    assert_eq!(
                        RowCopy {
                            mode: 0,
                            source: pixmap(src_base, row_bytes, depth, [0, 0, 8, 14]),
                            destination: pixmap(dst_base, row_bytes, depth, [0, 0, 8, 14]),
                            source_rect: src_rect,
                            destination_rect: dst_rect,
                            clip: dst_rect,
                            palette: use_palette.then_some(&palette),
                        }
                        .execute_clipped_rows(&mut ppc, Some((band_top, &shifted_rows))),
                        RowCopyOutcome::Completed
                    );
                    let mut actual_ppc = vec![0u8; buf_len];
                    ppc.read_bytes_into(dst_base, &mut actual_ppc).unwrap();
                    assert_eq!(actual_ppc, expected_bytes, "ppc depth={depth} pal={use_palette} alias={alias_shift:?}");

                    let mut bus = MacMemoryBus::new(0x40_0000);
                    bus.write_bytes(src_base, &initial);
                    if alias_shift.is_none() {
                        let init_dst: Vec<u8> =
                            (0..buf_len).map(|i| ((i * 97 + 0x5a) & 0xff) as u8).collect();
                        bus.write_bytes(dst_base, &init_dst);
                    }
                    assert_eq!(
                        RowCopy {
                            mode: 0,
                            source: pixmap(src_base, row_bytes, depth, [0, 0, 8, 14]),
                            destination: pixmap(dst_base, row_bytes, depth, [0, 0, 8, 14]),
                            source_rect: src_rect,
                            destination_rect: dst_rect,
                            clip: dst_rect,
                            palette: use_palette.then_some(&palette),
                        }
                        .execute_clipped_rows(&mut bus, Some((band_top, &shifted_rows))),
                        RowCopyOutcome::Completed
                    );
                    let mut actual_bus = vec![0u8; buf_len];
                    bus.read_bytes_into(dst_base, &mut actual_bus);
                    assert_eq!(actual_bus, expected_bytes, "m68k depth={depth} pal={use_palette} alias={alias_shift:?}");
                }
            }
        }

        // Empty covered intervals return NoOp without touching memory.
        let mut ppc = GuestAddressSpace::new();
        assert_eq!(
            RowCopy {
                mode: 0,
                source: pixmap(SOURCE, 8, 8, [0, 0, 2, 8]),
                destination: pixmap(DESTINATION, 8, 8, [0, 0, 2, 8]),
                source_rect: [0, 2, 2, 6],
                destination_rect: [0, 2, 2, 6],
                clip: [0, 2, 2, 6],
                palette: None,
            }
            .execute_clipped_rows(&mut ppc, Some((0, &[vec![0, 2, 6, 8], vec![]]))),
            RowCopyOutcome::NoOp
        );
    }

    #[test]
    fn row_copy_scratch_reuses_high_water_length_across_large_small_large_copies() {
        {
            let mut large = RowCopyScratch::take(2048);
            assert_eq!(large.as_slice().len(), 2048);
            large.as_mut_slice().fill(0xAA);
        }
        {
            let mut small = RowCopyScratch::take(32);
            assert_eq!(small.as_slice().len(), 32);
            assert!(small.buf.len() >= 2048, "small take must retain high-water buf.len()");
            small.as_mut_slice().fill(0x55);
        }
        {
            let large_again = RowCopyScratch::take(2048);
            assert_eq!(large_again.as_slice().len(), 2048);
            assert!(large_again.buf.len() >= 2048);
            let vec = large_again.into_vec();
            assert_eq!(vec.len(), 2048);
        }
    }
}
