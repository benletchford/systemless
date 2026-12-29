//! Pixel storage for classic OpenGL drawables. Coordinates at this boundary use
//! OpenGL's lower-left origin; QuickDraw's guest framebuffer uses the upper-left.

#![allow(dead_code)]

use super::classic_gl::gpu::{self, ClassicGlGpuBatch};
use super::{PpcFrontBuffer, PpcSectionMem};
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_DRAWABLE_PIXELS: usize = 4096 * 4096;
const MAX_DEFERRED_DEPTH_BATCHES: usize = 32;
const MAX_DEFERRED_DEPTH_VERTICES: usize = 65_536;
const MAX_RETAINED_PRESENT_SCRATCH_BYTES: usize = 4 * 1024 * 1024;
static NEXT_FRAMEBUFFER_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_COLOR_PLANE_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static PRESENT_SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassicGlColorBuffer {
    Front,
    Back,
}

/// State used by `glClear`. `scissor` is in lower-left OpenGL coordinates.
/// See OpenGL 1.2.1, sections 4.1.2 and 4.2.2-4.2.3.
/// <https://registry.khronos.org/OpenGL/specs/gl/glspec121.pdf>
#[derive(Debug, Clone, Copy)]
pub struct ClassicGlClear {
    pub color: Option<(ClassicGlColorBuffer, [u8; 4])>,
    pub color_mask: [bool; 4],
    pub depth: Option<f32>,
    pub depth_mask: bool,
    pub stencil: Option<u8>,
    pub stencil_mask: u8,
    pub scissor: Option<(i32, i32, u32, u32)>,
}

#[derive(Debug)]
pub struct ClassicGlFramebuffer {
    id: u64,
    front_color_id: u64,
    front_color_revision: u64,
    back_color_id: u64,
    back_color_revision: u64,
    depth_revision: u64,
    pub(crate) deferred_depth: Vec<ClassicGlGpuBatch>,
    width: usize,
    height: usize,
    front: Vec<[u8; 4]>,
    back: Option<Vec<[u8; 4]>>,
    depth: Vec<f32>,
    stencil: Vec<u8>,
}

impl Clone for ClassicGlFramebuffer {
    fn clone(&self) -> Self {
        let mut copy = Self {
            id: NEXT_FRAMEBUFFER_ID.fetch_add(1, Ordering::Relaxed),
            front_color_id: NEXT_COLOR_PLANE_ID.fetch_add(1, Ordering::Relaxed),
            front_color_revision: self.front_color_revision,
            back_color_id: NEXT_COLOR_PLANE_ID.fetch_add(1, Ordering::Relaxed),
            back_color_revision: self.back_color_revision,
            depth_revision: self.depth_revision,
            deferred_depth: Vec::new(),
            width: self.width,
            height: self.height,
            front: self.front.clone(),
            back: self.back.clone(),
            depth: self.depth.clone(),
            stencil: self.stencil.clone(),
        };
        for batch in &self.deferred_depth {
            gpu::replay_depth_on_cpu(batch, &mut copy);
        }
        copy
    }
}

impl ClassicGlFramebuffer {
    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn color_plane_state(&self, buffer: ClassicGlColorBuffer) -> (u64, u64) {
        match buffer {
            ClassicGlColorBuffer::Front => (self.front_color_id, self.front_color_revision),
            ClassicGlColorBuffer::Back => (self.back_color_id, self.back_color_revision),
        }
    }

    pub fn depth_revision(&self) -> u64 {
        self.depth_revision
    }

    pub(crate) fn depth_cpu_stale(&self) -> bool {
        !self.deferred_depth.is_empty()
    }

    pub(crate) fn can_defer_depth_batch(&self, vertices: usize, replaces_queue: bool) -> bool {
        if replaces_queue {
            return vertices <= MAX_DEFERRED_DEPTH_VERTICES;
        }
        if self.deferred_depth.len() >= MAX_DEFERRED_DEPTH_BATCHES {
            return false;
        }
        let queued_vertices: usize = self
            .deferred_depth
            .iter()
            .map(|batch| batch.vertices.len())
            .sum();
        queued_vertices.saturating_add(vertices) <= MAX_DEFERRED_DEPTH_VERTICES
    }

    pub(crate) fn depth_mut(&mut self) -> &mut [f32] {
        &mut self.depth
    }

    pub fn width(&self) -> u32 {
        self.width as u32
    }

    pub fn height(&self) -> u32 {
        self.height as u32
    }

    pub fn new(width: u32, height: u32, double_buffered: bool) -> Option<Self> {
        let (width, height) = (usize::try_from(width).ok()?, usize::try_from(height).ok()?);
        let len = width.checked_mul(height)?;
        if len == 0 || len > MAX_DRAWABLE_PIXELS {
            return None;
        }
        let color = vec![[0, 0, 0, 0]; len];
        Some(Self {
            id: NEXT_FRAMEBUFFER_ID.fetch_add(1, Ordering::Relaxed),
            front_color_id: NEXT_COLOR_PLANE_ID.fetch_add(1, Ordering::Relaxed),
            front_color_revision: 1,
            back_color_id: NEXT_COLOR_PLANE_ID.fetch_add(1, Ordering::Relaxed),
            back_color_revision: 1,
            depth_revision: 1,
            deferred_depth: Vec::new(),
            width,
            height,
            front: color.clone(),
            back: double_buffered.then_some(color),
            depth: vec![1.0; len],
            stencil: vec![0; len],
        })
    }

    fn color(&self, buffer: ClassicGlColorBuffer) -> Option<&[[u8; 4]]> {
        match buffer {
            ClassicGlColorBuffer::Front => Some(&self.front),
            ClassicGlColorBuffer::Back => self.back.as_deref(),
        }
    }

    fn color_mut(&mut self, buffer: ClassicGlColorBuffer) -> Option<&mut [[u8; 4]]> {
        match buffer {
            ClassicGlColorBuffer::Front => Some(&mut self.front),
            ClassicGlColorBuffer::Back => self.back.as_deref_mut(),
        }
    }

    fn index(&self, x: u32, y: u32) -> Option<usize> {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        (x < self.width && y < self.height).then(|| y * self.width + x)
    }

    pub(crate) fn bump_color_revision(&mut self, buffer: ClassicGlColorBuffer) -> u64 {
        let rev = match buffer {
            ClassicGlColorBuffer::Front => &mut self.front_color_revision,
            ClassicGlColorBuffer::Back => &mut self.back_color_revision,
        };
        *rev = rev.wrapping_add(1);
        *rev
    }

    pub fn clear_color(&mut self, buffer: ClassicGlColorBuffer, rgba: [u8; 4]) -> bool {
        let Some(pixels) = self.color_mut(buffer) else {
            return false;
        };
        pixels.fill(rgba);
        self.bump_color_revision(buffer);
        true
    }

    pub fn clear(&mut self, clear: ClassicGlClear) -> bool {
        if let Some((buffer, _)) = clear.color {
            if self.color(buffer).is_none() {
                return false;
            }
        }
        let (left, bottom, right, top) = match clear.scissor {
            Some((x, y, width, height)) => (
                i64::from(x).clamp(0, self.width as i64) as usize,
                i64::from(y).clamp(0, self.height as i64) as usize,
                (i64::from(x) + i64::from(width)).clamp(0, self.width as i64) as usize,
                (i64::from(y) + i64::from(height)).clamp(0, self.height as i64) as usize,
            ),
            None => (0, 0, self.width, self.height),
        };
        for y in bottom..top {
            for x in left..right {
                let index = y * self.width + x;
                if let Some((buffer, rgba)) = clear.color {
                    let pixel = &mut self.color_mut(buffer).expect("buffer checked above")[index];
                    for component in 0..4 {
                        if clear.color_mask[component] {
                            pixel[component] = rgba[component];
                        }
                    }
                }
                if let Some(depth) = clear.depth {
                    if clear.depth_mask {
                        self.depth[index] = depth.clamp(0.0, 1.0);
                    }
                }
                if let Some(stencil) = clear.stencil {
                    let old = self.stencil[index];
                    self.stencil[index] =
                        (old & !clear.stencil_mask) | (stencil & clear.stencil_mask);
                }
            }
        }
        if left < right && bottom < top {
            if let Some((buffer, _)) = clear.color {
                if clear.color_mask.iter().any(|&m| m) {
                    self.bump_color_revision(buffer);
                }
            }
            if clear.depth.is_some() && clear.depth_mask {
                self.depth_revision = self.depth_revision.wrapping_add(1);
                if left == 0 && bottom == 0 && right == self.width && top == self.height {
                    self.deferred_depth.clear();
                }
            }
        }
        true
    }

    pub fn depth_at(&self, x: u32, y: u32) -> Option<f32> {
        self.depth.get(self.index(x, y)?).copied()
    }

    pub fn stencil_at(&self, x: u32, y: u32) -> Option<u8> {
        self.stencil.get(self.index(x, y)?).copied()
    }

    pub fn pixel(&self, buffer: ClassicGlColorBuffer, x: u32, y: u32) -> Option<[u8; 4]> {
        self.color(buffer)?.get(self.index(x, y)?).copied()
    }

    pub fn set_pixel(
        &mut self,
        buffer: ClassicGlColorBuffer,
        x: u32,
        y: u32,
        rgba: [u8; 4],
    ) -> bool {
        let Some(index) = self.index(x, y) else {
            return false;
        };
        let Some(pixel) = self
            .color_mut(buffer)
            .and_then(|pixels| pixels.get_mut(index))
        else {
            return false;
        };
        *pixel = rgba;
        self.bump_color_revision(buffer);
        true
    }

    /// Copies the entire pixel rectangle in OpenGL's bottom-up row order.
    pub fn read_rgba(
        &self,
        buffer: ClassicGlColorBuffer,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    ) -> Option<Vec<u8>> {
        let end_x = x.checked_add(width)?;
        let end_y = y.checked_add(height)?;
        if usize::try_from(end_x).ok()? > self.width || usize::try_from(end_y).ok()? > self.height {
            return None;
        }
        let len = usize::try_from(width.checked_mul(height)?.checked_mul(4)?).ok()?;
        let mut result = Vec::with_capacity(len);
        for row in y..end_y {
            for col in x..end_x {
                result.extend_from_slice(&self.pixel(buffer, col, row)?);
            }
        }
        Some(result)
    }

    /// Presents a completed color buffer to a 16-bit QuickDraw RGB555 surface.
    /// The guest rows are top-down and big-endian.
    pub fn present_rgb555(
        &self,
        buffer: ClassicGlColorBuffer,
        memory: &mut PpcSectionMem,
        surface: PpcFrontBuffer,
    ) -> bool {
        if surface.depth != 16
            || usize::try_from(surface.width).ok() != Some(self.width)
            || usize::try_from(surface.height).ok() != Some(self.height)
            || surface.row_bytes < surface.width.saturating_mul(2)
        {
            return false;
        }
        let Some(pixels) = self.color(buffer) else {
            return false;
        };
        let row_bytes = self.width * 2;
        let contiguous = surface.row_bytes as usize == row_bytes;
        PRESENT_SCRATCH.with(|scratch| {
            let mut buf = scratch.borrow_mut();
            let result = if contiguous {
                let total_bytes = row_bytes * self.height;
                if u64::from(surface.base_addr)
                    .checked_add(total_bytes as u64)
                    .is_none_or(|end| end > (1u64 << 32))
                {
                    return false;
                }
                buf.resize(total_bytes, 0);
                for guest_y in 0..self.height {
                    let source_y = self.height - guest_y - 1;
                    let src = &pixels[source_y * self.width..(source_y + 1) * self.width];
                    let dst = &mut buf[guest_y * row_bytes..(guest_y + 1) * row_bytes];
                    pack_rgba8_to_rgb555_be_row(src, dst);
                }
                memory.write_bytes(surface.base_addr, &buf).is_some()
            } else {
                buf.resize(row_bytes, 0);
                let mut ok = true;
                for guest_y in 0..self.height {
                    let source_y = self.height - guest_y - 1;
                    let src = &pixels[source_y * self.width..(source_y + 1) * self.width];
                    pack_rgba8_to_rgb555_be_row(src, &mut buf);
                    let Some(address) = u32::try_from(guest_y)
                        .ok()
                        .and_then(|y| y.checked_mul(surface.row_bytes))
                        .and_then(|offset| surface.base_addr.checked_add(offset))
                    else {
                        ok = false;
                        break;
                    };
                    if memory.write_bytes(address, &buf).is_none() {
                        ok = false;
                        break;
                    }
                }
                ok
            };
            if buf.capacity() > MAX_RETAINED_PRESENT_SCRATCH_BYTES {
                buf.clear();
                buf.shrink_to(MAX_RETAINED_PRESENT_SCRATCH_BYTES);
            }
            result
        })
    }

    /// Mutable views of one color buffer with the shared depth and stencil
    /// planes, for the CPU rasterizer.
    pub fn raster_target(
        &mut self,
        buffer: ClassicGlColorBuffer,
    ) -> Option<super::classic_gl::RasterTarget<'_>> {
        self.bump_color_revision(buffer);
        self.depth_revision = self.depth_revision.wrapping_add(1);
        self.gpu_target_mut(buffer)
    }

    /// Mutable views of one color buffer and shared depth plane for host GPU
    /// readback without marking depth as CPU-modified.
    pub(crate) fn gpu_target_mut(
        &mut self,
        buffer: ClassicGlColorBuffer,
    ) -> Option<super::classic_gl::RasterTarget<'_>> {
        let (width, height) = (self.width, self.height);
        let color = match buffer {
            ClassicGlColorBuffer::Front => &mut self.front,
            ClassicGlColorBuffer::Back => self.back.as_mut()?,
        };
        Some(super::classic_gl::RasterTarget {
            width,
            height,
            color,
            depth: &mut self.depth,
            stencil: &mut self.stencil,
        })
    }

    pub(crate) fn bump_depth_revision(&mut self) -> u64 {
        self.depth_revision = self.depth_revision.wrapping_add(1);
        self.depth_revision
    }

    /// Presents a completed color buffer to a 16-bit RGB555 or 32-bit
    /// xRGB8888 QuickDraw surface of the same size.
    pub fn present(
        &self,
        buffer: ClassicGlColorBuffer,
        memory: &mut PpcSectionMem,
        surface: PpcFrontBuffer,
    ) -> bool {
        match surface.depth {
            16 => self.present_rgb555(buffer, memory, surface),
            32 => self.present_xrgb8888(buffer, memory, surface),
            _ => false,
        }
    }

    fn present_xrgb8888(
        &self,
        buffer: ClassicGlColorBuffer,
        memory: &mut PpcSectionMem,
        surface: PpcFrontBuffer,
    ) -> bool {
        if usize::try_from(surface.width).ok() != Some(self.width)
            || usize::try_from(surface.height).ok() != Some(self.height)
            || surface.row_bytes < surface.width.saturating_mul(4)
        {
            return false;
        }
        let Some(pixels) = self.color(buffer) else {
            return false;
        };
        let row_bytes = self.width * 4;
        let contiguous = surface.row_bytes as usize == row_bytes;
        PRESENT_SCRATCH.with(|scratch| {
            let mut buf = scratch.borrow_mut();
            let result = if contiguous {
                let total_bytes = row_bytes * self.height;
                if u64::from(surface.base_addr)
                    .checked_add(total_bytes as u64)
                    .is_none_or(|end| end > (1u64 << 32))
                {
                    return false;
                }
                buf.resize(total_bytes, 0);
                for guest_y in 0..self.height {
                    let source_y = self.height - guest_y - 1;
                    let src = &pixels[source_y * self.width..(source_y + 1) * self.width];
                    let dst = &mut buf[guest_y * row_bytes..(guest_y + 1) * row_bytes];
                    pack_rgba8_to_xrgb8888_row(src, dst);
                }
                memory.write_bytes(surface.base_addr, &buf).is_some()
            } else {
                buf.resize(row_bytes, 0);
                let mut ok = true;
                for guest_y in 0..self.height {
                    let source_y = self.height - guest_y - 1;
                    let src = &pixels[source_y * self.width..(source_y + 1) * self.width];
                    pack_rgba8_to_xrgb8888_row(src, &mut buf);
                    let Some(address) = u32::try_from(guest_y)
                        .ok()
                        .and_then(|y| y.checked_mul(surface.row_bytes))
                        .and_then(|offset| surface.base_addr.checked_add(offset))
                    else {
                        ok = false;
                        break;
                    };
                    if memory.write_bytes(address, &buf).is_none() {
                        ok = false;
                        break;
                    }
                }
                ok
            };
            if buf.capacity() > MAX_RETAINED_PRESENT_SCRATCH_BYTES {
                buf.clear();
                buf.shrink_to(MAX_RETAINED_PRESENT_SCRATCH_BYTES);
            }
            result
        })
    }

    pub fn swap(&mut self) -> bool {
        let Some(back) = self.back.as_mut() else {
            return false;
        };
        std::mem::swap(&mut self.front, back);
        std::mem::swap(&mut self.front_color_id, &mut self.back_color_id);
        std::mem::swap(
            &mut self.front_color_revision,
            &mut self.back_color_revision,
        );
        true
    }
}

#[inline]
fn pack_rgba8_to_rgb555_be_row(src: &[[u8; 4]], dst: &mut [u8]) {
    for (out, &[r, g, b, _]) in dst.chunks_exact_mut(2).zip(src) {
        let rgb555 = (u16::from(r >> 3) << 10) | (u16::from(g >> 3) << 5) | u16::from(b >> 3);
        out[0] = (rgb555 >> 8) as u8;
        out[1] = rgb555 as u8;
    }
}

#[inline]
fn pack_rgba8_to_xrgb8888_row(src: &[[u8; 4]], dst: &mut [u8]) {
    for (out, &[r, g, b, _]) in dst.chunks_exact_mut(4).zip(src) {
        out[0] = 0;
        out[1] = r;
        out[2] = g;
        out[3] = b;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ppc::PpcMemory;

    #[test]
    fn back_buffer_clear_readback_and_swap() {
        let mut frame = ClassicGlFramebuffer::new(2, 2, true).unwrap();
        assert!(frame.clear_color(ClassicGlColorBuffer::Back, [255, 32, 0, 255]));
        assert_eq!(
            frame.read_rgba(ClassicGlColorBuffer::Back, 0, 0, 2, 1),
            Some(vec![255, 32, 0, 255, 255, 32, 0, 255])
        );
        assert_eq!(frame.pixel(ClassicGlColorBuffer::Front, 0, 0), Some([0; 4]));
        assert!(frame.swap());
        assert_eq!(
            frame.pixel(ClassicGlColorBuffer::Front, 0, 0),
            Some([255, 32, 0, 255])
        );
    }

    #[test]
    fn clear_respects_scissor_and_write_masks() {
        let mut frame = ClassicGlFramebuffer::new(3, 2, true).unwrap();
        assert!(frame.clear_color(ClassicGlColorBuffer::Back, [10, 20, 30, 40]));
        assert!(frame.clear(ClassicGlClear {
            color: Some((ClassicGlColorBuffer::Back, [1, 2, 3, 4])),
            color_mask: [true, false, true, false],
            depth: Some(0.25),
            depth_mask: true,
            stencil: Some(0xf0),
            stencil_mask: 0x0f,
            scissor: Some((1, 0, 1, 1)),
        }));
        assert_eq!(
            frame.pixel(ClassicGlColorBuffer::Back, 1, 0),
            Some([1, 20, 3, 40])
        );
        assert_eq!(
            frame.pixel(ClassicGlColorBuffer::Back, 0, 0),
            Some([10, 20, 30, 40])
        );
        assert_eq!(
            frame.pixel(ClassicGlColorBuffer::Back, 1, 1),
            Some([10, 20, 30, 40])
        );
        assert_eq!(frame.depth_at(1, 0), Some(0.25));
        assert_eq!(frame.depth_at(1, 1), Some(1.0));
        assert_eq!(frame.stencil_at(1, 0), Some(0));
        assert!(frame.clear(ClassicGlClear {
            color: None,
            color_mask: [false; 4],
            depth: Some(0.5),
            depth_mask: false,
            stencil: Some(0x0a),
            stencil_mask: 0x0f,
            scissor: Some((-1, 0, 2, 1)),
        }));
        assert_eq!(frame.depth_at(0, 0), Some(1.0));
        assert_eq!(frame.stencil_at(0, 0), Some(0x0a));
        assert_eq!(frame.stencil_at(1, 0), Some(0));
    }

    #[test]
    fn presenting_flips_rows_and_writes_big_endian_rgb555() {
        let mut frame = ClassicGlFramebuffer::new(1, 2, false).unwrap();
        assert!(frame.set_pixel(ClassicGlColorBuffer::Front, 0, 0, [255, 0, 0, 255]));
        assert!(frame.set_pixel(ClassicGlColorBuffer::Front, 0, 1, [0, 255, 0, 255]));
        let mut memory = PpcSectionMem::new();
        memory.add_region(0x1000, vec![0; 4]);
        let surface = PpcFrontBuffer {
            base_addr: 0x1000,
            row_bytes: 2,
            width: 1,
            height: 2,
            depth: 16,
        };
        assert!(frame.present_rgb555(ClassicGlColorBuffer::Front, &mut memory, surface));
        assert_eq!(memory.read_u16_be(0x1000), Some(0x03e0));
        assert_eq!(memory.read_u16_be(0x1002), Some(0x7c00));
    }

    #[test]
    fn readback_uses_lower_left_origin_and_checks_bounds() {
        let mut frame = ClassicGlFramebuffer::new(2, 2, false).unwrap();
        assert!(frame.set_pixel(ClassicGlColorBuffer::Front, 0, 0, [1, 2, 3, 4]));
        assert!(frame.set_pixel(ClassicGlColorBuffer::Front, 0, 1, [5, 6, 7, 8]));
        assert_eq!(
            frame.read_rgba(ClassicGlColorBuffer::Front, 0, 0, 1, 2),
            Some(vec![1, 2, 3, 4, 5, 6, 7, 8])
        );
        assert_eq!(
            frame.read_rgba(ClassicGlColorBuffer::Front, 1, 1, 2, 1),
            None
        );
        assert!(!frame.swap());
        assert!(ClassicGlFramebuffer::new(4097, 4097, true).is_none());
    }

    #[test]
    fn presenting_rgb555_and_xrgb8888_matches_between_contiguous_and_padded_rows() {
        let mut frame = ClassicGlFramebuffer::new(2, 2, false).unwrap();
        assert!(frame.set_pixel(ClassicGlColorBuffer::Front, 0, 0, [255, 8, 16, 128]));
        assert!(frame.set_pixel(ClassicGlColorBuffer::Front, 1, 0, [32, 240, 48, 255]));
        assert!(frame.set_pixel(ClassicGlColorBuffer::Front, 0, 1, [64, 96, 248, 0]));
        assert!(frame.set_pixel(ClassicGlColorBuffer::Front, 1, 1, [120, 180, 210, 99]));

        for (depth, bpp) in [(16u32, 2u32), (32u32, 4u32)] {
            let mut mem_contig = PpcSectionMem::new();
            mem_contig.add_region(0x1000, vec![0xAA; (2 * 2 * bpp) as usize]);
            let mut mem_padded = PpcSectionMem::new();
            let padded_stride = 2 * bpp + 4;
            mem_padded.add_region(0x1000, vec![0xAA; (2 * padded_stride) as usize]);

            assert!(frame.present(
                ClassicGlColorBuffer::Front,
                &mut mem_contig,
                PpcFrontBuffer {
                    base_addr: 0x1000,
                    row_bytes: 2 * bpp,
                    width: 2,
                    height: 2,
                    depth,
                },
            ));
            assert!(frame.present(
                ClassicGlColorBuffer::Front,
                &mut mem_padded,
                PpcFrontBuffer {
                    base_addr: 0x1000,
                    row_bytes: padded_stride,
                    width: 2,
                    height: 2,
                    depth,
                },
            ));
            for y in 0..2u32 {
                let row_len = (2 * bpp) as u32;
                let a: Vec<u8> = (0..row_len)
                    .map(|i| mem_contig.read_u8(0x1000 + y * (2 * bpp) + i).unwrap())
                    .collect();
                let b: Vec<u8> = (0..row_len)
                    .map(|i| mem_padded.read_u8(0x1000 + y * padded_stride + i).unwrap())
                    .collect();
                assert_eq!(a, b, "depth={depth} row={y}");
            }
        }
    }

    #[test]
    fn depth_replay_budget_applies_to_replacement_batches() {
        let mut fb = ClassicGlFramebuffer::new(1, 1, true).unwrap();
        let limit = MAX_DEFERRED_DEPTH_VERTICES;
        assert!(!fb.can_defer_depth_batch(limit + 1, true));
        assert!(fb.can_defer_depth_batch(limit, true));
        for _ in 0..MAX_DEFERRED_DEPTH_BATCHES {
            fb.deferred_depth.push(ClassicGlGpuBatch::default());
        }
        assert!(!fb.can_defer_depth_batch(1, false));
        assert!(fb.can_defer_depth_batch(limit, true));
        assert!(!fb.can_defer_depth_batch(limit + 1, true));
    }
}
