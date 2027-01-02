//! PowerPC QuickDraw 2D drawing primitives, text rendering, PixMap access, and blit transfers.

#[path = "quickdraw_gpu_blit.rs"]
mod gpu_blit;

use super::graphics::*;
use super::regions::*;
use super::*;

pub(crate) fn ppc_sync_gworld_pen(memory: &mut PpcSectionMem, current_gworld: u32, h: i16, v: i16) {
    if current_gworld == 0
        || !ppc_memory_can_write_bytes(memory, current_gworld + PPC_CGRAF_PORT_PN_LOC_OFFSET, 4)
    {
        return;
    }
    let _ = memory.write_u16_be(current_gworld + PPC_CGRAF_PORT_PN_LOC_OFFSET, v as u16);
    let _ = memory.write_u16_be(current_gworld + PPC_CGRAF_PORT_PN_LOC_OFFSET + 2, h as u16);
}

pub(crate) fn ppc_gworld_pen(memory: &mut PpcSectionMem, current_gworld: u32) -> Option<(i16, i16)> {
    if current_gworld == 0 {
        return None;
    }
    let v = memory.read_u16_be(current_gworld.checked_add(PPC_CGRAF_PORT_PN_LOC_OFFSET)?)? as i16;
    let h = memory.read_u16_be(
        current_gworld
            .checked_add(PPC_CGRAF_PORT_PN_LOC_OFFSET)?
            .checked_add(2)?,
    )? as i16;
    Some((h, v))
}

pub(crate) fn ppc_set_pen_size(cpu: &PpcCpu, memory: &mut PpcSectionMem, current_gworld: u32) {
    if current_gworld == 0
        || !ppc_memory_can_write_bytes(memory, current_gworld + PPC_CGRAF_PORT_PN_SIZE_OFFSET, 4)
    {
        return;
    }
    // Inside Macintosh: Imaging With QuickDraw (1994), p. 3-20: PenSize's
    // parameters are horizontal width then vertical height, while Point fields
    // are stored vertical first.
    let _ = memory.write_u16_be(
        current_gworld + PPC_CGRAF_PORT_PN_SIZE_OFFSET,
        cpu.gpr[4] as u16,
    );
    let _ = memory.write_u16_be(
        current_gworld + PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2,
        cpu.gpr[3] as u16,
    );
}

pub(crate) fn ppc_set_pen_normal(memory: &mut PpcSectionMem, current_gworld: u32) {
    if current_gworld == 0
        || !ppc_memory_can_write_bytes(memory, current_gworld + PPC_CGRAF_PORT_PN_SIZE_OFFSET, 6)
    {
        return;
    }
    // Imaging With QuickDraw (1994), p. 3-23: PenNormal restores a 1x1
    // black pen in patCopy mode without changing its location.
    let _ = memory.write_u16_be(current_gworld + PPC_CGRAF_PORT_PN_SIZE_OFFSET, 1);
    let _ = memory.write_u16_be(current_gworld + PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2, 1);
    let _ = memory.write_u16_be(
        current_gworld + PPC_CGRAF_PORT_PN_MODE_OFFSET,
        PPC_QD_PEN_MODE_PAT_COPY as u16,
    );
    if memory
        .read_u16_be(current_gworld + 6)
        .is_some_and(|v| v & 0xc000 == 0xc000)
    {
        let _ = memory.write_u32_be(current_gworld + 58, 0);
    } else {
        // A basic GrafPort holds pnPat itself at +58.
        let _ = memory.write_bytes(current_gworld + 58, &[0xff; 8]);
    }
}

/// `pnLoc`, `pnSize` and `pnMode`, the part of PenState every port stores
/// contiguously at the same offsets.
const PPC_PEN_STATE_HEADER_SIZE: u32 = 10;
const PPC_PEN_STATE_SIZE: u32 = PPC_PEN_STATE_HEADER_SIZE + 8;
const PPC_PORT_PN_PAT_OFFSET: u32 = PPC_CGRAF_PORT_PN_MODE_OFFSET + 2;

fn ppc_port_is_color(memory: &mut PpcSectionMem, port: u32) -> bool {
    memory
        .read_u16_be(port.wrapping_add(6))
        .is_some_and(|version| version & 0xc000 == 0xc000)
}

/// PenState.pnPat for a colour port, whose bytes at +58 are the pnPixPat and
/// fillPixPat handles rather than a pattern: pat1Data of the installed PixPat
/// (Imaging With QuickDraw (1994), p. 4-58), or the bit pattern from PenPat.
fn ppc_color_port_pen_pattern(
    memory: &mut PpcSectionMem,
    port: u32,
    bit_pattern: [u8; 8],
) -> [u8; 8] {
    let mut pattern = [0u8; 8];
    let installed = memory
        .read_u32_be(port.wrapping_add(PPC_PORT_PN_PAT_OFFSET))
        .filter(|handle| *handle != 0)
        .and_then(|handle| memory.read_u32_be(handle))
        .filter(|record| *record != 0)
        .and_then(|record| {
            memory.read_bytes_into(
                record.wrapping_add(crate::quickdraw::PIXPAT_PAT1_DATA_OFFSET),
                &mut pattern,
            )
        });
    if installed.is_some() {
        pattern
    } else {
        bit_pattern
    }
}

/// The bit pattern Paint operations use in `port`: a basic GrafPort's
/// pnPat, or the pattern of a colour port's pnPixPat, which PenPat installs
/// there (black when the port has none). Imaging With QuickDraw (1994),
/// p. 3-47.
pub(crate) fn ppc_port_pen_pattern(memory: &mut PpcSectionMem, port: u32) -> [u8; 8] {
    if port == 0 {
        return [0xff; 8];
    }
    if ppc_port_is_color(memory, port) {
        return ppc_color_port_pen_pattern(memory, port, [0xff; 8]);
    }
    let mut pattern = [0u8; 8];
    match memory.read_bytes_into(port.wrapping_add(PPC_PORT_PN_PAT_OFFSET), &mut pattern) {
        Some(_) => pattern,
        None => [0xff; 8],
    }
}

/// Install `pattern` as `port`'s pen pattern, as PenPat does: a basic
/// GrafPort holds it in pnPat, and a colour port gets a PixPat handle for it
/// in pnPixPat (Imaging With QuickDraw (1994), pp. 3-47 and 4-23). The
/// PixPat is Systemless's own, one per port (`owned`), and later patterns in
/// that port reuse it. A caller's handle that PenPixPat installed is
/// replaced, not written to. Without memory for a PixPat the port is left
/// with none, which paints black.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_install_port_pen_pattern(
    memory: &mut PpcSectionMem,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    heap_cursor: &mut u32,
    last_mem_error: &mut i16,
    owned: &mut HashMap<u32, u32>,
    port: u32,
    pattern: [u8; 8],
) {
    if port == 0 {
        return;
    }
    let field = port.wrapping_add(PPC_PORT_PN_PAT_OFFSET);
    if !ppc_port_is_color(memory, port) {
        let _ = memory.write_bytes(field, &pattern);
        return;
    }
    let reusable = owned
        .get(&port)
        .copied()
        .filter(|&handle| memory.read_u32_be(handle).is_some_and(|record| record != 0));
    let handle = if let Some(handle) = reusable {
        handle
    } else {
        let handle = process_memory_manager.new_native_handle(
            memory,
            crate::quickdraw::PIXPAT_RECORD_SIZE,
            true,
        );
        ppc_apply_process_native_allocator(
            process_memory_manager,
            memory,
            heap_cursor,
            last_mem_error,
        );
        if handle != 0 {
            owned.insert(port, handle);
        }
        handle
    };
    let record = match handle {
        0 => 0,
        handle => memory.read_u32_be(handle).unwrap_or(0),
    };
    if record == 0 {
        return;
    }
    let _ = memory.write_u16_be(record, 0);
    let _ = memory.write_bytes(
        record.wrapping_add(crate::quickdraw::PIXPAT_PAT1_DATA_OFFSET),
        &pattern,
    );
    let _ = memory.write_u32_be(field, handle);
}

pub(crate) fn ppc_get_pen_state(memory: &mut PpcSectionMem, current_gworld: u32, state_ptr: u32) {
    let pen = current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_LOC_OFFSET);
    let size = if ppc_port_is_color(memory, current_gworld) {
        PPC_PEN_STATE_HEADER_SIZE
    } else {
        PPC_PEN_STATE_SIZE
    };
    let Some(mut bytes) = ppc_memory_read_bytes(memory, pen, size) else {
        return;
    };
    if size == PPC_PEN_STATE_HEADER_SIZE {
        bytes.extend_from_slice(&ppc_port_pen_pattern(memory, current_gworld));
    }
    if ppc_memory_can_write_bytes(memory, state_ptr, PPC_PEN_STATE_SIZE) {
        let _ = memory.write_bytes(state_ptr, &bytes);
    }
}

/// The pen values SetPenState installed that the dispatcher also holds outside
/// the port.
pub(crate) struct PpcRestoredPen {
    pub(crate) location: (i16, i16),
    pub(crate) pattern: [u8; 8],
}

pub(crate) fn ppc_set_pen_state(
    memory: &mut PpcSectionMem,
    current_gworld: u32,
    state_ptr: u32,
) -> Option<PpcRestoredPen> {
    if state_ptr == 0 {
        return None;
    }
    let bytes = ppc_memory_read_bytes(memory, state_ptr, PPC_PEN_STATE_SIZE)?;
    let pen = current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_LOC_OFFSET);
    // Imaging With QuickDraw (1994), pp. 3-37 and 3-43--3-44: PenState is
    // pnLoc, pnSize, pnMode and an 8-byte pnPat, 18 bytes in all. Only a basic
    // GrafPort stores it contiguously. A colour port has the pnPixPat and
    // fillPixPat handles where pnPat would be, so the caller installs its
    // pattern as PenPat does (`ppc_install_port_pen_pattern`), leaving the
    // fill pattern untouched.
    let color_port = ppc_port_is_color(memory, current_gworld);
    let size = if color_port {
        PPC_PEN_STATE_HEADER_SIZE
    } else {
        PPC_PEN_STATE_SIZE
    };
    if !ppc_memory_can_write_bytes(memory, pen, size) {
        return None;
    }
    memory.write_bytes(pen, &bytes[..size as usize])?;
    let mut pattern = [0u8; 8];
    pattern.copy_from_slice(&bytes[PPC_PEN_STATE_HEADER_SIZE as usize..]);
    Some(PpcRestoredPen {
        location: (
            i16::from_be_bytes([bytes[2], bytes[3]]),
            i16::from_be_bytes([bytes[0], bytes[1]]),
        ),
        pattern,
    })
}

pub(crate) fn ppc_sync_gworld_text(
    memory: &mut PpcSectionMem,
    current_gworld: u32,
    text_mode: i16,
    text_size: i16,
) {
    if current_gworld == 0
        || !ppc_memory_can_write_bytes(memory, current_gworld + PPC_CGRAF_PORT_TX_MODE_OFFSET, 4)
    {
        return;
    }
    let _ = memory.write_u16_be(
        current_gworld + PPC_CGRAF_PORT_TX_MODE_OFFSET,
        text_mode as u16,
    );
    let _ = memory.write_u16_be(
        current_gworld + PPC_CGRAF_PORT_TX_SIZE_OFFSET,
        text_size as u16,
    );
}

pub(crate) fn ppc_line_to(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    from: (i16, i16),
    to: (i16, i16),
    color: PpcRgbColor,
    explicit_index: Option<u8>,
) -> bool {
    ppc_line_to_with_mode(
        memory,
        gworlds,
        current_gworld,
        from,
        to,
        color,
        explicit_index,
        color,
        PPC_QD_PEN_MODE_PAT_COPY as u16,
    )
}

/// Draws a line with a pattern transfer mode (patCopy..notPatBic, 8..15)
/// and the solid pen pattern. Imaging With QuickDraw (1994), pp. 3-5 and
/// 3-21: LineTo draws with the port's pnMode. Where the pattern is set,
/// patOr paints the foreground, patXor inverts the destination and patBic
/// paints the background; the notPat modes act where it is clear. So a
/// patXor caret drawn twice restores the destination, as on the 68K path
/// (`apply_boolean_row_8`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_line_to_with_mode(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    from: (i16, i16),
    to: (i16, i16),
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    back_color: PpcRgbColor,
    pen_mode: u16,
) -> bool {
    let boolean_mode = pen_mode & 7;
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    if memory
        .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_VIS_OFFSET))
        .is_some_and(|visibility| (visibility as i16) < 0)
    {
        return false;
    }
    let front_buffer = surface.front_buffer;
    if !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return false;
    }
    let Some(color_pixel) =
        ppc_quickdraw_surface_fore_pixel(memory, surface, color, explicit_index)
    else {
        return false;
    };
    let clip_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));

    let (x0, y0) = surface.local_point((i32::from(from.0), i32::from(from.1)));
    let (x1, y1) = surface.local_point((i32::from(to.0), i32::from(to.1)));
    let pen_height = i32::from(
        memory
            .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET))
            .unwrap_or(1),
    );
    let pen_width = i32::from(
        memory
            .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2))
            .unwrap_or(1),
    );
    if boolean_mode != 0 {
        if boolean_mode > 4 {
            // notPatOr, notPatXor and notPatBic leave the destination alone
            // under a solid pen.
            return false;
        }
        let back_pixel = ppc_quickdraw_surface_color_pixel(memory, surface, back_color);
        // The pen covers some pixels more than once; collect them so each
        // destination pixel is combined with the pen exactly once.
        let mut pixels = std::collections::BTreeSet::new();
        ppc_visit_line_centers((x0, y0), (x1, y1), |x: i32, y: i32| {
            for py in y..y.saturating_add(pen_height) {
                for px in x..x.saturating_add(pen_width) {
                    pixels.insert((py, px));
                }
            }
        });
        let mut wrote = false;
        for (py, px) in pixels {
            if !ppc_local_point_in_port_regions(
                surface,
                (px, py),
                vis_storage.as_deref(),
                clip_storage.as_deref(),
            ) {
                continue;
            }
            let Some(destination) = ppc_quickdraw_read_pixel(memory, front_buffer, (px, py))
            else {
                continue;
            };
            let pixel = match boolean_mode {
                1 => color_pixel,
                2 => !destination & ppc_pen_pixel_value_mask(front_buffer.depth),
                _ => match back_pixel {
                    Some(pixel) => pixel,
                    None => continue,
                },
            };
            wrote |= ppc_quickdraw_write_raw_pixel(memory, front_buffer, (px, py), pixel);
        }
        return wrote;
    }
    if let Some(wrote) = ppc_gpu_line(
        memory,
        surface,
        (x0, y0),
        (x1, y1),
        (pen_width, pen_height),
        color_pixel,
        [vis_storage.as_deref(), clip_storage.as_deref()],
    ) {
        return wrote;
    }
    let mut wrote = false;
    let paint_pen = |x: i32, y: i32| {
        for py in y..y.saturating_add(pen_height) {
            for px in x..x.saturating_add(pen_width) {
                if ppc_local_point_in_port_regions(
                    surface,
                    (px, py),
                    vis_storage.as_deref(),
                    clip_storage.as_deref(),
                ) {
                    wrote |=
                        ppc_quickdraw_write_raw_pixel(memory, front_buffer, (px, py), color_pixel);
                }
            }
        }
    };

    ppc_visit_line_centers((x0, y0), (x1, y1), paint_pen);

    wrote
}

/// A pen whose pattern is not solid: a basic port's pnPat, or a colour port's
/// pnPixPat, with the pen mode that combines it with the destination.
pub(crate) struct PpcPatternPen {
    sampler: PpcPixPatSampler,
    /// Added to a pixel-image coordinate to reach the pattern's coordinate.
    anchor: (i32, i32),
    pub(super) mode: u16,
}

impl PpcPatternPen {
    /// The port's pen, or `None` when a solid pattern in the foreground colour
    /// draws the same as no pattern.
    pub(crate) fn for_port(
        memory: &mut PpcSectionMem,
        gworlds: &[PpcGWorldRecord],
        port: u32,
        (fore_color, fore_index): (PpcRgbColor, Option<u8>),
        back_color: PpcRgbColor,
    ) -> Option<Self> {
        let pixpat = if ppc_port_is_color(memory, port) {
            memory
                .read_u32_be(port.wrapping_add(PPC_PORT_PN_PAT_OFFSET))
                .unwrap_or(0)
        } else {
            0
        };
        let bit_pattern = ppc_port_pen_pattern(memory, port);
        if pixpat == 0 && bit_pattern == [0xff; 8] {
            return None;
        }
        let surface = ppc_live_quickdraw_surface(memory, gworlds, port)?;
        let fore_pixel = ppc_quickdraw_surface_fore_pixel(memory, surface, fore_color, fore_index)?;
        let back_pixel =
            ppc_quickdraw_surface_color_pixel(memory, surface, back_color).unwrap_or(0);
        // PaintRect samples a pnPixPat in port coordinates and a basic port's
        // pnPat in pixel-image coordinates.
        let (sampler, anchor) = if pixpat != 0 {
            (
                ppc_decode_pixpat_sampler(memory, surface, pixpat, fore_pixel, back_pixel),
                (i32::from(surface.left), i32::from(surface.top)),
            )
        } else {
            let kind = PpcPixPatKind::Mono {
                pat1: bit_pattern,
                fore_pixel,
                back_pixel,
            };
            let sampler = PpcPixPatSampler {
                width: 8,
                height: 8,
                kind,
            };
            (sampler, (0, 0))
        };
        if matches!(&sampler.kind, PpcPixPatKind::Mono { pat1, .. } if *pat1 == [0xff; 8]) {
            return None;
        }
        let mode = memory
            .read_u16_be(port.wrapping_add(PPC_CGRAF_PORT_PN_MODE_OFFSET))
            .filter(|&mode| mode < 16)
            .unwrap_or(PPC_QD_PEN_MODE_PAT_COPY as u16);
        Some(Self {
            sampler,
            anchor,
            mode: mode & 7,
        })
    }

    /// Combines the pen with the pixel at (h, v) in pixel-image coordinates.
    fn draw(
        &self,
        memory: &mut PpcSectionMem,
        front_buffer: PpcFrontBuffer,
        (px, py): (i32, i32),
    ) -> bool {
        let (Ok(x), Ok(y)) = (
            i16::try_from(px + self.anchor.0),
            i16::try_from(py + self.anchor.1),
        ) else {
            return false;
        };
        let pixel = if self.mode == 0 {
            self.sampler.sample(x, y)
        } else {
            let Some(destination) = ppc_quickdraw_read_pixel(memory, front_buffer, (px, py)) else {
                return false;
            };
            self.sampler
                .combine(x, y, destination, front_buffer.depth, self.mode)
        };
        ppc_quickdraw_write_raw_pixel(memory, front_buffer, (px, py), pixel)
    }
}

/// Line and LineTo with the port's pen pattern: a basic port's pnPat, or a
/// colour port's pnPixPat, anchored as PaintRect anchors each. A bit pattern
/// selects, pixel by pixel, where the pen mode acts: patCopy paints the
/// foreground where it is set and the background where it is clear, patOr
/// and patBic paint the foreground and the background where it is set,
/// patXor inverts there, and the notPat modes use the inverted pattern. A
/// colour pixel pattern combines with the destination as it does in
/// PaintRect. A solid pattern in the foreground colour draws through
/// `ppc_line_to_with_mode`, unchanged.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_line_to_with_pen_pattern(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    from: (i16, i16),
    to: (i16, i16),
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    back_color: PpcRgbColor,
    pen_mode: u16,
) -> bool {
    let solid = |memory: &mut PpcSectionMem| {
        ppc_line_to_with_mode(
            memory,
            gworlds,
            current_gworld,
            from,
            to,
            color,
            explicit_index,
            back_color,
            pen_mode,
        )
    };
    let Some(pen) = PpcPatternPen::for_port(
        memory,
        gworlds,
        current_gworld,
        (color, explicit_index),
        back_color,
    ) else {
        return solid(memory);
    };
    let pen = PpcPatternPen {
        mode: pen_mode & 7,
        ..pen
    };
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    if memory
        .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_VIS_OFFSET))
        .is_some_and(|visibility| (visibility as i16) < 0)
    {
        return false;
    }
    let front_buffer = surface.front_buffer;
    if !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return false;
    }
    let clip_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));
    let (x0, y0) = surface.local_point((i32::from(from.0), i32::from(from.1)));
    let (x1, y1) = surface.local_point((i32::from(to.0), i32::from(to.1)));
    let pen_side = |memory: &mut PpcSectionMem, offset: u32| {
        i32::from(
            memory
                .read_u16_be(current_gworld.wrapping_add(offset))
                .unwrap_or(1) as i16,
        )
    };
    let pen_height = pen_side(memory, PPC_CGRAF_PORT_PN_SIZE_OFFSET);
    let pen_width = pen_side(memory, PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2);
    if pen_height <= 0 || pen_width <= 0 {
        return false;
    }
    // The pen covers some pixels more than once. Its columns in one row are
    // contiguous, so one span for each visible row combines each destination
    // pixel with the pen exactly once.
    let columns = i32::try_from(front_buffer.width).unwrap_or(i32::MAX);
    let mut spans: Vec<Option<(i32, i32)>> = vec![None; front_buffer.height as usize];
    ppc_visit_line_centers((x0, y0), (x1, y1), |x: i32, y: i32| {
        let rows = y.max(0) as usize..(y.saturating_add(pen_height).max(0) as usize);
        let rows = rows.start..rows.end.min(spans.len());
        for span in spans.get_mut(rows).into_iter().flatten() {
            let (left, right) = (x, x.saturating_add(pen_width));
            *span = Some(match *span {
                Some((first, last)) => (first.min(left), last.max(right)),
                None => (left, right),
            });
        }
    });
    let pixels = (0..).zip(spans).flat_map(|(py, span)| {
        let (left, right) = span.unwrap_or((0, 0));
        (left.max(0)..right.min(columns)).map(move |px| (py, px))
    });
    let mut wrote = false;
    for (py, px) in pixels {
        if ppc_local_point_in_port_regions(
            surface,
            (px, py),
            vis_storage.as_deref(),
            clip_storage.as_deref(),
        ) {
            wrote |= pen.draw(memory, front_buffer, (px, py));
        }
    }
    wrote
}

fn ppc_pen_pixel_value_mask(depth: u32) -> u16 {
    match depth {
        1 | 2 | 4 | 8 => (1u16 << depth) - 1,
        _ => u16::MAX,
    }
}

fn ppc_visit_line_centers(from: (i32, i32), to: (i32, i32), mut paint_pen: impl FnMut(i32, i32)) {
    let (x0, y0) = from;
    let (x1, y1) = to;
    if x0 == x1 {
        let (top, bottom) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        for y in top..=bottom {
            paint_pen(x0, y);
        }
    } else if y0 == y1 {
        let (left, right) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        for x in left..=right {
            paint_pen(x, y0);
        }
    } else {
        let (sx, sy, ex, ey) = if y0 <= y1 {
            (x0, y0, x1, y1)
        } else {
            (x1, y1, x0, y0)
        };
        let dh = (ex - sx).abs();
        let dv = ey - sy;
        let x_dir = if ex > sx { 1 } else { -1 };
        if dv >= dh {
            let slope = (((i64::from(ex - sx)) << 16) + i64::from(dv) / 2) / i64::from(dv);
            let mut x_fixed = ((i64::from(sx)) << 16) | 0x8000;
            x_fixed += slope >> 1;
            for y in sy..=ey {
                paint_pen((x_fixed >> 16) as i32, y);
                x_fixed += slope;
            }
        } else {
            let slope = (((i64::from(dv)) << 16) + i64::from(dh) / 2) / i64::from(dh);
            let mut y_fixed = ((i64::from(sy)) << 16) | 0x8000;
            y_fixed += slope >> 1;
            let mut x = sx;
            for _ in 0..=dh {
                paint_pen(x, (y_fixed >> 16) as i32);
                x += x_dir;
                y_fixed += slope;
            }
        }
    }
}

fn ppc_gpu_line(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    from: (i32, i32),
    to: (i32, i32),
    pen: (i32, i32),
    color: u16,
    clips: [Option<&[u8]>; 2],
) -> Option<bool> {
    let fb = surface.front_buffer;
    if !memory.quickdraw_gpu_renderer().prefers_precomputed_raster() {
        return None;
    }
    if pen.0 == 0 || pen.1 == 0 || fb.width == 0 || fb.height == 0 {
        return Some(false);
    }
    if fb.width > 32767
        || fb.height > 32767
        || i32::from(surface.left) + fb.width as i32 > 32767
        || i32::from(surface.top) + fb.height as i32 > 32767
    {
        return None;
    }
    let count = (i64::from(to.0) - i64::from(from.0))
        .unsigned_abs()
        .max((i64::from(to.1) - i64::from(from.1)).unsigned_abs())
        + 1;
    if count.saturating_mul((pen.1 as u64).min(u64::from(fb.height))) > 1_000_000 {
        return None;
    }
    let mut stamps = vec![Vec::<(i16, i16)>::new(); fb.height as usize];
    ppc_visit_line_centers(from, to, |x, y| {
        let left = x.max(0);
        let right = x.saturating_add(pen.0).min(fb.width as i32);
        if left >= right {
            return;
        }
        for y in y.max(0)..y.saturating_add(pen.1).min(fb.height as i32) {
            stamps[y as usize].push((
                (left + i32::from(surface.left)) as i16,
                (right + i32::from(surface.left)) as i16,
            ));
        }
    });
    let mut rows: Vec<Vec<i16>> = stamps
        .into_iter()
        .map(|mut row| {
            row.sort_unstable();
            let mut merged = Vec::<(i16, i16)>::new();
            for (left, right) in row {
                if let Some(last) = merged.last_mut() {
                    if left <= last.1 {
                        last.1 = last.1.max(right);
                        continue;
                    }
                }
                merged.push((left, right));
            }
            merged
                .into_iter()
                .flat_map(|(left, right)| [left, right])
                .collect()
        })
        .collect();
    let bottom = (i32::from(surface.top) + fb.height as i32) as i16;
    for clip in clips.into_iter().flatten() {
        let clips = ppc_region_rows_for_band(clip, surface.top, bottom)?;
        for (row, clip) in rows.iter_mut().zip(clips) {
            *row = ppc_region_intersect_rows(row, &clip);
        }
    }
    let Some(first) = rows.iter().position(|row| !row.is_empty()) else {
        return Some(false);
    };
    let last = rows.iter().rposition(|row| !row.is_empty())?;
    ppc_gpu_region_rows(
        memory,
        surface,
        (i32::from(surface.top) + first as i32) as i16,
        &rows[first..=last],
        [255; 8],
        [[0, u32::from(color)]; 2],
    )
}

pub(crate) fn ppc_local_point_in_port_regions(
    surface: PpcQuickDrawSurface,
    (x, y): (i32, i32),
    vis_storage: Option<&[u8]>,
    clip_storage: Option<&[u8]>,
) -> bool {
    let port_h = x + i32::from(surface.left);
    let port_v = y + i32::from(surface.top);
    let port_point = i16::try_from(port_h).ok().zip(i16::try_from(port_v).ok());
    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 2-20--2-21 and
    // 2-47--2-49: every QuickDraw primitive is constrained by the
    // intersection of the current port's visRgn and clipRgn.
    port_point.is_some_and(|(h, v)| {
        vis_storage.is_none_or(|storage| ppc_point_in_region_storage(storage, v, h))
            && clip_storage.is_none_or(|storage| ppc_point_in_region_storage(storage, v, h))
    })
}

fn ppc_cached_point_in_port_regions(
    surface: PpcQuickDrawSurface,
    (x, y): (i32, i32),
    vis: &mut regions::PpcRegionRowCache<'_>,
    clip: &mut regions::PpcRegionRowCache<'_>,
) -> bool {
    let port_h = x + i32::from(surface.left);
    let port_v = y + i32::from(surface.top);
    i16::try_from(port_h)
        .ok()
        .zip(i16::try_from(port_v).ok())
        .is_some_and(|(h, v)| vis.contains(v, h) && clip.contains(v, h))
}

pub(crate) fn ppc_draw_oval(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    rect_ptr: u32,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    frame_only: bool,
    pen: Option<&PpcPatternPen>,
) -> bool {
    let Some(rect) = ppc_read_rect(memory, rect_ptr) else {
        return false;
    };
    ppc_draw_oval_bounds(
        memory,
        gworlds,
        current_gworld,
        rect,
        color,
        explicit_index,
        frame_only,
        pen,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_draw_oval_bounds(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    rect: (i16, i16, i16, i16),
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    frame_only: bool,
    pen: Option<&PpcPatternPen>,
) -> bool {
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    let (top, left, bottom, right) = surface.local_rect(rect);
    let width = right - left;
    let height = bottom - top;
    if width <= 0 || height <= 0 || !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return false;
    }
    let Some(color_pixel) =
        ppc_quickdraw_surface_fore_pixel(memory, surface, color, explicit_index)
    else {
        return false;
    };
    let pen_height = i32::from(
        memory
            .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET))
            .unwrap_or(1),
    )
    .max(1);
    let pen_width = i32::from(
        memory
            .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2))
            .unwrap_or(1),
    )
    .max(1);
    let spans = TrapDispatcher::compute_oval_spans(width as i16, height as i16);
    let inner_left = left + pen_width;
    let inner_top = top + pen_height;
    let inner_width = width - 2 * pen_width;
    let inner_height = height - 2 * pen_height;
    let inner_spans =
        TrapDispatcher::compute_oval_spans(inner_width.max(0) as i16, inner_height.max(0) as i16);
    if pen.is_none() && memory.quickdraw_gpu_renderer().prefers_precomputed_raster() {
        let result = (|| {
            use crate::quickdraw::raster::paint::{ClipRows, Ink, TransferMode};
            use crate::quickdraw::raster::region_rows::{difference_rows, intersect_rows};
            let area = crate::trap::types::Rect {
                top: i16::try_from(top.max(0) + i32::from(surface.top)).ok()?,
                left: i16::try_from(left.max(0) + i32::from(surface.left)).ok()?,
                bottom: i16::try_from(
                    bottom.min(front_buffer.height as i32) + i32::from(surface.top),
                )
                .ok()?,
                right: i16::try_from(
                    right.min(front_buffer.width as i32) + i32::from(surface.left),
                )
                .ok()?,
            };
            if area.top >= area.bottom || area.left >= area.right {
                return Some(false);
            }
            let mut rows = ppc_port_clip_rows(memory, current_gworld, area.top, area.bottom)?
                .clipped_rows(area)?;
            for (dy, row) in rows.iter_mut().enumerate() {
                let y = i32::from(area.top) + dy as i32 - i32::from(surface.top);
                let Some(&(l, r)) = spans.get(usize::try_from(y - top).ok()?) else {
                    row.clear();
                    continue;
                };
                let clamp = |x: i32| {
                    (x + i32::from(surface.left)).clamp(i32::from(area.left), i32::from(area.right))
                        as i16
                };
                let (l, r) = (clamp(left + i32::from(l)), clamp(left + i32::from(r)));
                if l >= r {
                    row.clear();
                    continue;
                }
                *row = intersect_rows(row, &[l, r]);
                if frame_only && y >= inner_top && y < inner_top + inner_height {
                    if let Some(&(l, r)) = inner_spans.get((y - inner_top) as usize) {
                        let (l, r) = (
                            clamp(inner_left + i32::from(l)),
                            clamp(inner_left + i32::from(r)),
                        );
                        if l < r {
                            *row = difference_rows(row, &[l, r]);
                        }
                    }
                }
            }
            let clip = ClipRows::from_rows(area.top, rows);
            let ink = Ink {
                fg: u32::from(color_pixel),
                bg: u32::from(color_pixel),
                pattern: [0xff; 8],
                mode: TransferMode::PatCopy,
                pat_origin: (0, 0),
            };
            ppc_gpu_pattern_rect(memory, surface, area, &clip, &ink)
        })();
        if let Some(wrote) = result {
            return wrote;
        }
    }
    let clip_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));
    let mut wrote = false;
    for y in top.max(0)..bottom.min(front_buffer.height as i32) {
        let row = (y - top) as usize;
        let Some(&(span_left, span_right)) = spans.get(row) else {
            continue;
        };
        let outer_left = left + i32::from(span_left);
        let outer_right = left + i32::from(span_right);
        for x in outer_left.max(0)..outer_right.min(front_buffer.width as i32) {
            let inner = if frame_only && y >= inner_top && y < inner_top + inner_height {
                let inner_row = (y - inner_top) as usize;
                inner_spans
                    .get(inner_row)
                    .is_some_and(|&(span_left, span_right)| {
                        x >= inner_left + i32::from(span_left)
                            && x < inner_left + i32::from(span_right)
                    })
            } else {
                false
            };
            if (!frame_only || !inner)
                && ppc_local_point_in_port_regions(
                    surface,
                    (x, y),
                    vis_storage.as_deref(),
                    clip_storage.as_deref(),
                )
            {
                wrote |= match pen {
                    Some(pen) => pen.draw(memory, front_buffer, (x, y)),
                    None => {
                        ppc_quickdraw_write_raw_pixel(memory, front_buffer, (x, y), color_pixel)
                    }
                };
            }
        }
    }
    wrote
}

pub(crate) fn ppc_paint_arc(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    rect_ptr: u32,
    start_angle: i16,
    arc_angle: i16,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
) -> bool {
    ppc_draw_arc(
        memory,
        gworlds,
        current_gworld,
        rect_ptr,
        (start_angle, arc_angle),
        color,
        explicit_index,
        false,
        None,
    )
}

/// PaintArc, or with `frame` set FrameArc, which draws only the part of the
/// oval's outline (pen-sized, inside the rectangle) that the wedge covers.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_draw_arc(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    rect_ptr: u32,
    (start_angle, arc_angle): (i16, i16),
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    frame: bool,
    pattern_pen: Option<&PpcPatternPen>,
) -> bool {
    // Inside Macintosh: Imaging With QuickDraw, pp. 3-73–3-74: PaintArc
    // paints the wedge inside the oval, with zero at 12 o'clock and positive
    // angles proceeding clockwise.
    let Some(rect) = ppc_read_rect(memory, rect_ptr) else {
        return false;
    };
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    let (top, left, bottom, right) = surface.local_rect(rect);
    let width = right - left;
    let height = bottom - top;
    if width <= 0
        || height <= 0
        || arc_angle == 0
        || !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16)
    {
        return false;
    }
    let Some(color_pixel) =
        ppc_quickdraw_surface_fore_pixel(memory, surface, color, explicit_index)
    else {
        return false;
    };

    let mut a_start = start_angle as f64;
    let mut a_extent = arc_angle as f64;
    if a_extent < 0.0 {
        a_start += a_extent;
        a_extent = -a_extent;
    }
    if a_extent > 360.0 {
        a_extent = 360.0;
    }
    a_start = a_start.rem_euclid(360.0);
    let a_end = a_start + a_extent;

    let cx = (left as f64 + right as f64) / 2.0;
    let cy = (top as f64 + bottom as f64) / 2.0;
    let rx = width as f64 / 2.0;
    let ry = height as f64 / 2.0;
    let mut pen = |offset: u32| {
        f64::from(
            memory
                .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET + offset))
                .unwrap_or(1)
                .max(1),
        )
    };
    let (inner_rx, inner_ry) = (rx - pen(2), ry - pen(0));

    let covered = |x: i32, y: i32| {
        let dx = (x as f64 - cx + 0.5) / rx;
        let dy = (y as f64 - cy + 0.5) / ry;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq > 1.0 {
            return false;
        }
        if frame && inner_rx > 0.0 && inner_ry > 0.0 {
            let ix = (x as f64 - cx + 0.5) / inner_rx;
            let iy = (y as f64 - cy + 0.5) / inner_ry;
            if ix * ix + iy * iy < 1.0 {
                return false;
            }
        }
        let angle = (-(y as f64 - cy + 0.5)).atan2(x as f64 - cx + 0.5);
        let mut mac_angle = 90.0 - angle.to_degrees();
        if mac_angle < 0.0 {
            mac_angle += 360.0;
        }
        (mac_angle >= a_start && mac_angle < a_end)
            || (a_end > 360.0 && mac_angle + 360.0 < a_end)
    };
    let (x0, y0, x1, y1) = (
        left.max(0),
        top.max(0),
        right.min(front_buffer.width as i32),
        bottom.min(front_buffer.height as i32),
    );
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));
    let clip_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
    let port_row = |y: i32| {
        (y + i32::from(surface.top)).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
    };
    let (band_top, band_bottom) = (port_row(y0), port_row(y1));
    let mut vis_rows =
        regions::PpcRegionRowCache::for_band(vis_storage.as_deref(), band_top, band_bottom);
    let mut clip_rows =
        regions::PpcRegionRowCache::for_band(clip_storage.as_deref(), band_top, band_bottom);
    let mut drawn = |x: i32, y: i32| {
        covered(x, y)
            && ppc_cached_point_in_port_regions(surface, (x, y), &mut vis_rows, &mut clip_rows)
    };
    if pattern_pen.is_none()
        && memory.quickdraw_gpu_renderer().prefers_precomputed_raster()
        && i64::from((x1 - x0).max(0)) * i64::from((y1 - y0).max(0)) <= 4_194_304
    {
        let mut points = Vec::new();
        for y in y0..y1 {
            for x in x0..x1 {
                if drawn(x, y) {
                    points.push((x, y));
                }
            }
        }
        if points.is_empty() {
            return false;
        }
        if ppc_gpu_text_points(
            memory,
            surface,
            None,
            None,
            points,
            (0, 0),
            color_pixel,
            0,
            (1, 1),
        ) {
            return true;
        }
    }
    let mut wrote = false;
    for y in y0..y1 {
        for x in x0..x1 {
            if drawn(x, y) {
                wrote |= match pattern_pen {
                    Some(pen) => pen.draw(memory, front_buffer, (x, y)),
                    None => {
                        ppc_quickdraw_write_raw_pixel(memory, front_buffer, (x, y), color_pixel)
                    }
                };
            }
        }
    }
    wrote
}

// Rows are in port coordinates. Callers apply their existing region clips;
// this helper only intersects the pixel image and preserves pattern phase.
pub(super) fn ppc_gpu_region_rows(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    top: i16,
    rows: &[Vec<i16>],
    pattern: [u8; 8],
    transfer: [[u32; 2]; 2],
) -> Option<bool> {
    use crate::quickdraw::gpu::{try_native_rectangle, QuickDrawGpuCommand, RasterTarget};
    let fb = surface.front_buffer;
    if !memory.quickdraw_gpu_renderer().prefers_precomputed_raster()
        || !matches!(fb.depth, 1 | 2 | 4 | 8 | 16)
        || fb.width > 32767
        || fb.height > 32767
    {
        return None;
    }
    let y0 = i32::from(top).max(i32::from(surface.top));
    let y1 = (i32::from(top) + rows.len() as i32)
        .min(i32::from(surface.top) + fb.height as i32)
        .min(32767);
    let x0 = i32::from(surface.left);
    let x1 = (x0 + fb.width as i32).min(32767);
    if y1 <= y0 || x1 <= x0 {
        return Some(false);
    }
    let clips: Vec<Vec<i32>> = rows[(y0 - i32::from(top)) as usize..(y1 - i32::from(top)) as usize]
        .iter()
        .map(|row| {
            row.chunks_exact(2)
                .filter_map(|p| {
                    let left = i32::from(p[0]).max(x0);
                    let right = i32::from(p[1]).min(x1);
                    (left < right).then_some([left, right])
                })
                .flatten()
                .collect()
        })
        .collect();
    let Some(left) = clips.iter().flatten().copied().min() else {
        return Some(false);
    };
    let right = clips.iter().flatten().copied().max()?;
    let area = [left, y0, right, y1];
    let command = QuickDrawGpuCommand {
        mask: None,
        clip_rows: Some(clips),
        polygon_edges: None,
        area,
        rect: area,
        border: None,
        pattern,
        transfer,
    };
    try_native_rectangle(
        memory,
        RasterTarget {
            base: fb.base_addr,
            row_bytes: fb.row_bytes,
            depth: fb.depth as u16,
            origin: [i32::from(surface.left), i32::from(surface.top)],
        },
        command,
    )
    .then_some(true)
}

pub(crate) fn ppc_paint_region(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    region_handle: u32,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
) -> bool {
    let Some(storage) = ppc_region_storage(memory, region_handle) else {
        return false;
    };
    let Some((top, _, bottom, _)) = ppc_region_storage_bbox(&storage) else {
        return true;
    };
    let Some(mut rows) = ppc_region_rows_for_band(&storage, top, bottom) else {
        return false;
    };
    // Drawing is confined to the port's visRgn and clipRgn, so windows in
    // front stay intact.
    if ppc_clip_rows_to_port(memory, current_gworld, top, &mut rows).is_none() {
        return false;
    }
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    let Some(color_pixel) =
        ppc_quickdraw_surface_fore_pixel(memory, surface, color, explicit_index)
    else {
        return false;
    };
    if let Some(wrote) = ppc_gpu_region_rows(
        memory,
        surface,
        top,
        &rows,
        [255; 8],
        [[0, u32::from(color_pixel)]; 2],
    ) {
        return wrote;
    }
    let mut wrote = false;
    for (row, endpoints) in rows.iter().enumerate() {
        let y = i32::from(top) + row as i32 - i32::from(surface.top);
        for interval in endpoints.chunks_exact(2) {
            for x in (i32::from(interval[0]) - i32::from(surface.left))
                ..(i32::from(interval[1]) - i32::from(surface.left))
            {
                wrote |= ppc_quickdraw_write_raw_pixel(memory, front_buffer, (x, y), color_pixel);
            }
        }
    }
    wrote
}

enum PpcPixPatKind {
    ColorDirect {
        pixels: Vec<u16>,
    },
    ColorIndexed {
        data: Vec<u8>,
        row_bytes: u32,
        pixel_size: u16,
        src_to_dst: [u16; 256],
    },
    Mono {
        pat1: [u8; 8],
        fore_pixel: u16,
        back_pixel: u16,
    },
    /// A pixel image of one colour.
    Solid {
        pixel: u16,
    },
}

struct PpcPixPatSampler {
    width: i32,
    height: i32,
    kind: PpcPixPatKind,
}

impl PpcPixPatSampler {
    /// The bit pattern with its foreground and background pixels that patCopy
    /// can draw this pattern as.
    fn as_bit_pattern(&self) -> Option<([u8; 8], u16, u16)> {
        match self.kind {
            PpcPixPatKind::Mono {
                pat1,
                fore_pixel,
                back_pixel,
            } => Some((pat1, fore_pixel, back_pixel)),
            PpcPixPatKind::Solid { pixel } => Some(([0xFF; 8], pixel, pixel)),
            _ => None,
        }
    }

    /// The pixel a Boolean transfer `mode` leaves over `destination`. A bit
    /// pattern applies the foreground colour (patOr), the background colour
    /// (patBic) or an inversion (patXor) where its bits are set and leaves
    /// other pixels alone; a pixel image combines pixel values (Imaging With
    /// QuickDraw (1994), pp. 3-9--3-10 and 4-33).
    fn combine(&self, x: i16, y: i16, destination: u16, depth: u32, mode: u16) -> u16 {
        let PpcPixPatKind::Mono {
            pat1,
            fore_pixel,
            back_pixel,
        } = &self.kind
        else {
            return ppc_deep_mask_boolean_pixel(
                u32::from(self.sample(x, y)),
                u32::from(destination),
                depth,
                mode & 7,
            ) as u16;
        };
        let bits = pat1[y.rem_euclid(8) as usize];
        let set = (bits << x.rem_euclid(8)) & 0x80 != 0;
        let set = set != (mode & 4 != 0);
        match (mode & 3, set) {
            (0 | 1, true) => *fore_pixel,
            (0, false) | (3, true) => *back_pixel,
            (2, true) => {
                destination
                    ^ match depth {
                        1 | 2 | 4 | 8 => (1 << depth) - 1,
                        _ => 0x7fff,
                    }
            }
            _ => destination,
        }
    }

    fn sample(&self, x: i16, y: i16) -> u16 {
        match &self.kind {
            PpcPixPatKind::ColorDirect { pixels } => {
                let x = i32::from(x).rem_euclid(self.width) as usize;
                let y = i32::from(y).rem_euclid(self.height) as usize;
                pixels[y * self.width as usize + x]
            }
            PpcPixPatKind::ColorIndexed {
                data,
                row_bytes,
                pixel_size,
                src_to_dst,
            } => {
                let tile_x = i32::from(x).rem_euclid(self.width) as u32;
                let tile_y = i32::from(y).rem_euclid(self.height) as u32;
                let row_offset = (tile_y.saturating_mul(*row_bytes)) as usize;
                let src_val = match *pixel_size {
                    1 => {
                        let byte = data
                            .get(row_offset.saturating_add((tile_x / 8) as usize))
                            .copied()
                            .unwrap_or(0);
                        (byte >> (7 - (tile_x & 7))) & 1
                    }
                    2 => {
                        let byte = data
                            .get(row_offset.saturating_add((tile_x / 4) as usize))
                            .copied()
                            .unwrap_or(0);
                        (byte >> (6 - 2 * (tile_x & 3))) & 3
                    }
                    4 => {
                        let byte = data
                            .get(row_offset.saturating_add((tile_x / 2) as usize))
                            .copied()
                            .unwrap_or(0);
                        if tile_x & 1 == 0 {
                            byte >> 4
                        } else {
                            byte & 0x0F
                        }
                    }
                    8 => data
                        .get(row_offset.saturating_add(tile_x as usize))
                        .copied()
                        .unwrap_or(0),
                    _ => 0,
                };
                src_to_dst[usize::from(src_val)]
            }
            PpcPixPatKind::Mono {
                pat1,
                fore_pixel,
                back_pixel,
            } => {
                let tile_x = (i32::from(x).rem_euclid(8)) as u32;
                let tile_y = (i32::from(y).rem_euclid(8)) as usize;
                let bit = (pat1[tile_y] >> (7 - tile_x)) & 1;
                if bit != 0 {
                    *fore_pixel
                } else {
                    *back_pixel
                }
            }
            PpcPixPatKind::Solid { pixel } => *pixel,
        }
    }
}

fn ppc_generated_pixpat_rgb(memory: &mut PpcSectionMem, pp_ptr: u32) -> Option<PpcRgbColor> {
    let map = memory
        .read_u32_be(pp_ptr + 2)
        .and_then(|handle| memory.read_u32_be(handle))
        .filter(|ptr| *ptr != 0)?;
    let table = memory
        .read_u32_be(map + 42)
        .and_then(|handle| memory.read_u32_be(handle))
        .filter(|ptr| *ptr != 0)?;
    let last = table + 8 + u32::from(memory.read_u16_be(table + 6)?) * 8;
    Some(PpcRgbColor {
        red: memory.read_u16_be(last + 2)?,
        green: memory.read_u16_be(last + 4)?,
        blue: memory.read_u16_be(last + 6)?,
    })
}

fn ppc_decode_pixpat_sampler(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    ppat_handle: u32,
    fore_pixel: u16,
    back_pixel: u16,
) -> PpcPixPatSampler {
    let fallback = PpcPixPatSampler {
        width: 8,
        height: 8,
        kind: PpcPixPatKind::Mono {
            pat1: [0xFF; 8],
            fore_pixel,
            back_pixel,
        },
    };
    if ppat_handle == 0 {
        return fallback;
    }
    let Some(pp_ptr) = memory.read_u32_be(ppat_handle) else {
        return fallback;
    };
    if pp_ptr == 0 {
        return fallback;
    }

    let pat_type = memory.read_u16_be(pp_ptr).unwrap_or(0);
    let mut pat1 = [0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55];
    for (i, b) in pat1.iter_mut().enumerate() {
        if let Some(byte) = memory.read_u8(pp_ptr + 20 + i as u32) {
            *b = byte;
        }
    }

    if pat_type == 0 {
        return PpcPixPatSampler {
            width: 8,
            height: 8,
            kind: PpcPixPatKind::Mono {
                pat1,
                fore_pixel,
                back_pixel,
            },
        };
    }

    // A MakeRGBPat pattern holds its colour in the last colorSpec and resolves
    // it for the destination at drawing time. As on the 68K path, it draws as
    // the closest solid colour rather than a ROM dither.
    if pat_type == 2 {
        if let Some(pixel) = ppc_generated_pixpat_rgb(memory, pp_ptr)
            .and_then(|color| ppc_quickdraw_surface_color_pixel(memory, surface, color))
        {
            return PpcPixPatSampler {
                width: 8,
                height: 8,
                kind: PpcPixPatKind::Solid { pixel },
            };
        }
    }

    // A compiled 'ppat' resource (offsets) is tried first, then a live record
    // (handles), as `crate::quickdraw::pixpat` reads them.
    let parsed = crate::quickdraw::pixpat::compiled_image(memory, pp_ptr, |map| {
        let (row_bytes, top, left, bottom, right, pixel_size, table_offset) = *map;
        row_bytes != 0
            && i32::from(bottom) > i32::from(top)
            && i32::from(right) > i32::from(left)
            && matches!(pixel_size, 1 | 2 | 4 | 8 | 16 | 32)
            && (pixel_size >= 16 || table_offset != 0)
            && table_offset <= 0x200000
    })
    .or_else(|| {
        crate::quickdraw::pixpat::live_image(memory, pp_ptr).filter(|image| {
            image.row_bytes != 0
                && image.width > 0
                && image.height > 0
                && matches!(image.pixel_size, 1 | 2 | 4 | 8 | 16 | 32)
                && image.data_ptr != 0
        })
    })
    .map(|image| {
        (
            image.row_bytes,
            image.width,
            image.height,
            image.pixel_size,
            image.data_ptr,
            image.table_ptr,
        )
    });

    if let Some((row_bytes, width, height, pixel_size, data_ptr, table_ptr)) = parsed {
        let data_len = (height as usize).saturating_mul(row_bytes as usize);
        let mut data = vec![0u8; data_len];
        if memory.read_bytes_into(data_ptr, &mut data).is_some() {
            let src_clut = if table_ptr != 0 {
                crate::quickdraw::pixpat::read_color_table(
                    memory,
                    table_ptr,
                    TrapDispatcher::standard_mac_8bpp_clut(),
                )
            } else {
                TrapDispatcher::standard_mac_8bpp_clut()
            };

            let dst_fallback =
                TrapDispatcher::standard_mac_indexed_clut(surface.front_buffer.depth as u16)
                    .map(|(clut, _)| clut)
                    .unwrap_or_else(TrapDispatcher::standard_mac_8bpp_clut);
            let dst_clut = if let Some(handle) = surface.ctable_handle {
                ppc_read_ctable_clut(memory, handle, &dst_fallback).unwrap_or(dst_fallback)
            } else if surface.front_buffer.base_addr == PPC_MAIN_SCREEN_BASE {
                ppc_read_ctable_clut(memory, PPC_MAIN_CTABLE_HANDLE, &dst_fallback)
                    .unwrap_or(dst_fallback)
            } else {
                dst_fallback
            };

            if matches!(pixel_size, 16 | 32) {
                let bytes_per_pixel = usize::from(pixel_size / 8);
                if (row_bytes as usize) < width as usize * bytes_per_pixel {
                    return fallback;
                }
                let mut pixels = Vec::with_capacity(width as usize * height as usize);
                for y in 0..height as usize {
                    for x in 0..width as usize {
                        let offset = y * row_bytes as usize + x * bytes_per_pixel;
                        let rgb = if pixel_size == 16 {
                            let pixel = u16::from_be_bytes([data[offset], data[offset + 1]]);
                            let expand = |value: u16| {
                                (value << 11) | (value << 6) | (value << 1) | (value >> 4)
                            };
                            [
                                expand((pixel >> 10) & 31),
                                expand((pixel >> 5) & 31),
                                expand(pixel & 31),
                            ]
                        } else {
                            // Classic 32-bit direct pixels are xRGB; the first byte is padding.
                            [
                                u16::from(data[offset + 1]) * 257,
                                u16::from(data[offset + 2]) * 257,
                                u16::from(data[offset + 3]) * 257,
                            ]
                        };
                        let pixel = match surface.front_buffer.depth {
                            depth @ (1 | 2 | 4 | 8) => {
                                let count = ppc_indexed_depth_entry_count(depth).unwrap_or(256);
                                u16::from(pict::closest_clut_index(
                                    rgb[0], rgb[1], rgb[2], &dst_clut,
                                )) & (count as u16 - 1)
                            }
                            16 => ppc_rgb_color_to_rgb555(PpcRgbColor {
                                red: rgb[0],
                                green: rgb[1],
                                blue: rgb[2],
                            }),
                            _ => return fallback,
                        };
                        pixels.push(pixel);
                    }
                }
                return PpcPixPatSampler {
                    width,
                    height,
                    kind: PpcPixPatKind::ColorDirect { pixels },
                };
            }

            let mut src_to_dst = [0u16; 256];
            for (value, dst) in src_to_dst.iter_mut().enumerate() {
                let rgb = src_clut[value];
                *dst = match surface.front_buffer.depth {
                    depth @ (1 | 2 | 4 | 8) => {
                        let entry_count = ppc_indexed_depth_entry_count(depth).unwrap_or(256);
                        u16::from(pict::closest_clut_index(rgb[0], rgb[1], rgb[2], &dst_clut))
                            & (entry_count as u16 - 1)
                    }
                    16 => ppc_rgb_color_to_rgb555(PpcRgbColor {
                        red: rgb[0],
                        green: rgb[1],
                        blue: rgb[2],
                    }),
                    _ => 0,
                };
            }

            return PpcPixPatSampler {
                width,
                height,
                kind: PpcPixPatKind::ColorIndexed {
                    data,
                    row_bytes,
                    pixel_size,
                    src_to_dst,
                },
            };
        }
    }

    PpcPixPatSampler {
        width: 8,
        height: 8,
        kind: PpcPixPatKind::Mono {
            pat1,
            fore_pixel,
            back_pixel,
        },
    }
}

fn ppc_fill_rows_with_pixpat(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    top: i16,
    mut rows: Vec<Vec<i16>>,
    sampler: &PpcPixPatSampler,
    mode: u16,
) -> bool {
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    // Keep only the rows the pixel image has: a rectangle may cover the whole
    // coordinate range.
    let bounds = ppc_surface_port_bounds(surface);
    let rows_bottom = i32::from(top) + rows.len() as i32;
    let bottom = rows_bottom.min(i32::from(bounds.bottom)) as i16;
    let first = top.max(bounds.top);
    if bottom <= first {
        return false;
    }
    rows.truncate((i32::from(bottom) - i32::from(top)) as usize);
    rows.drain(..(i32::from(first) - i32::from(top)) as usize);
    let top = first;
    let clip_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));

    for storage in [vis_storage.as_deref(), clip_storage.as_deref()]
        .into_iter()
        .flatten()
    {
        let Some(clip_rows) = ppc_region_rows_for_band(storage, top, bottom) else {
            return false;
        };
        for (row, clip) in rows.iter_mut().zip(clip_rows) {
            *row = ppc_region_intersect_rows(row, &clip);
        }
    }

    let (surf_top, surf_left, surf_right) = (bounds.top, bounds.left, bounds.right);
    let front_buffer = surface.front_buffer;

    if mode & 7 == 0 {
        if let Some((pat1, fore_pixel, back_pixel)) = sampler.as_bit_pattern() {
            if let Some(wrote) = ppc_gpu_region_rows(
                memory,
                surface,
                top,
                &rows,
                pat1,
                [[0, u32::from(back_pixel)], [0, u32::from(fore_pixel)]],
            ) {
                return wrote;
            }
        }
    }
    let mut wrote = false;
    let mut copy_row = Vec::new();
    for (row_idx, endpoints) in rows.iter().enumerate() {
        let y = (i32::from(top) + row_idx as i32) as i16;
        let buf_y = i32::from(y) - i32::from(surf_top);
        for interval in endpoints.chunks_exact(2) {
            let seg_left = interval[0].max(surf_left);
            let seg_right = interval[1].min(surf_right);
            if seg_right <= seg_left {
                continue;
            }
            // The sampler is already detached from guest memory. In copy mode,
            // publish one contiguous interval instead of notifying memory and
            // presentation once per pixel. Keep the scalar path for packed
            // pixels, Boolean modes, invalid strides and partially mapped rows.
            if mode & 7 == 0 && matches!(front_buffer.depth, 8 | 16) {
                let lanes = front_buffer.depth / 8;
                let pixel_addr = |x: i16| {
                    let point = (i32::from(x) - i32::from(surf_left), buf_y);
                    if lanes == 1 {
                        ppc_front_buffer_8bpp_pixel_addr(front_buffer, point)
                    } else {
                        ppc_q3_front_buffer_pixel_addr(front_buffer, point)
                    }
                };
                let count = (i32::from(seg_right) - i32::from(seg_left)) as u32;
                if let Some(start) = pixel_addr(seg_left) {
                    if start
                        .checked_add((count - 1) * lanes)
                        .is_some_and(|last| pixel_addr(seg_right - 1) == Some(last))
                    {
                        let byte_count = (count * lanes) as usize;
                        copy_row.clear();
                        copy_row.reserve(byte_count);
                        let tile_end = i32::from(seg_left) + (count as i32).min(sampler.width);
                        for x in i32::from(seg_left)..tile_end {
                            let pixel = sampler.sample(x as i16, y);
                            if lanes == 1 {
                                copy_row.push(pixel as u8);
                            } else {
                                copy_row.extend_from_slice(&pixel.to_be_bytes());
                            }
                        }
                        // The first tile starts at the clipped interval's phase.
                        // Repeat its encoded bytes without sampling later tiles.
                        while copy_row.len() < byte_count {
                            let repeat = copy_row.len().min(byte_count - copy_row.len());
                            copy_row.extend_from_within(..repeat);
                        }
                        if memory.write_bytes(start, &copy_row).is_some() {
                            wrote = true;
                            continue;
                        }
                    }
                }
            }
            for x in seg_left..seg_right {
                let buf_x = i32::from(x) - i32::from(surf_left);
                let pixel = if mode & 7 == 0 {
                    sampler.sample(x, y)
                } else {
                    let Some(destination) =
                        ppc_quickdraw_read_pixel(memory, front_buffer, (buf_x, buf_y))
                    else {
                        continue;
                    };
                    sampler.combine(x, y, destination, front_buffer.depth, mode)
                };
                wrote |= ppc_quickdraw_write_raw_pixel(memory, front_buffer, (buf_x, buf_y), pixel);
            }
        }
    }
    wrote
}

pub(crate) fn ppc_fill_color_region(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    region_handle: u32,
    ppat_handle: u32,
    quickdraw_fore_color: PpcRgbColor,
    quickdraw_fore_index: Option<u8>,
    quickdraw_back_color: PpcRgbColor,
    quickdraw_back_index: Option<u8>,
) -> bool {
    let Some(storage) = ppc_region_storage(memory, region_handle) else {
        return false;
    };
    let Some((top, _, bottom, _)) = ppc_region_storage_bbox(&storage) else {
        return true;
    };
    let Some(rows) = ppc_region_rows_for_band(&storage, top, bottom) else {
        return false;
    };
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let fore_pixel = ppc_quickdraw_surface_fore_pixel(
        memory,
        surface,
        quickdraw_fore_color,
        quickdraw_fore_index,
    )
    .unwrap_or(1);
    let back_pixel = ppc_quickdraw_surface_fore_pixel(
        memory,
        surface,
        quickdraw_back_color,
        quickdraw_back_index,
    )
    .unwrap_or(0);
    let sampler =
        ppc_decode_pixpat_sampler(memory, surface, ppat_handle, fore_pixel, back_pixel);
    ppc_fill_rows_with_pixpat(
        memory,
        gworlds,
        current_gworld,
        top,
        rows,
        &sampler,
        8,
    )
}

/// EraseRect uses the background pattern in patCopy mode, independently of
/// pen ink/mode. IM: Imaging With QuickDraw, pp. 3-9 and 4-60. Reuse the
/// PixPat sampler and clipped rows so color tiles and mono patterns share
/// the same port-coordinate phase, including low-depth destinations.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_erase_rect(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    port: u32,
    rect: (i16, i16, i16, i16),
    pixpat: u32,
    pattern: [u8; 8],
    fore: (PpcRgbColor, Option<u8>),
    back: (PpcRgbColor, Option<u8>),
) -> bool {
    let (top, left, bottom, right) = rect;
    if bottom <= top || right <= left {
        return true;
    }
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, port) else {
        return false;
    };
    let Some(fore_pixel) = ppc_quickdraw_surface_fore_pixel(memory, surface, fore.0, fore.1) else {
        return false;
    };
    let Some(back_pixel) = ppc_quickdraw_surface_fore_pixel(memory, surface, back.0, back.1) else {
        return false;
    };
    if pixpat == 0 {
        let bounds = ppc_surface_port_bounds(surface);
        let area = crate::trap::types::Rect {
            top: top.max(bounds.top),
            left: left.max(bounds.left),
            bottom: bottom.min(bounds.bottom),
            right: right.min(bounds.right),
        };
        if area.top >= area.bottom || area.left >= area.right {
            return false;
        }
        let ink = crate::quickdraw::raster::paint::Ink {
            fg: u32::from(fore_pixel),
            bg: u32::from(back_pixel),
            pattern,
            mode: crate::quickdraw::raster::paint::TransferMode::PatCopy,
            pat_origin: (0, 0),
        };
        let writes = PpcRunWrites::PerPixelOnFailure;
        if let Some(wrote) = ppc_draw_mono_rect(memory, surface, port, area, true, &ink, writes) {
            return wrote;
        }
    }
    let sampler = if pixpat != 0 {
        ppc_decode_pixpat_sampler(memory, surface, pixpat, fore_pixel, back_pixel)
    } else {
        PpcPixPatSampler {
            width: 8,
            height: 8,
            kind: PpcPixPatKind::Mono {
                pat1: pattern,
                fore_pixel,
                back_pixel,
            },
        }
    };
    let rows = vec![vec![left, right]; (i32::from(bottom) - i32::from(top)) as usize];
    ppc_fill_rows_with_pixpat(memory, gworlds, port, top, rows, &sampler, 8)
}

pub(crate) fn ppc_fill_color_rect(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    rect: (i16, i16, i16, i16),
    ppat_handle: u32,
    quickdraw_fore_color: PpcRgbColor,
    quickdraw_fore_index: Option<u8>,
    quickdraw_back_color: PpcRgbColor,
    quickdraw_back_index: Option<u8>,
) -> bool {
    let (top, left, bottom, right) = rect;
    if bottom <= top || right <= left {
        return true;
    }
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let rows = vec![vec![left, right]; (bottom as i32 - top as i32).max(0) as usize];
    let fore_pixel = ppc_quickdraw_surface_fore_pixel(
        memory,
        surface,
        quickdraw_fore_color,
        quickdraw_fore_index,
    )
    .unwrap_or(1);
    let back_pixel = ppc_quickdraw_surface_fore_pixel(
        memory,
        surface,
        quickdraw_back_color,
        quickdraw_back_index,
    )
    .unwrap_or(0);
    let sampler =
        ppc_decode_pixpat_sampler(memory, surface, ppat_handle, fore_pixel, back_pixel);
    ppc_fill_rows_with_pixpat(
        memory,
        gworlds,
        current_gworld,
        top,
        rows,
        &sampler,
        8,
    )
}

pub(crate) fn ppc_fill_region_with_mono_pattern(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    region_handle: u32,
    pattern: Option<[u8; 8]>,
    quickdraw_fore_color: PpcRgbColor,
    quickdraw_fore_index: Option<u8>,
    quickdraw_back_color: PpcRgbColor,
    quickdraw_back_index: Option<u8>,
) -> bool {
    let Some(storage) = ppc_region_storage(memory, region_handle) else {
        return false;
    };
    let Some((top, _, bottom, _)) = ppc_region_storage_bbox(&storage) else {
        return true;
    };
    let Some(rows) = ppc_region_rows_for_band(&storage, top, bottom) else {
        return false;
    };
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let fore_pixel = ppc_quickdraw_surface_fore_pixel(
        memory,
        surface,
        quickdraw_fore_color,
        quickdraw_fore_index,
    )
    .unwrap_or(1);
    let back_pixel = ppc_quickdraw_surface_fore_pixel(
        memory,
        surface,
        quickdraw_back_color,
        quickdraw_back_index,
    )
    .unwrap_or(0);
    let sampler = PpcPixPatSampler {
        width: 8,
        height: 8,
        kind: PpcPixPatKind::Mono {
            pat1: pattern.unwrap_or([0xFF; 8]),
            fore_pixel,
            back_pixel,
        },
    };
    ppc_fill_rows_with_pixpat(
        memory,
        gworlds,
        current_gworld,
        top,
        rows,
        &sampler,
        8,
    )
}

pub(crate) fn ppc_frame_region(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    region_handle: u32,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    pen: Option<&PpcPatternPen>,
) -> bool {
    // Inside Macintosh: Imaging With QuickDraw, pp. 3-100–3-101: FrameRgn
    // draws the outline just inside the region boundary using the pen size.
    let Some(storage) = ppc_region_storage(memory, region_handle) else {
        return false;
    };
    let Some((top, left, bottom, right)) = ppc_region_storage_bbox(&storage) else {
        return true;
    };
    let Some(rows) = ppc_region_rows_for_band(&storage, top, bottom) else {
        return false;
    };
    // The outline follows the whole region; only its visible part is drawn.
    let mut visible_rows = rows.clone();
    if ppc_clip_rows_to_port(memory, current_gworld, top, &mut visible_rows).is_none() {
        return false;
    }
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    let Some(color_pixel) =
        ppc_quickdraw_surface_fore_pixel(memory, surface, color, explicit_index)
    else {
        return false;
    };
    let pen_height = i32::from(
        memory
            .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET))
            .unwrap_or(1),
    )
    .max(1);
    let pen_width = i32::from(
        memory
            .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2))
            .unwrap_or(1),
    )
    .max(1);

    let row_contains = |row_idx: i32, x: i16| -> bool {
        if row_idx < 0 || (row_idx as usize) >= rows.len() {
            return false;
        }
        rows[row_idx as usize]
            .chunks_exact(2)
            .any(|interval| x >= interval[0] && x < interval[1])
    };

    if pen.is_none()
        && memory.quickdraw_gpu_renderer().prefers_precomputed_raster()
        && front_buffer.width <= 32767
        && front_buffer.height <= 32767
    {
        let width = (i32::from(right).min(i32::from(surface.left) + front_buffer.width as i32)
            - i32::from(left).max(i32::from(surface.left)))
        .max(0) as u64;
        let height = (i32::from(bottom).min(i32::from(surface.top) + front_buffer.height as i32)
            - i32::from(top).max(i32::from(surface.top)))
        .max(0) as u64;
        let work = width
            .saturating_mul(height)
            .saturating_mul(2 * pen_height as u64 + 1);
        if work <= 64_000_000 {
            let mut frame_rows = vec![Vec::new(); rows.len()];
            for (row_idx, endpoints) in visible_rows.iter().enumerate() {
                let v = i32::from(top) + row_idx as i32;
                if v < i32::from(surface.top)
                    || v >= i32::from(surface.top) + front_buffer.height as i32
                {
                    continue;
                }
                for interval in endpoints.chunks_exact(2) {
                    let left = i32::from(interval[0]).max(i32::from(surface.left));
                    let right = i32::from(interval[1])
                        .min(i32::from(surface.left) + front_buffer.width as i32);
                    let mut run = None;
                    for h in left..right {
                        let h = h as i16;
                        let inside = (row_idx as i32 - pen_height..=row_idx as i32 + pen_height)
                            .all(|source_row| {
                                row_contains(source_row, h.saturating_sub(pen_width as i16))
                                    && row_contains(source_row, h.saturating_add(pen_width as i16))
                            });
                        if !inside && run.is_none() {
                            run = Some(h);
                        }
                        if inside {
                            if let Some(start) = run.take() {
                                frame_rows[row_idx].extend([start, h]);
                            }
                        }
                    }
                    if let Some(start) = run {
                        frame_rows[row_idx].extend([start, right as i16]);
                    }
                }
            }
            if let Some(wrote) = ppc_gpu_region_rows(
                memory,
                surface,
                top,
                &frame_rows,
                [255; 8],
                [[0, u32::from(color_pixel)]; 2],
            ) {
                return wrote;
            }
        }
    }
    let mut wrote = false;
    for (row_idx, endpoints) in visible_rows.iter().enumerate() {
        let v = i32::from(top) + row_idx as i32;
        let y = v - i32::from(surface.top);
        for interval in endpoints.chunks_exact(2) {
            for h in interval[0]..interval[1] {
                let x = i32::from(h) - i32::from(surface.left);
                let inside_inset =
                    (row_idx as i32 - pen_height..=row_idx as i32 + pen_height).all(|source_row| {
                        row_contains(source_row, h.saturating_sub(pen_width as i16))
                            && row_contains(source_row, h.saturating_add(pen_width as i16))
                    });
                if !inside_inset {
                    wrote |= match pen {
                        Some(pen) => pen.draw(memory, front_buffer, (x, y)),
                        None => {
                            ppc_quickdraw_write_raw_pixel(memory, front_buffer, (x, y), color_pixel)
                        }
                    };
                }
            }
        }
    }
    wrote
}

/// The oval inscribed in `rect` as one interval list per row from `rect.0`.
pub(crate) fn ppc_oval_rows((top, left, bottom, right): (i16, i16, i16, i16)) -> Vec<Vec<i16>> {
    TrapDispatcher::compute_oval_spans(right.saturating_sub(left), bottom.saturating_sub(top))
        .into_iter()
        .map(|(l, r)| vec![left.saturating_add(l), left.saturating_add(r)])
        .collect()
}

/// A rounded rectangle as one interval list per row from `rect.0`.
pub(crate) fn ppc_round_rect_rows(
    (top, left, bottom, right): (i16, i16, i16, i16),
    oval_width: i16,
    oval_height: i16,
) -> Vec<Vec<i16>> {
    let shape = Rect {
        top,
        left,
        bottom,
        right,
    };
    TrapDispatcher::compute_rrect_spans(&shape, oval_width, oval_height)
        .into_iter()
        .map(|(l, r)| vec![l, r])
        .collect()
}

/// A negative pnVis hides every shape verb, as in the 68K shape path.
/// Imaging With QuickDraw (1994), p. 3-41: "Whenever pnVis is negative,
/// the pen doesn't draw on the screen."
pub(crate) fn ppc_port_pen_hidden(memory: &mut PpcSectionMem, port: u32) -> bool {
    memory
        .read_u16_be(port.wrapping_add(PPC_CGRAF_PORT_PN_VIS_OFFSET))
        .is_some_and(|visibility| (visibility as i16) < 0)
}

/// Intersects port-coordinate rows starting at `top` with visRgn and clipRgn.
fn ppc_clip_rows_to_port(
    memory: &mut PpcSectionMem,
    current_gworld: u32,
    top: i16,
    rows: &mut [Vec<i16>],
) -> Option<()> {
    // A region can span more rows than an i16 counts.
    let bottom = i32::from(top).checked_add(i32::try_from(rows.len()).ok()?)?;
    let bottom = i16::try_from(bottom).ok()?;
    for offset in [PPC_CGRAF_PORT_VIS_RGN_OFFSET, PPC_CGRAF_PORT_CLIP_RGN_OFFSET] {
        let Some(storage) = memory
            .read_u32_be(current_gworld.wrapping_add(offset))
            .and_then(|region| ppc_region_storage(memory, region))
        else {
            continue;
        };
        let clip_rows = ppc_region_rows_for_band(&storage, top, bottom)?;
        for (row, clip) in rows.iter_mut().zip(clip_rows) {
            *row = ppc_region_intersect_rows(row, &clip);
        }
    }
    Some(())
}

/// Complements the pixels of port-coordinate rows starting at `top`, clipped
/// to visRgn and clipRgn, independent of the pen and colours.
pub(crate) fn ppc_invert_rows(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    top: i16,
    mut rows: Vec<Vec<i16>>,
) -> bool {
    if ppc_port_pen_hidden(memory, current_gworld) {
        return false;
    }
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    let mask = match front_buffer.depth {
        depth @ (1 | 2 | 4 | 8) => (1u16 << depth) - 1,
        16 => 0x7fff,
        _ => return false,
    };
    if ppc_clip_rows_to_port(memory, current_gworld, top, &mut rows).is_none() {
        return false;
    }
    let mut wrote = false;
    for (row, endpoints) in rows.iter().enumerate() {
        let y = i32::from(top) + row as i32 - i32::from(surface.top);
        if y < 0 || y >= front_buffer.height as i32 {
            continue;
        }
        for interval in endpoints.chunks_exact(2) {
            let left = (i32::from(interval[0]) - i32::from(surface.left)).max(0);
            let right = (i32::from(interval[1]) - i32::from(surface.left))
                .min(front_buffer.width as i32);
            for x in left..right {
                if let Some(pixel) = ppc_quickdraw_read_pixel(memory, front_buffer, (x, y)) {
                    wrote |= ppc_invert_pixel_detail(memory, front_buffer, (x, y), pixel, mask);
                }
            }
        }
    }
    wrote
}

/// Fills port-coordinate rows starting at `top` with a PixPat in patCopy mode,
/// clipped to visRgn and clipRgn by `ppc_fill_rows_with_pixpat`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_fill_color_rows(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    top: i16,
    rows: Vec<Vec<i16>>,
    ppat_handle: u32,
    (fore_color, fore_index): (PpcRgbColor, Option<u8>),
    (back_color, back_index): (PpcRgbColor, Option<u8>),
) -> bool {
    if ppc_port_pen_hidden(memory, current_gworld) {
        return false;
    }
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let fore_pixel =
        ppc_quickdraw_surface_fore_pixel(memory, surface, fore_color, fore_index).unwrap_or(1);
    let back_pixel =
        ppc_quickdraw_surface_fore_pixel(memory, surface, back_color, back_index).unwrap_or(0);
    let sampler = ppc_decode_pixpat_sampler(memory, surface, ppat_handle, fore_pixel, back_pixel);
    ppc_fill_rows_with_pixpat(
        memory,
        gworlds,
        current_gworld,
        top,
        rows,
        &sampler,
        8,
    )
}

/// Fills port-coordinate rows starting at `top` with a bit pattern in patCopy
/// mode, clipped to visRgn and clipRgn by `ppc_fill_rows_with_pixpat`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_fill_mono_rows(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    top: i16,
    rows: Vec<Vec<i16>>,
    pat1: [u8; 8],
    (fore_color, fore_index): (PpcRgbColor, Option<u8>),
    (back_color, back_index): (PpcRgbColor, Option<u8>),
) -> bool {
    if ppc_port_pen_hidden(memory, current_gworld) {
        return false;
    }
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let sampler = PpcPixPatSampler {
        width: 8,
        height: 8,
        kind: PpcPixPatKind::Mono {
            pat1,
            fore_pixel: ppc_quickdraw_surface_fore_pixel(memory, surface, fore_color, fore_index)
                .unwrap_or(1),
            back_pixel: ppc_quickdraw_surface_fore_pixel(memory, surface, back_color, back_index)
                .unwrap_or(0),
        },
    };
    ppc_fill_rows_with_pixpat(
        memory,
        gworlds,
        current_gworld,
        top,
        rows,
        &sampler,
        8,
    )
}

/// The wedge of the oval in `rect` as interval lists per row, limited to the
/// port's pixel image, with the first row's port coordinate. Uses the same
/// pixel-centre test as PowerPC PaintArc and the 68K `draw_arc`.
pub(crate) fn ppc_arc_rows(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    (top, left, bottom, right): (i16, i16, i16, i16),
    (start_angle, arc_angle): (i16, i16),
) -> Option<(i16, Vec<Vec<i16>>)> {
    let surface = ppc_live_quickdraw_surface(memory, gworlds, current_gworld)?;
    let (width, height) = (i32::from(right) - i32::from(left), i32::from(bottom) - i32::from(top));
    if width <= 0 || height <= 0 || arc_angle == 0 {
        return None;
    }
    let mut a_start = f64::from(start_angle);
    let mut a_extent = f64::from(arc_angle);
    if a_extent < 0.0 {
        a_start += a_extent;
        a_extent = -a_extent;
    }
    let a_start = a_start.rem_euclid(360.0);
    let a_end = a_start + a_extent.min(360.0);
    let cx = (f64::from(left) + f64::from(right)) / 2.0;
    let cy = (f64::from(top) + f64::from(bottom)) / 2.0;
    let (rx, ry) = (f64::from(width) / 2.0, f64::from(height) / 2.0);
    let covered = |x: i32, y: i32| {
        let (ox, oy) = (f64::from(x) - cx + 0.5, f64::from(y) - cy + 0.5);
        if (ox / rx).powi(2) + (oy / ry).powi(2) > 1.0 {
            return false;
        }
        let mut mac_angle = 90.0 - (-oy).atan2(ox).to_degrees();
        if mac_angle < 0.0 {
            mac_angle += 360.0;
        }
        (mac_angle >= a_start && mac_angle < a_end) || (a_end > 360.0 && mac_angle + 360.0 < a_end)
    };
    let image_left = i32::from(surface.left);
    let image_top = i32::from(surface.top);
    let x0 = i32::from(left).max(image_left);
    let x1 = i32::from(right).min(image_left + surface.front_buffer.width as i32);
    let y0 = i32::from(top).max(image_top);
    let y1 = i32::from(bottom).min(image_top + surface.front_buffer.height as i32);
    if x0 >= x1 || y0 >= y1 {
        return None;
    }
    let rows = (y0..y1)
        .map(|y| {
            let mut row = Vec::new();
            let mut start = None;
            for x in x0..=x1 {
                match (x < x1 && covered(x, y), start) {
                    (true, None) => start = Some(x),
                    (false, Some(from)) => {
                        row.extend([from as i16, x as i16]);
                        start = None;
                    }
                    _ => {}
                }
            }
            row
        })
        .collect();
    Some((i16::try_from(y0).ok()?, rows))
}

/// The bit images and geometry shared by SeedFill and CalcMask.
#[derive(Clone, Copy)]
pub(crate) struct PpcMaskImages {
    pub(crate) source: u32,
    pub(crate) destination: u32,
    pub(crate) source_row: i16,
    pub(crate) destination_row: i16,
    pub(crate) height: i16,
    pub(crate) words: i16,
}

/// The largest image either call processes, the 68K SeedFill limit.
const PPC_MASK_MAX_PIXELS: usize = 4 * 1024 * 1024;

/// SeedFill when `seed` holds (seedH, seedV), otherwise CalcMask.
///
/// SeedFill sets the bits 4-connected to the seed with the seed's value, as
/// the 68K `seed_fill_1bpp_mask` does, and a seed outside the image clears the
/// destination. CalcMask sets the bits paint cannot reach through 0 bits from
/// any edge (Inside Macintosh Volume IV (1986), p. IV-22). A call with invalid
/// geometry or inaccessible memory changes nothing.
pub(crate) fn ppc_compute_bit_mask(
    memory: &mut PpcSectionMem,
    images: PpcMaskImages,
    seed: Option<(i16, i16)>,
) -> Option<()> {
    let height = usize::try_from(images.height).ok().filter(|h| *h > 0)?;
    let width_bytes = usize::try_from(images.words).ok().filter(|w| *w > 0)? * 2;
    let width = width_bytes * 8;
    let source_row = usize::try_from(images.source_row).ok()?;
    let destination_row = usize::try_from(images.destination_row).ok()?;
    if images.source == 0
        || images.destination == 0
        || source_row < width_bytes
        || destination_row < width_bytes
        || width * height > PPC_MASK_MAX_PIXELS
    {
        return None;
    }

    let row_address = |base: u32, row_bytes: usize, y: usize| base.wrapping_add((y * row_bytes) as u32);
    let mut source = Vec::with_capacity(width * height);
    for y in 0..height {
        let bytes = ppc_memory_read_bytes(
            memory,
            row_address(images.source, source_row, y),
            width_bytes as u32,
        )?;
        source.extend((0..width).map(|x| bytes[x / 8] & (0x80 >> (x % 8)) != 0));
    }
    for y in 0..height {
        if !ppc_memory_can_write_bytes(
            memory,
            row_address(images.destination, destination_row, y),
            width_bytes as u32,
        ) {
            return None;
        }
    }

    let mut stack = Vec::new();
    let passable = match seed {
        Some((h, v)) => {
            let (x, y) = (usize::try_from(h).ok(), usize::try_from(v).ok());
            match (x, y) {
                (Some(x), Some(y)) if x < width && y < height => {
                    stack.push((x, y));
                    Some(source[y * width + x])
                }
                _ => None,
            }
        }
        None => {
            for y in 0..height {
                stack.extend([(0, y), (width - 1, y)]);
            }
            for x in 0..width {
                stack.extend([(x, 0), (x, height - 1)]);
            }
            Some(false)
        }
    };
    let mut reached = vec![false; width * height];
    if let Some(passable) = passable {
        while let Some((x, y)) = stack.pop() {
            let index = y * width + x;
            if reached[index] || source[index] != passable {
                continue;
            }
            reached[index] = true;
            if x > 0 {
                stack.push((x - 1, y));
            }
            if x + 1 < width {
                stack.push((x + 1, y));
            }
            if y > 0 {
                stack.push((x, y - 1));
            }
            if y + 1 < height {
                stack.push((x, y + 1));
            }
        }
    }

    let mut bytes = vec![0u8; width_bytes];
    for y in 0..height {
        bytes.fill(0);
        for x in 0..width {
            // SeedFill sets what the flood reached, CalcMask what it did not.
            if reached[y * width + x] == seed.is_some() {
                bytes[x / 8] |= 0x80 >> (x % 8);
            }
        }
        memory.write_bytes(row_address(images.destination, destination_row, y), &bytes)?;
    }
    Some(())
}

pub(crate) fn ppc_invert_region(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    region_handle: u32,
) -> bool {
    let Some(storage) = ppc_region_storage(memory, region_handle) else {
        return false;
    };
    let Some((top, _, bottom, _)) = ppc_region_storage_bbox(&storage) else {
        return true;
    };
    let Some(rows) = ppc_region_rows_for_band(&storage, top, bottom) else {
        return false;
    };
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    let mask = match front_buffer.depth {
        depth @ (1 | 2 | 4 | 8) => (1u16 << depth) - 1,
        16 => 0x7fff,
        _ => return false,
    };
    let mut wrote = false;
    for (row, endpoints) in rows.iter().enumerate() {
        let y = i32::from(top) + row as i32 - i32::from(surface.top);
        for interval in endpoints.chunks_exact(2) {
            for x in (i32::from(interval[0]) - i32::from(surface.left))
                ..(i32::from(interval[1]) - i32::from(surface.left))
            {
                if let Some(pixel) = ppc_quickdraw_read_pixel(memory, front_buffer, (x, y)) {
                    wrote |= ppc_invert_pixel_detail(memory, front_buffer, (x, y), pixel, mask);
                }
            }
        }
    }
    wrote
}

pub(crate) fn ppc_current_text_font(memory: &mut PpcSectionMem, current_gworld: u32) -> i16 {
    if current_gworld == 0 {
        return PPC_QD_TEXT_FONT_DEFAULT;
    }
    memory
        .read_u16_be(current_gworld + PPC_CGRAF_PORT_TX_FONT_OFFSET)
        .map(|font| font as i16)
        .unwrap_or(PPC_QD_TEXT_FONT_DEFAULT)
}

pub(crate) fn ppc_port_char_extra_packed(memory: &mut PpcSectionMem, port: u32) -> i16 {
    if port == 0
        || !memory
            .read_u16_be(port + 6)
            .is_some_and(|version| version & 0xc000 == 0xc000)
    {
        return 0;
    }
    memory
        .read_u16_be(port + PPC_CGRAF_PORT_CH_EXTRA_OFFSET)
        .unwrap_or(0) as i16
}

/// Extra advance a port adds to text: CharExtra's amount after each nonspace
/// character and SpaceExtra's after each space. Inside Macintosh: Text
/// (1993), p. 3-23; Volume I (1985), p. I-171.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct PpcTextExtra {
    /// chExtra: signed 4.12 pixels per txSize.
    pub(crate) char_extra: i16,
    /// spExtra: Fixed pixels.
    pub(crate) space_extra: i32,
}

impl PpcTextExtra {
    pub(crate) fn of_port(memory: &mut PpcSectionMem, port: u32) -> Self {
        if port == 0 {
            return Self::default();
        }
        Self {
            char_extra: ppc_port_char_extra_packed(memory, port),
            space_extra: memory
                .read_u32_be(port + PPC_CGRAF_PORT_SP_EXTRA_OFFSET)
                .unwrap_or(0) as i32,
        }
    }

    /// The whole pixels added to `bytes`.
    pub(crate) fn width(self, text_size: i16, bytes: &[u8]) -> i32 {
        let spaces = bytes.iter().filter(|&&byte| byte == b' ').count() as i32;
        self.pixels(text_size, spaces, bytes.len() as i32 - spaces)
    }

    pub(crate) fn pixels(self, text_size: i16, spaces: i32, nonspaces: i32) -> i32 {
        let space_pixels = (i64::from(self.space_extra) * i64::from(spaces) + 0x8000) >> 16;
        ppc_char_extra_pixels(self.char_extra, text_size, nonspaces)
            .saturating_add(space_pixels.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
    }
}

fn ppc_char_extra_pixels(packed: i16, text_size: i16, nonspaces: i32) -> i32 {
    let effective_size = if text_size == PPC_QD_TEXT_SIZE_SYSTEM {
        12
    } else {
        i32::from(text_size.max(1))
    };
    let scaled = i32::from(packed)
        .saturating_mul(effective_size)
        .saturating_mul(nonspaces);
    if scaled >= 0 {
        scaled.saturating_add(2048) / 4096
    } else {
        -scaled.saturating_neg().saturating_add(2048) / 4096
    }
}

pub(crate) fn ppc_current_text_style(memory: &mut PpcSectionMem, current_gworld: u32) -> u8 {
    if current_gworld == 0 {
        return 0;
    }
    memory
        .read_u8(current_gworld + PPC_CGRAF_PORT_TX_FACE_OFFSET)
        .unwrap_or(0)
}

pub(super) fn get_glyph(
    font: i16,
    size: i16,
    ch: char,
) -> Option<(&'static crate::quickdraw::fonts::Glyph, &'static [u8])> {
    // PPC text passes MacRoman bytes widened to char without Unicode decoding.
    const NONBREAKING_SPACE: char = 0xCAu8 as char;
    const PER_MILLE: char = 0xE4u8 as char;
    const SINGLE_LOW_QUOTE: char = 0xE2u8 as char;
    const DOUBLE_LOW_QUOTE: char = 0xE3u8 as char;
    const DOUBLE_DAGGER: char = 0xE0u8 as char;
    const MIDDLE_DOT: char = 0xE1u8 as char;
    const FI_LIGATURE: char = 0xDEu8 as char;
    const FL_LIGATURE: char = 0xDFu8 as char;
    const SINGLE_LEFT: char = 0xDCu8 as char;
    const SINGLE_RIGHT: char = 0xDDu8 as char;
    const OMEGA: char = 0xBDu8 as char;
    const INFINITY: char = 0xB0u8 as char;
    const CAPITAL_SLASHED_O: char = 0xAFu8 as char;
    const LOGICAL_NOT: char = 0xC2u8 as char;
    const DIVISION: char = 0xD6u8 as char;
    const SMALL_Y_DIAERESIS: char = 0xD8u8 as char;
    const CAPITAL_Y_DIAERESIS: char = 0xD9u8 as char;
    const LOZENGE: char = 0xD7u8 as char;
    const CAPITAL_OE: char = 0xCEu8 as char;
    const SMALL_OE: char = 0xCFu8 as char;
    const CAPITAL_A_TILDE: char = 0xCCu8 as char;
    const CAPITAL_O_ACUTE: char = 0xEEu8 as char;
    const CAPITAL_O_CIRCUMFLEX: char = 0xEFu8 as char;
    const CAPITAL_O_GRAVE: char = 0xF1u8 as char;
    const CAPITAL_U_ACUTE: char = 0xF2u8 as char;
    const CAPITAL_U_CIRCUMFLEX: char = 0xF3u8 as char;
    const DOTLESS_I: char = 0xF5u8 as char;
    const SPACING_CIRCUMFLEX: char = 0xF6u8 as char;
    const SPACING_TILDE: char = 0xF7u8 as char;
    const SPACING_MACRON: char = 0xF8u8 as char;
    const SPACING_BREVE: char = 0xF9u8 as char;
    const SPACING_DOT_ABOVE: char = 0xFAu8 as char;
    const SPACING_RING_ABOVE: char = 0xFBu8 as char;
    const SPACING_CEDILLA: char = 0xFCu8 as char;
    const SPACING_DOUBLE_ACUTE: char = 0xFDu8 as char;
    const SPACING_OGONEK: char = 0xFEu8 as char;
    const SPACING_CARON: char = 0xFFu8 as char;
    const CAPITAL_U_GRAVE: char = 0xF4u8 as char;
    const CAPITAL_O_TILDE: char = 0xCDu8 as char;
    const CAPITAL_A_CIRCUMFLEX: char = 0xE5u8 as char;
    const CAPITAL_E_CIRCUMFLEX: char = 0xE6u8 as char;
    const CAPITAL_A_ACUTE: char = 0xE7u8 as char;
    const CAPITAL_E_DIAERESIS: char = 0xE8u8 as char;
    const CAPITAL_E_GRAVE: char = 0xE9u8 as char;
    const CAPITAL_I_ACUTE: char = 0xEAu8 as char;
    const CAPITAL_I_CIRCUMFLEX: char = 0xEBu8 as char;
    const CAPITAL_I_DIAERESIS: char = 0xECu8 as char;
    const CAPITAL_I_GRAVE: char = 0xEDu8 as char;
    const CAPITAL_A_GRAVE: char = 0xCBu8 as char;
    const FLORIN: char = 0xC4u8 as char;
    const APPROX_EQUAL: char = 0xC5u8 as char;
    const INCREMENT: char = 0xC6u8 as char;
    const SQUARE_ROOT: char = 0xC3u8 as char;
    const INVERTED_QUESTION: char = 0xC0u8 as char;
    const INVERTED_EXCLAMATION: char = 0xC1u8 as char;
    const SMALL_AE: char = 0xBEu8 as char;
    const SMALL_SLASHED_O: char = 0xBFu8 as char;
    const CAPITAL_AE: char = 0xAEu8 as char;
    const NOT_EQUAL: char = 0xADu8 as char;
    const ACUTE: char = 0xABu8 as char;
    const DIAERESIS: char = 0xACu8 as char;
    const TRADEMARK: char = 0xAAu8 as char;
    const PILCROW: char = 0xA6u8 as char;
    const MICRO_SIGN: char = 0xB5u8 as char;
    const PARTIAL_DIFFERENTIAL: char = 0xB6u8 as char;
    const SUMMATION: char = 0xB7u8 as char;
    const PRODUCT: char = 0xB8u8 as char;
    const PI: char = 0xB9u8 as char;
    const INTEGRAL: char = 0xBAu8 as char;
    const FEMININE_ORDINAL: char = 0xBBu8 as char;
    const MASCULINE_ORDINAL: char = 0xBCu8 as char;
    const LESS_EQUAL: char = 0xB2u8 as char;
    const GREATER_EQUAL: char = 0xB3u8 as char;
    const PLUS_MINUS: char = 0xB1u8 as char;
    const SECTION_SIGN: char = 0xA4u8 as char;
    // Match the Chicago 12 glyphs in Mac OS 8.1 edit fields.
    // Chicago 12 on Mac OS 8.1 mirrors the two braces within five-pixel cells.
    if matches!(ch, '@' | '#' | '$' | '%' | '&' | '*' | '+' | '/' | '<' | '=' | '>' | '?' | '[' | '\\' | ']' | '^' | '_' | '{' | '|' | '}' | SECTION_SIGN | PILCROW | TRADEMARK | ACUTE | DIAERESIS | NOT_EQUAL | CAPITAL_AE | CAPITAL_SLASHED_O | SMALL_AE | SMALL_SLASHED_O | INVERTED_QUESTION | INVERTED_EXCLAMATION | LOGICAL_NOT | SQUARE_ROOT | CAPITAL_A_GRAVE | CAPITAL_A_CIRCUMFLEX | CAPITAL_E_CIRCUMFLEX | CAPITAL_A_ACUTE | CAPITAL_E_DIAERESIS | CAPITAL_E_GRAVE
        | CAPITAL_I_ACUTE | CAPITAL_I_CIRCUMFLEX | CAPITAL_I_DIAERESIS | CAPITAL_I_GRAVE
        | CAPITAL_A_TILDE | CAPITAL_O_TILDE
        | CAPITAL_O_ACUTE | CAPITAL_O_CIRCUMFLEX | CAPITAL_O_GRAVE
        | CAPITAL_U_ACUTE | CAPITAL_U_CIRCUMFLEX | CAPITAL_U_GRAVE
        | DOTLESS_I | SPACING_CIRCUMFLEX | SPACING_TILDE
        | SPACING_MACRON | SPACING_BREVE | SPACING_DOT_ABOVE
        | SPACING_RING_ABOVE | SPACING_CEDILLA | SPACING_DOUBLE_ACUTE
        | SPACING_OGONEK | SPACING_CARON
        | CAPITAL_OE | SMALL_OE | DIVISION | LOZENGE | SMALL_Y_DIAERESIS | CAPITAL_Y_DIAERESIS | FLORIN | APPROX_EQUAL | INCREMENT | NONBREAKING_SPACE | SINGLE_LEFT | SINGLE_RIGHT | FI_LIGATURE | FL_LIGATURE | DOUBLE_DAGGER | MIDDLE_DOT | SINGLE_LOW_QUOTE | DOUBLE_LOW_QUOTE | PER_MILLE | OMEGA | INFINITY | PLUS_MINUS | LESS_EQUAL | GREATER_EQUAL | MICRO_SIGN | PARTIAL_DIFFERENTIAL | SUMMATION | PRODUCT | PI | INTEGRAL | FEMININE_ORDINAL | MASCULINE_ORDINAL)
        && font == PPC_QD_TEXT_FONT_DEFAULT
        && matches!(size, 0 | 12)
        && crate::quickdraw::fonts::bundled_face_in_use(font, 12)
    {
        use crate::quickdraw::fonts::Glyph;
        use std::sync::LazyLock;

        if ch == DOTLESS_I {
            const STEM: Glyph = Glyph {
                width: 2, height: 7, origin_x: 1, origin_y: -7, advance: 4, data_offset: 0,
            };
            return Some((&STEM, &[255; 14]));
        }
        // These are spacing accents with their own advance, distinct from ASCII ^ and ~.
        const CIRCUMFLEX: Glyph = Glyph {
            width: 4, height: 2, origin_x: 1, origin_y: -10, advance: 6, data_offset: 0,
        };
        const TILDE: Glyph = Glyph { width: 5, origin_y: -11, ..CIRCUMFLEX };
        const MACRON: Glyph = Glyph { height: 1, origin_y: -9, ..CIRCUMFLEX };
        const BREVE: Glyph = Glyph { origin_y: -11, ..CIRCUMFLEX };
        const DOT_ABOVE: Glyph = Glyph { width: 2, origin_x: 2, ..BREVE };
        const RING_ABOVE: Glyph = Glyph { height: 3, origin_y: -12, ..CIRCUMFLEX };
        const CEDILLA: Glyph = Glyph { width: 3, origin_x: 2, origin_y: 0, ..RING_ABOVE };
        const OGONEK: Glyph = Glyph { width: 2, ..CEDILLA };
        // The last column of the double acute overhangs its six-pixel advance.
        const DOUBLE_ACUTE: Glyph = Glyph { width: 6, ..CIRCUMFLEX };
        match ch {
            SPACING_CIRCUMFLEX => return Some((&CIRCUMFLEX, &[0, 255, 255, 0, 255, 0, 0, 255])),
            SPACING_TILDE => return Some((&TILDE, &[0, 255, 255, 0, 255, 255, 0, 255, 255, 0])),
            SPACING_MACRON => return Some((&MACRON, &[255; 4])),
            SPACING_BREVE => return Some((&BREVE, &[255, 0, 0, 255, 0, 255, 255, 0])),
            SPACING_DOT_ABOVE => return Some((&DOT_ABOVE, &[255; 4])),
            SPACING_RING_ABOVE => return Some((&RING_ABOVE, &[
                0, 255, 255, 0,
                255, 0, 0, 255,
                0, 255, 255, 0,
            ])),
            SPACING_CEDILLA => return Some((&CEDILLA, &[0, 255, 0, 0, 0, 255, 255, 255, 0])),
            SPACING_DOUBLE_ACUTE => return Some((&DOUBLE_ACUTE, &[
                0, 255, 255, 0, 255, 255,
                255, 255, 0, 255, 255, 0,
            ])),
            SPACING_OGONEK => return Some((&OGONEK, &[0, 255, 255, 0, 255, 255])),
            SPACING_CARON => return Some((&CIRCUMFLEX, &[255, 0, 0, 255, 0, 255, 255, 0])),
            _ => {}
        }

        if ch == PER_MILLE {
            // Chicago 12 uses all 15 columns, including the last circle.
            const SIGN: Glyph = Glyph {
                width: 15, height: 9, origin_x: 0, origin_y: -9, advance: 15, data_offset: 0,
            };
            static INK: LazyLock<[u8; 135]> = LazyLock::new(|| {
                let rows = [0x3880, 0x6C80, 0x6D00, 0x3900, 0x0200, 0x05CE, 0x077B, 0x0B7B, 0x09CE];
                std::array::from_fn(|i| if rows[i / 15] & (0x4000 >> (i % 15)) != 0 { 255 } else { 0 })
            });
            return Some((&SIGN, &INK[..]));
        }

        if matches!(ch, SMALL_Y_DIAERESIS | CAPITAL_Y_DIAERESIS) {
            // Chicago 12 uses the full advance for the ink. The lower-case
            // descender extends two rows below the baseline.
            const SMALL: Glyph = Glyph {
                width: 7, height: 12, origin_x: 0, origin_y: -10, advance: 7, data_offset: 0,
            };
            const CAPITAL: Glyph = Glyph {
                width: 8, height: 12, origin_x: 0, origin_y: -12, advance: 8, data_offset: 0,
            };
            static SMALL_INK: LazyLock<[u8; 84]> = LazyLock::new(|| {
                let rows = [0x22, 0x22, 0, 0x63, 0x63, 0x32, 0x36, 0x1C, 0x1C, 0x08, 0x18, 0x30];
                std::array::from_fn(|i| if rows[i / 7] & (0x40 >> (i % 7)) != 0 { 255 } else { 0 })
            });
            static CAPITAL_INK: LazyLock<[u8; 96]> = LazyLock::new(|| {
                let rows = [0x22, 0x22, 0, 0xE3, 0x62, 0x66, 0x34, 0x3C, 0x18, 0x18, 0x18, 0x18];
                std::array::from_fn(|i| if rows[i / 8] & (0x80 >> (i % 8)) != 0 { 255 } else { 0 })
            });
            return if ch == SMALL_Y_DIAERESIS {
                Some((&SMALL, &*SMALL_INK))
            } else {
                Some((&CAPITAL, &*CAPITAL_INK))
            };
        }

        // Mac OS 8.1 Chicago 12 uses a two-row division bar and an eight-pixel lozenge cell.
        if ch == DIVISION {
            const SIGN: Glyph = Glyph {
                width: 6, height: 8, origin_x: 1, origin_y: -8, advance: 7, data_offset: 0,
            };
            static INK: LazyLock<[u8; 48]> = LazyLock::new(|| {
                let rows = [0x0C, 0x0C, 0, 0x3F, 0x3F, 0, 0x0C, 0x0C];
                std::array::from_fn(|i| if rows[i / 6] & (0x20 >> (i % 6)) != 0 { 255 } else { 0 })
            });
            return Some((&SIGN, &*INK));
        }
        if ch == LOZENGE {
            const SIGN: Glyph = Glyph {
                width: 7, height: 7, origin_x: 1, origin_y: -7, advance: 8, data_offset: 0,
            };
            static INK: LazyLock<[u8; 49]> = LazyLock::new(|| {
                let rows = [0x08, 0x14, 0x22, 0x41, 0x22, 0x14, 0x08];
                std::array::from_fn(|i| if rows[i / 7] & (0x40 >> (i % 7)) != 0 { 255 } else { 0 })
            });
            return Some((&SIGN, &*INK));
        }

        if matches!(ch, CAPITAL_OE | SMALL_OE) {
            // Chicago 12 gives lowercase œ a wider cell than uppercase Œ.
            const CAPITAL: Glyph = Glyph {
                width: 11, height: 9, origin_x: 0, origin_y: -9, advance: 11, data_offset: 0,
            };
            const SMALL: Glyph = Glyph {
                width: 12, height: 7, origin_x: 0, origin_y: -7, advance: 12, data_offset: 0,
            };
            static CAPITAL_INK: LazyLock<[u8; 99]> = LazyLock::new(|| {
                let rows = [0x1FF, 0x330, 0x630, 0x630, 0x63E, 0x630, 0x630, 0x330, 0x1FF];
                std::array::from_fn(|i| if rows[i / 11] & (0x400 >> (i % 11)) != 0 { 255 } else { 0 })
            });
            static SMALL_INK: LazyLock<[u8; 84]> = LazyLock::new(|| {
                let rows = [0x3DC, 0x666, 0x666, 0x67E, 0x660, 0x660, 0x3DE];
                std::array::from_fn(|i| if rows[i / 12] & (0x800 >> (i % 12)) != 0 { 255 } else { 0 })
            });
            return if ch == CAPITAL_OE {
                Some((&CAPITAL, &*CAPITAL_INK))
            } else {
                Some((&SMALL, &*SMALL_INK))
            };
        }

        if matches!(ch, FEMININE_ORDINAL | MASCULINE_ORDINAL) {
            const ORDINAL: Glyph = Glyph {
                width: 5, height: 7, origin_x: 1, origin_y: -9, advance: 6, data_offset: 0,
            };
            fn ink(rows: [u8; 7]) -> [u8; 35] {
                std::array::from_fn(|i| if rows[i / 5] & (16 >> (i % 5)) != 0 { 255 } else { 0 })
            }
            static FEMININE: LazyLock<[u8; 35]> = LazyLock::new(|| ink([
                0b01110, 0b00011, 0b01111, 0b11011, 0b01111, 0, 0b11111,
            ]));
            static MASCULINE: LazyLock<[u8; 35]> = LazyLock::new(|| ink([
                0b01110, 0b11011, 0b11011, 0b11011, 0b01110, 0, 0b11111,
            ]));
            let data = if ch == FEMININE_ORDINAL { &*FEMININE } else { &*MASCULINE };
            return Some((&ORDINAL, data));
        }

        if matches!(ch, MICRO_SIGN | PARTIAL_DIFFERENTIAL) {
            const PARTIAL: Glyph = Glyph {
                width: 6, height: 9, origin_x: 1, origin_y: -9, advance: 8, data_offset: 0,
            };
            // The micro sign descends two pixels below the baseline.
            const MICRO: Glyph = Glyph { origin_y: -7, ..PARTIAL };
            fn ink(rows: [u8; 9]) -> [u8; 54] {
                std::array::from_fn(|i| if rows[i / 6] & (32 >> (i % 6)) != 0 { 255 } else { 0 })
            }
            static MICRO_INK: LazyLock<[u8; 54]> = LazyLock::new(|| ink([
                0b110011, 0b110011, 0b110011, 0b110011, 0b110011,
                0b110111, 0b111011, 0b110000, 0b110000,
            ]));
            static PARTIAL_INK: LazyLock<[u8; 54]> = LazyLock::new(|| ink([
                0b011100, 0b000110, 0b000011, 0b011111, 0b110011,
                0b110011, 0b110011, 0b110011, 0b011110,
            ]));
            return if ch == MICRO_SIGN {
                Some((&MICRO, &*MICRO_INK))
            } else {
                Some((&PARTIAL, &*PARTIAL_INK))
            };
        }

        if ch == INTEGRAL {
            const SYMBOL: Glyph = Glyph {
                width: 6, height: 11, origin_x: 0, origin_y: -9, advance: 6, data_offset: 0,
            };
            static INK: LazyLock<[u8; 66]> = LazyLock::new(|| {
                std::array::from_fn(|i| {
                    let row = match i / 6 {
                        0 => 0b000111,
                        10 => 0b111000,
                        _ => 0b001100,
                    };
                    if row & (32 >> (i % 6)) != 0 { 255 } else { 0 }
                })
            });
            return Some((&SYMBOL, &*INK));
        }

        if matches!(ch, SUMMATION | PRODUCT | PI) {
            // Chicago 12 leaves a leading column on the sum, but adjacent products touch.
            const SUM: Glyph = Glyph {
                width: 6, height: 9, origin_x: 1, origin_y: -9, advance: 7, data_offset: 0,
            };
            const PROD: Glyph = Glyph {
                width: 8, height: 9, origin_x: 0, origin_y: -9, advance: 8, data_offset: 0,
            };
            // Lowercase pi shares the product sign's top bar but has shorter stems.
            const LOWER_PI: Glyph = Glyph { height: 7, origin_y: -7, ..PROD };
            static SUM_INK: LazyLock<[u8; 54]> = LazyLock::new(|| {
                const ROWS: [u8; 9] = [
                    0b111111, 0b111000, 0b011100, 0b001110, 0b000110,
                    0b001100, 0b011000, 0b111111, 0b111111,
                ];
                std::array::from_fn(|i| if ROWS[i / 6] & (32 >> (i % 6)) != 0 { 255 } else { 0 })
            });
            static PROD_INK: LazyLock<[u8; 72]> = LazyLock::new(|| {
                std::array::from_fn(|i| {
                    if i < 8 || matches!(i % 8, 1 | 2 | 5 | 6) { 255 } else { 0 }
                })
            });
            return if ch == SUMMATION {
                Some((&SUM, &*SUM_INK))
            } else if ch == PI {
                Some((&LOWER_PI, &PROD_INK[..8 * 7]))
            } else {
                Some((&PROD, &*PROD_INK))
            };
        }

        if matches!(ch, LESS_EQUAL | GREATER_EQUAL) {
            const SYMBOL: Glyph = Glyph {
                width: 5, height: 9, origin_x: 1, origin_y: -8, advance: 6, data_offset: 0,
            };
            // Chicago 12 mirrors the chevron above a two-row bar.
            const ROWS: [u8; 9] = [
                0b00110, 0b01100, 0b11000, 0b11000, 0b01100, 0b00110, 0, 0b11111, 0b11111,
            ];
            static LESS: LazyLock<[u8; 45]> = LazyLock::new(|| {
                std::array::from_fn(|i| if ROWS[i / 5] & (16 >> (i % 5)) != 0 { 255 } else { 0 })
            });
            static GREATER: LazyLock<[u8; 45]> = LazyLock::new(|| {
                std::array::from_fn(|i| if ROWS[i / 5] & (1 << (i % 5)) != 0 { 255 } else { 0 })
            });
            return Some((&SYMBOL, if ch == LESS_EQUAL { &*LESS } else { &*GREATER }));
        }

        if ch == NONBREAKING_SPACE {
            // Chicago 12 advances eight pixels for MacRoman 0xCA in Mac OS 8.1.
            const BLANK: Glyph = Glyph {
                width: 0, height: 0, origin_x: 0, origin_y: 0, advance: 8, data_offset: 0,
            };
            return Some((&BLANK, &[]));
        }
        if matches!(ch, SINGLE_LOW_QUOTE | DOUBLE_LOW_QUOTE) {
            // Chicago 12 repeats the single mark three pixels to the right.
            const SINGLE: Glyph = Glyph {
                width: 2, height: 4, origin_x: 1, origin_y: -2, advance: 4, data_offset: 0,
            };
            const DOUBLE: Glyph = Glyph { width: 5, advance: 7, ..SINGLE };
            const SINGLE_INK: [[u8; 2]; 4] = [[255, 255], [255, 255], [0, 255], [255, 0]];
            const DOUBLE_INK: [[u8; 5]; 4] = [
                [255, 255, 0, 255, 255],
                [255, 255, 0, 255, 255],
                [0, 255, 0, 0, 255],
                [255, 0, 0, 255, 0],
            ];
            return if ch == SINGLE_LOW_QUOTE {
                Some((&SINGLE, SINGLE_INK.as_flattened()))
            } else {
                Some((&DOUBLE, DOUBLE_INK.as_flattened()))
            };
        }

        // Chicago 12 on Mac OS 8.1 places both marks one pixel inside the cell.
        if ch == DOUBLE_DAGGER {
            const DAGGER: Glyph = Glyph {
                width: 4, height: 11, origin_x: 1, origin_y: -9, advance: 5, data_offset: 0,
            };
            const STEM: [u8; 4] = [0, 255, 255, 0];
            const BAR: [u8; 4] = [255; 4];
            const INK: [[u8; 4]; 11] = [
                STEM, STEM, BAR, STEM, BAR, STEM, STEM, STEM, STEM, STEM, STEM,
            ];
            return Some((&DAGGER, INK.as_flattened()));
        }
        if ch == MIDDLE_DOT {
            const DOT: Glyph = Glyph {
                width: 2, height: 2, origin_x: 1, origin_y: -5, advance: 4, data_offset: 0,
            };
            return Some((&DOT, &[255; 4]));
        }

        if matches!(ch, FI_LIGATURE | FL_LIGATURE) {
            // Both ligatures share the stems. Only ﬁ has a trailing blank column.
            const FI: Glyph = Glyph {
                width: 7, height: 9, origin_x: 0, origin_y: -9, advance: 8, data_offset: 0,
            };
            const FL: Glyph = Glyph { advance: 7, ..FI };
            const STEMS: [u8; 7] = [0, 255, 255, 0, 0, 255, 255];
            const FI_INK: [[u8; 7]; 9] = [
                [0, 0, 255, 255, 255, 0, 0],
                [0, 255, 255, 0, 0, 0, 0],
                [255; 7],
                STEMS, STEMS, STEMS, STEMS, STEMS, STEMS,
            ];
            const FL_INK: [[u8; 7]; 9] = [
                [0, 0, 255, 255, 255, 255, 255],
                STEMS,
                [255, 255, 255, 255, 0, 255, 255],
                STEMS, STEMS, STEMS, STEMS, STEMS, STEMS,
            ];
            return Some(if ch == FI_LIGATURE {
                (&FI, FI_INK.as_flattened())
            } else {
                (&FL, FL_INK.as_flattened())
            });
        }

        // Chicago 12 single guillemets have different bearings and advances.
        if matches!(ch, SINGLE_LEFT | SINGLE_RIGHT) {
            const LEFT: Glyph = Glyph {
                width: 3, height: 6, origin_x: 0, origin_y: -6, advance: 5, data_offset: 0,
            };
            const RIGHT: Glyph = Glyph {
                origin_x: 1, advance: 4, ..LEFT
            };
            const OPEN: [[u8; 3]; 6] = [
                [0, 0, 255], [0, 255, 255], [255, 255, 0],
                [255, 255, 0], [0, 255, 255], [0, 0, 255],
            ];
            const CLOSE: [[u8; 3]; 6] = [
                [255, 0, 0], [255, 255, 0], [0, 255, 255],
                [0, 255, 255], [255, 255, 0], [255, 0, 0],
            ];
            return Some(if ch == SINGLE_LEFT {
                (&LEFT, OPEN.as_flattened())
            } else {
                (&RIGHT, CLOSE.as_flattened())
            });
        }

        if ch == OMEGA {
            const SIGN: Glyph = Glyph {
                width: 8, height: 9, origin_x: 1, origin_y: -9, advance: 9, data_offset: 0,
            };
            static INK: LazyLock<[u8; 72]> = LazyLock::new(|| {
                let rows = [0x3C, 0x66, 0xC3, 0xC3, 0xC3, 0xC3, 0x66, 0x24, 0xE7];
                std::array::from_fn(|i| if rows[i / 8] & (0x80 >> (i % 8)) != 0 { 255 } else { 0 })
            });
            return Some((&SIGN, &*INK));
        }
        if ch == INFINITY {
            const SYMBOL: Glyph = Glyph {
                width: 7, height: 4, origin_x: 1, origin_y: -6, advance: 9, data_offset: 0,
            };
            static INK: LazyLock<[u8; 28]> = LazyLock::new(|| {
                let rows = [0b0110110, 0b1011001, 0b1001101, 0b0110110];
                std::array::from_fn(|i| if rows[i / 7] & (64 >> (i % 7)) != 0 { 255 } else { 0 })
            });
            return Some((&SYMBOL, &*INK));
        }

        if matches!(ch, CAPITAL_I_ACUTE | CAPITAL_I_CIRCUMFLEX | CAPITAL_I_DIAERESIS | CAPITAL_I_GRAVE) {
            const LETTER: Glyph = Glyph {
                width: 5, height: 12, origin_x: 0, origin_y: -12, advance: 5, data_offset: 0,
            };
            const STEM: [u8; 5] = [0, 0, 255, 255, 0];
            const DOTS: [u8; 5] = [0, 255, 0, 0, 255];
            const fn bitmap(top: [u8; 5], bottom: [u8; 5]) -> [[u8; 5]; 12] {
                let mut rows = [STEM; 12];
                rows[0] = top;
                rows[1] = bottom;
                rows[2] = [0; 5];
                rows
            }
            const ACUTE_I: [[u8; 5]; 12] = bitmap([0, 0, 0, 255, 255], STEM);
            const CIRCUMFLEX_I: [[u8; 5]; 12] = bitmap(STEM, DOTS);
            const DIAERESIS_I: [[u8; 5]; 12] = bitmap(DOTS, DOTS);
            const GRAVE_I: [[u8; 5]; 12] = bitmap([0, 255, 255, 0, 0], STEM);
            let ink = match ch {
                CAPITAL_I_ACUTE => &ACUTE_I,
                CAPITAL_I_CIRCUMFLEX => &CIRCUMFLEX_I,
                CAPITAL_I_DIAERESIS => &DIAERESIS_I,
                _ => &GRAVE_I,
            };
            return Some((&LETTER, ink.as_flattened()));
        }

        if matches!(ch, CAPITAL_E_CIRCUMFLEX | CAPITAL_E_DIAERESIS | CAPITAL_E_GRAVE) {
            const LETTER: Glyph = Glyph {
                width: 7, height: 12, origin_x: 0, origin_y: -12, advance: 7, data_offset: 0,
            };
            fn bitmap(accent: [u8; 2]) -> [u8; 84] {
                let rows = [
                    accent[0], accent[1], 0, 0x7E, 0x60, 0x60, 0x60, 0x7C, 0x60, 0x60, 0x60, 0x7E,
                ];
                std::array::from_fn(|i| if rows[i / 7] & (128 >> (i % 7)) != 0 { 255 } else { 0 })
            }
            static CIRCUMFLEX: LazyLock<[u8; 84]> = LazyLock::new(|| bitmap([0x18, 0x24]));
            static DIAERESIS: LazyLock<[u8; 84]> = LazyLock::new(|| bitmap([0x24, 0x24]));
            static GRAVE: LazyLock<[u8; 84]> = LazyLock::new(|| bitmap([0x30, 0x18]));
            let ink = match ch {
                CAPITAL_E_CIRCUMFLEX => &CIRCUMFLEX,
                CAPITAL_E_DIAERESIS => &DIAERESIS,
                _ => &GRAVE,
            };
            return Some((&LETTER, &**ink));
        }

        if matches!(ch, CAPITAL_A_GRAVE | CAPITAL_A_CIRCUMFLEX | CAPITAL_A_ACUTE | CAPITAL_A_TILDE | CAPITAL_O_TILDE
            | CAPITAL_O_ACUTE | CAPITAL_O_CIRCUMFLEX | CAPITAL_O_GRAVE
            | CAPITAL_U_ACUTE | CAPITAL_U_CIRCUMFLEX | CAPITAL_U_GRAVE) {
            const LETTER: Glyph = Glyph {
                width: 8, height: 12, origin_x: 0, origin_y: -12, advance: 8, data_offset: 0,
            };
            // Chicago 12 positions the tilde differently over A and O.
            fn bitmap(rows: [u8; 12]) -> [u8; 96] {
                std::array::from_fn(|i| if rows[i / 8] & (128 >> (i % 8)) != 0 { 255 } else { 0 })
            }
            static A_GRAVE: LazyLock<[u8; 96]> = LazyLock::new(|| bitmap([
                0x30, 0x18, 0x00, 0x18, 0x18, 0x3C, 0x3C, 0x26, 0x66, 0x7E, 0xC3, 0xC3,
            ]));
            static A_CIRCUMFLEX: LazyLock<[u8; 96]> = LazyLock::new(|| bitmap([
                0x18, 0x24, 0x00, 0x18, 0x18, 0x3C, 0x3C, 0x26, 0x66, 0x7E, 0xC3, 0xC3,
            ]));
            static A_ACUTE: LazyLock<[u8; 96]> = LazyLock::new(|| bitmap([
                0x0C, 0x18, 0x00, 0x18, 0x18, 0x3C, 0x3C, 0x26, 0x66, 0x7E, 0xC3, 0xC3,
            ]));
            static A_TILDE: LazyLock<[u8; 96]> = LazyLock::new(|| bitmap([
                0x34, 0x58, 0x00, 0x18, 0x18, 0x3C, 0x3C, 0x26, 0x66, 0x7E, 0xC3, 0xC3,
            ]));
            fn accented_o(top: u8, bottom: u8) -> [u8; 96] {
                bitmap([top, bottom, 0, 0x1C, 0x36, 0x63, 0x63, 0x63, 0x63, 0x63, 0x36, 0x1C])
            }
            static O_TILDE: LazyLock<[u8; 96]> = LazyLock::new(|| accented_o(0x0D, 0x16));
            static O_ACUTE: LazyLock<[u8; 96]> = LazyLock::new(|| accented_o(0x06, 0x0C));
            static O_CIRCUMFLEX: LazyLock<[u8; 96]> = LazyLock::new(|| accented_o(0x0C, 0x12));
            static O_GRAVE: LazyLock<[u8; 96]> = LazyLock::new(|| accented_o(0x18, 0x0C));
            fn accented_u(top: u8, bottom: u8) -> [u8; 96] {
                bitmap([top, bottom, 0, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x61, 0x32, 0x1C])
            }
            static U_ACUTE: LazyLock<[u8; 96]> = LazyLock::new(|| accented_u(0x06, 0x0C));
            static U_CIRCUMFLEX: LazyLock<[u8; 96]> = LazyLock::new(|| accented_u(0x0C, 0x12));
            static U_GRAVE: LazyLock<[u8; 96]> = LazyLock::new(|| accented_u(0x18, 0x0C));
            let ink = match ch {
                CAPITAL_A_CIRCUMFLEX => &A_CIRCUMFLEX,
                CAPITAL_A_ACUTE => &A_ACUTE,
                CAPITAL_A_TILDE => &A_TILDE,
                CAPITAL_O_ACUTE => &O_ACUTE,
                CAPITAL_O_CIRCUMFLEX => &O_CIRCUMFLEX,
                CAPITAL_O_GRAVE => &O_GRAVE,
                CAPITAL_U_ACUTE => &U_ACUTE,
                CAPITAL_U_CIRCUMFLEX => &U_CIRCUMFLEX,
                CAPITAL_U_GRAVE => &U_GRAVE,
                CAPITAL_O_TILDE => &O_TILDE,
                _ => &A_GRAVE,
            };
            return Some((&LETTER, &**ink));
        }

        if ch == FLORIN {
            const SIGN: Glyph = Glyph {
                width: 6, height: 11, origin_x: 0, origin_y: -9, advance: 6, data_offset: 0,
            };
            static INK: LazyLock<[u8; 66]> = LazyLock::new(|| {
                let rows = [
                    0b000111, 0b001100, 0b001100, 0b001100, 0b011110, 0b001100,
                    0b001100, 0b001100, 0b001100, 0b001100, 0b111000,
                ];
                std::array::from_fn(|i| if rows[i / 6] & (32 >> (i % 6)) != 0 { 255 } else { 0 })
            });
            return Some((&SIGN, &*INK));
        }

        if ch == APPROX_EQUAL {
            const SIGN: Glyph = Glyph {
                width: 5, height: 5, origin_x: 1, origin_y: -6, advance: 7, data_offset: 0,
            };
            static INK: LazyLock<[u8; 25]> = LazyLock::new(|| {
                let rows = [0b01101, 0b10110, 0, 0b01101, 0b10110];
                std::array::from_fn(|i| if rows[i / 5] & (16 >> (i % 5)) != 0 { 255 } else { 0 })
            });
            return Some((&SIGN, &*INK));
        }

        if ch == INCREMENT {
            const SIGN: Glyph = Glyph {
                width: 8, height: 9, origin_x: 0, origin_y: -9, advance: 8, data_offset: 0,
            };
            static INK: LazyLock<[u8; 72]> = LazyLock::new(|| {
                let rows = [0x18, 0x18, 0x38, 0x2C, 0x2C, 0x6E, 0x46, 0xC6, 0xFF];
                std::array::from_fn(|i| if rows[i / 8] & (128 >> (i % 8)) != 0 { 255 } else { 0 })
            });
            return Some((&SIGN, &*INK));
        }

        if ch == LOGICAL_NOT {
            const SIGN: Glyph = Glyph {
                width: 5, height: 3, origin_x: 1, origin_y: -5, advance: 7, data_offset: 0,
            };
            static INK: [u8; 15] = [
                255, 255, 255, 255, 255,
                255, 255, 255, 255, 255,
                0, 0, 0, 0, 255,
            ];
            return Some((&SIGN, &INK));
        }

        if ch == SQUARE_ROOT {
            const SIGN: Glyph = Glyph {
                width: 8, height: 9, origin_x: 0, origin_y: -9, advance: 7, data_offset: 0,
            };
            static INK: LazyLock<[u8; 72]> = LazyLock::new(|| {
                let rows = [0x01, 0x03, 0x02, 0x06, 0x04, 0xCC, 0xE8, 0x78, 0x30];
                std::array::from_fn(|i| if rows[i / 8] & (128 >> (i % 8)) != 0 { 255 } else { 0 })
            });
            return Some((&SIGN, &*INK));
        }

        if ch == INVERTED_QUESTION {
            const MARK: Glyph = Glyph {
                width: 5, height: 9, origin_x: 1, origin_y: -9, advance: 6, data_offset: 0,
            };
            static INK: LazyLock<[u8; 45]> = LazyLock::new(|| {
                let rows = [0b00110, 0b00110, 0, 0b00110, 0b00110, 0b01100, 0b11000, 0b11000, 0b01111];
                std::array::from_fn(|i| if rows[i / 5] & (16 >> (i % 5)) != 0 { 255 } else { 0 })
            });
            return Some((&MARK, &*INK));
        }

        if ch == INVERTED_EXCLAMATION {
            const MARK: Glyph = Glyph {
                width: 2, height: 9, origin_x: 2, origin_y: -9, advance: 5, data_offset: 0,
            };
            static INK: [u8; 18] = [
                255, 255, 255, 255, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
            ];
            return Some((&MARK, &INK));
        }

        if ch == SMALL_AE {
            const LETTER: Glyph = Glyph {
                width: 10, height: 7, origin_x: 1, origin_y: -7, advance: 12, data_offset: 0,
            };
            static INK: LazyLock<[u8; 70]> = LazyLock::new(|| {
                let rows = [
                    0b0111101110, 0b0000110011, 0b0111110011,
                    0b1100111111, 0b1100110000, 0b1101110000,
                    0b0110001111,
                ];
                std::array::from_fn(|i| if rows[i / 10] & (512 >> (i % 10)) != 0 { 255 } else { 0 })
            });
            return Some((&LETTER, &*INK));
        }

        if ch == SMALL_SLASHED_O {
            const LETTER: Glyph = Glyph {
                width: 6, height: 9, origin_x: 1, origin_y: -8, advance: 8, data_offset: 0,
            };
            static INK: LazyLock<[u8; 54]> = LazyLock::new(|| {
                let rows = [
                    0b000001, 0b011110, 0b110011,
                    0b110111, 0b111011, 0b111011,
                    0b110011, 0b011110, 0b100000,
                ];
                std::array::from_fn(|i| if rows[i / 6] & (32 >> (i % 6)) != 0 { 255 } else { 0 })
            });
            return Some((&LETTER, &*INK));
        }

        if ch == CAPITAL_SLASHED_O {
            // The upper tip of the slash extends into the next cell.
            const LETTER: Glyph = Glyph {
                width: 8, height: 9, origin_x: 1, origin_y: -9, advance: 8, data_offset: 0,
            };
            static INK: LazyLock<[u8; 72]> = LazyLock::new(|| {
                let rows = [
                    0b00111001, 0b01101110, 0b11000110,
                    0b11001110, 0b11010110, 0b11010110,
                    0b11100110, 0b01101100, 0b10111000,
                ];
                std::array::from_fn(|i| if rows[i / 8] & (128 >> (i % 8)) != 0 { 255 } else { 0 })
            });
            return Some((&LETTER, &*INK));
        }

        if ch == CAPITAL_AE {
            const LETTER: Glyph = Glyph {
                width: 10, height: 9, origin_x: 0, origin_y: -9, advance: 10, data_offset: 0,
            };
            static INK: LazyLock<[u8; 90]> = LazyLock::new(|| {
                let rows = [
                    0b0000111111, 0b0001111000, 0b0001111000,
                    0b0011011000, 0b0011011110, 0b0110011000,
                    0b0111111000, 0b1100011000, 0b1100011111,
                ];
                std::array::from_fn(|i| if rows[i / 10] & (512 >> (i % 10)) != 0 { 255 } else { 0 })
            });
            return Some((&LETTER, &*INK));
        }

        if ch == NOT_EQUAL {
            const SIGN: Glyph = Glyph {
                width: 5, height: 7, origin_x: 1, origin_y: -7, advance: 7, data_offset: 0,
            };
            const BAR: [u8; 5] = [255; 5];
            const INK: [[u8; 5]; 7] = [
                [0, 0, 0, 255, 0],
                BAR, BAR,
                [0, 0, 255, 0, 0],
                BAR, BAR,
                [0, 255, 0, 0, 0],
            ];
            return Some((&SIGN, INK.as_flattened()));
        }

        if ch == ACUTE {
            const MARK: Glyph = Glyph {
                width: 3, height: 2, origin_x: 2, origin_y: -10, advance: 6, data_offset: 0,
            };
            return Some((&MARK, &[0, 255, 255, 255, 255, 0]));
        }
        if ch == DIAERESIS {
            const MARK: Glyph = Glyph {
                width: 4, height: 2, origin_x: 1, origin_y: -11, advance: 6, data_offset: 0,
            };
            return Some((&MARK, &[255, 0, 0, 255, 255, 0, 0, 255]));
        }

        if ch == TRADEMARK {
            const MARK: Glyph = Glyph {
                width: 8, height: 4, origin_x: 0, origin_y: -9, advance: 8, data_offset: 0,
            };
            const INK: [[u8; 8]; 4] = [
                [255, 255, 255, 255, 0, 0, 0, 255],
                [0, 255, 0, 255, 255, 0, 255, 255],
                [0, 255, 0, 255, 0, 255, 0, 255],
                [0, 255, 0, 255, 0, 255, 0, 255],
            ];
            return Some((&MARK, INK.as_flattened()));
        }

        if ch == PILCROW {
            const PARAGRAPH: Glyph = Glyph {
                width: 6, height: 9, origin_x: 0, origin_y: -9, advance: 7, data_offset: 0,
            };
            const BOWL: [u8; 6] = [255, 255, 0, 255, 0, 255];
            const STEMS: [u8; 6] = [0, 0, 0, 255, 0, 255];
            const INK: [[u8; 6]; 9] = [
                [0, 255, 255, 255, 255, 255],
                BOWL, BOWL, BOWL,
                [0, 255, 255, 255, 0, 255],
                STEMS, STEMS, STEMS, STEMS,
            ];
            return Some((&PARAGRAPH, INK.as_flattened()));
        }

        if ch == SECTION_SIGN {
            const SECTION: Glyph = Glyph {
                width: 4, height: 9, origin_x: 1, origin_y: -9, advance: 5, data_offset: 0,
            };
            const INK: [[u8; 4]; 9] = [
                [0, 255, 255, 255],
                [255, 0, 0, 0],
                [255, 255, 0, 0],
                [255, 255, 255, 0],
                [255, 0, 0, 255],
                [0, 255, 255, 255],
                [0, 0, 255, 255],
                [0, 0, 0, 255],
                [255, 255, 255, 0],
            ];
            return Some((&SECTION, INK.as_flattened()));
        }

        if ch == '^' {
            const CIRCUMFLEX: Glyph = Glyph {
                width: 6, height: 5, origin_x: 1, origin_y: -9, advance: 7, data_offset: 0,
            };
            const TIP: [u8; 6] = [0, 0, 255, 255, 0, 0];
            const MIDDLE: [u8; 6] = [0, 255, 255, 255, 255, 0];
            const BASE: [u8; 6] = [255, 255, 0, 0, 255, 255];
            const INK: [[u8; 6]; 5] = [TIP, MIDDLE, MIDDLE, BASE, BASE];
            return Some((&CIRCUMFLEX, INK.as_flattened()));
        }

        if ch == '?' {
            const QUESTION: Glyph = Glyph {
                width: 5, height: 9, origin_x: 1, origin_y: -9, advance: 6, data_offset: 0,
            };
            const HOOK: [u8; 5] = [0, 0, 0, 255, 255];
            const STEM: [u8; 5] = [0, 255, 255, 0, 0];
            const INK: [[u8; 5]; 9] = [
                [255, 255, 255, 255, 0],
                HOOK,
                HOOK,
                [0, 0, 255, 255, 0],
                STEM,
                STEM,
                [0; 5],
                STEM,
                STEM,
            ];
            return Some((&QUESTION, INK.as_flattened()));
        }

        if matches!(ch, '/' | '\\') {
            // The diagonals mirror across the full cell, including the blank column.
            const SLASH: Glyph = Glyph {
                width: 5, height: 9, origin_x: 1, origin_y: -9, advance: 6, data_offset: 0,
            };
            const BACKSLASH: Glyph = Glyph { origin_x: 0, ..SLASH };
            const fn diagonal(reverse: bool) -> [u8; 45] {
                let mut ink = [0; 45];
                let mut y = 0usize;
                while y < 9 {
                    let row = if reverse { 8 - y } else { y };
                    ink[y * 5 + row / 2] = 255;
                    ink[y * 5 + row.div_ceil(2)] = 255;
                    y += 1;
                }
                ink
            }
            const FORWARD: [u8; 45] = diagonal(true);
            const BACKWARD: [u8; 45] = diagonal(false);
            return Some(if ch == '/' { (&SLASH, &FORWARD) } else { (&BACKSLASH, &BACKWARD) });
        }

        if ch == '|' {
            const BAR: Glyph = Glyph {
                width: 2, height: 11, origin_x: 2, origin_y: -9, advance: 5, data_offset: 0,
            };
            return Some((&BAR, &[255; 22]));
        }

        if ch == '_' {
            const UNDERSCORE: Glyph = Glyph {
                width: 5, height: 1, origin_x: 1, origin_y: 1, advance: 6, data_offset: 0,
            };
            return Some((&UNDERSCORE, &[255; 5]));
        }

        if matches!(ch, '<' | '>') {
            const SIGN: Glyph = Glyph {
                width: 4, height: 6, origin_x: 1, origin_y: -6, advance: 6, data_offset: 0,
            };
            const LEFT: [u8; 4] = [255, 255, 0, 0];
            const MID: [u8; 4] = [0, 255, 255, 0];
            const RIGHT: [u8; 4] = [0, 0, 255, 255];
            const LESS: [[u8; 4]; 6] = [RIGHT, MID, LEFT, LEFT, MID, RIGHT];
            const GREATER: [[u8; 4]; 6] = [LEFT, MID, RIGHT, RIGHT, MID, LEFT];
            let rows = if ch == '<' { &LESS } else { &GREATER };
            return Some((&SIGN, rows.as_flattened()));
        }

        if matches!(ch, '[' | ']') {
            const BRACKET: Glyph = Glyph {
                width: 3, height: 11, origin_x: 1, origin_y: -9, advance: 5, data_offset: 0,
            };
            const fn bracket_ink(gap: usize) -> [u8; 33] {
                let mut ink = [255; 33];
                let mut row = 1;
                while row < 10 {
                    ink[3 * row + gap] = 0;
                    row += 1;
                }
                ink
            }
            const OPEN: [u8; 33] = bracket_ink(2);
            const CLOSE: [u8; 33] = bracket_ink(0);
            return Some((&BRACKET, if ch == '[' { &OPEN } else { &CLOSE }));
        }

        if ch == '@' {
            const AT_SIGN: Glyph = Glyph {
                width: 10, height: 11, origin_x: 1, origin_y: -9, advance: 11, data_offset: 0,
            };
            static INK: LazyLock<[u8; 110]> = LazyLock::new(|| {
                let rows = [
                    0b0001111000, 0b0110000110, 0b0100000010, 0b1001101001,
                    0b1011011001, 0b1011011001, 0b1011011001, 0b1001101110,
                    0b0100000000, 0b0110000000, 0b0001111000,
                ];
                std::array::from_fn(|i| if rows[i / 10] & (512 >> (i % 10)) != 0 { 255 } else { 0 })
            });
            return Some((&AT_SIGN, &INK[..]));
        }

        if ch == '#' {
            const NUMBER_SIGN: Glyph = Glyph {
                width: 9, height: 9, origin_x: 0, origin_y: -9, advance: 10, data_offset: 0,
            };
            static INK: LazyLock<[u8; 81]> = LazyLock::new(|| {
                let rows = [
                    0b000010100, 0b000010100, 0b011111111,
                    0b011111111, 0b000101000, 0b111111110,
                    0b111111110, 0b001010000, 0b001010000,
                ];
                std::array::from_fn(|i| if rows[i / 9] & (256 >> (i % 9)) != 0 { 255 } else { 0 })
            });
            return Some((&NUMBER_SIGN, &INK[..]));
        }

        if ch == '%' {
            const PERCENT: Glyph = Glyph {
                width: 11, height: 9, origin_x: 0, origin_y: -9, advance: 11, data_offset: 0,
            };
            static INK: LazyLock<[u8; 99]> = LazyLock::new(|| {
                let rows = [
                    0b01110001000, 0b11011001000, 0b11011010000,
                    0b01110100000, 0b00000100000, 0b00001001110,
                    0b00001011011, 0b00010011011, 0b00010001110,
                ];
                std::array::from_fn(|i| if rows[i / 11] & (1024 >> (i % 11)) != 0 { 255 } else { 0 })
            });
            return Some((&PERCENT, &INK[..]));
        }

        if ch == '&' {
            const AMPERSAND: Glyph = Glyph {
                width: 8, height: 9, origin_x: 1, origin_y: -9, advance: 9, data_offset: 0,
            };
            static INK: LazyLock<[u8; 72]> = LazyLock::new(|| {
                let rows = [
                    0b00111000, 0b01101100, 0b01101100,
                    0b00111000, 0b01110011, 0b11011011,
                    0b11001110, 0b11001110, 0b01111011,
                ];
                std::array::from_fn(|i| if rows[i / 8] & (128 >> (i % 8)) != 0 { 255 } else { 0 })
            });
            return Some((&AMPERSAND, &INK[..]));
        }

        if ch == '$' {
            const DOLLAR: Glyph = Glyph {
                width: 6, height: 11, origin_x: 1, origin_y: -10, advance: 7, data_offset: 0,
            };
            static INK: LazyLock<[u8; 66]> = LazyLock::new(|| {
                let rows = [
                    0b000100, 0b011111, 0b110100, 0b110100, 0b111100, 0b011110,
                    0b001111, 0b001011, 0b001011, 0b111110, 0b001000,
                ];
                std::array::from_fn(|i| if rows[i / 6] & (32 >> (i % 6)) != 0 { 255 } else { 0 })
            });
            return Some((&DOLLAR, &INK[..]));
        }

        if ch == '=' {
            const EQUALS: Glyph = Glyph {
                width: 5, height: 5, origin_x: 0, origin_y: -6, advance: 8, data_offset: 0,
            };
            const INK: [u8; 25] = [
                255, 255, 255, 255, 255,
                255, 255, 255, 255, 255,
                0, 0, 0, 0, 0,
                255, 255, 255, 255, 255,
                255, 255, 255, 255, 255,
            ];
            return Some((&EQUALS, &INK));
        }

        if matches!(ch, '+' | PLUS_MINUS) {
            const PLUS: Glyph = Glyph {
                width: 6, height: 6, origin_x: 0, origin_y: -7, advance: 7, data_offset: 0,
            };
            const INK: [u8; 54] = [
                0, 0, 255, 255, 0, 0,
                0, 0, 255, 255, 0, 0,
                255, 255, 255, 255, 255, 255,
                255, 255, 255, 255, 255, 255,
                0, 0, 255, 255, 0, 0,
                0, 0, 255, 255, 0, 0,
                // The plus-minus adds a blank row and a two-row minus.
                0, 0, 0, 0, 0, 0,
                255, 255, 255, 255, 255, 255,
                255, 255, 255, 255, 255, 255,
            ];
            if ch == PLUS_MINUS {
                const PM: Glyph = Glyph {
                    height: 9, origin_x: 1, origin_y: -8, ..PLUS
                };
                return Some((&PM, &INK));
            }
            return Some((&PLUS, &INK[..36]));
        }

        if ch == '*' {
            const STAR: Glyph = Glyph {
                width: 6, height: 5, origin_x: 0, origin_y: -8, advance: 7, data_offset: 0,
            };
            const INK: [u8; 30] = [
                0, 255, 0, 0, 255, 0,
                0, 0, 255, 255, 0, 0,
                255, 255, 255, 255, 255, 255,
                0, 0, 255, 255, 0, 0,
                0, 255, 0, 0, 255, 0,
            ];
            return Some((&STAR, &INK));
        }

        const LEFT: Glyph = Glyph {
            width: 4, height: 11, origin_x: 1, origin_y: -9, advance: 5, data_offset: 0,
        };
        const RIGHT: Glyph = Glyph { origin_x: 0, ..LEFT };
        static LEFT_INK: LazyLock<[u8; 44]> = LazyLock::new(|| {
            let rows = [3, 6, 6, 6, 12, 6, 6, 6, 6, 6, 3];
            std::array::from_fn(|i| if rows[i / 4] & (8 >> (i % 4)) != 0 { 255 } else { 0 })
        });
        static RIGHT_INK: LazyLock<[u8; 44]> =
            LazyLock::new(|| std::array::from_fn(|i| LEFT_INK[i ^ 3]));
        return if ch == '{' {
            Some((&LEFT, &LEFT_INK[..]))
        } else {
            Some((&RIGHT, &RIGHT_INK[..]))
        };
    }
    if matches!(ch, '\x06' | '\x1b' | '\x7f') {
        use crate::quickdraw::fonts::{get_macroman_glyph, system_control_glyph, Glyph};
        if let Some(glyph) = get_macroman_glyph(font, size, ch as u8) {
            return Some(glyph);
        }
        // Mac OS 8.1 Chicago 12 draws Control-F as a chevron. Escape
        // has the same advance but uses the circular arrow.
        if ch == '\x06' && font == PPC_QD_TEXT_FONT_DEFAULT && matches!(size, 0 | 12) {
            const CHEVRON: Glyph = Glyph {
                width: 7, height: 5, origin_x: 2, origin_y: -9, advance: 11, data_offset: 0,
            };
            const INK: [u8; 35] = [
                0, 0, 0, 255, 0, 0, 0,
                0, 0, 255, 255, 255, 0, 0,
                0, 255, 255, 0, 255, 255, 0,
                255, 255, 255, 0, 255, 255, 255,
                0, 255, 0, 0, 0, 255, 0,
            ];
            return Some((&CHEVRON, &INK));
        }
        if let Some(glyph) = system_control_glyph(font, size, ch) {
            return Some(glyph);
        }
    }
    crate::quickdraw::text::get_glyph(font, size, ch)
}

pub(crate) fn ppc_text_byte_advance_for_font(ch: u8, text_font: i16, text_size: i16) -> i16 {
    let (face, numerator, denominator) = get_font_face_scale_ratio(text_font, text_size);
    get_glyph(text_font, face.size, ch as char)
        .map(|(glyph, _)| ppc_scale_font_value(i32::from(glyph.advance), numerator, denominator))
        .unwrap_or(6)
}

#[cfg(test)]
pub(crate) fn ppc_text_byte_advance(ch: u8, text_size: i16) -> i16 {
    ppc_text_byte_advance_for_font(ch, PPC_QD_TEXT_FONT_DEFAULT, text_size)
}

pub(crate) fn ppc_text_bytes_advance_for_font(bytes: &[u8], text_font: i16, text_size: i16) -> i16 {
    let (face, numerator, denominator) = get_font_face_scale_ratio(text_font, text_size);
    let base_advance = bytes.iter().fold(0i32, |advance, ch| {
        advance.saturating_add(
            get_glyph(text_font, face.size, *ch as char)
                .map(|(glyph, _)| i32::from(glyph.advance))
                .unwrap_or(6),
        )
    });
    ppc_scale_font_value(base_advance, numerator, denominator)
}

// Inside Macintosh: Text (1993), Text Utilities, TruncString. Use the
// current QuickDraw font and Roman ellipsis, retaining Pascal byte lengths.
pub(crate) fn ppc_trunc_string(
    memory: &mut PpcSectionMem,
    string: u32,
    width: i16,
    where_: u16,
    font: i16,
    size: i16,
    style: u8,
    extra: PpcTextExtra,
) -> i16 {
    let Some(bytes) = ppc_read_pstring_bytes(memory, string) else {
        return crate::text_utils::TRUNC_ERR;
    };
    let measure = |text: &[u8]| {
        (i32::from(ppc_text_width_bytes(font, size, style, text)) + extra.width(size, text))
            .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
    };
    let eval = crate::text_utils::evaluate_trunc_string(
        &bytes,
        width,
        where_,
        crate::text_utils::MAC_ROMAN_ELLIPSIS,
        measure,
    );
    if let Some(new_text) = eval.new_text {
        if ppc_write_pstring_bytes(memory, string, &new_text) {
            eval.result
        } else {
            crate::text_utils::TRUNC_ERR
        }
    } else {
        eval.result
    }
}

pub(crate) fn ppc_text_width_bytes(text_font: i16, text_size: i16, style: u8, bytes: &[u8]) -> i16 {
    let (text_font, style) = crate::quickdraw::fonts::styled_face(text_font, text_size, style);
    let style = QuickDrawTextStyle::from_bits(style);
    let (face, numerator, denominator) = get_font_face_scale_ratio(text_font, text_size);
    let base_advance = bytes.iter().fold(0i32, |advance, ch| {
        advance.saturating_add(
            get_glyph(text_font, face.size, *ch as char)
                .map(|(glyph, _)| style.glyph_advance(i32::from(glyph.advance)))
                .unwrap_or_else(|| style.glyph_advance(6)),
        )
    });
    ppc_scale_font_value(base_advance, numerator, denominator)
}

pub(crate) fn ppc_scale_font_value(value: i32, numerator: i32, denominator: i32) -> i16 {
    ppc_scale_font_distance(value, numerator, denominator)
        .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
}

/// [`ppc_scale_font_value`] for a distance a stretch may still bring into
/// QuickDraw's coordinate range.
fn ppc_scale_font_distance(value: i32, numerator: i32, denominator: i32) -> i32 {
    value
        .saturating_mul(numerator)
        .saturating_add(denominator / 2)
        / denominator
}

pub(crate) fn ppc_scale_font_floor(value: i32, numerator: i32, denominator: i32) -> i32 {
    let scaled = value.saturating_mul(numerator);
    if scaled >= 0 {
        scaled / denominator
    } else {
        -((-scaled).saturating_add(denominator - 1) / denominator)
    }
}

/// The horizontal scaling a text bottleneck applies on top of the strike it
/// draws: StdText's numer.h/denom.h relative to numer.v/denom.v, which has
/// already selected the size. Inside Macintosh: Imaging With QuickDraw
/// (1994), StdText.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PpcTextStretch {
    numer: i32,
    denom: i32,
}

impl PpcTextStretch {
    pub(crate) const NONE: Self = Self { numer: 1, denom: 1 };

    /// `numer/denom` in lowest terms. A ratio that is not positive is no
    /// stretch.
    pub(crate) fn new(numer: i32, denom: i32) -> Self {
        if numer <= 0 || denom <= 0 {
            return Self::NONE;
        }
        let (mut divisor, mut rest) = (numer, denom);
        while rest != 0 {
            (divisor, rest) = (rest, divisor % rest);
        }
        Self {
            numer: numer / divisor,
            denom: denom / divisor,
        }
    }

    pub(crate) fn is_none(self) -> bool {
        self.numer == self.denom
    }

    /// The pen advance of a run that advances `advance` unstretched, not yet
    /// limited to QuickDraw's coordinates.
    fn distance(self, advance: i32) -> i64 {
        let (numer, denom) = (i64::from(self.numer), i64::from(self.denom));
        (i64::from(advance) * numer + denom / 2).div_euclid(denom)
    }

    fn floor(self, distance: i32) -> i32 {
        (i64::from(distance) * i64::from(self.numer))
            .div_euclid(i64::from(self.denom))
            .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
    }
}

/// A [`PpcTextStretch`] anchored at the left edge of the run it draws, in
/// the surface's coordinates.
#[derive(Clone, Copy)]
struct PpcTextRunStretch {
    stretch: PpcTextStretch,
    origin: i32,
    /// The size of the surface's pixel image. Stretched pixels outside it
    /// are never visited, as a large ratio can produce millions of them.
    size: (i32, i32),
}

impl PpcTextRunStretch {
    fn new(stretch: PpcTextStretch, origin: i32, front: PpcFrontBuffer) -> Self {
        let pixels = |length: u32| i32::try_from(length).unwrap_or(i32::MAX);
        Self {
            stretch,
            origin,
            size: (pixels(front.width), pixels(front.height)),
        }
    }

    /// Where the unstretched column edge `x` lands.
    fn x(self, x: i32) -> i32 {
        if self.stretch.is_none() {
            return x;
        }
        self.origin
            .saturating_add(self.stretch.floor(x.saturating_sub(self.origin)))
    }

    /// The visible columns of the unstretched character cell `left..right`.
    fn cell(self, left: i32, right: i32) -> (i32, i32) {
        if self.stretch.is_none() {
            return (left, right);
        }
        (self.x(left).max(0), self.x(right).min(self.size.0))
    }

    /// The visible rows of `top..bottom`.
    fn rows(self, top: i32, bottom: i32) -> std::ops::Range<i32> {
        if self.stretch.is_none() {
            return top..bottom;
        }
        top.max(0)..bottom.min(self.size.1)
    }

    /// The visible columns that the unstretched ink columns `left..right`
    /// cover. Ink always covers at least one column.
    fn ink(self, left: i32, right: i32) -> (i32, i32) {
        if self.stretch.is_none() {
            return (left, right);
        }
        let stretched = self.x(left);
        let end = self.x(right).max(stretched.saturating_add(1));
        (stretched.max(0), end.min(self.size.0))
    }

    /// The pixels a narrowed run has painted. Columns that land on the same
    /// pixel must reach a mode that is not a plain copy only once.
    fn painted(self, text_mode: i16) -> Option<HashSet<(i32, i32)>> {
        (!self.stretch.is_none() && text_mode & 0x3f != 0).then(HashSet::new)
    }
}

#[cfg(test)]
pub(crate) fn ppc_text_bytes_advance(bytes: &[u8], text_size: i16) -> i16 {
    ppc_text_bytes_advance_for_font(bytes, PPC_QD_TEXT_FONT_DEFAULT, text_size)
}

pub(crate) fn ppc_read_pascal_string(memory: &mut PpcSectionMem, string_ptr: u32) -> Option<Vec<u8>> {
    let len = memory.read_u8(string_ptr)? as u32;
    let mut bytes = Vec::with_capacity(len as usize);
    for offset in 0..len {
        bytes.push(memory.read_u8(string_ptr.checked_add(1 + offset)?)?);
    }
    Some(bytes)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_begin_outline_text_glyph(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    vis: Option<&[u8]>,
    clip: Option<&[u8]>,
    glyph: &crate::quickdraw::fonts::Glyph,
    data: &[u8],
    h: i32,
    v: i32,
    color: u16,
    style: QuickDrawTextStyle,
    italic: Option<i16>,
    underline: Option<(i16, i16)>,
) {
    let mut slot = memory.presentation();
    if slot.is_none() || !matches!(surface.front_buffer.depth, 8 | 16) {
        return;
    }
    let (Ok(h), Ok(v)) = (i16::try_from(h), i16::try_from(v)) else {
        return;
    };
    slot.begin_outline_glyph(glyph, data, h, v, style.bold(), italic, underline);
    slot.style_outline_glyph(style);
    let bounds = slot.as_ref().and_then(|p| p.glyph_bounds());
    let Some((top, left, bottom, right)) = bounds else {
        return;
    };
    // The one-bit glyph the guest then stores can reach past the outline
    // (bitmap and outline faces differ in places, such as the arm of an "r").
    // Cells over its box too make such pixels show the background, like the
    // uncovered pixels inside the outline; cells nothing stores into stay
    // blank and go when the run ends.
    let bitmap_left = i32::from(h) + i32::from(glyph.origin_x);
    let bitmap_top = i32::from(v) + i32::from(glyph.origin_y);
    let bitmap_right = bitmap_left
        + i32::from(glyph.width)
        + i32::from(style.bold())
        + italic.map_or(0, |_| (i32::from(glyph.height) + 1) / 2);
    let bitmap_bottom = bitmap_top + i32::from(glyph.height);
    let (top, left, bottom, right) = (
        top.min(bitmap_top),
        left.min(bitmap_left),
        bottom.max(bitmap_bottom),
        right.max(bitmap_right),
    );
    let fb = surface.front_buffer;
    let lanes = fb.depth / 8;
    let band_top = (top.max(0) + i32::from(surface.top))
        .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    let band_bottom = (bottom.min(fb.height as i32) + i32::from(surface.top))
        .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    let mut vis_rows = regions::PpcRegionRowCache::for_band(vis, band_top, band_bottom);
    let mut clip_rows = regions::PpcRegionRowCache::for_band(clip, band_top, band_bottom);
    let foreground = if lanes == 1 {
        [color as u8, 0]
    } else {
        color.to_be_bytes()
    };
    const STACK_PIXELS: usize = 64;
    let mut backgrounds_stack = [0u8; STACK_PIXELS * 2];
    let stored_stack = [255u8; STACK_PIXELS];
    let mut backgrounds_heap = Vec::new();
    let mut stored_heap = Vec::new();
    let left = left.max(0);
    let right = right.min(fb.width as i32);
    for y in top.max(0)..bottom.min(fb.height as i32) {
        let mut x = left;
        while x < right {
            if !ppc_cached_point_in_port_regions(surface, (x, y), &mut vis_rows, &mut clip_rows) {
                x += 1;
                continue;
            }
            let start = x;
            x += 1;
            while x < right
                && ppc_cached_point_in_port_regions(surface, (x, y), &mut vis_rows, &mut clip_rows)
            {
                x += 1;
            }
            let count = (x - start) as usize;
            let byte_len = count * lanes as usize;
            let address = fb.base_addr + y as u32 * fb.row_bytes + start as u32 * lanes;
            let backgrounds: &mut [u8] = if byte_len <= backgrounds_stack.len() {
                &mut backgrounds_stack[..byte_len]
            } else {
                backgrounds_heap.resize(byte_len, 0);
                &mut backgrounds_heap
            };
            if memory.read_bytes_into(address, backgrounds).is_some() {
                // Keep blank cells too: the later bitmap stores may hit any
                // byte in this interval. The span API preserves the scalar
                // coverage and repeated-ink rules while grouping offscreen work.
                let stored: &[u8] = if count <= stored_stack.len() {
                    &stored_stack[..count]
                } else {
                    stored_heap.resize(count, 255);
                    &stored_heap
                };
                if let Some(mut p) = slot.as_mut() {
                    p.glyph_span(
                        address,
                        (start as i16, y as i16),
                        lanes as usize,
                        &foreground[..lanes as usize],
                        backgrounds,
                        stored,
                    );
                }
                continue;
            }
            // A partially mapped row still registers each readable byte, as
            // before. Never manufacture a background for an inaccessible lane.
            for x in start..x {
                let address = fb.base_addr + y as u32 * fb.row_bytes + x as u32 * lanes;
                for lane in 0..lanes {
                    let Some(background) = memory.read_u8(address + lane) else {
                        continue;
                    };
                    if let Some(mut p) = slot.as_mut() {
                        p.glyph_pixel(
                            address + lane,
                            x as i16,
                            y as i16,
                            foreground[lane as usize],
                            background,
                        );
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn ppc_gpu_text_glyph(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    vis: Option<&[u8]>,
    clip: Option<&[u8]>,
    glyph: &crate::quickdraw::fonts::Glyph,
    data: &[u8],
    pen: (i32, i32),
    color: u16,
    text_mode: i16,
) -> bool {
    let size = [u32::from(glyph.width), u32::from(glyph.height)];
    let Some(source) = data.get(
        glyph.data_offset
            ..glyph
                .data_offset
                .saturating_add((size[0] * size[1]) as usize),
    ) else {
        return false;
    };
    ppc_gpu_text_mask(
        memory,
        surface,
        vis,
        clip,
        size,
        source,
        (
            pen.0 + i32::from(glyph.origin_x),
            pen.1 + i32::from(glyph.origin_y),
        ),
        color,
        text_mode,
        false,
    )
}

fn ppc_gpu_text_mask(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    vis: Option<&[u8]>,
    clip: Option<&[u8]>,
    size: [u32; 2],
    source: &[u8],
    pen: (i32, i32),
    color: u16,
    text_mode: i16,
    repeat_transfer: bool,
) -> bool {
    use crate::quickdraw::gpu::{
        try_native_rectangle, QuickDrawGpuCommand, QuickDrawGpuMask, RasterTarget,
    };
    if !memory.quickdraw_gpu_renderer().prefers_precomputed_raster() {
        return false;
    }
    (|| {
        let [width, height] = size;
        if width == 0 || height == 0 {
            return Some(true);
        }
        let fb = surface.front_buffer;
        let (left, top) = pen;
        let right = left.checked_add(width as i32)?;
        let bottom = top.checked_add(height as i32)?;
        let port_x = |x: i32| x.checked_add(i32::from(surface.left));
        let port_y = |y: i32| y.checked_add(i32::from(surface.top));
        let area = crate::trap::types::Rect {
            left: i16::try_from(port_x(left.max(0))?).ok()?,
            top: i16::try_from(port_y(top.max(0))?).ok()?,
            right: i16::try_from(port_x(right.min(fb.width as i32))?).ok()?,
            bottom: i16::try_from(port_y(bottom.min(fb.height as i32))?).ok()?,
        };
        if area.left >= area.right || area.top >= area.bottom {
            return Some(true);
        }
        let mut rows = vec![
            vec![area.left, area.right];
            (i32::from(area.bottom) - i32::from(area.top)) as usize
        ];
        for storage in [vis, clip].into_iter().flatten() {
            let clips = ppc_region_rows_for_band(storage, area.top, area.bottom)?;
            for (row, clip) in rows.iter_mut().zip(clips) {
                *row = ppc_region_intersect_rows(row, &clip);
            }
        }
        let bits = (1u32 << fb.depth) - 1;
        // `color` is already the mode's ink (see ppc_text_mode_ink_pixel):
        // srcXor flips those bits, every other mode stores it.
        let transfer = match text_mode & 0x3f {
            2 => [bits, u32::from(color)],
            _ => [0, u32::from(color)],
        };
        let command = QuickDrawGpuCommand {
            mask: Some(QuickDrawGpuMask {
                repeat_transfer,
                origin: [port_x(left)?, port_y(top)?],
                size: [width, height],
                coverage: source.to_vec(),
                threshold: if repeat_transfer { 1 } else { 128 },
            }),
            area: [
                i32::from(area.left),
                i32::from(area.top),
                i32::from(area.right),
                i32::from(area.bottom),
            ],
            rect: [
                i32::from(area.left),
                i32::from(area.top),
                i32::from(area.right),
                i32::from(area.bottom),
            ],
            clip_rows: Some(
                rows.into_iter()
                    .map(|row| row.into_iter().map(i32::from).collect())
                    .collect(),
            ),
            polygon_edges: None,
            border: None,
            pattern: [0xff; 8],
            transfer: [transfer; 2],
        };
        Some(try_native_rectangle(
            memory,
            RasterTarget {
                base: fb.base_addr,
                row_bytes: fb.row_bytes,
                depth: fb.depth as u16,
                origin: [i32::from(surface.left), i32::from(surface.top)],
            },
            command,
        ))
    })()
    .unwrap_or(false)
}

fn ppc_gpu_text_points(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    vis: Option<&[u8]>,
    clip: Option<&[u8]>,
    points: impl IntoIterator<Item = (i32, i32)>,
    pen: (i32, i32),
    color: u16,
    text_mode: i16,
    scale: (i32, i32),
) -> bool {
    if !memory.quickdraw_gpu_renderer().prefers_precomputed_raster() {
        return false;
    }
    let fb = surface.front_buffer;
    let (numerator, denominator) = scale;
    if numerator <= 0 || denominator <= 0 {
        return false;
    }
    let rectangles: Vec<_> = points
        .into_iter()
        .filter_map(|(x, y)| {
            let sx = ppc_scale_font_floor(x, numerator, denominator);
            let sy = ppc_scale_font_floor(y, numerator, denominator);
            let left = pen.0.checked_add(sx)?.max(0);
            let top = pen.1.checked_add(sy)?.max(0);
            let right = pen
                .0
                .checked_add(
                    ppc_scale_font_floor(x.checked_add(1)?, numerator, denominator)
                        .max(sx.checked_add(1)?),
                )?
                .min(fb.width as i32);
            let bottom = pen
                .1
                .checked_add(
                    ppc_scale_font_floor(y.checked_add(1)?, numerator, denominator)
                        .max(sy.checked_add(1)?),
                )?
                .min(fb.height as i32);
            (left < right && top < bottom).then_some([left, top, right, bottom])
        })
        .collect();
    let Some(left) = rectangles.iter().map(|r| r[0]).min() else {
        return true;
    };
    let top = rectangles.iter().map(|r| r[1]).min().unwrap();
    let right = rectangles.iter().map(|r| r[2]).max().unwrap();
    let bottom = rectangles.iter().map(|r| r[3]).max().unwrap();
    let size = [(right - left) as u32, (bottom - top) as u32];
    let count = u64::from(size[0]) * u64::from(size[1]);
    let work: u64 = rectangles
        .iter()
        .map(|r| (r[2] - r[0]) as u64 * (r[3] - r[1]) as u64)
        .sum();
    if count > 4_000_000 || work > 64_000_000 {
        return false;
    }
    let mut coverage = vec![0; count as usize];
    for r in rectangles {
        for y in r[1]..r[3] {
            for x in r[0]..r[2] {
                let cell =
                    &mut coverage[(y - top) as usize * size[0] as usize + (x - left) as usize];
                // Keep zero distinct from even positive counts to retain write observers.
                *cell = if *cell == 0 { 1 } else { 3 - *cell };
            }
        }
    }
    ppc_gpu_text_mask(
        memory,
        surface,
        vis,
        clip,
        size,
        &coverage,
        (left, top),
        color,
        text_mode,
        true,
    )
}

pub(crate) fn ppc_apply_text_pixel(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    vis_storage: Option<&[u8]>,
    clip_storage: Option<&[u8]>,
    point: (i32, i32),
    color_pixel: u16,
    text_mode: i16,
) -> bool {
    if !ppc_local_point_in_port_regions(surface, point, vis_storage, clip_storage) {
        return false;
    }
    ppc_apply_text_pixel_unclipped(memory, surface, point, color_pixel, text_mode)
}

fn ppc_apply_text_pixel_unclipped(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    point: (i32, i32),
    color_pixel: u16,
    text_mode: i16,
) -> bool {
    let front_buffer = surface.front_buffer;
    let mode = text_mode & 0x3f;
    match mode {
        2 => {
            let Some(dst) = ppc_quickdraw_read_pixel(memory, front_buffer, point) else {
                return false;
            };
            ppc_quickdraw_write_raw_pixel(memory, front_buffer, point, dst ^ color_pixel)
        }
        _ => ppc_quickdraw_write_raw_pixel(memory, front_buffer, point, color_pixel),
    }
}

/// Inside Macintosh: Imaging With QuickDraw (boolean transfer modes in a
/// colour port): where a glyph is set, srcXor inverts the destination pixel
/// and srcBic paints it with the background colour; neither uses the
/// foreground colour. Return the ink those modes apply: the inversion mask
/// for srcXor and the background pixel for srcBic. Treating them as bitwise
/// operations on the foreground pixel made both no-ops for a black
/// foreground on direct-colour screens, where black is pixel 0.
fn ppc_text_mode_ink_pixel(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    port: u32,
    color_pixel: u16,
    text_mode: i16,
) -> u16 {
    match text_mode & 0x3f {
        2 => match surface.front_buffer.depth {
            16 => 0x7fff,
            depth => ((1u32 << depth) - 1) as u16,
        },
        3 => ppc_read_rgb_color(memory, port + PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET)
            .and_then(|color| ppc_quickdraw_surface_color_pixel(memory, surface, color))
            .unwrap_or(color_pixel),
        _ => color_pixel,
    }
}

/// Host-drawn chrome belongs to the screen, not to the application's current
/// QuickDraw clip. Preserve the complete region header (including a complex
/// region's size) while drawing menu, window, and dialog labels.
pub(crate) fn ppc_with_unclipped_screen_port<R>(
    memory: &mut PpcSectionMem,
    draw: impl FnOnce(&mut PpcSectionMem) -> R,
) -> R {
    let saved = memory
        .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
        .and_then(|handle| ppc_rgn_ptr(memory, handle).map(|ptr| (handle, ptr)))
        .and_then(|(handle, ptr)| {
            ppc_memory_read_bytes(memory, ptr, 10).map(|bytes| (handle, ptr, bytes))
        });
    if let Some((handle, _, _)) = &saved {
        let _ = ppc_write_rgn_bbox(memory, *handle, i16::MIN, i16::MIN, i16::MAX, i16::MAX);
    }
    let result = draw(memory);
    if let Some((_, ptr, bytes)) = saved {
        let _ = memory.write_bytes(ptr, &bytes);
    }
    result
}

pub(crate) fn ppc_draw_text_bytes(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    pen: (i16, i16),
    text_font: i16,
    text_size: i16,
    text_mode: i16,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    bytes: &[u8],
) -> i16 {
    ppc_draw_text_bytes_clipped(
        memory,
        gworlds,
        current_gworld,
        pen,
        text_font,
        text_size,
        text_mode,
        color,
        explicit_index,
        None,
        bytes,
    )
}

/// [`ppc_draw_text_bytes`], additionally clipped to `clip_rect` in port
/// coordinates.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_draw_text_bytes_clipped(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    pen: (i16, i16),
    text_font: i16,
    text_size: i16,
    text_mode: i16,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    clip_rect: Option<(i16, i16, i16, i16)>,
    bytes: &[u8],
) -> i16 {
    let extra = PpcTextExtra::of_port(memory, current_gworld);
    let advance = i32::from(ppc_text_bytes_advance_for_font(bytes, text_font, text_size))
        .saturating_add(extra.width(text_size, bytes))
        .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    ppc_draw_text_chars(
        memory,
        gworlds,
        current_gworld,
        pen,
        text_font,
        text_size,
        text_mode,
        color,
        explicit_index,
        clip_rect,
        bytes.iter().map(|byte| char::from(*byte)),
    );
    advance
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_draw_text_bytes_styled(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    pen: (i16, i16),
    text_font: i16,
    text_size: i16,
    text_mode: i16,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    style: u8,
    bytes: &[u8],
) -> i16 {
    ppc_draw_text_bytes_styled_clipped(
        memory,
        gworlds,
        current_gworld,
        pen,
        text_font,
        text_size,
        text_mode,
        color,
        explicit_index,
        style,
        None,
        bytes,
    )
}

/// [`ppc_draw_text_bytes_styled`], additionally clipped to `clip_rect` in
/// port coordinates.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_draw_text_bytes_styled_clipped(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    pen: (i16, i16),
    text_font: i16,
    text_size: i16,
    text_mode: i16,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    style: u8,
    clip_rect: Option<(i16, i16, i16, i16)>,
    bytes: &[u8],
) -> i16 {
    ppc_draw_text_bytes_styled_stretched(
        memory,
        gworlds,
        current_gworld,
        pen,
        text_font,
        text_size,
        text_mode,
        color,
        explicit_index,
        style,
        clip_rect,
        PpcTextStretch::NONE,
        bytes,
    )
}

/// Measures a run of text piece by piece. Scaling and rounding apply to the
/// totals, so a run measures the same however it is split.
pub(crate) struct PpcTextMeasure {
    text_font: i16,
    text_size: i16,
    style: QuickDrawTextStyle,
    stretch: PpcTextStretch,
    extra: PpcTextExtra,
    /// In strike units.
    base_advance: i32,
    spaces: i32,
    nonspaces: i32,
}

impl PpcTextMeasure {
    pub(crate) fn new(
        memory: &mut PpcSectionMem,
        port: u32,
        text_font: i16,
        text_size: i16,
        style: u8,
        stretch: PpcTextStretch,
    ) -> Self {
        // A family's own bold face, where one stands in, replaces synthesized
        // bold: its glyphs and widths, with no extra advance or second strike.
        let (text_font, style) = crate::quickdraw::fonts::styled_face(text_font, text_size, style);
        Self {
            text_font,
            text_size,
            style: QuickDrawTextStyle::from_bits(style),
            stretch,
            extra: PpcTextExtra::of_port(memory, port),
            base_advance: 0,
            spaces: 0,
            nonspaces: 0,
        }
    }

    pub(crate) fn add(&mut self, bytes: &[u8]) {
        let (face, ..) = get_font_face_scale_ratio(self.text_font, self.text_size);
        for &byte in bytes {
            let advance = get_glyph(self.text_font, face.size, char::from(byte))
                .map_or(6, |(glyph, _)| i32::from(glyph.advance));
            self.base_advance = self
                .base_advance
                .saturating_add(self.style.glyph_advance(advance));
            self.spaces += i32::from(byte == b' ');
            self.nonspaces += i32::from(byte != b' ');
        }
    }

    /// The pen advance of the text so far, not yet limited to QuickDraw's
    /// coordinates.
    pub(crate) fn distance(&self) -> i64 {
        let (_, numerator, denominator) = get_font_face_scale_ratio(self.text_font, self.text_size);
        let extra = self
            .extra
            .pixels(self.text_size, self.spaces, self.nonspaces);
        self.stretch.distance(
            ppc_scale_font_distance(self.base_advance, numerator, denominator)
                .saturating_add(extra),
        )
    }

    pub(crate) fn advance(&self) -> i16 {
        self.distance()
            .clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16
    }
}

/// [`ppc_draw_text_bytes_styled_clipped`] with the run and its pen advance
/// stretched horizontally by `stretch`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_draw_text_bytes_styled_stretched(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    pen: (i16, i16),
    text_font: i16,
    text_size: i16,
    text_mode: i16,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    style: u8,
    clip_rect: Option<(i16, i16, i16, i16)>,
    stretch: PpcTextStretch,
    bytes: &[u8],
) -> i16 {
    let mut measure =
        PpcTextMeasure::new(memory, current_gworld, text_font, text_size, style, stretch);
    measure.add(bytes);
    let (text_font, style) = (measure.text_font, measure.style);
    if style.is_plain() && !matches!(text_mode & 0x3f, 4..=7) {
        ppc_draw_text_chars_stretched(
            memory,
            gworlds,
            current_gworld,
            pen,
            text_font,
            text_size,
            text_mode,
            color,
            explicit_index,
            clip_rect,
            stretch,
            bytes.iter().map(|byte| char::from(*byte)),
        );
    } else {
        ppc_draw_text_chars_styled(
            memory,
            gworlds,
            current_gworld,
            pen,
            text_font,
            text_size,
            text_mode,
            color,
            explicit_index,
            style,
            measure.base_advance,
            clip_rect,
            stretch,
            bytes.iter().map(|byte| char::from(*byte)),
        );
    }
    measure.advance()
}

// srcCopy replaces the complete character cell, including a space's background.
#[allow(clippy::too_many_arguments)]
fn ppc_clear_text_cell(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    port: u32,
    vis: Option<&[u8]>,
    clip: Option<&[u8]>,
    left: i32,
    baseline: i32,
    advance: i32,
    metrics: super::super::super::quickdraw::fonts::FontMetrics,
    numerator: i32,
    denominator: i32,
    run: PpcTextRunStretch,
) {
    let Some(background) = ppc_read_rgb_color(memory, port + PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET)
        .and_then(|color| ppc_quickdraw_surface_color_pixel(memory, surface, color))
    else {
        return;
    };
    let top = baseline + ppc_scale_font_floor(-i32::from(metrics.ascent), numerator, denominator);
    let bottom =
        baseline + ppc_scale_font_floor(i32::from(metrics.descent), numerator, denominator);
    let right = left + ppc_scale_font_floor(advance, numerator, denominator);
    let (left, right) = run.cell(left, right);
    let band_top = (top + i32::from(surface.top))
        .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    let band_bottom = (bottom + i32::from(surface.top))
        .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    let mut vis_rows = regions::PpcRegionRowCache::for_band(vis, band_top, band_bottom);
    let mut clip_rows = regions::PpcRegionRowCache::for_band(clip, band_top, band_bottom);
    for y in run.rows(top, bottom) {
        for x in left..right {
            if ppc_cached_point_in_port_regions(surface, (x, y), &mut vis_rows, &mut clip_rows) {
                let _ =
                    ppc_quickdraw_write_raw_pixel(memory, surface.front_buffer, (x, y), background);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_draw_text_chars(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    pen: (i16, i16),
    text_font: i16,
    text_size: i16,
    text_mode: i16,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    clip_rect: Option<(i16, i16, i16, i16)>,
    chars: impl IntoIterator<Item = char>,
) {
    ppc_draw_text_chars_stretched(
        memory,
        gworlds,
        current_gworld,
        pen,
        text_font,
        text_size,
        text_mode,
        color,
        explicit_index,
        clip_rect,
        PpcTextStretch::NONE,
        chars,
    );
}

/// [`ppc_draw_text_chars`] with the run stretched horizontally by `stretch`.
#[allow(clippy::too_many_arguments)]
fn ppc_draw_text_chars_stretched(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    pen: (i16, i16),
    text_font: i16,
    text_size: i16,
    text_mode: i16,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    clip_rect: Option<(i16, i16, i16, i16)>,
    stretch: PpcTextStretch,
    chars: impl IntoIterator<Item = char>,
) {
    // One text run: its offscreen detail is kept or dropped together.
    let _run = PpcDetailRun::begin(memory);
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return;
    };
    let front_buffer = surface.front_buffer;
    if !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return;
    }
    let Some(color_pixel) =
        ppc_quickdraw_surface_fore_pixel(memory, surface, color, explicit_index)
    else {
        return;
    };
    let color_pixel =
        ppc_text_mode_ink_pixel(memory, surface, current_gworld, color_pixel, text_mode);
    let clip_storage = ppc_port_clip_storage(memory, current_gworld, clip_rect);
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));

    let mut text_vis_rows = regions::PpcRegionRowCache::new(vis_storage.as_deref());
    let mut text_clip_rows = regions::PpcRegionRowCache::new(clip_storage.as_deref());
    let (local_h, local_v) = surface.local_point((i32::from(pen.0), i32::from(pen.1)));
    let run = PpcTextRunStretch::new(stretch, local_h, front_buffer);
    let mut painted = run.painted(text_mode);
    let (face, numerator, denominator) = get_font_face_scale_ratio(text_font, text_size);
    let mut base_advance = 0i32;
    let extra = PpcTextExtra::of_port(memory, current_gworld);
    let (mut spaces, mut nonspaces) = (0i32, 0i32);
    let chars: Vec<char> = chars.into_iter().collect();
    for ch in chars {
        let local_h = local_h + extra.pixels(text_size, spaces, nonspaces);
        if let Some((glyph, data)) = get_glyph(text_font, face.size, ch) {
            if text_mode & 0x3f == 0 {
                ppc_clear_text_cell(
                    memory,
                    surface,
                    current_gworld,
                    vis_storage.as_deref(),
                    clip_storage.as_deref(),
                    local_h + ppc_scale_font_floor(base_advance, numerator, denominator),
                    local_v,
                    i32::from(glyph.advance),
                    get_font_metrics(text_font, face.size),
                    numerator,
                    denominator,
                    run,
                );
            }
            if matches!(text_mode & 0x3f, 0 | 1) && numerator == denominator && stretch.is_none() {
                ppc_begin_outline_text_glyph(
                    memory,
                    surface,
                    vis_storage.as_deref(),
                    clip_storage.as_deref(),
                    glyph,
                    data,
                    local_h + base_advance,
                    local_v,
                    color_pixel,
                    QuickDrawTextStyle::from_bits(0),
                    None,
                    None,
                );
            }
            let gpu_glyph = if !stretch.is_none() {
                false
            } else if numerator == denominator {
                ppc_gpu_text_glyph(
                    memory,
                    surface,
                    vis_storage.as_deref(),
                    clip_storage.as_deref(),
                    glyph,
                    data,
                    (local_h + base_advance, local_v),
                    color_pixel,
                    text_mode,
                )
            } else {
                let width = usize::from(glyph.width);
                let points = (0..usize::from(glyph.height)).flat_map(|row| {
                    (0..width).filter_map(move |col| {
                        let index = glyph.data_offset + row * width + col;
                        (data.get(index).copied().unwrap_or(0) >= 128).then_some((
                            base_advance + i32::from(glyph.origin_x) + col as i32,
                            i32::from(glyph.origin_y) + row as i32,
                        ))
                    })
                });
                ppc_gpu_text_points(
                    memory,
                    surface,
                    vis_storage.as_deref(),
                    clip_storage.as_deref(),
                    points,
                    (local_h, local_v),
                    color_pixel,
                    text_mode,
                    (numerator, denominator),
                )
            };
            if !gpu_glyph {
                let width = glyph.width as usize;
                let height = glyph.height as usize;
                for row in 0..height {
                    for col in 0..width {
                        let index = glyph.data_offset + row * width + col;
                        if index < data.len() && data[index] >= 128 {
                            let source_x = base_advance + i32::from(glyph.origin_x) + col as i32;
                            let source_y = i32::from(glyph.origin_y) + row as i32;
                            let left =
                                local_h + ppc_scale_font_floor(source_x, numerator, denominator);
                            let right = local_h
                                + ppc_scale_font_floor(source_x + 1, numerator, denominator).max(
                                    ppc_scale_font_floor(source_x, numerator, denominator) + 1,
                                );
                            let (left, right) = run.ink(left, right);
                            let top =
                                local_v + ppc_scale_font_floor(source_y, numerator, denominator);
                            let bottom = local_v
                                + ppc_scale_font_floor(source_y + 1, numerator, denominator).max(
                                    ppc_scale_font_floor(source_y, numerator, denominator) + 1,
                                );
                            for y in run.rows(top, bottom) {
                                for x in left..right {
                                    if painted.as_mut().is_some_and(|seen| !seen.insert((x, y))) {
                                        continue;
                                    }
                                    if ppc_cached_point_in_port_regions(
                                        surface, (x, y), &mut text_vis_rows, &mut text_clip_rows,
                                    ) {
                                        let _ = ppc_apply_text_pixel_unclipped(
                                            memory, surface, (x, y), color_pixel, text_mode,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
            memory.presentation().end_outline_glyph();
            base_advance = base_advance.saturating_add(i32::from(glyph.advance));
        } else {
            base_advance = base_advance.saturating_add(6);
        }
        spaces += i32::from(ch == ' ');
        nonspaces += i32::from(ch != ' ');
    }
}

#[allow(clippy::too_many_arguments)]
fn ppc_apply_scaled_text_source_pixel(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    vis_storage: Option<&[u8]>,
    clip_storage: Option<&[u8]>,
    local_h: i32,
    local_v: i32,
    source_x: i32,
    source_y: i32,
    numerator: i32,
    denominator: i32,
    color_pixel: u16,
    text_mode: i16,
    run: PpcTextRunStretch,
    painted: &mut Option<HashSet<(i32, i32)>>,
) {
    let scaled_x = ppc_scale_font_floor(source_x, numerator, denominator);
    let scaled_y = ppc_scale_font_floor(source_y, numerator, denominator);
    let left = local_h + scaled_x;
    let right =
        local_h + ppc_scale_font_floor(source_x + 1, numerator, denominator).max(scaled_x + 1);
    let (left, right) = run.ink(left, right);
    let top = local_v + scaled_y;
    let bottom =
        local_v + ppc_scale_font_floor(source_y + 1, numerator, denominator).max(scaled_y + 1);
    for y in run.rows(top, bottom) {
        for x in left..right {
            if painted.as_mut().is_some_and(|seen| !seen.insert((x, y))) {
                continue;
            }
            let _ = ppc_apply_text_pixel(
                memory,
                surface,
                vis_storage,
                clip_storage,
                (x, y),
                color_pixel,
                text_mode,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_draw_text_chars_styled(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    pen: (i16, i16),
    text_font: i16,
    text_size: i16,
    text_mode: i16,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    style: QuickDrawTextStyle,
    line_advance: i32,
    clip_rect: Option<(i16, i16, i16, i16)>,
    stretch: PpcTextStretch,
    chars: impl IntoIterator<Item = char>,
) {
    // One text run: its offscreen detail is kept or dropped together.
    let _run = PpcDetailRun::begin(memory);
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return;
    };
    let front_buffer = surface.front_buffer;
    if !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return;
    }
    let Some(color_pixel) =
        ppc_quickdraw_surface_fore_pixel(memory, surface, color, explicit_index)
    else {
        return;
    };
    let color_pixel =
        ppc_text_mode_ink_pixel(memory, surface, current_gworld, color_pixel, text_mode);
    let clip_storage = ppc_port_clip_storage(memory, current_gworld, clip_rect);
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));
    let (local_h, local_v) = surface.local_point((i32::from(pen.0), i32::from(pen.1)));
    let run = PpcTextRunStretch::new(stretch, local_h, front_buffer);
    let mut painted = run.painted(text_mode);
    let (face, numerator, denominator) = get_font_face_scale_ratio(text_font, text_size);
    let metrics = get_font_metrics(text_font, face.size);
    let mut source_advance = 0i32;
    let extra = PpcTextExtra::of_port(memory, current_gworld);
    let (mut spaces, mut nonspaces) = (0i32, 0i32);

    for ch in chars {
        let local_h = local_h + extra.pixels(text_size, spaces, nonspaces);
        let (glyph_hit, synthetic_italic) = if style.italic() {
            if let Some(hit) = get_glyph_italic(text_font, face.size, ch) {
                (Some(hit), false)
            } else {
                (get_glyph(text_font, face.size, ch), true)
            }
        } else {
            (get_glyph(text_font, face.size, ch), false)
        };
        let Some((glyph, data)) = glyph_hit else {
            source_advance = source_advance.saturating_add(6);
            spaces += i32::from(ch == ' ');
            nonspaces += i32::from(ch != ' ');
            continue;
        };
        if text_mode & 0x3f == 0 {
            ppc_clear_text_cell(
                memory,
                surface,
                current_gworld,
                vis_storage.as_deref(),
                clip_storage.as_deref(),
                local_h + ppc_scale_font_floor(source_advance, numerator, denominator),
                local_v,
                style.glyph_advance(i32::from(glyph.advance)),
                metrics,
                numerator,
                denominator,
                run,
            );
        }
        if matches!(text_mode & 0x3f, 0 | 1) && numerator == denominator && stretch.is_none() {
            ppc_begin_outline_text_glyph(
                memory,
                surface,
                vis_storage.as_deref(),
                clip_storage.as_deref(),
                glyph,
                data,
                local_h + source_advance,
                local_v,
                color_pixel,
                style,
                synthetic_italic.then_some(metrics.descent),
                style.underline().then_some((
                    glyph.advance as i16,
                    get_underline_thickness(text_font, face.size).max(1),
                )),
            );
        }
        let mut base_pixels = HashSet::new();
        for row in 0..glyph.height as usize {
            for col in 0..glyph.width as usize {
                let index = glyph.data_offset + row * glyph.width as usize + col;
                if index >= data.len() || data[index] < 128 {
                    continue;
                }
                let source_y = i32::from(glyph.origin_y) + row as i32;
                let slant = synthetic_italic.then(|| {
                    get_italic_slant(
                        text_font,
                        face.size,
                        &metrics,
                        0,
                        i16::try_from(source_y).unwrap_or(0),
                    )
                });
                let source_x = source_advance
                    + i32::from(glyph.origin_x)
                    + col as i32
                    + i32::from(slant.unwrap_or(0));
                base_pixels.insert((source_x, source_y));
                if style.bold() {
                    base_pixels.insert((source_x + 1, source_y));
                }
            }
        }

        if style.underline() && style.smear_max().is_some() && line_advance > 0 {
            let underline_offset: i32 = if style.shadow() { -1 } else { 0 };
            let synthetic_italic =
                style.italic() && get_glyph_italic(text_font, face.size, 'A').is_none();
            let underline_left = if synthetic_italic {
                get_italic_underline_extend_left(text_font, face.size, style.bold(), false)
            } else {
                0
            };
            let underline_right = if synthetic_italic {
                get_italic_end_extend(text_font, face.size, &metrics)
            } else {
                0
            };
            let final_effect_advance = style.glyph_advance(0);
            for source_x in underline_offset.saturating_sub(i32::from(underline_left))
                ..line_advance
                    .saturating_sub(final_effect_advance)
                    .saturating_add(underline_offset)
                    .saturating_add(i32::from(underline_right))
            {
                base_pixels.insert((source_x, 1));
            }
        }

        let mut paint_pixels = Vec::new();
        if let Some(smear_max) = style.smear_max() {
            let min_x = base_pixels
                .iter()
                .map(|(x, _)| *x)
                .min()
                .unwrap_or(source_advance)
                - 1;
            let max_x = base_pixels
                .iter()
                .map(|(x, _)| *x)
                .max()
                .unwrap_or(source_advance)
                + smear_max;
            let min_y = base_pixels.iter().map(|(_, y)| *y).min().unwrap_or(0) - 1;
            let max_y = base_pixels.iter().map(|(_, y)| *y).max().unwrap_or(0) + smear_max;
            for source_y in min_y..=max_y {
                for source_x in min_x..=max_x {
                    if base_pixels.contains(&(source_x, source_y)) {
                        continue;
                    }
                    let smeared = (-1..=smear_max).any(|dy| {
                        (-1..=smear_max)
                            .any(|dx| base_pixels.contains(&(source_x - dx, source_y - dy)))
                    });
                    if smeared {
                        paint_pixels.push((source_x, source_y));
                    }
                }
            }
        } else {
            for (source_x, source_y) in base_pixels.iter().copied() {
                paint_pixels.push((source_x, source_y));
            }
        }
        // Inverted source modes operate on both the ink and the white part of
        // the character cell. Keep this on the CPU so presentation sees the
        // same result regardless of whether the GPU text path is available.
        if matches!(text_mode & 0x3f, 4..=7) {
            if style.underline() && style.smear_max().is_none() {
                let thickness = get_underline_thickness(text_font, face.size).max(1);
                for y in 1..=i32::from(thickness) {
                    for x in source_advance..source_advance + style.glyph_advance(i32::from(glyph.advance)) {
                        paint_pixels.push((x, y));
                    }
                }
            }
            let mut ink = HashSet::new();
            for (source_x, source_y) in paint_pixels {
                let x = ppc_scale_font_floor(source_x, numerator, denominator);
                let y = ppc_scale_font_floor(source_y, numerator, denominator);
                let right = ppc_scale_font_floor(source_x + 1, numerator, denominator).max(x + 1);
                let bottom = ppc_scale_font_floor(source_y + 1, numerator, denominator).max(y + 1);
                let (ink_left, ink_right) = run.ink(local_h + x, local_h + right);
                for py in run.rows(local_v + y, local_v + bottom) {
                    for px in ink_left..ink_right {
                        ink.insert((px, py));
                    }
                }
            }
            let left = local_h + ppc_scale_font_floor(source_advance, numerator, denominator);
            let right = left + ppc_scale_font_floor(style.glyph_advance(i32::from(glyph.advance)), numerator, denominator);
            let (left, right) = run.cell(left, right);
            let top = local_v + ppc_scale_font_floor(-i32::from(metrics.ascent), numerator, denominator);
            let bottom = local_v + ppc_scale_font_floor(i32::from(metrics.descent), numerator, denominator);
            let background = ppc_read_rgb_color(memory, current_gworld + PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET)
                .and_then(|color| ppc_quickdraw_surface_color_pixel(memory, surface, color));
            if let Some(background) = background {
                let mut points = ink.clone();
                for y in run.rows(top, bottom) {
                    for x in left..right {
                        points.insert((x, y));
                    }
                }
                for point in points {
                    if !ppc_local_point_in_port_regions(surface, point, vis_storage.as_deref(), clip_storage.as_deref()) {
                        continue;
                    }
                    let covered = ink.contains(&point);
                    let pixel = match (text_mode & 0x3f, covered) {
                        (4, true) => Some(background),
                        (4 | 5, false) => Some(color_pixel),
                        (6, false) => ppc_quickdraw_read_pixel(memory, front_buffer, point).map(|dst| dst ^ match front_buffer.depth { 16 => 0x7fff, depth => (1u16 << depth) - 1 }),
                        (7, false) => Some(background),
                        _ => None,
                    };
                    if let Some(pixel) = pixel {
                        let _ = ppc_quickdraw_write_raw_pixel(memory, front_buffer, point, pixel);
                    }
                }
            }
            source_advance = source_advance.saturating_add(style.glyph_advance(i32::from(glyph.advance)));
            spaces += i32::from(ch == ' ');
            nonspaces += i32::from(ch != ' ');
            continue;
        }
        let gpu_painted = stretch.is_none()
            && ppc_gpu_text_points(
                memory,
                surface,
                vis_storage.as_deref(),
                clip_storage.as_deref(),
                paint_pixels.iter().copied(),
                (local_h, local_v),
                color_pixel,
                text_mode,
                (numerator, denominator),
            );
        if !gpu_painted {
            for (source_x, source_y) in paint_pixels {
                ppc_apply_scaled_text_source_pixel(
                    memory,
                    surface,
                    vis_storage.as_deref(),
                    clip_storage.as_deref(),
                    local_h,
                    local_v,
                    source_x,
                    source_y,
                    numerator,
                    denominator,
                    color_pixel,
                    text_mode,
                    run,
                    &mut painted,
                );
            }
        }
        memory.presentation().end_outline_glyph();
        source_advance =
            source_advance.saturating_add(style.glyph_advance(i32::from(glyph.advance)));
        spaces += i32::from(ch == ' ');
        nonspaces += i32::from(ch != ' ');
    }

    if style.underline() && style.smear_max().is_none() && source_advance > 0 && !matches!(text_mode & 0x3f, 4..=7) {
        let thickness = get_underline_thickness(text_font, face.size).max(1);
        let gpu_painted = stretch.is_none()
            && ppc_gpu_text_points(
                memory,
                surface,
                vis_storage.as_deref(),
                clip_storage.as_deref(),
                (1..=i32::from(thickness)).flat_map(|y| (0..source_advance).map(move |x| (x, y))),
                (local_h, local_v),
                color_pixel,
                text_mode,
                (numerator, denominator),
            );
        if !gpu_painted {
            for dy in 1..=i32::from(thickness) {
                for source_x in 0..source_advance {
                    ppc_apply_scaled_text_source_pixel(
                        memory,
                        surface,
                        vis_storage.as_deref(),
                        clip_storage.as_deref(),
                        local_h,
                        local_v,
                        source_x,
                        dy,
                        numerator,
                        denominator,
                        color_pixel,
                        text_mode,
                        run,
                        &mut painted,
                    );
                }
            }
        }
    }
}

pub(crate) fn ppc_paint_rect(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    fore_color: PpcRgbColor,
    explicit_index: Option<u8>,
    back_color: PpcRgbColor,
    pattern: &[u8; 8],
) -> bool {
    let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) else {
        return false;
    };
    // Color QuickDraw takes its pen image from the live port, even when
    // the legacy monochrome pattern is solid black.
    let color_port = memory
        .read_u16_be(current_gworld.wrapping_add(6))
        .is_some_and(|version| version & 0xc000 == 0xc000);
    let pixpat = if color_port {
        memory
            .read_u32_be(current_gworld.wrapping_add(58))
            .unwrap_or(0)
    } else {
        0
    };
    if pixpat != 0 {
        let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
            return false;
        };
        let (top, left, bottom, right) = rect;
        if bottom <= top || right <= left {
            return true;
        }
        let fore_pixel =
            ppc_quickdraw_surface_fore_pixel(memory, surface, fore_color, explicit_index)
                .unwrap_or(1);
        let back_pixel =
            ppc_quickdraw_surface_color_pixel(memory, surface, back_color).unwrap_or(0);
        let sampler = ppc_decode_pixpat_sampler(memory, surface, pixpat, fore_pixel, back_pixel);
        let rows = vec![vec![left, right]; (i32::from(bottom) - i32::from(top)) as usize];
        let mode = memory
            .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_MODE_OFFSET))
            .unwrap_or(8);
        return ppc_fill_rows_with_pixpat(
            memory,
            gworlds,
            current_gworld,
            top,
            rows,
            &sampler,
            mode,
        );
    }
    // Only notPatCopy is distinguished here; other pattern modes still copy.
    let inverted = pattern.map(|row| !row);
    let not_pat_copy = memory
        .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_MODE_OFFSET))
        == Some(12);
    let pattern = if not_pat_copy { &inverted } else { pattern };
    if pattern.iter().all(|row| *row == 0xff) {
        return ppc_paint_rect_bounds(
            memory,
            gworlds,
            current_gworld,
            rect,
            fore_color,
            explicit_index,
        );
    }
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    if !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return false;
    }
    let Some(fore_pixel) =
        ppc_quickdraw_surface_fore_pixel(memory, surface, fore_color, explicit_index)
    else {
        return false;
    };
    let Some(back_pixel) = ppc_quickdraw_surface_color_pixel(memory, surface, back_color) else {
        return false;
    };
    let (top, left, bottom, right) = surface.local_rect(rect);
    let left = left.max(0).min(front_buffer.width as i32);
    let top = top.max(0).min(front_buffer.height as i32);
    let right = right.max(0).min(front_buffer.width as i32);
    let bottom = bottom.max(0).min(front_buffer.height as i32);
    if left >= right || top >= bottom {
        return false;
    }
    if let Some(area) = ppc_local_to_port_rect(surface, top, left, bottom, right) {
        let ink = crate::quickdraw::raster::paint::Ink {
            fg: u32::from(fore_pixel),
            bg: u32::from(back_pixel),
            pattern: *pattern,
            mode: crate::quickdraw::raster::paint::TransferMode::PatCopy,
            pat_origin: (surface.left, surface.top),
        };
        let writes = PpcRunWrites::PerPixelOnFailure;
        if let Some(wrote) =
            ppc_draw_mono_rect(memory, surface, current_gworld, area, true, &ink, writes)
        {
            return wrote;
        }
    }
    let clip_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));
    let mut wrote = false;
    for y in top..bottom {
        let pattern_row = pattern[(y as usize) & 7];
        for x in left..right {
            if !ppc_local_point_in_port_regions(
                surface,
                (x, y),
                vis_storage.as_deref(),
                clip_storage.as_deref(),
            ) {
                continue;
            }
            let mask = 0x80 >> ((x as usize) & 7);
            let pixel = if pattern_row & mask != 0 {
                fore_pixel
            } else {
                back_pixel
            };
            wrote |= ppc_quickdraw_write_raw_pixel(memory, front_buffer, (x, y), pixel);
        }
    }
    wrote
}

pub(crate) fn ppc_paint_rect_bounds(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    rect: (i16, i16, i16, i16),
    color: PpcRgbColor,
    explicit_index: Option<u8>,
) -> bool {
    ppc_paint_rect_bounds_with_clip(
        memory,
        gworlds,
        current_gworld,
        rect,
        color,
        explicit_index,
        true,
    )
}

pub(crate) fn ppc_paint_window_background_bounds(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    window: u32,
    rect: (i16, i16, i16, i16),
    color: PpcRgbColor,
) -> bool {
    ppc_paint_rect_bounds_with_clip(memory, gworlds, window, rect, color, None, false)
}

fn ppc_local_to_port_rect(
    surface: PpcQuickDrawSurface,
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
) -> Option<crate::trap::types::Rect> {
    Some(crate::trap::types::Rect {
        top: i16::try_from(top + i32::from(surface.top)).ok()?,
        left: i16::try_from(left + i32::from(surface.left)).ok()?,
        bottom: i16::try_from(bottom + i32::from(surface.top)).ok()?,
        right: i16::try_from(right + i32::from(surface.left)).ok()?,
    })
}

fn ppc_paint_rect_bounds_with_clip(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    rect: (i16, i16, i16, i16),
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    respect_clip: bool,
) -> bool {
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    if !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return false;
    }

    let (top, left, bottom, right) = surface.local_rect(rect);
    let left = left.max(0).min(front_buffer.width as i32);
    let top = top.max(0).min(front_buffer.height as i32);
    let right = right.max(0).min(front_buffer.width as i32);
    let bottom = bottom.max(0).min(front_buffer.height as i32);
    if left >= right || top >= bottom {
        return false;
    }

    let Some(color_pixel) =
        ppc_quickdraw_surface_fore_pixel(memory, surface, color, explicit_index)
    else {
        return false;
    };
    // Window Manager exposure painting uses visRgn without the application's
    // clipRgn; ordinary QuickDraw drawing uses their intersection.
    if let Some(area) = ppc_local_to_port_rect(surface, top, left, bottom, right) {
        let ink = crate::quickdraw::raster::paint::Ink {
            fg: u32::from(color_pixel),
            bg: u32::from(color_pixel),
            pattern: [0xff; 8],
            mode: crate::quickdraw::raster::paint::TransferMode::PatCopy,
            pat_origin: (0, 0),
        };
        if let Some(wrote) = ppc_draw_mono_rect(
            memory,
            surface,
            current_gworld,
            area,
            respect_clip,
            &ink,
            PpcRunWrites::Whole,
        ) {
            return wrote;
        }
    }
    let clip_storage = respect_clip
        .then(|| {
            memory
                .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
                .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn))
        })
        .flatten();
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));
    // Per-pixel writes preserve neighboring packed 2/4-bit PixMap fields and
    // handle malformed region storage or coordinates outside i16.
    let mut wrote = false;
    for y in top..bottom {
        for x in left..right {
            if ppc_local_point_in_port_regions(
                surface,
                (x, y),
                vis_storage.as_deref(),
                clip_storage.as_deref(),
            ) {
                wrote |= ppc_quickdraw_write_raw_pixel(memory, front_buffer, (x, y), color_pixel);
            }
        }
    }
    wrote
}

pub(crate) fn ppc_invert_rect(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
) -> bool {
    let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) else {
        return false;
    };
    ppc_invert_rect_bounds(memory, gworlds, current_gworld, rect)
}

pub(crate) fn ppc_invert_pixel_detail(
    memory: &mut PpcSectionMem,
    front: PpcFrontBuffer,
    point: (i32, i32),
    pixel: u16,
    mask: u16,
) -> bool {
    let mut detail = crate::memory::SavedPixels::<()>::default();
    ppc_capture_saved_detail(memory, front, point, &mut detail, 0);
    let wrote = ppc_quickdraw_write_raw_pixel(memory, front, point, pixel ^ mask);
    if wrote && matches!(front.depth, 8 | 16) {
        let lanes = (front.depth / 8) as usize;
        detail.transform_detail(|offset, value| value ^ (mask >> ((lanes - 1 - offset) * 8)) as u8);
        ppc_restore_saved_detail(memory, front, point, &detail, 0);
    }
    wrote
}

pub(crate) fn ppc_invert_rect_bounds(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    rect: (i16, i16, i16, i16),
) -> bool {
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    if !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return false;
    }
    let (top, left, bottom, right) = surface.local_rect(rect);
    let left = left.max(0).min(front_buffer.width as i32);
    let top = top.max(0).min(front_buffer.height as i32);
    let right = right.max(0).min(front_buffer.width as i32);
    let bottom = bottom.max(0).min(front_buffer.height as i32);
    if left >= right || top >= bottom {
        return false;
    }
    let Some(area) = ppc_local_to_port_rect(surface, top, left, bottom, right) else {
        return false;
    };

    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 3-42--3-43:
    // InvertRect complements every destination pixel in the rectangle and is
    // independent of the current foreground color and pen pattern. Like every
    // QuickDraw drawing call it is limited to the port's visRgn and clipRgn
    // (pp. 2-10--2-11), so a highlight wider than the clip rectangle must not
    // spill into scroll bars or neighbouring windows.
    let rows = vec![vec![area.left, area.right]; (area.bottom - area.top) as usize];
    ppc_invert_rows(memory, gworlds, current_gworld, area.top, rows)
}

pub(crate) fn ppc_frame_rect(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
) -> bool {
    let Some((top, left, bottom, right)) = ppc_read_rect(memory, cpu.gpr[3]) else {
        return false;
    };
    if left >= right || top >= bottom {
        return false;
    }
    let pen_height = (memory
        .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET))
        .unwrap_or(1) as i16)
        .clamp(0, bottom.saturating_sub(top));
    let pen_width = (memory
        .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2))
        .unwrap_or(1) as i16)
        .clamp(0, right.saturating_sub(left));
    if pen_width == 0 || pen_height == 0 {
        return true;
    }

    // Each edge is painted through the port's visRgn and clipRgn: drawing
    // into a back window must not run over the windows in front of it.
    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 2-10--2-11.
    let edges = [
        (top, left, top.saturating_add(pen_height), right),
        (bottom.saturating_sub(pen_height), left, bottom, right),
        (top, left, bottom, left.saturating_add(pen_width)),
        (top, right.saturating_sub(pen_width), bottom, right),
    ];
    let mut wrote = false;
    for edge in edges {
        wrote |=
            ppc_paint_rect_bounds(memory, gworlds, current_gworld, edge, color, explicit_index);
    }
    wrote
}

/// FrameRect with a pen whose pattern is not solid. Each visible pixel of the
/// frame is combined with the pen once, also where two edges overlap.
pub(crate) fn ppc_frame_rect_with_pattern_pen(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    rect: (i16, i16, i16, i16),
    pen: &PpcPatternPen,
) -> bool {
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    if !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return false;
    }
    let mut pen_side = |offset: u32| {
        let side = memory.read_u16_be(current_gworld.wrapping_add(offset));
        i32::from(side.unwrap_or(1) as i16)
    };
    let pen_height = pen_side(PPC_CGRAF_PORT_PN_SIZE_OFFSET);
    let pen_width = pen_side(PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2);
    if pen_height <= 0 || pen_width <= 0 {
        return false;
    }
    let clip_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));
    let (top, left, bottom, right) = surface.local_rect(rect);
    let columns = left.max(0)..right.min(front_buffer.width as i32);
    let mut wrote = false;
    for y in top.max(0)..bottom.min(front_buffer.height as i32) {
        let edge_row = y < top + pen_height || y >= bottom - pen_height;
        for x in columns.clone() {
            if (edge_row || x < left + pen_width || x >= right - pen_width)
                && ppc_local_point_in_port_regions(
                    surface,
                    (x, y),
                    vis_storage.as_deref(),
                    clip_storage.as_deref(),
                )
            {
                wrote |= pen.draw(memory, front_buffer, (x, y));
            }
        }
    }
    wrote
}

/// FrameRect with the port's pnMode and a solid pen, combined as in
/// [`ppc_line_to_with_mode`]. A patXor outline framed twice restores the
/// destination, so each pixel of the frame is visited once. Imaging With
/// QuickDraw (1994), pp. 3-5 and 3-21.
pub(crate) fn ppc_frame_rect_with_pen_mode(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    fore: (PpcRgbColor, Option<u8>),
    back: (PpcRgbColor, Option<u8>),
) -> bool {
    let pen_mode = memory
        .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_MODE_OFFSET))
        .filter(|&mode| mode < 16)
        .unwrap_or(PPC_QD_PEN_MODE_PAT_COPY as u16);
    match pen_mode & 7 {
        0 | 1 => ppc_frame_rect(cpu, memory, gworlds, current_gworld, fore.0, fore.1),
        2 => {
            let Some((top, left, bottom, right)) = ppc_read_rect(memory, cpu.gpr[3]) else {
                return false;
            };
            if left >= right || top >= bottom {
                return false;
            }
            let mut pen_size = |offset| {
                let size = memory.read_u16_be(
                    current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET + offset),
                );
                i32::from(size.unwrap_or(1) as i16).max(0)
            };
            let (pen_height, pen_width) = (pen_size(0), pen_size(2));
            if pen_height == 0 || pen_width == 0 {
                return true;
            }
            let (first, last) = (i32::from(top), i32::from(bottom));
            let (inner_left, inner_right) =
                (i32::from(left) + pen_width, i32::from(right) - pen_width);
            let rows = (first..last)
                .map(|y| {
                    let edge = y < first + pen_height || y >= last - pen_height;
                    if edge || inner_left >= inner_right {
                        vec![left, right]
                    } else {
                        vec![left, inner_left as i16, inner_right as i16, right]
                    }
                })
                .collect();
            ppc_invert_rows(memory, gworlds, current_gworld, top, rows)
        }
        3 | 4 => ppc_frame_rect(cpu, memory, gworlds, current_gworld, back.0, back.1),
        // notPatOr, notPatXor and notPatBic leave the destination alone
        // under a solid pen.
        _ => false,
    }
}

#[derive(Clone, Copy)]
struct PpcRoundedRect {
    bounds: [i32; 4], // left, top, right, bottom in pixel-image coordinates
    corner: [i32; 2],
}
impl PpcRoundedRect {
    /// A convex row has one interval. Binary search retains the exact f64
    /// membership rule while avoiding a CPU coverage test for every pixel.
    fn span(self, y: i32) -> Option<[i32; 2]> {
        let [left, top, right, bottom] = self.bounds;
        if left >= right || y < top || y >= bottom {
            return None;
        }
        let inside = |x| {
            ppc_point_in_rounded_rect(
                x,
                y,
                left,
                top,
                right,
                bottom,
                self.corner[0],
                self.corner[1],
            )
        };
        let middle = left + (right - left) / 2;
        if !inside(middle) {
            return None;
        }
        let (mut lo, mut hi) = (left, middle);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if inside(mid) {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        let first = lo;
        let (mut lo, mut hi) = (middle + 1, right);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if inside(mid) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        Some([first, lo])
    }
}

fn ppc_gpu_round_rect(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    port: u32,
    outer: PpcRoundedRect,
    inner: Option<PpcRoundedRect>,
    pixel: u16,
) -> Option<bool> {
    use crate::quickdraw::raster::paint::{ClipRows, Ink, TransferMode};
    use crate::quickdraw::raster::region_rows::{difference_rows, intersect_rows};
    if !memory.quickdraw_gpu_renderer().prefers_precomputed_raster() {
        return None;
    }
    let [left, top, right, bottom] = outer.bounds;
    if left >= right || top >= bottom {
        return Some(false);
    }
    let area = crate::trap::types::Rect {
        left: i16::try_from(left + i32::from(surface.left)).ok()?,
        top: i16::try_from(top + i32::from(surface.top)).ok()?,
        right: i16::try_from(right + i32::from(surface.left)).ok()?,
        bottom: i16::try_from(bottom + i32::from(surface.top)).ok()?,
    };
    let mut rows = ppc_port_clip_rows(memory, port, area.top, area.bottom)?.clipped_rows(area)?;
    for (dy, row) in rows.iter_mut().enumerate() {
        let y = top + dy as i32;
        let to_port =
            |span: [i32; 2]| span.map(|x| (x.clamp(left, right) + i32::from(surface.left)) as i16);
        let Some(span) = outer.span(y) else {
            row.clear();
            continue;
        };
        *row = intersect_rows(row, &to_port(span));
        if let Some(span) = inner.and_then(|shape| shape.span(y)) {
            *row = difference_rows(row, &to_port(span));
        }
    }
    let clip = ClipRows::from_rows(area.top, rows);
    let ink = Ink {
        fg: u32::from(pixel),
        bg: u32::from(pixel),
        pattern: [0xff; 8],
        mode: TransferMode::PatCopy,
        pat_origin: (0, 0),
    };
    ppc_gpu_pattern_rect(memory, surface, area, &clip, &ink)
}

#[test]
fn gpu_native_rounded_row_boundaries_match_floating_point_membership() {
    for width in 1..=19 {
        for height in 1..=15 {
            for ow in [0, 1, 2, 7, 32] {
                for oh in [0, 1, 2, 7, 32] {
                    let shape = PpcRoundedRect {
                        bounds: [-9, -7, -9 + width, -7 + height],
                        corner: [ow, oh],
                    };
                    for y in -8..=-7 + height {
                        let span = shape.span(y);
                        for x in -10..=-9 + width {
                            let expected = x >= -9
                                && x < -9 + width
                                && y >= -7
                                && y < -7 + height
                                && ppc_point_in_rounded_rect(
                                    x,
                                    y,
                                    -9,
                                    -7,
                                    -9 + width,
                                    -7 + height,
                                    ow,
                                    oh,
                                );
                            assert_eq!(
                                span.is_some_and(|[l, r]| x >= l && x < r),
                                expected,
                                "size={width},{height};corner={ow},{oh};point={x},{y}"
                            );
                        }
                    }
                }
            }
        }
    }
}

pub(crate) fn ppc_frame_round_rect(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    pen: Option<&PpcPatternPen>,
) -> bool {
    let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) else {
        return false;
    };
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    if !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return false;
    }
    let (top, left, bottom, right) = surface.local_rect(rect);
    let left = left.max(0).min(front_buffer.width as i32);
    let top = top.max(0).min(front_buffer.height as i32);
    let right = right.max(0).min(front_buffer.width as i32);
    let bottom = bottom.max(0).min(front_buffer.height as i32);
    if left >= right || top >= bottom {
        return false;
    }
    let pen_height = i32::from(
        memory
            .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET))
            .unwrap_or(1),
    )
    .min(bottom - top);
    let pen_width = i32::from(
        memory
            .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2))
            .unwrap_or(1),
    )
    .min(right - left);
    if pen_width == 0 || pen_height == 0 {
        return true;
    }
    let oval_width = (cpu.gpr[4] as u16 as i16).max(0) as i32;
    let oval_height = (cpu.gpr[5] as u16 as i16).max(0) as i32;
    let Some(color_pixel) =
        ppc_quickdraw_surface_fore_pixel(memory, surface, color, explicit_index)
    else {
        return false;
    };
    let clip_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));
    let inner_left = left + pen_width;
    let inner_top = top + pen_height;
    let inner_right = right - pen_width;
    let inner_bottom = bottom - pen_height;
    if pen.is_none() {
        if let Some(wrote) = ppc_gpu_round_rect(
            memory,
            surface,
            current_gworld,
            PpcRoundedRect {
                bounds: [left, top, right, bottom],
                corner: [oval_width, oval_height],
            },
            Some(PpcRoundedRect {
                bounds: [inner_left, inner_top, inner_right, inner_bottom],
                corner: [
                    oval_width.saturating_sub(pen_width.saturating_mul(2)),
                    oval_height.saturating_sub(pen_height.saturating_mul(2)),
                ],
            }),
            color_pixel,
        ) {
            return wrote;
        }
    }
    let mut wrote = false;
    for y in top..bottom {
        for x in left..right {
            let outer =
                ppc_point_in_rounded_rect(x, y, left, top, right, bottom, oval_width, oval_height);
            let inner = inner_left < inner_right
                && inner_top < inner_bottom
                && ppc_point_in_rounded_rect(
                    x,
                    y,
                    inner_left,
                    inner_top,
                    inner_right,
                    inner_bottom,
                    oval_width.saturating_sub(pen_width.saturating_mul(2)),
                    oval_height.saturating_sub(pen_height.saturating_mul(2)),
                );
            if outer
                && !inner
                && ppc_local_point_in_port_regions(
                    surface,
                    (x, y),
                    vis_storage.as_deref(),
                    clip_storage.as_deref(),
                )
            {
                wrote |= match pen {
                    Some(pen) => pen.draw(memory, front_buffer, (x, y)),
                    None => {
                        ppc_quickdraw_write_raw_pixel(memory, front_buffer, (x, y), color_pixel)
                    }
                };
            }
        }
    }
    wrote
}

pub(crate) fn ppc_paint_round_rect(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
) -> bool {
    let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) else {
        return false;
    };
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    if !matches!(front_buffer.depth, 1 | 2 | 4 | 8 | 16) {
        return false;
    }
    let (top, left, bottom, right) = surface.local_rect(rect);
    let left = left.max(0).min(front_buffer.width as i32);
    let top = top.max(0).min(front_buffer.height as i32);
    let right = right.max(0).min(front_buffer.width as i32);
    let bottom = bottom.max(0).min(front_buffer.height as i32);
    if left >= right || top >= bottom {
        return false;
    }
    let oval_width = (cpu.gpr[4] as u16 as i16).max(0) as i32;
    let oval_height = (cpu.gpr[5] as u16 as i16).max(0) as i32;
    let Some(color_pixel) =
        ppc_quickdraw_surface_fore_pixel(memory, surface, color, explicit_index)
    else {
        return false;
    };
    let clip_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
    let vis_storage = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|vis_rgn| ppc_region_storage(memory, vis_rgn));
    if let Some(wrote) = ppc_gpu_round_rect(
        memory,
        surface,
        current_gworld,
        PpcRoundedRect {
            bounds: [left, top, right, bottom],
            corner: [oval_width, oval_height],
        },
        None,
        color_pixel,
    ) {
        return wrote;
    }
    let mut wrote = false;
    for y in top..bottom {
        for x in left..right {
            if ppc_point_in_rounded_rect(x, y, left, top, right, bottom, oval_width, oval_height)
                && ppc_local_point_in_port_regions(
                    surface,
                    (x, y),
                    vis_storage.as_deref(),
                    clip_storage.as_deref(),
                )
            {
                wrote |= ppc_quickdraw_write_raw_pixel(memory, front_buffer, (x, y), color_pixel);
            }
        }
    }
    wrote
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_point_in_rounded_rect(
    x: i32,
    y: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    oval_width: i32,
    oval_height: i32,
) -> bool {
    let radius_x = (oval_width.min(right - left).max(0) as f64) / 2.0;
    let radius_y = (oval_height.min(bottom - top).max(0) as f64) / 2.0;
    if radius_x == 0.0 || radius_y == 0.0 {
        return (left..right).contains(&x) && (top..bottom).contains(&y);
    }
    let px = f64::from(x) + 0.5;
    let py = f64::from(y) + 0.5;
    let center_x = if px < f64::from(left) + radius_x {
        f64::from(left) + radius_x
    } else if px > f64::from(right) - radius_x {
        f64::from(right) - radius_x
    } else {
        px
    };
    let center_y = if py < f64::from(top) + radius_y {
        f64::from(top) + radius_y
    } else if py > f64::from(bottom) - radius_y {
        f64::from(bottom) - radius_y
    } else {
        py
    };
    let dx = (px - center_x) / radius_x;
    let dy = (py - center_y) / radius_y;
    dx * dx + dy * dy <= 1.0
}

pub(crate) const PPC_PIXELS_PURGEABLE: u32 = 1 << 6;
pub(crate) const PPC_PIXELS_LOCKED: u32 = 1 << 7;
pub(crate) const PPC_KEEP_LOCAL: u32 = 1 << 3;

pub(crate) fn ppc_gworld_pixel_state_from_mirror(record: &PpcGWorldRecord) -> u32 {
    (u32::from(!record.pixels_no_purge) * PPC_PIXELS_PURGEABLE)
        | (u32::from(record.pixels_locked) * PPC_PIXELS_LOCKED)
}

fn ppc_gworld_pixel_mirror_signature(gworlds: &[PpcGWorldRecord]) -> u64 {
    let mut hash = (gworlds.len() as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    for record in gworlds {
        let word = (u64::from(record.pixmap_handle) << 2)
            | (u64::from(record.pixels_locked) << 1)
            | u64::from(record.pixels_no_purge);
        hash = (hash ^ word)
            .wrapping_mul(0x517c_c1b7_2722_0a95)
            .rotate_left(5);
    }
    hash
}

#[cfg(test)]
thread_local! {
    static PIXEL_STATE_MIRROR_SCANS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub(crate) fn pixel_state_mirror_scan_count() -> u64 {
    PIXEL_STATE_MIRROR_SCANS.with(std::cell::Cell::get)
}

pub(crate) fn ppc_sync_gworld_pixel_state_mirrors(
    gworlds: &mut [PpcGWorldRecord],
    pixel_states: &SharedProcessQuickDrawPixelStates,
) {
    let pre_signature = ppc_gworld_pixel_mirror_signature(gworlds);
    if pixel_states.mirrors_match(pre_signature) {
        return;
    }
    #[cfg(test)]
    PIXEL_STATE_MIRROR_SCANS.with(|count| count.set(count.get() + 1));
    // Runs when pixel-state revision or GWorld mirror state changed: one
    // registry borrow and one lookup per record.
    pixel_states.with_mut(|states| {
        for record in gworlds.iter_mut() {
            if record.pixmap_handle == 0 {
                continue;
            }
            // Synthetic/native records created before the process registry
            // existed contribute their old booleans exactly once; after this
            // adoption the registry is canonical.
            let state = *states
                .entry(record.pixmap_handle)
                .or_insert_with(|| ppc_gworld_pixel_state_from_mirror(record));
            record.pixels_locked = state & PPC_PIXELS_LOCKED != 0;
            record.pixels_no_purge = state & PPC_PIXELS_PURGEABLE == 0;
        }
    });
    let post_signature = ppc_gworld_pixel_mirror_signature(gworlds);
    pixel_states.record_synced_mirrors(post_signature);
}

/// Return a process-owned state word, adopting a legacy native mirror only
/// for a record that predates the shared registry. This compatibility path is
/// intentionally one-way: every subsequent transition writes the registry.
pub(crate) fn ppc_ensure_gworld_pixel_state(
    gworlds: &[PpcGWorldRecord],
    pixel_states: &SharedProcessQuickDrawPixelStates,
    pixmap_handle: u32,
) -> Option<u32> {
    if pixmap_handle == 0 {
        return None;
    }
    if let Some(state) = pixel_states.get_quickdraw_pixel_state(pixmap_handle) {
        return Some(state);
    }
    let state = gworlds
        .iter()
        .find(|record| record.pixmap_handle == pixmap_handle)
        .map(ppc_gworld_pixel_state_from_mirror)?;
    pixel_states.set_quickdraw_pixel_state(pixmap_handle, state);
    Some(state)
}

pub(crate) fn ppc_sync_gworld_pixel_state_mirror(
    gworlds: &mut [PpcGWorldRecord],
    pixmap_handle: u32,
    state: u32,
) {
    // Ports can share one PixMapHandle (for example, the screen's), so every
    // matching record must see the transition before the signature is recorded.
    for record in gworlds
        .iter_mut()
        .filter(|record| record.pixmap_handle == pixmap_handle)
    {
        record.pixels_locked = state & PPC_PIXELS_LOCKED != 0;
        record.pixels_no_purge = state & PPC_PIXELS_PURGEABLE == 0;
    }
}

fn ppc_commit_gworld_pixel_state_transition(
    gworlds: &mut [PpcGWorldRecord],
    pixel_states: &SharedProcessQuickDrawPixelStates,
    pixmap_handle: u32,
    existing: u32,
    next: u32,
) {
    let was_synced = pixel_states.mirrors_match(ppc_gworld_pixel_mirror_signature(gworlds));
    if next != existing {
        pixel_states.set_quickdraw_pixel_state(pixmap_handle, next);
    }
    ppc_sync_gworld_pixel_state_mirror(gworlds, pixmap_handle, next);
    if was_synced {
        pixel_states.record_synced_mirrors(ppc_gworld_pixel_mirror_signature(gworlds));
    }
}

pub(crate) fn ppc_set_gworld_pixel_state(
    gworlds: &mut [PpcGWorldRecord],
    pixel_states: &SharedProcessQuickDrawPixelStates,
    pixmap_handle: u32,
    state: u32,
) {
    let Some(existing) = ppc_ensure_gworld_pixel_state(gworlds, pixel_states, pixmap_handle)
    else {
        return;
    };
    let masked = state & (PPC_KEEP_LOCAL | PPC_PIXELS_PURGEABLE | PPC_PIXELS_LOCKED);
    let preserved = existing & !(PPC_PIXELS_PURGEABLE | PPC_PIXELS_LOCKED);
    let next = preserved | masked;
    ppc_commit_gworld_pixel_state_transition(gworlds, pixel_states, pixmap_handle, existing, next);
}

pub(crate) fn ppc_lock_pixels(
    gworlds: &mut [PpcGWorldRecord],
    pixel_states: &SharedProcessQuickDrawPixelStates,
    pixmap_handle: u32,
) -> u32 {
    let Some(state) = ppc_ensure_gworld_pixel_state(gworlds, pixel_states, pixmap_handle) else {
        return 0;
    };
    let next = state | PPC_PIXELS_LOCKED;
    ppc_commit_gworld_pixel_state_transition(gworlds, pixel_states, pixmap_handle, state, next);
    1
}

pub(crate) fn ppc_unlock_pixels(
    gworlds: &mut [PpcGWorldRecord],
    pixel_states: &SharedProcessQuickDrawPixelStates,
    pixmap_handle: u32,
) {
    let Some(state) = ppc_ensure_gworld_pixel_state(gworlds, pixel_states, pixmap_handle) else {
        return;
    };
    let next = state & !PPC_PIXELS_LOCKED;
    ppc_commit_gworld_pixel_state_transition(gworlds, pixel_states, pixmap_handle, state, next);
}

pub(crate) fn ppc_allow_purge_pixels(
    gworlds: &mut [PpcGWorldRecord],
    pixel_states: &SharedProcessQuickDrawPixelStates,
    pixmap_handle: u32,
) {
    let Some(state) = ppc_ensure_gworld_pixel_state(gworlds, pixel_states, pixmap_handle) else {
        return;
    };
    let next = state | PPC_PIXELS_PURGEABLE;
    ppc_commit_gworld_pixel_state_transition(gworlds, pixel_states, pixmap_handle, state, next);
}

pub(crate) fn ppc_no_purge_pixels(
    gworlds: &mut [PpcGWorldRecord],
    pixel_states: &SharedProcessQuickDrawPixelStates,
    pixmap_handle: u32,
) {
    let Some(state) = ppc_ensure_gworld_pixel_state(gworlds, pixel_states, pixmap_handle) else {
        return;
    };
    let next = state & !PPC_PIXELS_PURGEABLE;
    ppc_commit_gworld_pixel_state_transition(gworlds, pixel_states, pixmap_handle, state, next);
}

pub(crate) fn ppc_read_pixmap_bits(memory: &mut PpcSectionMem, pixmap: u32) -> Option<PpcPixMapBits> {
    let base_addr = memory.read_u32_be(pixmap)?;
    let packed_row_bytes = memory.read_u16_be(pixmap + 4)?;
    let row_bytes = u32::from(packed_row_bytes & 0x3fff);
    let (top, left, bottom, right) = ppc_read_rect(memory, pixmap + 6)?;
    let width = u32::try_from(i32::from(right) - i32::from(left)).ok()?;
    let height = u32::try_from(i32::from(bottom) - i32::from(top)).ok()?;
    if base_addr == 0 || row_bytes == 0 || width == 0 || height == 0 {
        return None;
    }
    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 3-12 and 4-46:
    // BitMap is the 14-byte prefix shared with PixMap, and a set high bit in
    // rowBytes distinguishes the extended PixMap record. Never read pmSize
    // from the bytes following a basic BitMap; inside a GrafPort those bytes
    // are portRect/visRgn fields and can look like a bogus depth such as -1.
    let depth = if packed_row_bytes & 0x8000 == 0 {
        1
    } else {
        memory
            .read_u16_be(pixmap + 32)
            .map(u32::from)
            .filter(|depth| *depth != 0)
            .unwrap_or_else(|| {
                if row_bytes >= width.saturating_mul(2) {
                    16
                } else {
                    0
                }
            })
    };
    if depth == 0 {
        return None;
    }
    if packed_row_bytes & 0x8000 != 0 && matches!(depth, 1 | 2 | 4 | 8 | 16 | 32) {
        let required_row_bytes = width.checked_mul(depth)?.checked_add(7)? / 8;
        if row_bytes < required_row_bytes {
            return None;
        }
    }
    Some(PpcPixMapBits {
        base_addr,
        row_bytes,
        top,
        left,
        bottom,
        right,
        width,
        height,
        depth,
    })
}

pub(crate) fn ppc_read_pixmap_handle_bits(
    memory: &mut PpcSectionMem,
    pixmap_handle: u32,
) -> Option<PpcPixMapBits> {
    let pixmap = memory.read_u32_be(pixmap_handle)?;
    ppc_read_pixmap_bits(memory, pixmap)
}

pub(crate) fn ppc_pixmap_bits_from_record(record: PpcGWorldRecord) -> Option<PpcPixMapBits> {
    let right = ppc_u32_to_i16_saturating(record.width);
    let bottom = ppc_u32_to_i16_saturating(record.height);
    Some(PpcPixMapBits {
        base_addr: record.base_addr,
        row_bytes: record.row_bytes,
        top: 0,
        left: 0,
        bottom,
        right,
        width: record.width,
        height: record.height,
        depth: record.depth,
    })
}

// Imaging With QuickDraw, CopyBits: the high two rowBytes bits mark
// CGrafPort.portBits, whose baseAddr slot holds a PixMapHandle. The proxy
// may be copied onto the stack and need not belong to a tracked GWorld.
fn ppc_is_color_port_bitmap_proxy(memory: &mut PpcSectionMem, bits: u32) -> bool {
    bits.checked_add(4)
        .and_then(|flags| memory.read_u16_be(flags))
        .is_some_and(|flags| flags & 0xc000 == 0xc000)
}

fn ppc_color_port_bitmap_proxy_pixmap(memory: &mut PpcSectionMem, bits: u32) -> Option<u32> {
    let handle = memory.read_u32_be(bits).filter(|handle| *handle != 0)?;
    memory.read_u32_be(handle).filter(|pixmap| *pixmap != 0)
}

pub(crate) fn ppc_resolve_pixmap_bits(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    bits_ptr: u32,
) -> Option<PpcPixMapBits> {
    ppc_resolve_pixmap_bits_with_provenance(memory, gworlds, bits_ptr).map(|resolved| resolved.bits)
}

/// Returns `PPC_MAIN_PIXMAP` when `bits_ptr` is a basic `BitMap` (`rowBytes`
/// high bit clear) whose `baseAddr` addresses a multi-bit main screen.
pub(crate) fn ppc_screen_bitmap_pixmap(
    memory: &mut PpcSectionMem,
    bits_ptr: u32,
) -> Option<u32> {
    let basic_bitmap = bits_ptr
        .checked_add(4)
        .and_then(|row_bytes| memory.read_u16_be(row_bytes))
        .is_some_and(|row_bytes| row_bytes & 0x8000 == 0);
    if !basic_bitmap {
        return None;
    }
    let base_addr = memory.read_u32_be(bits_ptr).filter(|addr| *addr != 0)?;
    let screen = ppc_read_pixmap_bits(memory, PPC_MAIN_PIXMAP)?;
    (screen.base_addr == base_addr && screen.depth != 1).then_some(PPC_MAIN_PIXMAP)
}

/// An old-style GrafPort's portBits is a basic BitMap. When it addresses the
/// screen, Color QuickDraw draws through the screen's PixMap, so a window
/// created with NewWindow on a 16-bit screen still receives 16-bit pixels.
/// Such a BitMap keeps its own bounds and takes the screen's depth and
/// rowBytes; any other BitMap remains one bit deep.
pub(crate) fn ppc_screen_bitmap_as_screen_pixmap(
    memory: &mut PpcSectionMem,
    bits_ptr: u32,
    bits: PpcPixMapBits,
) -> PpcPixMapBits {
    let Some(pixmap) = ppc_screen_bitmap_pixmap(memory, bits_ptr) else {
        return bits;
    };
    let Some(screen) = ppc_read_pixmap_bits(memory, pixmap) else {
        return bits;
    };
    PpcPixMapBits {
        row_bytes: screen.row_bytes,
        depth: screen.depth,
        ..bits
    }
}

pub(crate) fn ppc_resolve_pixmap_bits_with_provenance(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    bits_ptr: u32,
) -> Option<PpcResolvedPixMapBits> {
    if bits_ptr == 0 {
        return None;
    }
    if let Some(record) = gworlds
        .iter()
        .find(|record| {
            record.pixmap == bits_ptr
                || record.pixmap_handle == bits_ptr
                || record.port == bits_ptr
                || record.port.checked_add(2) == Some(bits_ptr)
        })
        .copied()
    {
        if record.port == bits_ptr || record.port.checked_add(2) == Some(bits_ptr) {
            let surface = ppc_live_quickdraw_surface_pixels(memory, gworlds, record.port)?;
            let front = surface.front_buffer;
            let bits = PpcPixMapBits {
                base_addr: front.base_addr,
                row_bytes: front.row_bytes,
                top: surface.top,
                left: surface.left,
                bottom: ppc_i32_to_i16_saturating(
                    i32::from(surface.top).saturating_add(front.height as i32),
                ),
                right: ppc_i32_to_i16_saturating(
                    i32::from(surface.left).saturating_add(front.width as i32),
                ),
                width: front.width,
                height: front.height,
                depth: front.depth,
            };
            let exact_bottom = i64::from(surface.top) + i64::from(front.height);
            let exact_right = i64::from(surface.left) + i64::from(front.width);
            return Some(PpcResolvedPixMapBits {
                bits,
                guest_bounds: false,
                authoritative_bounds: i16::try_from(exact_bottom).is_ok()
                    && i16::try_from(exact_right).is_ok(),
            });
        }
        let bits = if record.pixmap_handle == bits_ptr {
            ppc_read_pixmap_handle_bits(memory, bits_ptr)
        } else {
            ppc_read_pixmap_bits(memory, record.pixmap)
        };
        return bits
            .map(|bits| PpcResolvedPixMapBits {
                bits,
                guest_bounds: true,
                authoritative_bounds: true,
            })
            .or_else(|| {
                ppc_pixmap_bits_from_record(record).map(|bits| PpcResolvedPixMapBits {
                    bits,
                    guest_bounds: false,
                    authoritative_bounds: i16::try_from(record.height).is_ok()
                        && i16::try_from(record.width).is_ok(),
                })
            });
    }
    if ppc_is_color_port_bitmap_proxy(memory, bits_ptr) {
        let pixmap = ppc_color_port_bitmap_proxy_pixmap(memory, bits_ptr)?;
        return ppc_read_pixmap_bits(memory, pixmap).map(|bits| PpcResolvedPixMapBits {
            bits,
            guest_bounds: true,
            authoritative_bounds: true,
        });
    }
    if let Some(bits) = ppc_read_pixmap_bits(memory, bits_ptr) {
        return Some(PpcResolvedPixMapBits {
            bits: ppc_screen_bitmap_as_screen_pixmap(memory, bits_ptr, bits),
            guest_bounds: true,
            authoritative_bounds: true,
        });
    }
    let pixmap_or_handle = memory.read_u32_be(bits_ptr)?;
    ppc_read_pixmap_bits(memory, pixmap_or_handle)
        .or_else(|| ppc_read_pixmap_handle_bits(memory, pixmap_or_handle))
        .map(|bits| PpcResolvedPixMapBits {
            bits,
            guest_bounds: true,
            authoritative_bounds: true,
        })
}

pub(crate) fn ppc_read_pixmap_raw_pixel(
    memory: &mut PpcSectionMem,
    bits: PpcPixMapBits,
    x: i32,
    y: i32,
) -> Option<u32> {
    if x < i32::from(bits.left)
        || x >= i32::from(bits.right)
        || y < i32::from(bits.top)
        || y >= i32::from(bits.bottom)
    {
        return None;
    }
    let x_offset = u32::try_from(x - i32::from(bits.left)).ok()?;
    let y_offset = u32::try_from(y - i32::from(bits.top)).ok()?;
    let row = bits
        .base_addr
        .checked_add(y_offset.checked_mul(bits.row_bytes)?)?;
    match bits.depth {
        1 | 2 | 4 => {
            let bit_offset = x_offset.checked_mul(bits.depth)?;
            let byte_offset = bit_offset / 8;
            if byte_offset >= bits.row_bytes {
                return None;
            }
            let shift = 8u32.checked_sub(bits.depth)?.checked_sub(bit_offset & 7)?;
            let mask = (1u8 << bits.depth) - 1;
            memory
                .read_u8(row.checked_add(byte_offset)?)
                .map(|byte| u32::from((byte >> shift) & mask))
        }
        8 => {
            if x_offset >= bits.row_bytes {
                return None;
            }
            memory.read_u8(row.checked_add(x_offset)?).map(u32::from)
        }
        16 => {
            let byte_offset = x_offset.checked_mul(2)?;
            if byte_offset.checked_add(2)? > bits.row_bytes {
                return None;
            }
            memory
                .read_u16_be(row.checked_add(byte_offset)?)
                .map(u32::from)
        }
        32 => {
            let byte_offset = x_offset.checked_mul(4)?;
            if byte_offset.checked_add(4)? > bits.row_bytes {
                return None;
            }
            memory.read_u32_be(row.checked_add(byte_offset)?)
        }
        _ => None,
    }
}

pub(crate) fn ppc_pixmap_pixel_rgb(
    bits: PpcPixMapBits,
    pixel: u32,
    clut: Option<&[[u16; 3]; 256]>,
) -> Option<[u16; 3]> {
    match bits.depth {
        1 => Some(if pixel == 0 {
            [u16::MAX; 3]
        } else {
            [0; 3]
        }),
        _depth @ (2 | 4 | 8) => clut?.get(pixel as usize).copied(),
        16 => Some(ppc_rgb555_to_rgb16(pixel as u16)),
        32 => Some([
            u16::from(((pixel >> 16) & 0xff) as u8) * 0x0101,
            u16::from(((pixel >> 8) & 0xff) as u8) * 0x0101,
            u16::from((pixel & 0xff) as u8) * 0x0101,
        ]),
        _ => None,
    }
}

pub(crate) fn ppc_rgb_to_pixmap_pixel(
    bits: PpcPixMapBits,
    rgb: [u16; 3],
    clut: Option<&[[u16; 3]; 256]>,
) -> Option<u32> {
    match bits.depth {
        1 => {
            let black_distance = u64::from(rgb[0]).pow(2)
                + u64::from(rgb[1]).pow(2)
                + u64::from(rgb[2]).pow(2);
            let white_distance = u64::from(u16::MAX - rgb[0]).pow(2)
                + u64::from(u16::MAX - rgb[1]).pow(2)
                + u64::from(u16::MAX - rgb[2]).pow(2);
            Some(u32::from(black_distance <= white_distance))
        }
        depth @ (2 | 4 | 8) => Some(u32::from(ppc_rgb_color_to_index_in_clut(
            PpcRgbColor {
                red: rgb[0],
                green: rgb[1],
                blue: rgb[2],
            },
            clut?,
            ppc_indexed_depth_entry_count(depth)?,
        ))),
        16 => Some(u32::from(ppc_rgb_color_to_rgb555(PpcRgbColor {
            red: rgb[0],
            green: rgb[1],
            blue: rgb[2],
        }))),
        32 => Some(
            (u32::from(rgb[0] >> 8) << 16)
                | (u32::from(rgb[1] >> 8) << 8)
                | u32::from(rgb[2] >> 8),
        ),
        _ => None,
    }
}

pub(crate) fn ppc_blend_deep_mask_rgb(source: [u16; 3], destination: [u16; 3], mask: [u16; 3]) -> [u16; 3] {
    std::array::from_fn(|component| {
        let source = u64::from(source[component]);
        let destination = u64::from(destination[component]);
        let mask = u64::from(mask[component]);
        ((source * (u64::from(u16::MAX) - mask) + destination * mask + 32_767)
            / u64::from(u16::MAX)) as u16
    })
}

pub(crate) fn ppc_deep_mask_boolean_pixel(source: u32, destination: u32, depth: u32, mode: u16) -> u32 {
    if depth == 1 {
        let source = u32::from(source != 0);
        let destination = u32::from(destination != 0);
        return match mode {
            0 => source,
            1 => source | destination,
            2 => source ^ destination,
            3 => (!source) & destination & 1,
            4 => 1 - source,
            5 => (1 - source) | destination,
            6 => (1 - source) ^ destination,
            7 => source & destination,
            _ => source,
        };
    }
    let value_mask = match depth {
        2 | 4 | 8 => (1u32 << depth) - 1,
        16 => u32::from(u16::MAX),
        32 => u32::MAX,
        _ => 0,
    };
    match mode {
        0 => source,
        1 => source | destination,
        2 => source ^ destination,
        3 => (!source) & destination & value_mask,
        4 => !source & value_mask,
        5 => (!source & value_mask) | destination,
        6 => (!source & value_mask) ^ destination,
        7 => source & destination,
        _ => source,
    }
}

#[cfg(test)]
thread_local! {
    /// Tests compare the row fast path with the per-pixel loop.
    pub(crate) static FORCE_GENERIC_COPY_BITS: std::cell::Cell<bool> =
        const { std::cell::Cell::new(false) };
}

fn generic_copy_bits_forced() -> bool {
    #[cfg(test)]
    return FORCE_GENERIC_COPY_BITS.with(std::cell::Cell::get);
    #[cfg(not(test))]
    false
}

/// CopyBits from 8-bit indexed pixels to a 16-bit PixMap of the same size,
/// a row at a time, with exactly the per-pixel loop's result: every source
/// pixel is read before any destination pixel is written, pixels outside
/// `mask_rows` or equal to `skip_index` keep their destination, and each
/// written pixel is its colour table entry in RGB555.
///
/// `rows` and `columns` are destination coordinates and `shift` adds the
/// source offset. Returns `None`, having touched nothing, when some pixel
/// falls outside either PixMap or a source row cannot be read, so the
/// per-pixel loop can handle the copy. Otherwise returns the number of pixels
/// written, or `Some(None)` after a failed write, leaving destination memory
/// as the per-pixel loop would have.
#[allow(clippy::too_many_arguments)]
fn ppc_copy_indexed8_rows_to_rgb555(
    memory: &mut PpcSectionMem,
    src_bits: PpcPixMapBits,
    dst_bits: PpcPixMapBits,
    clut: &[[u16; 3]; 256],
    (rows, columns): (std::ops::Range<i32>, std::ops::Range<i32>),
    (shift_x, shift_y): (i32, i32),
    mask_storage: Option<&[u8]>,
    mask_rows: &mut regions::PpcRegionRowCache<'_>,
    skip_index: Option<u32>,
) -> Option<Option<usize>> {
    if rows.is_empty() || columns.is_empty() {
        return None;
    }
    let inside = |bits: PpcPixMapBits, x: std::ops::Range<i32>, y: std::ops::Range<i32>, lanes: i32| {
        x.start >= i32::from(bits.left)
            && x.end <= i32::from(bits.right)
            && y.start >= i32::from(bits.top)
            && y.end <= i32::from(bits.bottom)
            && (x.end - i32::from(bits.left)) * lanes <= bits.row_bytes as i32
    };
    let source_columns = columns.start + shift_x..columns.end + shift_x;
    let source_rows = rows.start + shift_y..rows.end + shift_y;
    if !inside(src_bits, source_columns.clone(), source_rows.clone(), 1)
        || !inside(dst_bits, columns.clone(), rows.clone(), 2)
    {
        return None;
    }
    let row_address = |bits: PpcPixMapBits, x: i32, y: i32, lanes: u32| {
        bits.base_addr
            .checked_add((y - i32::from(bits.top)) as u32 * bits.row_bytes)?
            .checked_add((x - i32::from(bits.left)) as u32 * lanes)
    };
    // Text detail in the source rides along: the rows are written plain
    // (replacing the destination's detail, as any plain pixel does), then
    // each source pixel that holds a detail cell gets it back, mapped to the
    // high and low bytes of its 16-bit pixel.
    let first = row_address(src_bits, source_columns.start, source_rows.start, 1)?;
    let last = row_address(src_bits, source_columns.end, source_rows.end - 1, 1)?;
    let presentation = memory.presentation();
    let carries_detail = presentation.may_hold_offscreen_detail(first, u64::from(last));
    let width = columns.len();
    let mut source = vec![0u8; width * rows.len()];
    for (bytes, y) in source.chunks_mut(width).zip(rows.clone()) {
        let address = row_address(src_bits, source_columns.start, y + shift_y, 1)?;
        memory.read_bytes_into(address, bytes)?;
    }
    let rgb555_be: [[u8; 2]; 256] = std::array::from_fn(|index| {
        let [red, green, blue] = clut[index];
        ppc_rgb_color_to_rgb555(PpcRgbColor { red, green, blue }).to_be_bytes()
    });
    let detail_bytes: Option<([u8; 256], [u8; 256])> = carries_detail.then(|| {
        (
            std::array::from_fn(|index| rgb555_be[index][0]),
            std::array::from_fn(|index| rgb555_be[index][1]),
        )
    });
    let skip_byte = skip_index.and_then(|value| u8::try_from(value).ok());
    enum RowMaskPlan<'a> {
        Unmasked,
        Empty,
        Rect((i16, i16, i16, i16)),
        Band {
            bbox: (i16, i16, i16, i16),
            band_top: i16,
            band: &'a [Vec<i16>],
        },
        Fallback,
    }
    // Extract the mask geometry once before scanning rows so rectangular and
    // band-decoded regions iterate horizontal spans instead of testing every
    // pixel through `mask_rows.contains`. Only tall complex regions (> 4096
    // rows, where `band_rows()` is `None`) use the per-pixel fallback.
    let mask_plan = match mask_storage {
        None => RowMaskPlan::Unmasked,
        Some(storage) => match regions::ppc_region_storage_bbox(storage) {
            None => RowMaskPlan::Empty,
            Some(bbox) if storage.len() == 10 => RowMaskPlan::Rect(bbox),
            Some(bbox) => match mask_rows.band_rows() {
                Some((band_top, band))
                    if i32::from(band_top) <= rows.start.max(i32::from(bbox.0))
                        && i32::from(band_top) + band.len() as i32
                            >= rows.end.min(i32::from(bbox.2)) =>
                {
                    RowMaskPlan::Band {
                        bbox,
                        band_top,
                        band,
                    }
                }
                _ => RowMaskPlan::Fallback,
            },
        },
    };
    let flush_run = |memory: &mut PpcSectionMem,
                     y: i32,
                     start: i32,
                     run: &[u8]|
     -> Option<()> {
        // The per-pixel loop fails at this same pixel when the address
        // does not fit, after the runs already written.
        let address = row_address(dst_bits, start, y, 2)?;
        if memory.write_bytes(address, run).is_none() {
            // Write what the per-pixel loop would have before it failed.
            for (offset, pixel) in run.chunks_exact(2).enumerate() {
                let pixel = u32::from(u16::from_be_bytes([pixel[0], pixel[1]]));
                ppc_write_pixmap_raw_pixel(memory, dst_bits, start + offset as i32, y, pixel)?;
            }
        }
        Some(())
    };
    let write_masked_span = |memory: &mut PpcSectionMem,
                             bytes: &[u8],
                             y: i32,
                             span_start: i32,
                             span_end: i32,
                             run: &mut Vec<u8>,
                             written: &mut usize|
     -> Option<()> {
        if span_start >= span_end {
            return Some(());
        }
        let base_offset = (span_start - columns.start) as usize;
        let span_bytes = &bytes[base_offset..base_offset + (span_end - span_start) as usize];
        if let Some(skip) = skip_byte {
            let mut cursor = 0usize;
            while cursor < span_bytes.len() {
                if span_bytes[cursor] == skip {
                    cursor += 1;
                    continue;
                }
                let run_start = cursor;
                while cursor < span_bytes.len() && span_bytes[cursor] != skip {
                    cursor += 1;
                }
                let slice = &span_bytes[run_start..cursor];
                run.resize(slice.len() * 2, 0);
                for (dst, &index) in run.chunks_exact_mut(2).zip(slice.iter()) {
                    dst.copy_from_slice(&rgb555_be[usize::from(index)]);
                }
                flush_run(memory, y, span_start + run_start as i32, run)?;
                *written += slice.len();
            }
        } else {
            run.resize(span_bytes.len() * 2, 0);
            for (dst, &index) in run.chunks_exact_mut(2).zip(span_bytes.iter()) {
                dst.copy_from_slice(&rgb555_be[usize::from(index)]);
            }
            flush_run(memory, y, span_start, run)?;
            *written += span_bytes.len();
        }
        Some(())
    };
    let mut details = crate::memory::SavedPixels::<()>::default();
    let mut written = 0;
    let mut run = Vec::with_capacity(width * 2);
    if matches!(mask_plan, RowMaskPlan::Fallback) {
        for (bytes, y) in source.chunks(width).zip(rows) {
            let mut x = columns.start;
            while x < columns.end {
                let kept = |x: i32, mask_rows: &mut regions::PpcRegionRowCache<'_>| {
                    let index = bytes[(x - columns.start) as usize];
                    mask_rows.contains(y as i16, x as i16) && skip_index != Some(u32::from(index))
                };
                if !kept(x, mask_rows) {
                    x += 1;
                    continue;
                }
                let start = x;
                run.clear();
                while x < columns.end && kept(x, mask_rows) {
                    let index = bytes[(x - columns.start) as usize];
                    run.extend_from_slice(&rgb555_be[usize::from(index)]);
                    x += 1;
                }
                if flush_run(memory, y, start, &run).is_none() {
                    return Some(None);
                }
                written += (x - start) as usize;
            }
            if let Some((high, low)) = detail_bytes.as_ref() {
                let source_row = row_address(src_bits, source_columns.start, y + shift_y, 1)?;
                for offset in presentation.offscreen_detail_offsets(source_row, width) {
                    let x = columns.start + offset as i32;
                    let index = bytes[offset];
                    if !mask_rows.contains(y as i16, x as i16)
                        || skip_index == Some(u32::from(index))
                    {
                        continue;
                    }
                    let Some(address) = row_address(dst_bits, x, y, 2) else {
                        continue;
                    };
                    presentation.capture_detail(&mut details, 0, source_row + offset as u32, 1);
                    presentation.restore_copy_detail(&details, 0, address, 1, Some(high));
                    presentation.restore_copy_detail(&details, 0, address + 1, 1, Some(low));
                }
            }
        }
        return Some(Some(written));
    }
    for (bytes, y) in source.chunks(width).zip(rows) {
        let y_i16 = y as i16;
        match mask_plan {
            RowMaskPlan::Unmasked => {
                if write_masked_span(
                    memory,
                    bytes,
                    y,
                    columns.start,
                    columns.end,
                    &mut run,
                    &mut written,
                )
                .is_none()
                {
                    return Some(None);
                }
            }
            RowMaskPlan::Empty => {}
            RowMaskPlan::Rect((top, left, bottom, right)) => {
                if y_i16 >= top && y_i16 < bottom {
                    let span_start = columns.start.max(i32::from(left));
                    let span_end = columns.end.min(i32::from(right));
                    if write_masked_span(
                        memory,
                        bytes,
                        y,
                        span_start,
                        span_end,
                        &mut run,
                        &mut written,
                    )
                    .is_none()
                    {
                        return Some(None);
                    }
                }
            }
            RowMaskPlan::Band {
                bbox: (top, left, bottom, right),
                band_top,
                band,
            } => {
                if y_i16 >= top && y_i16 < bottom {
                    let offset = (i32::from(y_i16) - i32::from(band_top)) as usize;
                    let clip_left = columns.start.max(i32::from(left));
                    let clip_right = columns.end.min(i32::from(right));
                    for interval in band[offset].chunks_exact(2) {
                        let span_start = i32::from(interval[0]).max(clip_left);
                        let span_end = i32::from(interval[1]).min(clip_right);
                        if write_masked_span(
                            memory,
                            bytes,
                            y,
                            span_start,
                            span_end,
                            &mut run,
                            &mut written,
                        )
                        .is_none()
                        {
                            return Some(None);
                        }
                    }
                }
            }
            RowMaskPlan::Fallback => unreachable!(),
        }
        if let Some((high, low)) = detail_bytes.as_ref() {
            let source_row = row_address(src_bits, source_columns.start, y + shift_y, 1)?;
            for offset in presentation.offscreen_detail_offsets(source_row, width) {
                let x = columns.start + offset as i32;
                let index = bytes[offset];
                let in_mask = match mask_plan {
                    RowMaskPlan::Unmasked => true,
                    RowMaskPlan::Empty => false,
                    RowMaskPlan::Rect((top, left, bottom, right)) => {
                        let x_i16 = x as i16;
                        y_i16 >= top && y_i16 < bottom && x_i16 >= left && x_i16 < right
                    }
                    RowMaskPlan::Band {
                        bbox: (top, left, bottom, right),
                        band_top,
                        band,
                    } => {
                        let x_i16 = x as i16;
                        if y_i16 < top || y_i16 >= bottom || x_i16 < left || x_i16 >= right {
                            false
                        } else {
                            let row_idx = (i32::from(y_i16) - i32::from(band_top)) as usize;
                            band[row_idx]
                                .chunks_exact(2)
                                .any(|iv| x_i16 >= iv[0] && x_i16 < iv[1])
                        }
                    }
                    RowMaskPlan::Fallback => unreachable!(),
                };
                if !in_mask || skip_index == Some(u32::from(index)) {
                    continue;
                }
                let Some(address) = row_address(dst_bits, x, y, 2) else {
                    continue;
                };
                presentation.capture_detail(&mut details, 0, source_row + offset as u32, 1);
                presentation.restore_copy_detail(&details, 0, address, 1, Some(high));
                presentation.restore_copy_detail(&details, 0, address + 1, 1, Some(low));
            }
        }
    }
    Some(Some(written))
}

pub(crate) fn ppc_write_pixmap_raw_pixel(
    memory: &mut PpcSectionMem,
    bits: PpcPixMapBits,
    x: i32,
    y: i32,
    pixel: u32,
) -> Option<()> {
    if x < i32::from(bits.left)
        || x >= i32::from(bits.right)
        || y < i32::from(bits.top)
        || y >= i32::from(bits.bottom)
    {
        return None;
    }
    let x_offset = u32::try_from(x - i32::from(bits.left)).ok()?;
    let y_offset = u32::try_from(y - i32::from(bits.top)).ok()?;
    let row = bits
        .base_addr
        .checked_add(y_offset.checked_mul(bits.row_bytes)?)?;
    match bits.depth {
        1 | 2 | 4 => {
            let bit_offset = x_offset.checked_mul(bits.depth)?;
            let byte_offset = bit_offset / 8;
            if byte_offset >= bits.row_bytes {
                return None;
            }
            let addr = row.checked_add(byte_offset)?;
            let shift = 8u32.checked_sub(bits.depth)?.checked_sub(bit_offset & 7)?;
            let value_mask = (1u8 << bits.depth) - 1;
            let field_mask = value_mask << shift;
            let byte = memory.read_u8(addr)?;
            memory.write_u8(
                addr,
                (byte & !field_mask) | (((pixel as u8) & value_mask) << shift),
            )?;
        }
        8 => {
            if x_offset >= bits.row_bytes {
                return None;
            }
            memory.write_u8(row.checked_add(x_offset)?, pixel as u8)?;
        }
        16 => {
            let byte_offset = x_offset.checked_mul(2)?;
            if byte_offset.checked_add(2)? > bits.row_bytes {
                return None;
            }
            memory.write_u16_be(row.checked_add(byte_offset)?, pixel as u16)?;
        }
        32 => {
            let byte_offset = x_offset.checked_mul(4)?;
            if byte_offset.checked_add(4)? > bits.row_bytes {
                return None;
            }
            memory.write_u32_be(row.checked_add(byte_offset)?, pixel)?;
        }
        _ => return None,
    }
    Some(())
}

pub(crate) fn ppc_resolve_pixmap_ctable_handle(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    bits_ptr: u32,
) -> Option<u32> {
    ppc_resolve_pixmap_ctable_handle_with_provenance(memory, gworlds, bits_ptr).handle
}

#[derive(Clone, Copy)]
pub(crate) struct PpcOptionalHandleResolution {
    pub(crate) handle: Option<u32>,
    pub(crate) known: bool,
}

pub(crate) fn ppc_resolve_pixmap_ctable_handle_with_provenance(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    bits_ptr: u32,
) -> PpcOptionalHandleResolution {
    let mut tracked_pixmap = None;
    for record in gworlds {
        if record.pixmap == bits_ptr {
            tracked_pixmap = Some(record.pixmap);
            break;
        }
        if record.pixmap_handle == bits_ptr {
            if let Some(pixmap) = memory.read_u32_be(bits_ptr) {
                tracked_pixmap = Some(pixmap);
                break;
            }
            continue;
        }
        if record.port == bits_ptr || record.port.checked_add(2) == Some(bits_ptr) {
            let Some(port_bits) = record.port.checked_add(2) else {
                continue;
            };
            let is_color = record
                .port
                .checked_add(6)
                .and_then(|row_bytes| memory.read_u16_be(row_bytes))
                .map(|row_bytes| row_bytes & 0x8000 != 0);
            match is_color {
                Some(true) => {
                    if let Some(pixmap) = memory
                        .read_u32_be(port_bits)
                        .and_then(|pixmap_handle| memory.read_u32_be(pixmap_handle))
                    {
                        tracked_pixmap = Some(pixmap);
                        break;
                    }
                }
                Some(false) => {
                    if let Some(screen_pixmap) = ppc_screen_bitmap_pixmap(memory, port_bits) {
                        tracked_pixmap = Some(screen_pixmap);
                        break;
                    }
                    if ppc_read_pixmap_bits(memory, port_bits).is_some() {
                        return PpcOptionalHandleResolution {
                            handle: None,
                            known: false,
                        };
                    }
                }
                None => {}
            }
        }
    }
    let pixmap = tracked_pixmap.or_else(|| {
        if ppc_is_color_port_bitmap_proxy(memory, bits_ptr) {
            return ppc_color_port_bitmap_proxy_pixmap(memory, bits_ptr);
        }
        if let Some(screen_pixmap) = ppc_screen_bitmap_pixmap(memory, bits_ptr) {
            return Some(screen_pixmap);
        }
        let direct_is_pixmap = bits_ptr
            .checked_add(4)
            .and_then(|row_bytes| memory.read_u16_be(row_bytes))
            .is_some_and(|row_bytes| row_bytes & 0x8000 != 0);
        if direct_is_pixmap {
            return Some(bits_ptr);
        }
        if ppc_read_pixmap_bits(memory, bits_ptr).is_some() {
            return None;
        }
        let indirect = memory.read_u32_be(bits_ptr)?;
        indirect
            .checked_add(4)
            .and_then(|row_bytes| memory.read_u16_be(row_bytes))
            .filter(|row_bytes| row_bytes & 0x8000 != 0)
            .map(|_| indirect)
    });
    let Some(pixmap) = pixmap else {
        return PpcOptionalHandleResolution {
            handle: None,
            known: false,
        };
    };
    let raw_handle = pixmap
        .checked_add(42)
        .and_then(|pm_table| memory.read_u32_be(pm_table));
    let Some(raw_handle) = raw_handle else {
        return PpcOptionalHandleResolution {
            handle: None,
            known: false,
        };
    };
    PpcOptionalHandleResolution {
        handle: (raw_handle != 0).then_some(raw_handle),
        known: true,
    }
}

pub(crate) fn ppc_color_tables_share_index_space(
    memory: &mut PpcSectionMem,
    src_ctable_handle: Option<u32>,
    dst_ctable_handle: Option<u32>,
) -> bool {
    let header = |memory: &mut PpcSectionMem, handle: Option<u32>| -> Option<(u32, usize)> {
        let table = handle
            .and_then(|handle| memory.read_u32_be(handle))
            .filter(|table| *table != 0)?;
        let mut bytes = [0u8; 4];
        memory.read_bytes_into(table.checked_add(4)?, &mut bytes)?;
        let flags = u16::from_be_bytes([bytes[0], bytes[1]]);
        if flags & 0xc000 != 0 {
            return None;
        }
        let entry_count = usize::from(u16::from_be_bytes([bytes[2], bytes[3]])).checked_add(1)?;
        (entry_count <= 256).then_some((table, entry_count))
    };
    let (Some((src_table, src_count)), Some((dst_table, dst_count))) = (
        header(memory, src_ctable_handle),
        header(memory, dst_ctable_handle),
    ) else {
        return false;
    };
    if src_count != dst_count {
        return false;
    }
    let identity = |memory: &mut PpcSectionMem, table: u32, entry_count: usize| {
        // Compare the indexed colors themselves, including resource tables
        // with a zero ctSeed. A seed is not evidence against content equality.
        // Remapping an identical offscreen table through a different current
        // device would change the pixel indices used by later palette changes.
        let byte_count = entry_count * 8;
        let mut entries = [0u8; 256 * 8];
        memory.read_bytes_into(table.checked_add(8)?, &mut entries[..byte_count])?;
        let mut colors = [None; 256];
        for entry in entries[..byte_count].chunks_exact(8) {
            let index = usize::from(u16::from_be_bytes([entry[0], entry[1]]));
            if index >= colors.len() || colors[index].is_some() {
                return None;
            }
            colors[index] = Some([
                u16::from_be_bytes([entry[2], entry[3]]),
                u16::from_be_bytes([entry[4], entry[5]]),
                u16::from_be_bytes([entry[6], entry[7]]),
            ]);
        }
        Some(colors)
    };
    matches!(
        (
            identity(memory, src_table, src_count),
            identity(memory, dst_table, dst_count),
        ),
        (Some(src), Some(dst)) if src == dst
    )
}

pub(crate) fn ppc_copy_bits_clut(
    memory: &mut PpcSectionMem,
    ctable_handle: u32,
    color_manager_clut: &[[u16; 3]; 256],
) -> [[u16; 3]; 256] {
    ppc_copy_bits_clut_with_provenance(memory, ctable_handle, color_manager_clut).0
}

pub(crate) fn ppc_copy_bits_clut_with_provenance(
    memory: &mut PpcSectionMem,
    ctable_handle: u32,
    color_manager_clut: &[[u16; 3]; 256],
) -> ([[u16; 3]; 256], bool) {
    if ctable_handle == 0 {
        return (*color_manager_clut, true);
    }
    // Inside Macintosh Volume V (1986), p. V-143: SetEntries updates the
    // current GDevice's ColorTable as well as its hardware lookup table.
    // Read even the main device table from guest memory so CopyBits sees
    // palette animation instead of the immutable startup palette.
    match ppc_read_ctable_clut(memory, ctable_handle, color_manager_clut) {
        Some(clut) => (clut, true),
        None => (*color_manager_clut, false),
    }
}

pub(crate) fn ppc_copy_bits_palette_index_map(
    memory: &mut PpcSectionMem,
    ctable_handle: u32,
    current_gworld: u32,
    current_gdevice: u32,
    toolbox_startup: &PpcToolboxStartupState,
    dst_clut: &[[u16; 3]; 256],
) -> Option<[u8; 256]> {
    let ctable = memory.read_u32_be(ctable_handle).filter(|ptr| *ptr != 0)?;
    let flags = memory.read_u16_be(ctable + 4)?;
    // Inside Macintosh Volume VI (1991), pp. 20-16--20-17: bit 14
    // links a source PixMap table to Palette Manager entries. The high bit
    // instead identifies a GDevice table, whose ColorSpec.value fields are
    // reserved and whose pixel values are implicit table positions.
    if flags & 0xc000 != 0x4000 {
        return None;
    }
    let entry_count = usize::from(memory.read_u16_be(ctable + 6)?)
        .saturating_add(1)
        .min(256);
    let assigned_palette = ppc_window_palette_handle(toolbox_startup, current_gworld);
    let palette_handle = if assigned_palette != 0 {
        assigned_palette
    } else {
        toolbox_startup.application_palette
    };
    let palette = memory.read_u32_be(palette_handle).filter(|ptr| *ptr != 0);
    let palette_count = palette
        .and_then(|ptr| memory.read_u16_be(ptr))
        .map(usize::from)
        .unwrap_or(0);
    let mut map = std::array::from_fn(|index| index as u8);
    for (slot, mapped) in map.iter_mut().enumerate().take(entry_count) {
        let spec = ctable + 8 + slot as u32 * 8;
        let palette_entry = usize::from(memory.read_u16_be(spec)?);
        let fallback = [
            memory.read_u16_be(spec + 2)?,
            memory.read_u16_be(spec + 4)?,
            memory.read_u16_be(spec + 6)?,
        ];
        let Some(palette_info) = palette
            .filter(|_| palette_entry < palette_count)
            .and_then(|ptr| ptr.checked_add(16 + palette_entry as u32 * 16))
        else {
            // Inside Macintosh Volume VI (1991), pp. 20-16--20-17: the
            // ColorSpec RGB is the required fallback when no palette exists
            // or the linked entry lies beyond that palette.
            *mapped = pict::closest_clut_index(fallback[0], fallback[1], fallback[2], dst_clut);
            continue;
        };
        if let Some(index) = ppc_palette_allocated_index(
            toolbox_startup,
            palette_handle,
            current_gdevice,
            palette_entry,
        ) {
            *mapped = index;
            continue;
        }
        let usage = memory.read_u16_be(palette_info + 6)?;
        if usage & 0x0008 != 0 {
            // Explicit entries are defined as the palette entry modulo the
            // indexed device's table size.
            *mapped = palette_entry as u8;
        } else {
            let color = ppc_read_rgb_color(memory, palette_info)?;
            let rgb = [color.red, color.green, color.blue];
            *mapped = if usage & 0x0004 != 0 {
                // Animated colors use the device index reserved for the
                // palette entry. Prefer the aligned allocation used by this
                // HLE, then find the exact active-device entry; if the
                // reservation is gone, Palette Manager semantics degrade to
                // an ordinary courteous color match.
                dst_clut
                    .get(palette_entry)
                    .filter(|candidate| **candidate == rgb)
                    .map(|_| palette_entry)
                    .or_else(|| dst_clut.iter().position(|candidate| *candidate == rgb))
                    .map(|index| index as u8)
                    .unwrap_or_else(|| {
                        pict::closest_clut_index(color.red, color.green, color.blue, dst_clut)
                    })
            } else {
                pict::closest_clut_index(color.red, color.green, color.blue, dst_clut)
            };
        }
    }
    Some(map)
}

pub(crate) fn ppc_copy_bits_linked_palette_clut(
    memory: &mut PpcSectionMem,
    ctable_handle: u32,
    current_gworld: u32,
    _current_gdevice: u32,
    toolbox_startup: &PpcToolboxStartupState,
    fallback_clut: &[[u16; 3]; 256],
) -> Option<[[u16; 3]; 256]> {
    let ctable = memory.read_u32_be(ctable_handle).filter(|ptr| *ptr != 0)?;
    (memory.read_u16_be(ctable + 4)? & 0xc000 == 0x4000).then_some(())?;
    let entry_count = usize::from(memory.read_u16_be(ctable + 6)?)
        .saturating_add(1)
        .min(256);
    let assigned_palette = ppc_window_palette_handle(toolbox_startup, current_gworld);
    let palette_handle = if assigned_palette != 0 {
        assigned_palette
    } else {
        toolbox_startup.application_palette
    };
    let palette = memory.read_u32_be(palette_handle).filter(|ptr| *ptr != 0);
    let palette_count = palette
        .and_then(|ptr| memory.read_u16_be(ptr))
        .map(usize::from)
        .unwrap_or(0);
    let mut clut = *fallback_clut;
    for (slot, color) in clut.iter_mut().enumerate().take(entry_count) {
        let spec = ctable + 8 + slot as u32 * 8;
        let palette_entry = usize::from(memory.read_u16_be(spec)?);
        let color_ptr = palette
            .filter(|_| palette_entry < palette_count)
            .and_then(|ptr| ptr.checked_add(16 + palette_entry as u32 * 16))
            .unwrap_or(spec + 2);
        let rgb = ppc_read_rgb_color(memory, color_ptr)?;
        *color = [rgb.red, rgb.green, rgb.blue];
    }
    Some(clut)
}

pub(crate) fn ppc_record_copy_bits(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    commands: &mut Vec<u8>,
) -> bool {
    // Strip ditherCopy (bit 6, $40) and the pattern-mode bit (bit 3, $08):
    // CopyBits/StdBits ignore bit 3, so patCopy ($08) behaves as srcCopy ($00).
    if cpu.gpr[8] != 0 || cpu.gpr[7] as u16 & 0x37 != 0 {
        return false;
    }
    let Some(src_rect) = ppc_read_rect(memory, cpu.gpr[5]) else {
        return false;
    };
    let Some(dst_rect) = ppc_read_rect(memory, cpu.gpr[6]) else {
        return false;
    };
    ppc_record_indexed_bits(
        memory,
        gworlds,
        cpu.gpr[3],
        src_rect,
        dst_rect,
        cpu.gpr[7] as u16,
        None,
        commands,
    )
}

/// Appends an opcode that copies `src_rect` of an 8-bit indexed PixMap or
/// BitMap to `dst_rect`, as StdBits records a transfer into an open picture:
/// BitsRect, or BitsRgn when `mask_rgn` (region storage in destination
/// coordinates) limits the transfer. Inside Macintosh: Imaging With
/// QuickDraw (1994), pp. A-13 and A-26.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_record_indexed_bits(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    src_bits_ptr: u32,
    src_rect: (i16, i16, i16, i16),
    dst_rect: (i16, i16, i16, i16),
    mode: u16,
    mask_rgn: Option<&[u8]>,
    commands: &mut Vec<u8>,
) -> bool {
    let Some(src_bits) = ppc_resolve_pixmap_bits(memory, gworlds, src_bits_ptr) else {
        return false;
    };
    if src_bits.depth != 8 {
        return false;
    }
    let width = src_rect.3.saturating_sub(src_rect.1);
    let height = src_rect.2.saturating_sub(src_rect.0);
    if width <= 0 || height <= 0 || width > 0x3fff {
        return false;
    }
    let Some(ctable_handle) = ppc_resolve_pixmap_ctable_handle(memory, gworlds, src_bits_ptr) else {
        return false;
    };
    let Some(ctable) = memory.read_u32_be(ctable_handle).filter(|ptr| *ptr != 0) else {
        return false;
    };
    let Some(ct_seed) = memory.read_u32_be(ctable) else {
        return false;
    };
    let Some(ct_flags) = memory.read_u16_be(ctable + 4) else {
        return false;
    };
    let Some(ct_size) = memory.read_u16_be(ctable + 6) else {
        return false;
    };
    let entry_count = usize::from(ct_size).saturating_add(1).min(256);

    // Assemble the complete opcode before appending it so a malformed source
    // PixMap cannot leave a partial command in an otherwise valid picture.
    let mut recording = Vec::new();
    // BitsRect / BitsRgn with an indexed PixMap.
    pict::recording_push_word(&mut recording, if mask_rgn.is_some() { 0x0091 } else { 0x0090 });
    pict::recording_push_word(&mut recording, 0x8000 | width as u16);
    for value in [src_rect.0, src_rect.1, src_rect.2, src_rect.3] {
        pict::recording_push_word(&mut recording, value as u16);
    }
    pict::recording_push_word(&mut recording, 0); // pmVersion
    pict::recording_push_word(&mut recording, 1); // packType: unpacked
    recording.extend_from_slice(&0u32.to_be_bytes()); // packSize
    recording.extend_from_slice(&0x0048_0000u32.to_be_bytes()); // hRes
    recording.extend_from_slice(&0x0048_0000u32.to_be_bytes()); // vRes
    pict::recording_push_word(&mut recording, 0); // indexed pixelType
    pict::recording_push_word(&mut recording, 8); // pixelSize
    pict::recording_push_word(&mut recording, 1); // cmpCount
    pict::recording_push_word(&mut recording, 8); // cmpSize
    recording.extend_from_slice(&0u32.to_be_bytes()); // planeBytes
    recording.extend_from_slice(&0u32.to_be_bytes()); // pmTable is not serialized
    recording.extend_from_slice(&0u32.to_be_bytes()); // pmReserved
    recording.extend_from_slice(&ct_seed.to_be_bytes());
    pict::recording_push_word(&mut recording, ct_flags);
    pict::recording_push_word(&mut recording, entry_count.saturating_sub(1) as u16);
    for entry in 0..entry_count {
        let spec = ctable + 8 + entry as u32 * 8;
        let Some(bytes) = ppc_memory_read_bytes(memory, spec, 8) else {
            return false;
        };
        recording.extend_from_slice(&bytes);
    }
    for rect in [src_rect, dst_rect] {
        for value in [rect.0, rect.1, rect.2, rect.3] {
            pict::recording_push_word(&mut recording, value as u16);
        }
    }
    pict::recording_push_word(&mut recording, mode);
    if let Some(mask_rgn) = mask_rgn {
        // Region storage is whole words and begins with its own rgnSize, so
        // the pixel data that follows stays word aligned.
        let rgn_size = mask_rgn.get(..2).map(|size| u16::from_be_bytes([size[0], size[1]]));
        if mask_rgn.len() < 10 || rgn_size.map(usize::from) != Some(mask_rgn.len()) {
            return false;
        }
        recording.extend_from_slice(mask_rgn);
    }
    for y in src_rect.0..src_rect.2 {
        for x in src_rect.1..src_rect.3 {
            let Some(pixel) = ppc_read_pixmap_raw_pixel(memory, src_bits, i32::from(x), i32::from(y))
            else {
                return false;
            };
            recording.push(pixel as u8);
        }
    }
    if !recording.len().is_multiple_of(2) {
        recording.push(0);
    }
    commands.extend(recording);
    true
}

/// Applies one Color QuickDraw arithmetic transfer mode to a single RGB
/// component. `op` is the corresponding component of the port's OpColor:
/// the maximum allowable value for `addPin` and the minimum allowable value
/// for `subPin`. Inside Macintosh: Imaging With QuickDraw (1994),
/// pp. 4-38--4-40.
pub(crate) fn ppc_arithmetic_transfer_channel(
    mode: u16,
    source: u16,
    destination: u16,
    op: u16,
) -> u16 {
    match mode {
        33 => source.saturating_add(destination).min(op), // addPin
        34 => source.wrapping_add(destination),           // addOver
        35 => source.saturating_sub(destination).max(op), // subPin
        37 => source.max(destination),                    // addMax
        38 => source.wrapping_sub(destination),           // subOver
        39 => source.min(destination),                    // adMin
        _ => destination,
    }
}

/// One destination pixel for the Boolean CopyBits modes 1-7 (srcOr, srcXor,
/// srcBic, notSrcCopy, notSrcOr, notSrcXor, notSrcBic), or `None` when the
/// mode leaves the destination pixel unchanged. Bitmaps, and uncolorized
/// pixels that share one indexed color space, combine their values bitwise.
/// Otherwise Color QuickDraw applies the foreground and background colors
/// to black, white and weighted source colors, and inverts for the Xor modes
/// (so notSrcCopy with a white foreground and black background copies).
/// Inside Macintosh: Imaging With QuickDraw (1994), pp. 3-8--3-9 and
/// Table 4-1, pp. 4-32--4-34.
pub(crate) fn ppc_copy_bits_boolean_pixel(
    mode: u16,
    (src_bits, src_pixel, src_clut): (PpcPixMapBits, u32, Option<&[[u16; 3]; 256]>),
    (dst_bits, dst_pixel, dst_clut): (PpcPixMapBits, u32, Option<&[[u16; 3]; 256]>),
    shared_index_space: bool,
    fore_color: PpcRgbColor,
    back_color: PpcRgbColor,
) -> Option<u32> {
    if shared_index_space {
        let pixel_mask = if dst_bits.depth >= 8 {
            u8::MAX
        } else {
            (1u8 << dst_bits.depth) - 1
        };
        return TrapDispatcher::indexed_boolean_transfer(
            src_pixel as u8,
            dst_pixel as u8,
            mode,
            pixel_mask,
        )
        .map(u32::from);
    }
    let source = ppc_pixmap_pixel_rgb(src_bits, src_pixel, src_clut)?;
    let destination = ppc_pixmap_pixel_rgb(dst_bits, dst_pixel, dst_clut)?;
    let rgb = TrapDispatcher::copy_bits_direct_source_mode_rgb(
        source,
        destination,
        mode,
        [fore_color.red, fore_color.green, fore_color.blue],
        [back_color.red, back_color.green, back_color.blue],
    )?;
    ppc_rgb_to_pixmap_pixel(dst_bits, rgb, dst_clut)
}

/// visRgn ∩ clipRgn of the current port when `dst_bits` is that port's
/// pixel image: the same baseAddr and bounds.topLeft (QuickDraw BitMaps.a,
/// CopyBits). Other destinations are only clipped to their bounds and mask.
pub(super) fn ppc_copy_bits_current_port_clip(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    dst_bits: PpcPixMapBits,
) -> Option<Vec<u8>> {
    if current_gworld == 0 {
        return None;
    }
    let port_bits =
        ppc_resolve_pixmap_bits_with_provenance(memory, gworlds, current_gworld.wrapping_add(2))?
            .bits;
    if port_bits.base_addr != dst_bits.base_addr
        || port_bits.top != dst_bits.top
        || port_bits.left != dst_bits.left
    {
        return None;
    }
    let mut clip: Option<Vec<u8>> = None;
    for offset in [PPC_CGRAF_PORT_VIS_RGN_OFFSET, PPC_CGRAF_PORT_CLIP_RGN_OFFSET] {
        let Some(storage) = memory
            .read_u32_be(current_gworld.wrapping_add(offset))
            .and_then(|region| ppc_region_storage(memory, region))
        else {
            continue;
        };
        clip = Some(match clip {
            Some(previous) => ppc_region_storage_boolean(
                &previous,
                &storage,
                PpcRegionBooleanOp::Intersection,
            )
            .ok()?,
            None => storage,
        });
    }
    clip
}

pub(crate) fn ppc_copy_bits(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    current_gdevice: u32,
    toolbox_startup: &PpcToolboxStartupState,
    color_manager_clut: &[[u16; 3]; 256],
    fore_color: PpcRgbColor,
    fore_index: Option<u8>,
    back_color: PpcRgbColor,
    back_index: Option<u8>,
    op_color: PpcRgbColor,
) -> bool {
    // Detail this copy writes into an offscreen buffer is one run there, so a
    // guest store that later changes any of it drops all of it.
    let _run = PpcDetailRun::begin(memory);
    let src_bits_ptr = cpu.gpr[3];
    let dst_bits_ptr = cpu.gpr[4];
    let src_rect_ptr = cpu.gpr[5];
    let dst_rect_ptr = cpu.gpr[6];
    let transfer_mode = cpu.gpr[7] as u16;
    let mask_rgn = cpu.gpr[8];
    let mut reason = "ok";
    let mut trace_details = None;
    let copied = (|| {
        // Strip ditherCopy (bit 6, $40) and the pattern-mode bit (bit 3, $08).
        // CopyBits/StdBits operate on a source bitmap/pixmap without a pattern,
        // so classic Color QuickDraw ignores bit 3 (e.g. patCopy=$08 -> srcCopy=$00,
        // transparent+patCopy=$2C (44) -> transparent=$24 (36)).
        let mode = transfer_mode & 0x37;
        // 0 srcCopy, 1-7 Boolean modes, 32 blend, 33 addPin, 34 addOver,
        // 35 subPin, 36 transparent, 37 addMax, 38 subOver, 39 adMin.
        if !matches!(mode, 0..=7 | 32..=39) {
            reason = "unsupported-mode";
            return None;
        }
        let Some(src_resolved) =
            ppc_resolve_pixmap_bits_with_provenance(memory, gworlds, src_bits_ptr)
        else {
            reason = "src-bits";
            return None;
        };
        let Some(dst_resolved) =
            ppc_resolve_pixmap_bits_with_provenance(memory, gworlds, dst_bits_ptr)
        else {
            reason = "dst-bits";
            return None;
        };
        let src_bits = src_resolved.bits;
        let dst_bits = dst_resolved.bits;
        let transparent = mode == 36;
        let boolean = matches!(mode, 1..=7);
        // Black on white applies no colorizing, so Boolean modes between
        // pixels of one indexed color space reduce to bitwise pixel values.
        let uncolorized = [fore_color.red, fore_color.green, fore_color.blue] == [0; 3]
            && [back_color.red, back_color.green, back_color.blue] == [u16::MAX; 3];
        let supported_source = matches!(src_bits.depth, 1 | 2 | 4 | 8 | 16 | 32);
        let supported_destination = matches!(dst_bits.depth, 1 | 2 | 4 | 8 | 16 | 32);
        let compatible_depths = if transparent || boolean || mode == 0 {
            // Imaging With QuickDraw (1994), p. 3-117 and pp. 4-27--4-28:
            // CopyBits converts source colors into the destination device's
            // pixel format, and expands a BitMap through the foreground and
            // background colors. Source and destination depths need not match.
            supported_source && supported_destination
        } else {
            src_bits.depth == dst_bits.depth && supported_source
        };
        if !compatible_depths {
            reason = "depth";
            return None;
        }
        let (src_top, src_left, src_bottom, src_right) = if src_rect_ptr != 0 {
            ppc_read_rect(memory, src_rect_ptr).unwrap_or((
                src_bits.top,
                src_bits.left,
                src_bits.bottom,
                src_bits.right,
            ))
        } else {
            (src_bits.top, src_bits.left, src_bits.bottom, src_bits.right)
        };
        let (dst_top, dst_left, dst_bottom, dst_right) = if dst_rect_ptr != 0 {
            ppc_read_rect(memory, dst_rect_ptr).unwrap_or((
                dst_bits.top,
                dst_bits.left,
                dst_bits.bottom,
                dst_bits.right,
            ))
        } else {
            (dst_bits.top, dst_bits.left, dst_bits.bottom, dst_bits.right)
        };
        trace_details = Some((
            src_bits,
            dst_bits,
            (src_top, src_left, src_bottom, src_right),
            (dst_top, dst_left, dst_bottom, dst_right),
        ));

        let src_width = i64::from(src_right) - i64::from(src_left);
        let src_height = i64::from(src_bottom) - i64::from(src_top);
        let dst_width = i64::from(dst_right) - i64::from(dst_left);
        let dst_height = i64::from(dst_bottom) - i64::from(dst_top);
        if src_width <= 0 || src_height <= 0 || dst_width <= 0 || dst_height <= 0 {
            reason = "empty-rect";
            return None;
        }

        let mut copy_left = i32::from(dst_left).max(i32::from(dst_bits.left));
        let mut copy_top = i32::from(dst_top).max(i32::from(dst_bits.top));
        let mut copy_right = i32::from(dst_right).min(i32::from(dst_bits.right));
        let mut copy_bottom = i32::from(dst_bottom).min(i32::from(dst_bits.bottom));
        if copy_left >= copy_right || copy_top >= copy_bottom {
            reason = "clipped-empty";
            return None;
        }

        let mut mask_storage = if mask_rgn == 0 {
            None
        } else {
            let Some(storage) = ppc_region_storage(memory, mask_rgn) else {
                reason = "mask-rgn";
                return None;
            };
            Some(storage)
        };

        // A copy into the current port is also clipped to its visRgn and
        // clipRgn. Imaging With QuickDraw (1994), p. 3-116; Apple's CopyBits
        // (QuickDraw BitMaps.a) treats dstBits as the port when its baseAddr
        // and bounds.topLeft match the port's, and draws through StdBits,
        // which passes visRgn and clipRgn to the blit.
        if let Some(port_clip) =
            ppc_copy_bits_current_port_clip(memory, gworlds, current_gworld, dst_bits)
        {
            let clip = match mask_storage.take() {
                Some(mask) => ppc_region_storage_boolean(
                    &mask,
                    &port_clip,
                    PpcRegionBooleanOp::Intersection,
                )
                .ok()?,
                None => port_clip,
            };
            let Some((top, left, bottom, right)) = ppc_region_storage_bbox(&clip) else {
                reason = "port-clip-empty";
                return Some(());
            };
            copy_top = copy_top.max(i32::from(top));
            copy_left = copy_left.max(i32::from(left));
            copy_bottom = copy_bottom.min(i32::from(bottom));
            copy_right = copy_right.min(i32::from(right));
            if copy_left >= copy_right || copy_top >= copy_bottom {
                reason = "port-clip-empty";
                return Some(());
            }
            // A rectangular clip is fully expressed by the narrowed copy
            // bounds, which keeps whole-row copies on their fast path.
            if clip.len() > 10 || mask_rgn != 0 {
                mask_storage = Some(clip);
            }
        } else if let Some(mask) = mask_storage.as_deref() {
            let Some((top, left, bottom, right)) = ppc_region_storage_bbox(mask) else {
                if transparent || boolean {
                    return Some(());
                }
                reason = "no-pixels";
                return None;
            };
            copy_top = copy_top.max(i32::from(top));
            copy_left = copy_left.max(i32::from(left));
            copy_bottom = copy_bottom.min(i32::from(bottom));
            copy_right = copy_right.min(i32::from(right));
            if copy_left >= copy_right || copy_top >= copy_bottom {
                if transparent || boolean {
                    return Some(());
                }
                reason = "no-pixels";
                return None;
            }
        }

        // Resolve the color tables only for a transfer that draws: empty and
        // fully clipped copies return above without reading them.
        let src_ctable_resolution =
            ppc_resolve_pixmap_ctable_handle_with_provenance(memory, gworlds, src_bits_ptr);
        let dst_ctable_resolution =
            ppc_resolve_pixmap_ctable_handle_with_provenance(memory, gworlds, dst_bits_ptr);
        // Keep the legacy Option values below: unreadable lookup metadata has
        // always fallen back to the Color Manager table. The additional
        // provenance only prevents that fallback from selecting the new raw
        // indexed reducer as if a readable nil pmTable had been observed.
        let src_ctable = src_ctable_resolution.handle;
        let dst_ctable = dst_ctable_resolution.handle;
        let mut src_clut_resolution_known = false;
        let src_clut = ppc_indexed_depth_entry_count(src_bits.depth).map(|_| {
            let src_ctable = src_ctable.unwrap_or(0);
            if let Some(clut) = ppc_copy_bits_linked_palette_clut(
                memory,
                src_ctable,
                current_gworld,
                current_gdevice,
                toolbox_startup,
                color_manager_clut,
            ) {
                src_clut_resolution_known = src_ctable_resolution.known;
                clut
            } else {
                let (clut, known) =
                    ppc_copy_bits_clut_with_provenance(memory, src_ctable, color_manager_clut);
                src_clut_resolution_known = src_ctable_resolution.known && known;
                clut
            }
        });
        // Inside Macintosh Volume V (1986), p. V-69: CopyBits assumes that
        // an indexed destination uses the current GDevice's color table,
        // because that device's inverse table performs RGB-to-index mapping.
        // A destination PixMap's own ColorTable is therefore not the target
        // of the translation.
        // Imaging With QuickDraw (1994), pp. 4-27--4-28: CopyBits maps
        // colors into the current GDevice. The destination PixMap's table is
        // not the inverse-mapping target, even when it differs from that
        // device table.
        let dst_device_ctable_resolution =
            ppc_gdevice_ctable_handle_with_provenance(memory, current_gdevice);
        // A GWorld made without noNewDevice has its own device built from its
        // table, but its record shares the main device. Imaging With QuickDraw
        // (1994), chapter 6.
        // The shared record cannot tell a selected main device from the implicit
        // one, so screen destinations keep the main table and a noNewDevice GWorld
        // on the main device uses its own.
        let screen_base = gworlds
            .iter()
            .find(|record| record.port == PPC_MAIN_GWORLD)
            .map(|record| record.base_addr);
        let offscreen_device_ctable = gworlds
            .iter()
            .find(|record| {
                record.port == current_gworld
                    && record.port != PPC_MAIN_GWORLD
                    && record.gdevice == PPC_MAIN_GDEVICE
                    && Some(record.base_addr) != screen_base
                    && Some(dst_bits.base_addr) != screen_base
            })
            .filter(|_| current_gdevice == PPC_MAIN_GDEVICE)
            .and_then(|_| ppc_live_gworld_ctable_handle(memory, gworlds, current_gworld));
        let mut dst_clut_resolution_known = false;
        let dst_clut = ppc_indexed_depth_entry_count(dst_bits.depth).map(|_| {
            if let Some(handle) = offscreen_device_ctable {
                let (clut, known) =
                    ppc_copy_bits_clut_with_provenance(memory, handle, color_manager_clut);
                dst_clut_resolution_known = known;
                clut
            } else if let Some(handle) = dst_device_ctable_resolution.handle {
                let (clut, known) =
                    ppc_copy_bits_clut_with_provenance(memory, handle, color_manager_clut);
                dst_clut_resolution_known = dst_device_ctable_resolution.known && known;
                clut
            } else {
                dst_clut_resolution_known = dst_device_ctable_resolution.known;
                *color_manager_clut
            }
        });
        // Separate ordinary image tables can have different ctSeeds while
        // assigning the same RGB color to every pixel index. In that case
        // their pixels already share an index space, so CopyBits preserves
        // the raw indexes even if the handles and seeds differ.
        // Imaging With QuickDraw (1994), pp. 4-56--4-57 and 4-97.
        let same_indexed_ctable_identity = src_bits.depth == dst_bits.depth
            && ppc_indexed_depth_entry_count(src_bits.depth).is_some()
            && src_ctable_resolution.known
            && dst_ctable_resolution.known
            && ppc_color_tables_share_index_space(memory, src_ctable, dst_ctable);
        let mut indexed_palette_identity_known = false;
        let palette_map = if src_bits.depth == 8 && dst_bits.depth == 8 {
            let src_ctable = src_ctable.unwrap_or(0);
            let src_clut = src_clut.as_ref().unwrap();
            let dst_clut = dst_clut.as_ref().unwrap();
            let source_uses_device_indices =
                ppc_copy_bits_source_uses_device_indices(memory, src_ctable, dst_ctable);
            let linked_palette_map = ppc_copy_bits_palette_index_map(
                memory,
                src_ctable,
                current_gworld,
                current_gdevice,
                toolbox_startup,
                dst_clut,
            );
            if let Some(linked_palette_map) = linked_palette_map {
                Some(linked_palette_map)
            } else if same_indexed_ctable_identity {
                indexed_palette_identity_known =
                    src_clut_resolution_known && dst_clut_resolution_known;
                None
            } else {
                // Inside Macintosh Volume V (1986), p. V-135: the high
                // ctFlags bit distinguishes a GDevice table from a PixMap
                // image table. Its pixels are already device indexes, so an
                // indexed CopyBits preserves them.
                if source_uses_device_indices || src_clut == dst_clut {
                    indexed_palette_identity_known =
                        src_clut_resolution_known && dst_clut_resolution_known;
                    None
                } else {
                    Some(std::array::from_fn::<u8, 256, _>(|index| {
                        let [red, green, blue] = src_clut[index];
                        pict::closest_clut_index(red, green, blue, dst_clut)
                    }))
                }
            }
        } else if src_bits.depth == dst_bits.depth && matches!(src_bits.depth, 1 | 2 | 4) {
            let src_ctable = src_ctable.unwrap_or(0);
            let src_clut = src_clut.as_ref().unwrap();
            let dst_clut = dst_clut.as_ref().unwrap();
            let source_uses_device_indices =
                ppc_copy_bits_source_uses_device_indices(memory, src_ctable, dst_ctable);
            (!same_indexed_ctable_identity && !source_uses_device_indices && src_clut != dst_clut)
                .then(|| {
                    let entry_count = ppc_indexed_depth_entry_count(src_bits.depth).unwrap_or(1);
                    std::array::from_fn::<u8, 256, _>(|index| {
                        let [red, green, blue] = src_clut[index];
                        // The inverse lookup is constrained to the active
                        // destination table entries representable at this
                        // packed depth. Looking up in an 8-bit table and then
                        // masking the result does not preserve the matched
                        // color. Imaging With QuickDraw (1994), pp. 4-27--4-28
                        // and 4-81--4-82.
                        ppc_rgb_color_to_index_in_clut(
                            PpcRgbColor { red, green, blue },
                            dst_clut,
                            entry_count,
                        )
                    })
                })
        } else {
            None
        };
        // The mask snapshot cannot change during this transfer. Decode its
        // scanline intervals once, rather than allocating them per pixel.
        let mut mask_rows = regions::PpcRegionRowCache::for_band(
            mask_storage.as_deref(), copy_top as i16, copy_bottom as i16,
        );

        // Inside Macintosh: Imaging With QuickDraw (1994), pp. 3-112–3-116
        // and 4-27: CopyBits copies bitmap or PixMap pixels between graphics
        // ports and GWorlds, including indexed-color PixMaps. The import
        // resolves records and masks; the shared operation owns pure
        // byte-aligned or packed srcCopy format, mode, and geometry eligibility.
        {
            use crate::copy_bits::{BytePixmap, Indexed8ScalingSelection, RowCopy, RowCopyOutcome};

            let row_copy = RowCopy {
                mode,
                source: BytePixmap {
                    base: src_bits.base_addr,
                    row_bytes: src_bits.row_bytes,
                    depth: src_bits.depth,
                    bounds: [src_bits.top, src_bits.left, src_bits.bottom, src_bits.right]
                        .map(i32::from),
                },
                destination: BytePixmap {
                    base: dst_bits.base_addr,
                    row_bytes: dst_bits.row_bytes,
                    depth: dst_bits.depth,
                    bounds: [dst_bits.top, dst_bits.left, dst_bits.bottom, dst_bits.right]
                        .map(i32::from),
                },
                source_rect: [src_top, src_left, src_bottom, src_right].map(i32::from),
                destination_rect: [dst_top, dst_left, dst_bottom, dst_right].map(i32::from),
                clip: [copy_top, copy_left, copy_bottom, copy_right],
                palette: palette_map.as_ref(),
            };
            let outcome = match mask_storage.as_deref() {
                None => {
                    let indexed8_scaling = Indexed8ScalingSelection::from_adapter_facts(
                        mask_rgn == 0,
                        src_resolved.guest_bounds,
                        dst_resolved.authoritative_bounds,
                        indexed_palette_identity_known,
                        transfer_mode,
                    );
                    row_copy.execute_with_indexed8_scaling(memory, indexed8_scaling)
                }
                Some(storage) if memory.quickdraw_gpu_renderer().is_none() => {
                    if storage.len() == 10 {
                        row_copy.execute_clipped_rows(memory, None)
                    } else if let Some((band_top, band_rows)) = mask_rows.band_rows() {
                        row_copy
                            .execute_clipped_rows(memory, Some((i32::from(band_top), band_rows)))
                    } else {
                        RowCopyOutcome::Declined
                    }
                }
                Some(_) => RowCopyOutcome::Declined,
            };
            match outcome {
                RowCopyOutcome::Completed => return Some(()),
                RowCopyOutcome::NoOp if mask_rgn != 0 => {
                    reason = "no-pixels";
                    return None;
                }
                RowCopyOutcome::NoOp => {
                    reason = "row-copy-no-op";
                    return Some(());
                }
                RowCopyOutcome::Declined => {}
                RowCopyOutcome::ReadOrGeometryFailure => {
                    reason = "row-copy-read-or-geometry";
                    return None;
                }
                RowCopyOutcome::WriteFailure { .. } => {
                    reason = "row-copy-write";
                    return None;
                }
            }
        }

        let transparent_back_pixel = match src_bits.depth {
            1 => 0,
            8 if back_index.is_some() => u32::from(back_index.unwrap()),
            2 | 4 | 8 => {
                let clut = src_clut.as_ref()?;
                u32::from(ppc_rgb_color_to_index_in_clut(
                    back_color,
                    clut,
                    ppc_indexed_depth_entry_count(src_bits.depth)?,
                ))
            }
            16 => u32::from(ppc_rgb_color_to_rgb555(back_color)),
            32 => ppc_rgb_to_pixmap_pixel(
                src_bits,
                [back_color.red, back_color.green, back_color.blue],
                None,
            )?,
            _ => return None,
        };
        let bitmap_fore_pixel = match dst_bits.depth {
            1 | 2 | 4 | 8 if fore_index.is_some() => {
                let pixel_mask = ((1u16 << dst_bits.depth) - 1) as u8;
                u32::from(fore_index.unwrap() & pixel_mask)
            }
            1 | 2 | 4 | 8 => {
                let clut = dst_clut.as_ref()?;
                u32::from(ppc_rgb_color_to_index_in_clut(
                    fore_color,
                    clut,
                    ppc_indexed_depth_entry_count(dst_bits.depth)?,
                ))
            }
            16 => u32::from(ppc_rgb_color_to_rgb555(fore_color)),
            32 => ppc_rgb_to_pixmap_pixel(
                dst_bits,
                [fore_color.red, fore_color.green, fore_color.blue],
                None,
            )?,
            _ => return None,
        };
        let bitmap_back_pixel = match dst_bits.depth {
            1 | 2 | 4 | 8 if back_index.is_some() => {
                let pixel_mask = ((1u16 << dst_bits.depth) - 1) as u8;
                u32::from(back_index.unwrap() & pixel_mask)
            }
            1 | 2 | 4 | 8 => {
                let clut = dst_clut.as_ref()?;
                u32::from(ppc_rgb_color_to_index_in_clut(
                    back_color,
                    clut,
                    ppc_indexed_depth_entry_count(dst_bits.depth)?,
                ))
            }
            16 => u32::from(ppc_rgb_color_to_rgb555(back_color)),
            32 => ppc_rgb_to_pixmap_pixel(
                dst_bits,
                [back_color.red, back_color.green, back_color.blue],
                None,
            )?,
            _ => return None,
        };
        let mut details = crate::memory::SavedPixels::<()>::default();
        // An indexed source copied to a 16-bit destination changes every
        // pixel's representation, so presented text detail cannot be copied
        // byte for byte. Each source index instead maps to the high and low
        // bytes of its 16-bit pixel, one table per destination byte.
        let indexed_to_direct16 = (matches!(mode, 0 | 36)
            && src_bits.depth == 8
            && dst_bits.depth == 16)
            .then_some(src_clut.as_ref())
            .flatten()
            .map(|clut| {
                let (mut high, mut low) = ([0u8; 256], [0u8; 256]);
                for (index, &[red, green, blue]) in clut.iter().enumerate().take(256) {
                    let pixel = ppc_rgb_color_to_rgb555(PpcRgbColor { red, green, blue });
                    [high[index], low[index]] = pixel.to_be_bytes();
                }
                (high, low)
            });
        let gpu_selected = memory.quickdraw_gpu_renderer().prefers_blit(
            ((copy_right - copy_left) as usize).saturating_mul((copy_bottom - copy_top) as usize),
            matches!(mode, 32..=35 | 37..=39)
                || (matches!(src_bits.depth, 16 | 32) && dst_bits.depth <= 8),
        );
        // CLUT resolution remains on the host; sampling and destination color
        // lookup happen in the GPU kernel, including monochrome expansion.
        let gpu_palette = if !matches!(mode, 0 | 36) || !gpu_selected {
            None
        } else if src_bits.depth == 1 {
            Some(std::array::from_fn(|i| {
                if i == 0 {
                    bitmap_back_pixel
                } else {
                    bitmap_fore_pixel
                }
            }))
        } else if let Some(entries) = ppc_indexed_depth_entry_count(src_bits.depth) {
            let mut colors = [0u32; 256];
            for i in 0..entries {
                colors[i] = if src_bits.depth == dst_bits.depth {
                    u32::from(palette_map.as_ref().map_or(i as u8, |p| p[i]))
                } else {
                    let [red, green, blue] = src_clut.as_ref()?[i];
                    if let Some(count) = ppc_indexed_depth_entry_count(dst_bits.depth) {
                        u32::from(ppc_rgb_color_to_index_in_clut(
                            PpcRgbColor { red, green, blue },
                            dst_clut.as_ref()?,
                            count,
                        ))
                    } else {
                        ppc_rgb_to_pixmap_pixel(dst_bits, [red, green, blue], None)?
                    }
                };
            }
            Some(colors)
        } else {
            None
        };
        let gpu_writes = if matches!(mode, 0 | 32..=39)
            && gpu_selected
            && i64::from(copy_right - copy_left) * i64::from(copy_bottom - copy_top) <= 4_194_304
        {
            gpu_blit::sample_copy(
                memory,
                src_bits,
                dst_bits,
                [src_top, src_left, src_bottom, src_right].map(i32::from),
                [dst_top, dst_left, dst_bottom, dst_right].map(i32::from),
                [copy_top, copy_left, copy_bottom, copy_right],
                gpu_palette,
                (src_bits.depth > 8 && src_bits.depth != dst_bits.depth).then(|| {
                    crate::quickdraw::gpu::QuickDrawGpuDirectColor {
                        source_depth: src_bits.depth,
                        destination_depth: dst_bits.depth,
                        palette: dst_clut.as_ref().map_or_else(Vec::new, |clut| {
                            clut.iter()
                                .take(ppc_indexed_depth_entry_count(dst_bits.depth).unwrap_or(0))
                                .map(|rgb| {
                                    u32::from(ppc_rgb_color_to_rgb555(PpcRgbColor {
                                        red: rgb[0],
                                        green: rgb[1],
                                        blue: rgb[2],
                                    }))
                                })
                                .collect()
                        }),
                    }
                }),
                (mask_storage.is_some() || transparent).then(|| {
                    crate::quickdraw::gpu::QuickDrawGpuBlitClip {
                        coverage: mask_storage.as_ref().map(|_| {
                            let mut coverage = Vec::with_capacity(
                                (copy_bottom - copy_top) as usize
                                    * (copy_right - copy_left) as usize,
                            );
                            for y in copy_top..copy_bottom {
                                for x in copy_left..copy_right {
                                    coverage.push(u8::from(mask_rows.contains(y as i16, x as i16)));
                                }
                            }
                            coverage
                        }),
                        transparent: transparent.then_some([
                            transparent_back_pixel,
                            if src_bits.depth == 32 {
                                0x00ff_ffff
                            } else {
                                u32::MAX
                            },
                        ]),
                    }
                }),
                (!matches!(mode, 0 | 36)).then(|| {
                    let entries = if matches!(src_bits.depth, 2 | 4 | 8) {
                        1usize << src_bits.depth
                    } else {
                        0
                    };
                    crate::quickdraw::gpu::QuickDrawGpuArithmetic {
                        depth: src_bits.depth,
                        mode: u32::from(mode),
                        op: [op_color.red, op_color.green, op_color.blue],
                        source_clut: src_clut
                            .as_ref()
                            .map_or_else(Vec::new, |c| c[..entries].to_vec()),
                        destination_clut: dst_clut
                            .as_ref()
                            .map_or_else(Vec::new, |c| c[..entries].to_vec()),
                        background: Vec::new(),
                    }
                }),
                None,
                &mut details,
            )
        } else {
            None
        };
        let gpu_handled = gpu_writes.is_some();
        let mut writes = gpu_writes.unwrap_or_default();
        if !gpu_handled
            && !generic_copy_bits_forced()
            && matches!(mode, 0 | 36)
            && src_bits.depth == 8
            && dst_bits.depth == 16
            && src_width == dst_width
            && src_height == dst_height
        {
            if let Some(written) = src_clut.as_ref().and_then(|clut| {
                ppc_copy_indexed8_rows_to_rgb555(
                    memory,
                    src_bits,
                    dst_bits,
                    clut,
                    (copy_top..copy_bottom, copy_left..copy_right),
                    (i32::from(src_left) - i32::from(dst_left), i32::from(src_top) - i32::from(dst_top)),
                    mask_storage.as_deref(),
                    &mut mask_rows,
                    transparent.then_some(transparent_back_pixel),
                )
            }) {
                return match written? {
                    0 if transparent => Some(()),
                    0 => {
                        reason = "no-pixels";
                        None
                    }
                    _ => Some(()),
                };
            }
        }
        if !gpu_handled {
            // This transfer owns one destination palette snapshot. Cache exact
            // RGB555 conversions locally, with an out-of-range index sentinel.
            let mut direct_index_cache: Option<Vec<u16>> = None;
            for dst_y in copy_top..copy_bottom {
                let rel_y = i64::from(dst_y) - i64::from(dst_top);
                let src_y = i64::from(src_top) + (rel_y * src_height) / dst_height;
                let Ok(src_y) = i32::try_from(src_y) else {
                    continue;
                };
                for dst_x in copy_left..copy_right {
                    let rel_x = i64::from(dst_x) - i64::from(dst_left);
                    let src_x = i64::from(src_left) + (rel_x * src_width) / dst_width;
                    let Ok(src_x) = i32::try_from(src_x) else {
                        continue;
                    };
                    let Some(src_pixel) = ppc_read_pixmap_raw_pixel(memory, src_bits, src_x, src_y)
                    else {
                        continue;
                    };
                    if !mask_rows.contains(dst_y as i16, dst_x as i16) {
                        continue;
                    }
                    // The high byte of a classic 32-bit xRGB pixel is padding.
                    let transparent_source = if src_bits.depth == 32 {
                        src_pixel & 0x00ff_ffff
                    } else {
                        src_pixel
                    };
                    if transparent && transparent_source == transparent_back_pixel {
                        continue;
                    }
                    let pixel = if boolean {
                        let destination =
                            ppc_read_pixmap_raw_pixel(memory, dst_bits, dst_x, dst_y)?;
                        let Some(pixel) = ppc_copy_bits_boolean_pixel(
                            mode,
                            (src_bits, src_pixel, src_clut.as_ref()),
                            (dst_bits, destination, dst_clut.as_ref()),
                            src_bits.depth == dst_bits.depth
                                && (src_bits.depth == 1
                                    || (uncolorized
                                        && palette_map.is_none()
                                        && ppc_indexed_depth_entry_count(src_bits.depth)
                                            .is_some())),
                            fore_color,
                            back_color,
                        ) else {
                            continue;
                        };
                        pixel
                    } else if dst_bits.depth == 1
                        && matches!(mode, 32 | 33 | 34 | 35 | 37 | 38 | 39)
                    {
                        // Arithmetic modes on a one-bit destination use the
                        // Boolean fallbacks in Imaging With QuickDraw, Table 4-2.
                        let destination =
                            ppc_read_pixmap_raw_pixel(memory, dst_bits, dst_x, dst_y)?;
                        match mode {
                            32 => src_pixel,                     // srcCopy
                            33 | 37 => destination & !src_pixel, // srcBic
                            34 | 38 => destination ^ src_pixel,  // srcXor
                            35 | 39 => destination | src_pixel,  // srcOr
                            _ => unreachable!(),
                        }
                    } else if matches!(mode, 32 | 33 | 34 | 35 | 37 | 38 | 39) {
                        // Color QuickDraw arithmetic modes convert both pixels to
                        // their RGB components, combine each component, and assign
                        // the destination the closest representable color.
                        // Imaging With QuickDraw (1994), pp. 4-38--4-40.
                        let dst_pixel = ppc_read_pixmap_raw_pixel(memory, dst_bits, dst_x, dst_y)?;
                        let source_rgb =
                            ppc_pixmap_pixel_rgb(src_bits, src_pixel, src_clut.as_ref())?;
                        let destination_rgb =
                            ppc_pixmap_pixel_rgb(dst_bits, dst_pixel, dst_clut.as_ref())?;
                        let op = [op_color.red, op_color.green, op_color.blue];
                        let transformed: [u16; 3] = std::array::from_fn(|channel| {
                            if mode == 32 {
                                let weight = u64::from(op[channel]);
                                ((u64::from(source_rgb[channel]) * weight
                                    + u64::from(destination_rgb[channel]) * (65_536 - weight))
                                    >> 16) as u16
                            } else {
                                ppc_arithmetic_transfer_channel(
                                    mode,
                                    source_rgb[channel],
                                    destination_rgb[channel],
                                    op[channel],
                                )
                            }
                        });
                        ppc_rgb_to_pixmap_pixel(dst_bits, transformed, dst_clut.as_ref())?
                    } else if transparent && src_bits.depth == 1 {
                        bitmap_fore_pixel
                    } else if src_bits.depth == 1 {
                        if src_pixel == 0 {
                            bitmap_back_pixel
                        } else {
                            bitmap_fore_pixel
                        }
                    } else if ppc_indexed_depth_entry_count(src_bits.depth).is_some()
                        && src_bits.depth == dst_bits.depth
                    {
                        u32::from(
                            palette_map
                                .as_ref()
                                .map(|palette_map| palette_map[src_pixel as usize])
                                .unwrap_or(src_pixel as u8),
                        )
                    } else if ppc_indexed_depth_entry_count(src_bits.depth).is_some()
                        && dst_bits.depth == 16
                    {
                        let [red, green, blue] = src_clut.as_ref()?[src_pixel as usize];
                        u32::from(ppc_rgb_color_to_rgb555(PpcRgbColor { red, green, blue }))
                    } else if src_bits.depth == 16
                        && ppc_indexed_depth_entry_count(dst_bits.depth).is_some()
                    {
                        let clut = dst_clut.as_ref()?;
                        let indices = direct_index_cache
                            .get_or_insert_with(|| vec![u16::MAX; 1 << 15]);
                        let slot = &mut indices[(src_pixel & 0x7fff) as usize];
                        if *slot == u16::MAX {
                            let [red, green, blue] = ppc_rgb555_to_rgb16(src_pixel as u16);
                            *slot = u16::from(ppc_rgb_color_to_index_in_clut(
                                PpcRgbColor { red, green, blue },
                                clut,
                                ppc_indexed_depth_entry_count(dst_bits.depth)?,
                            ));
                        }
                        u32::from(*slot)
                    } else if ppc_indexed_depth_entry_count(src_bits.depth).is_some()
                        && ppc_indexed_depth_entry_count(dst_bits.depth).is_some()
                    {
                        let [red, green, blue] = src_clut.as_ref()?[src_pixel as usize];
                        u32::from(ppc_rgb_color_to_index_in_clut(
                            PpcRgbColor { red, green, blue },
                            dst_clut.as_ref()?,
                            ppc_indexed_depth_entry_count(dst_bits.depth)?,
                        ))
                    } else if src_bits.depth != dst_bits.depth
                        && (src_bits.depth == 32 || dst_bits.depth == 32)
                    {
                        let rgb = ppc_pixmap_pixel_rgb(src_bits, src_pixel, src_clut.as_ref())?;
                        ppc_rgb_to_pixmap_pixel(dst_bits, rgb, dst_clut.as_ref())?
                    } else {
                        src_pixel
                    };
                    if matches!(mode, 0 | 36)
                        && src_bits.depth == dst_bits.depth
                        && matches!(src_bits.depth, 8 | 16)
                        && src_pixel == pixel
                    {
                        let lanes = src_bits.depth / 8;
                        let address = src_bits.base_addr
                            + (src_y - i32::from(src_bits.top)) as u32 * src_bits.row_bytes
                            + (src_x - i32::from(src_bits.left)) as u32 * lanes;
                        memory.presentation().capture_detail(
                            &mut details,
                            writes.len() * lanes as usize,
                            address,
                            lanes as usize,
                        );
                    } else if indexed_to_direct16.is_some() {
                        let address = src_bits.base_addr
                            + (src_y - i32::from(src_bits.top)) as u32 * src_bits.row_bytes
                            + (src_x - i32::from(src_bits.left)) as u32;
                        memory
                            .presentation()
                            .capture_detail(&mut details, writes.len(), address, 1);
                    }
                    writes.push((dst_x, dst_y, pixel));
                }
            }
        }
        if writes.is_empty() {
            // Transparent and Boolean modes legitimately leave every
            // destination pixel untouched for some sources.
            if transparent || boolean {
                return Some(());
            }
            reason = "no-pixels";
            return None;
        }
        // A run of plain pixels along a single destination row, whose bytes
        // replace whatever detail the destination held there. Splitting at row
        // boundaries keeps each `discard_detail` call within one row so its
        // per-row text-count fast path stays exact.
        let mut plain_run: (i32, u32, Vec<u8>) = (0, 0, Vec::new());
        let copies_detail = details.detail_offsets().next().is_some();
        for (index, (x, y, pixel)) in writes.into_iter().enumerate() {
            ppc_write_pixmap_raw_pixel(memory, dst_bits, x, y, pixel)?;
            if matches!(dst_bits.depth, 8 | 16) {
                let lanes = dst_bits.depth / 8;
                let address = dst_bits.base_addr
                    + (y - i32::from(dst_bits.top)) as u32 * dst_bits.row_bytes
                    + (x - i32::from(dst_bits.left)) as u32 * lanes;
                if let Some((high, low)) = indexed_to_direct16.as_ref() {
                    if copies_detail && details.has_detail_at(index) {
                        let presentation = memory.presentation();
                        presentation.discard_detail(plain_run.1, &plain_run.2);
                        plain_run.2.clear();
                        presentation.restore_copy_detail(&details, index, address, 1, Some(high));
                        presentation.restore_copy_detail(&details, index, address + 1, 1, Some(low));
                    } else {
                        if plain_run.1 + plain_run.2.len() as u32 != address || plain_run.0 != y {
                            memory.presentation().discard_detail(plain_run.1, &plain_run.2);
                            plain_run = (y, address, std::mem::take(&mut plain_run.2));
                            plain_run.2.clear();
                        }
                        plain_run.2.extend_from_slice(&(pixel as u16).to_be_bytes());
                    }
                } else {
                    memory.presentation().restore_detail(
                        &details,
                        index * lanes as usize,
                        address,
                        lanes as usize,
                    );
                }
            }
        }
        memory.presentation().discard_detail(plain_run.1, &plain_run.2);
        Some(())
    })();
    let copied = copied.is_some();
    if ppc_hle_trace_enabled() {
        if let Some((src, dst, src_rect, dst_rect)) = trace_details {
            eprintln!(
                "[PPC-TRACE] CopyBits src=${:08X}[base=${:08X} rb={} depth={} bounds=({},{},{},{})] dst=${:08X}[base=${:08X} rb={} depth={} bounds=({},{},{},{})] srcRect=${:08X}({},{},{},{}) dstRect=${:08X}({},{},{},{}) mode=${:04X} maskRgn=${:08X} copied={} reason={}",
                src_bits_ptr,
                src.base_addr,
                src.row_bytes,
                src.depth,
                src.top,
                src.left,
                src.bottom,
                src.right,
                dst_bits_ptr,
                dst.base_addr,
                dst.row_bytes,
                dst.depth,
                dst.top,
                dst.left,
                dst.bottom,
                dst.right,
                src_rect_ptr,
                src_rect.0,
                src_rect.1,
                src_rect.2,
                src_rect.3,
                dst_rect_ptr,
                dst_rect.0,
                dst_rect.1,
                dst_rect.2,
                dst_rect.3,
                transfer_mode,
                mask_rgn,
                copied,
                reason,
            );
        } else {
            eprintln!(
                "[PPC-TRACE] CopyBits src=${:08X} dst=${:08X} srcRect=${:08X} dstRect=${:08X} mode=${:04X} maskRgn=${:08X} copied={} reason={}",
                src_bits_ptr,
                dst_bits_ptr,
                src_rect_ptr,
                dst_rect_ptr,
                transfer_mode,
                mask_rgn,
                copied,
                reason
            );
        }
    }
    copied
}

pub(crate) fn ppc_copy_mask(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    color_manager_clut: &[[u16; 3]; 256],
) -> bool {
    let src_bits_ptr = cpu.gpr[3];
    let mask_bits_ptr = cpu.gpr[4];
    let dst_bits_ptr = cpu.gpr[5];
    let src_rect_ptr = cpu.gpr[6];
    let mask_rect_ptr = cpu.gpr[7];
    let dst_rect_ptr = cpu.gpr[8];
    // Imaging With QuickDraw (1994), pp. 3-119--3-122: a pixel-map mask
    // averages source and destination weighted by the mask's color instead
    // of gating the transfer. That is CopyDeepMask's srcCopy transfer with
    // no mask region.
    if ppc_resolve_pixmap_bits(memory, gworlds, mask_bits_ptr).is_some_and(|mask| mask.depth != 1) {
        return ppc_copy_deep_mask_with(cpu, memory, gworlds, color_manager_clut, 0, 0, "CopyMask");
    }
    let mut reason = "ok";
    let mut trace_details = None;
    let copied = (|| {
        let Some(src_bits) = ppc_resolve_pixmap_bits(memory, gworlds, src_bits_ptr) else {
            reason = "src-bits";
            return None;
        };
        let Some(mask_bits) = ppc_resolve_pixmap_bits(memory, gworlds, mask_bits_ptr) else {
            reason = "mask-bits";
            return None;
        };
        let Some(dst_bits) = ppc_resolve_pixmap_bits(memory, gworlds, dst_bits_ptr) else {
            reason = "dst-bits";
            return None;
        };
        if src_bits.depth != dst_bits.depth || !matches!(src_bits.depth, 1 | 2 | 4 | 8 | 16) {
            reason = "depth";
            return None;
        }
        let src_rect = ppc_read_rect(memory, src_rect_ptr)?;
        let mask_rect = ppc_read_rect(memory, mask_rect_ptr)?;
        let dst_rect = ppc_read_rect(memory, dst_rect_ptr)?;
        trace_details = Some((src_bits, mask_bits, dst_bits, src_rect, mask_rect, dst_rect));

        let src_width = i64::from(src_rect.3) - i64::from(src_rect.1);
        let src_height = i64::from(src_rect.2) - i64::from(src_rect.0);
        let mask_width = i64::from(mask_rect.3) - i64::from(mask_rect.1);
        let mask_height = i64::from(mask_rect.2) - i64::from(mask_rect.0);
        let dst_width = i64::from(dst_rect.3) - i64::from(dst_rect.1);
        let dst_height = i64::from(dst_rect.2) - i64::from(dst_rect.0);
        if src_width <= 0
            || src_height <= 0
            || mask_width <= 0
            || mask_height <= 0
            || dst_width <= 0
            || dst_height <= 0
        {
            reason = "empty-rect";
            return None;
        }

        let palette_map = if let Some(entry_count) = ppc_indexed_depth_entry_count(src_bits.depth) {
            let src_ctable = ppc_resolve_pixmap_ctable_handle(memory, gworlds, src_bits_ptr);
            let dst_ctable = ppc_resolve_pixmap_ctable_handle(memory, gworlds, dst_bits_ptr);
            match (src_ctable, dst_ctable) {
                (Some(src_ctable), Some(dst_ctable)) if src_ctable != dst_ctable => {
                    let src_clut = ppc_copy_bits_clut(memory, src_ctable, color_manager_clut);
                    let dst_clut = ppc_copy_bits_clut(memory, dst_ctable, color_manager_clut);
                    (src_clut[..entry_count] != dst_clut[..entry_count]).then(|| {
                        std::array::from_fn::<u8, 256, _>(|index| {
                            if index >= entry_count {
                                return 0;
                            }
                            let [red, green, blue] = src_clut[index];
                            ppc_rgb_color_to_index_in_clut(
                                PpcRgbColor { red, green, blue },
                                &dst_clut,
                                entry_count,
                            )
                        })
                    })
                }
                _ => None,
            }
        } else {
            None
        };

        let copy_left = i32::from(dst_rect.1).max(i32::from(dst_bits.left));
        let copy_top = i32::from(dst_rect.0).max(i32::from(dst_bits.top));
        let copy_right = i32::from(dst_rect.3).min(i32::from(dst_bits.right));
        let copy_bottom = i32::from(dst_rect.2).min(i32::from(dst_bits.bottom));
        if copy_left >= copy_right || copy_top >= copy_bottom {
            reason = "clipped-empty";
            return None;
        }

        if memory.quickdraw_gpu_renderer().prefers_blit(
            ((copy_right - copy_left) as usize).saturating_mul((copy_bottom - copy_top) as usize),
            matches!(src_bits.depth, 16 | 32) && dst_bits.depth <= 8,
        )
            && i64::from(copy_right - copy_left) * i64::from(copy_bottom - copy_top) <= 4_194_304
        {
            let coverage = (copy_top..copy_bottom)
                .flat_map(|y| {
                    let mask_y = i64::from(mask_rect.0)
                        + (i64::from(y) - i64::from(dst_rect.0)) * mask_height / dst_height;
                    (copy_left..copy_right).map(move |x| {
                        let mask_x = i64::from(mask_rect.1)
                            + (i64::from(x) - i64::from(dst_rect.1)) * mask_width / dst_width;
                        (mask_x as i32, mask_y as i32)
                    })
                })
                .map(|(x, y)| {
                    u8::from(ppc_read_pixmap_raw_pixel(memory, mask_bits, x, y) == Some(1))
                })
                .collect();
            let mut ignored_details = crate::memory::SavedPixels::<()>::default();
            if let Some(writes) = gpu_blit::sample_copy(
                memory,
                src_bits,
                dst_bits,
                [src_rect.0, src_rect.1, src_rect.2, src_rect.3].map(i32::from),
                [dst_rect.0, dst_rect.1, dst_rect.2, dst_rect.3].map(i32::from),
                [copy_top, copy_left, copy_bottom, copy_right],
                palette_map.map(|p| p.map(u32::from)),
                None,
                Some(crate::quickdraw::gpu::QuickDrawGpuBlitClip {
                    coverage: Some(coverage),
                    transparent: None,
                }),
                None,
                None,
                &mut ignored_details,
            ) {
                if writes.is_empty() {
                    reason = "no-pixels";
                    return None;
                }
                for (x, y, pixel) in writes {
                    ppc_write_pixmap_raw_pixel(memory, dst_bits, x, y, pixel)?;
                }
                return Some(());
            }
        }

        if memory.quickdraw_gpu_renderer().is_none() {
            use crate::copy_bits::{BytePixmap, MaskedRowCopy, MaskedRowCopyOutcome};

            let to_pixmap = |bits: PpcPixMapBits| BytePixmap {
                base: bits.base_addr,
                row_bytes: bits.row_bytes,
                depth: bits.depth,
                bounds: [bits.top, bits.left, bits.bottom, bits.right].map(i32::from),
            };
            match (MaskedRowCopy {
                source: to_pixmap(src_bits),
                mask: to_pixmap(mask_bits),
                destination: to_pixmap(dst_bits),
                source_rect: [src_rect.0, src_rect.1, src_rect.2, src_rect.3].map(i32::from),
                mask_rect: [mask_rect.0, mask_rect.1, mask_rect.2, mask_rect.3].map(i32::from),
                destination_rect: [dst_rect.0, dst_rect.1, dst_rect.2, dst_rect.3].map(i32::from),
                clip: [copy_top, copy_left, copy_bottom, copy_right],
                palette: palette_map.as_ref(),
            })
            .execute(memory)
            {
                MaskedRowCopyOutcome::Completed { wrote_any: true } => return Some(()),
                MaskedRowCopyOutcome::Completed { wrote_any: false }
                | MaskedRowCopyOutcome::NoOp => {
                    reason = "no-pixels";
                    return None;
                }
                MaskedRowCopyOutcome::WriteFailure { .. } => {
                    reason = "write-failed";
                    return None;
                }
                MaskedRowCopyOutcome::Declined => {}
            }
        }

        // Imaging With QuickDraw (1994), pp. 3-119--3-120: CopyMask scales
        // srcRect and maskRect to dstRect, transferring a source pixel only
        // where the corresponding one-bit mask pixel is set (black).
        let mut writes = Vec::new();
        for dst_y in copy_top..copy_bottom {
            let rel_y = i64::from(dst_y) - i64::from(dst_rect.0);
            let src_y = i64::from(src_rect.0) + rel_y * src_height / dst_height;
            let mask_y = i64::from(mask_rect.0) + rel_y * mask_height / dst_height;
            let (Ok(src_y), Ok(mask_y)) = (i32::try_from(src_y), i32::try_from(mask_y)) else {
                continue;
            };
            for dst_x in copy_left..copy_right {
                let rel_x = i64::from(dst_x) - i64::from(dst_rect.1);
                let src_x = i64::from(src_rect.1) + rel_x * src_width / dst_width;
                let mask_x = i64::from(mask_rect.1) + rel_x * mask_width / dst_width;
                let (Ok(src_x), Ok(mask_x)) = (i32::try_from(src_x), i32::try_from(mask_x)) else {
                    continue;
                };
                if ppc_read_pixmap_raw_pixel(memory, mask_bits, mask_x, mask_y) != Some(1) {
                    continue;
                }
                let Some(mut pixel) = ppc_read_pixmap_raw_pixel(memory, src_bits, src_x, src_y)
                else {
                    continue;
                };
                if let Some(palette_map) = palette_map.as_ref() {
                    pixel = u32::from(palette_map[pixel as usize]);
                }
                writes.push((dst_x, dst_y, pixel));
            }
        }
        if writes.is_empty() {
            reason = "no-pixels";
            return None;
        }
        for (x, y, pixel) in writes {
            ppc_write_pixmap_raw_pixel(memory, dst_bits, x, y, pixel)?;
        }
        Some(())
    })();
    let copied = copied.is_some();
    if ppc_hle_trace_enabled() {
        if let Some((src, mask, dst, src_rect, mask_rect, dst_rect)) = trace_details {
            eprintln!(
                "[PPC-TRACE] CopyMask src=${src_bits_ptr:08X}[rb={} depth={} bounds=({},{},{},{})] mask=${mask_bits_ptr:08X}[rb={} depth={} bounds=({},{},{},{})] dst=${dst_bits_ptr:08X}[rb={} depth={} bounds=({},{},{},{})] srcRect={src_rect:?} maskRect={mask_rect:?} dstRect={dst_rect:?} copied={copied} reason={reason}",
                src.row_bytes,
                src.depth,
                src.top,
                src.left,
                src.bottom,
                src.right,
                mask.row_bytes,
                mask.depth,
                mask.top,
                mask.left,
                mask.bottom,
                mask.right,
                dst.row_bytes,
                dst.depth,
                dst.top,
                dst.left,
                dst.bottom,
                dst.right,
            );
        } else {
            eprintln!(
                "[PPC-TRACE] CopyMask src=${src_bits_ptr:08X} mask=${mask_bits_ptr:08X} dst=${dst_bits_ptr:08X} copied={copied} reason={reason}"
            );
        }
    }
    copied
}

pub(crate) fn ppc_copy_deep_mask(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    color_manager_clut: &[[u16; 3]; 256],
) -> bool {
    // Strip ditherCopy (bit 6, $40) and the pattern-mode bit (bit 3, $08),
    // matching CopyBits/StdBits.
    let mode = cpu.gpr[9] as u16 & 0x37;
    let mask_rgn = cpu.gpr[10];
    ppc_copy_deep_mask_with(cpu, memory, gworlds, color_manager_clut, mode, mask_rgn, "CopyDeepMask")
}

/// CopyDeepMask's transfer, reading the shared bitmap and rectangle arguments
/// from r3-r8; `mode` and `mask_rgn` come from the caller so CopyMask can
/// reuse it for deep masks. `name` labels the trace line.
pub(crate) fn ppc_copy_deep_mask_with(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    color_manager_clut: &[[u16; 3]; 256],
    mode: u16,
    mask_rgn: u32,
    name: &str,
) -> bool {
    let src_bits_ptr = cpu.gpr[3];
    let mask_bits_ptr = cpu.gpr[4];
    let dst_bits_ptr = cpu.gpr[5];
    let src_rect_ptr = cpu.gpr[6];
    let mask_rect_ptr = cpu.gpr[7];
    let dst_rect_ptr = cpu.gpr[8];
    let mut reason = "ok";
    let mut trace_details = None;
    let copied = (|| {
        let Some(src_bits) = ppc_resolve_pixmap_bits(memory, gworlds, src_bits_ptr) else {
            reason = "src-bits";
            return None;
        };
        let Some(mask_bits) = ppc_resolve_pixmap_bits(memory, gworlds, mask_bits_ptr) else {
            reason = "mask-bits";
            return None;
        };
        let Some(dst_bits) = ppc_resolve_pixmap_bits(memory, gworlds, dst_bits_ptr) else {
            reason = "dst-bits";
            return None;
        };
        if !matches!(src_bits.depth, 1 | 2 | 4 | 8 | 16 | 32)
            || !matches!(dst_bits.depth, 1 | 2 | 4 | 8 | 16 | 32)
            || !matches!(mask_bits.depth, 1 | 2 | 4 | 8 | 16 | 32)
        {
            reason = "depth";
            return None;
        }
        let src_rect = ppc_read_rect(memory, src_rect_ptr)?;
        let mask_rect = ppc_read_rect(memory, mask_rect_ptr)?;
        let dst_rect = ppc_read_rect(memory, dst_rect_ptr)?;
        trace_details = Some((src_bits, mask_bits, dst_bits, src_rect, mask_rect, dst_rect));

        let src_width = i64::from(src_rect.3) - i64::from(src_rect.1);
        let src_height = i64::from(src_rect.2) - i64::from(src_rect.0);
        let mask_width = i64::from(mask_rect.3) - i64::from(mask_rect.1);
        let mask_height = i64::from(mask_rect.2) - i64::from(mask_rect.0);
        let dst_width = i64::from(dst_rect.3) - i64::from(dst_rect.1);
        let dst_height = i64::from(dst_rect.2) - i64::from(dst_rect.0);
        if src_width <= 0
            || src_height <= 0
            || mask_width <= 0
            || mask_height <= 0
            || dst_width <= 0
            || dst_height <= 0
        {
            reason = "empty-rect";
            return None;
        }

        let mask_storage = if mask_rgn == 0 {
            None
        } else {
            let Some(storage) = ppc_region_storage(memory, mask_rgn) else {
                reason = "mask-rgn";
                return None;
            };
            Some(storage)
        };
        let src_clut = ppc_indexed_depth_entry_count(src_bits.depth).map(|_| {
            ppc_resolve_pixmap_ctable_handle(memory, gworlds, src_bits_ptr)
                .map(|handle| ppc_copy_bits_clut(memory, handle, color_manager_clut))
                .unwrap_or(*color_manager_clut)
        });
        let dst_clut = ppc_indexed_depth_entry_count(dst_bits.depth).map(|_| {
            ppc_resolve_pixmap_ctable_handle(memory, gworlds, dst_bits_ptr)
                .map(|handle| ppc_copy_bits_clut(memory, handle, color_manager_clut))
                .unwrap_or(*color_manager_clut)
        });
        let mask_clut = ppc_indexed_depth_entry_count(mask_bits.depth).map(|_| {
            ppc_resolve_pixmap_ctable_handle(memory, gworlds, mask_bits_ptr)
                .map(|handle| ppc_copy_bits_clut(memory, handle, color_manager_clut))
                .unwrap_or(*color_manager_clut)
        });

        let copy_left = i32::from(dst_rect.1).max(i32::from(dst_bits.left));
        let copy_top = i32::from(dst_rect.0).max(i32::from(dst_bits.top));
        let copy_right = i32::from(dst_rect.3).min(i32::from(dst_bits.right));
        let copy_bottom = i32::from(dst_rect.2).min(i32::from(dst_bits.bottom));
        if copy_left >= copy_right || copy_top >= copy_bottom {
            reason = "clipped-empty";
            return None;
        }

        if memory.quickdraw_gpu_renderer().prefers_blit(
            ((copy_right - copy_left) as usize).saturating_mul((copy_bottom - copy_top) as usize),
            true,
        )
            && i64::from(copy_right - copy_left) * i64::from(copy_bottom - copy_top) <= 4_194_304
        {
            let area = [copy_top, copy_left, copy_bottom, copy_right];
            let destination_rect = [dst_rect.0, dst_rect.1, dst_rect.2, dst_rect.3].map(i32::from);
            if let Some(operation) = gpu_blit::deep_mask_operation(
                memory,
                src_bits.depth,
                dst_bits.depth,
                mask_bits,
                src_clut.as_ref(),
                dst_clut.as_ref(),
                mask_clut.as_ref(),
                mode,
                [mask_rect.0, mask_rect.1, mask_rect.2, mask_rect.3].map(i32::from),
                destination_rect,
                area,
            ) {
                let clip = mask_storage.as_ref().map(|storage| {
                    crate::quickdraw::gpu::QuickDrawGpuBlitClip {
                        coverage: Some(
                            (copy_top..copy_bottom)
                                .flat_map(|y| {
                                    (copy_left..copy_right).map(move |x| {
                                        u8::from(ppc_point_in_region_storage(
                                            storage, y as i16, x as i16,
                                        ))
                                    })
                                })
                                .collect(),
                        ),
                        transparent: None,
                    }
                });
                let mut ignored_details = crate::memory::SavedPixels::<()>::default();
                if let Some(writes) = gpu_blit::sample_copy(
                    memory,
                    src_bits,
                    dst_bits,
                    [src_rect.0, src_rect.1, src_rect.2, src_rect.3].map(i32::from),
                    destination_rect,
                    area,
                    None,
                    None,
                    clip,
                    None,
                    Some(operation),
                    &mut ignored_details,
                ) {
                    if writes.is_empty() {
                        reason = "no-pixels";
                        return None;
                    }
                    for (x, y, pixel) in writes {
                        ppc_write_pixmap_raw_pixel(memory, dst_bits, x, y, pixel)?;
                    }
                    return Some(());
                }
            }
        }

        // Imaging With QuickDraw (1994), pp. 3-120--3-122: CopyDeepMask
        // scales the source and deep mask into dstRect, then clips the
        // transfer to maskRgn. For a deep mask, black selects the source,
        // white preserves the destination, and intermediate RGB components
        // weight the source and destination independently.
        let mut writes = Vec::new();
        for dst_y in copy_top..copy_bottom {
            let rel_y = i64::from(dst_y) - i64::from(dst_rect.0);
            let src_y = i64::from(src_rect.0) + rel_y * src_height / dst_height;
            let mask_y = i64::from(mask_rect.0) + rel_y * mask_height / dst_height;
            let (Ok(src_y), Ok(mask_y)) = (i32::try_from(src_y), i32::try_from(mask_y)) else {
                continue;
            };
            for dst_x in copy_left..copy_right {
                if mask_storage.as_ref().is_some_and(|storage| {
                    !ppc_point_in_region_storage(storage, dst_y as i16, dst_x as i16)
                }) {
                    continue;
                }
                let rel_x = i64::from(dst_x) - i64::from(dst_rect.1);
                let src_x = i64::from(src_rect.1) + rel_x * src_width / dst_width;
                let mask_x = i64::from(mask_rect.1) + rel_x * mask_width / dst_width;
                let (Ok(src_x), Ok(mask_x)) = (i32::try_from(src_x), i32::try_from(mask_x)) else {
                    continue;
                };
                let Some(src_pixel) = ppc_read_pixmap_raw_pixel(memory, src_bits, src_x, src_y)
                else {
                    continue;
                };
                let Some(source_rgb) = ppc_pixmap_pixel_rgb(src_bits, src_pixel, src_clut.as_ref())
                else {
                    continue;
                };
                let Some(destination_pixel) =
                    ppc_read_pixmap_raw_pixel(memory, dst_bits, dst_x, dst_y)
                else {
                    continue;
                };
                let Some(destination_rgb) =
                    ppc_pixmap_pixel_rgb(dst_bits, destination_pixel, dst_clut.as_ref())
                else {
                    continue;
                };

                let Some(mask_pixel) = ppc_read_pixmap_raw_pixel(memory, mask_bits, mask_x, mask_y)
                else {
                    continue;
                };
                if mask_bits.depth == 1 {
                    // A one-bit mask uses the historical BitMap convention:
                    // a set (black) bit copies the source and a clear (white)
                    // bit leaves the destination unchanged.
                    if mask_pixel == 0 {
                        continue;
                    }
                    let source_for_destination =
                        ppc_rgb_to_pixmap_pixel(dst_bits, source_rgb, dst_clut.as_ref())?;
                    let pixel = if mode <= 7 {
                        ppc_deep_mask_boolean_pixel(
                            source_for_destination,
                            destination_pixel,
                            dst_bits.depth,
                            mode,
                        )
                    } else {
                        source_for_destination
                    };
                    writes.push((dst_x, dst_y, pixel));
                    continue;
                }

                let Some(mask_rgb) =
                    ppc_pixmap_pixel_rgb(mask_bits, mask_pixel, mask_clut.as_ref())
                else {
                    continue;
                };
                let source_for_blend = if mode <= 7 && mode != 0 {
                    let source_for_destination =
                        ppc_rgb_to_pixmap_pixel(dst_bits, source_rgb, dst_clut.as_ref())?;
                    let mode_pixel = ppc_deep_mask_boolean_pixel(
                        source_for_destination,
                        destination_pixel,
                        dst_bits.depth,
                        mode,
                    );
                    ppc_pixmap_pixel_rgb(dst_bits, mode_pixel, dst_clut.as_ref())?
                } else {
                    source_rgb
                };
                let blended_rgb =
                    ppc_blend_deep_mask_rgb(source_for_blend, destination_rgb, mask_rgb);
                let pixel = ppc_rgb_to_pixmap_pixel(dst_bits, blended_rgb, dst_clut.as_ref())?;
                writes.push((dst_x, dst_y, pixel));
            }
        }
        if writes.is_empty() {
            reason = "no-pixels";
            return None;
        }
        for (x, y, pixel) in writes {
            ppc_write_pixmap_raw_pixel(memory, dst_bits, x, y, pixel)?;
        }
        Some(())
    })();
    let copied = copied.is_some();
    if ppc_hle_trace_enabled() {
        if let Some((src, mask, dst, src_rect, mask_rect, dst_rect)) = trace_details {
            eprintln!(
                "[PPC-TRACE] {name} src=${src_bits_ptr:08X}[rb={} depth={} bounds=({},{},{},{})] mask=${mask_bits_ptr:08X}[rb={} depth={} bounds=({},{},{},{})] dst=${dst_bits_ptr:08X}[rb={} depth={} bounds=({},{},{},{})] srcRect={src_rect:?} maskRect={mask_rect:?} dstRect={dst_rect:?} mode={mode} maskRgn=${mask_rgn:08X} copied={copied} reason={reason}",
                src.row_bytes,
                src.depth,
                src.top,
                src.left,
                src.bottom,
                src.right,
                mask.row_bytes,
                mask.depth,
                mask.top,
                mask.left,
                mask.bottom,
                mask.right,
                dst.row_bytes,
                dst.depth,
                dst.top,
                dst.left,
                dst.bottom,
                dst.right,
            );
        } else {
            eprintln!(
                "[PPC-TRACE] {name} src=${src_bits_ptr:08X} mask=${mask_bits_ptr:08X} dst=${dst_bits_ptr:08X} mode={mode} maskRgn=${mask_rgn:08X} copied={copied} reason={reason}"
            );
        }
    }
    copied
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ppc_write_pixmap(
    memory: &mut PpcSectionMem,
    pixmap: u32,
    base_addr: u32,
    row_bytes: u32,
    top: i16,
    left: i16,
    bottom: i16,
    right: i16,
    depth: u32,
) -> Option<()> {
    memory.write_u32_be(pixmap, base_addr)?;
    memory.write_u16_be(pixmap + 4, (row_bytes as u16) | 0x8000)?;
    ppc_write_rect(memory, pixmap + 6, top, left, bottom, right)?;
    memory.write_u16_be(pixmap + 14, 0)?;
    memory.write_u16_be(pixmap + 16, 0)?;
    memory.write_u32_be(pixmap + 18, 0)?;
    memory.write_u32_be(pixmap + 22, 0x0048_0000)?;
    memory.write_u32_be(pixmap + 26, 0x0048_0000)?;
    let (pixel_type, component_count, component_size) = match depth {
        16 => (16, 3, 5),
        32 => (16, 3, 8),
        _ => (0, 1, depth),
    };
    memory.write_u16_be(pixmap + 30, pixel_type)?;
    memory.write_u16_be(pixmap + 32, depth as u16)?;
    memory.write_u16_be(pixmap + 34, component_count)?;
    memory.write_u16_be(pixmap + 36, component_size as u16)?;
    memory.write_u32_be(pixmap + 38, 0)?;
    memory.write_u32_be(pixmap + 42, 0)?;
    memory.write_u32_be(pixmap + 46, 0)?;
    Some(())
}

pub(crate) fn ppc_read_packed_bitmap_index(
    memory: &mut PpcSectionMem,
    base_addr: u32,
    row_bytes: u32,
    pixel_size: u16,
    bounds: (i16, i16, i16, i16),
    v: i16,
    h: i16,
) -> Option<u8> {
    let (top, left, bottom, right) = bounds;
    if base_addr == 0 || v < top || v >= bottom || h < left || h >= right {
        return None;
    }
    let y = u32::try_from(i32::from(v) - i32::from(top)).ok()?;
    let x = u32::try_from(i32::from(h) - i32::from(left)).ok()?;
    let row = base_addr.checked_add(y.checked_mul(row_bytes)?)?;
    match pixel_size {
        1 => {
            let byte = memory.read_u8(row.checked_add(x / 8)?)?;
            Some((byte >> (7 - (x & 7))) & 1)
        }
        2 => {
            let byte = memory.read_u8(row.checked_add(x / 4)?)?;
            Some((byte >> (6 - 2 * (x & 3))) & 3)
        }
        4 => {
            let byte = memory.read_u8(row.checked_add(x / 2)?)?;
            Some(if x & 1 == 0 { byte >> 4 } else { byte & 15 })
        }
        8 => memory.read_u8(row.checked_add(x)?),
        _ => None,
    }
}

/// Draws inside one text run until dropped; see `begin_detail_run`.
struct PpcDetailRun {
    slot: crate::memory::presentation::PresentationSlot,
    previous: u32,
}

impl PpcDetailRun {
    fn begin(memory: &mut PpcSectionMem) -> Self {
        let slot = memory.presentation();
        let previous = slot.begin_detail_run();
        Self { slot, previous }
    }
}

impl Drop for PpcDetailRun {
    fn drop(&mut self) {
        self.slot.end_detail_run(self.previous);
    }
}

/// Whether an indexed CopyBits may copy source pixels without colour mapping
/// because they are already indexes into the destination's device table.
///
/// Inside Macintosh Volume V (1986), p. V-135: the high ctFlags bit marks a
/// GDevice table, whose entries are indexed by position, so its pixels are
/// device indexes. GDevice and standard system tables always carry a nonzero
/// ctSeed. A table with seed 0 came straight from a 'clut' resource (Diablo
/// II's banner GWorld uses clut 3200, flagged as a device table); its colours
/// are unrelated to the screen, so QuickDraw colour-maps it like any other
/// image table (Imaging With QuickDraw (1994), pp. 4-56--4-57).
fn ppc_copy_bits_source_uses_device_indices(
    memory: &mut PpcSectionMem,
    src_ctable: u32,
    dst_ctable: Option<u32>,
) -> bool {
    let header = |memory: &mut PpcSectionMem, handle: u32| {
        let table = memory.read_u32_be(handle).filter(|table| *table != 0)?;
        Some((memory.read_u32_be(table)?, memory.read_u16_be(table + 4)?))
    };
    let Some((src_seed, flags)) = header(memory, src_ctable) else {
        return false;
    };
    if flags & 0x8000 == 0 {
        return false;
    }
    src_seed != 0
        || dst_ctable
            .and_then(|handle| header(memory, handle))
            .is_none_or(|(dst_seed, _)| dst_seed == 0)
}
