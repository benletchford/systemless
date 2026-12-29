//! PowerPC QuickDraw surface pixel rendering, color matching, and CLUT conversion.

use super::*;

pub(crate) fn ppc_live_gworld_ctable_handle(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    gworld: u32,
) -> Option<u32> {
    let record_port = ppc_screen_record_port(gworld);
    let record = gworlds.iter().find(|record| record.port == record_port)?;
    let is_color = gworld
        .checked_add(6)
        .and_then(|row_bytes| memory.read_u16_be(row_bytes))
        .map(|row_bytes| row_bytes & 0x8000 != 0);
    let live_pixmap = match is_color {
        Some(true) => gworld
            .checked_add(2)
            .and_then(|port_bits| memory.read_u32_be(port_bits))
            .and_then(|pixmap_handle| memory.read_u32_be(pixmap_handle)),
        Some(false) => {
            let port_bits = gworld.checked_add(2)?;
            if let Some(screen_pixmap) = ppc_screen_bitmap_pixmap(memory, port_bits) {
                Some(screen_pixmap)
            } else if ppc_read_pixmap_bits(memory, port_bits).is_some() {
                return None;
            } else {
                None
            }
        }
        None => None,
    };
    let pixmap = live_pixmap.or_else(|| (record.pixmap != 0).then_some(record.pixmap))?;
    let ctable_handle = memory
        .read_u32_be(pixmap.checked_add(42)?)
        .filter(|ctable_handle| *ctable_handle != 0)?;
    let depth = ppc_read_pixmap_bits(memory, pixmap).map_or(0, |bits| bits.depth);
    Some(
        ppc_device_ctable_for_device_indexed_pixmap(memory, ctable_handle, record, depth)
            .unwrap_or(ctable_handle),
    )
}

pub(crate) fn ppc_live_gworld_clut(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    gworld: u32,
    _screen_clut: &[[u16; 3]; 256],
    color_manager_clut: &[[u16; 3]; 256],
) -> [[u16; 3]; 256] {
    let Some(ctable_handle) = ppc_live_gworld_ctable_handle(memory, gworlds, gworld) else {
        return *color_manager_clut;
    };
    // Imaging With QuickDraw (1994), "Color Tables": RGB-to-pixel mapping is
    // performed through the destination PixMap's logical ColorTable. A display
    // driver cscSetEntries request may temporarily fade the physical CLUT
    // without replacing that table, so never substitute the host's hardware
    // palette here—even for a PixMap whose baseAddr is the main screen.
    ppc_read_ctable_clut(memory, ctable_handle, color_manager_clut).unwrap_or(*color_manager_clut)
}

pub(crate) fn ppc_front_buffer_8bpp_pixel_addr(
    front_buffer: PpcFrontBuffer,
    (x, y): (i32, i32),
) -> Option<u32> {
    if x < 0 || y < 0 || front_buffer.depth != 8 {
        return None;
    }
    let (x, y) = (x as u32, y as u32);
    if x >= front_buffer.width || y >= front_buffer.height || x >= front_buffer.row_bytes {
        return None;
    }
    front_buffer
        .base_addr
        .checked_add(y.checked_mul(front_buffer.row_bytes)?)?
        .checked_add(x)
}

#[cfg(test)]
pub(crate) fn ppc_rgb_color_to_8bpp_index(color: PpcRgbColor) -> u8 {
    ppc_rgb_color_to_8bpp_index_in_clut(color, &TrapDispatcher::standard_mac_8bpp_clut())
}

#[cfg(test)]
pub(crate) fn ppc_rgb_color_to_8bpp_index_in_clut(
    color: PpcRgbColor,
    clut: &[[u16; 3]; 256],
) -> u8 {
    ppc_rgb555_to_clut_index(ppc_rgb_color_to_rgb555(color), clut)
}

pub(crate) fn ppc_indexed_depth_entry_count(depth: u32) -> Option<usize> {
    matches!(depth, 1 | 2 | 4 | 8).then(|| 1usize << depth)
}

pub(crate) fn ppc_rgb_color_to_index_in_clut(
    color: PpcRgbColor,
    clut: &[[u16; 3]; 256],
    entry_count: usize,
) -> u8 {
    ppc_rgb_color_to_valid_index_in_clut(color, clut, &[true; 256], entry_count).unwrap_or(0)
}

pub(crate) fn ppc_rgb_color_to_valid_index_in_clut(
    color: PpcRgbColor,
    clut: &[[u16; 3]; 256],
    valid: &[bool; 256],
    entry_count: usize,
) -> Option<u8> {
    let entry_count = entry_count.min(clut.len());
    // QuickDraw's inverse tables reserve exact black and white for the last
    // and first CLUT entries when those entries hold them, rather than
    // picking an arbitrary duplicate. A fade to black with SetEntries
    // collapses every entry to black; black drawn then must stay on the last
    // entry, or it turns white once the palette fades back in.
    // Imaging With QuickDraw (1994), p. 4-82; MakeITable in
    // references/executor/src/quickdraw/qColorMgr.cpp.
    let rgb = [color.red, color.green, color.blue];
    if let Some(terminal) = entry_count.checked_sub(1) {
        if rgb == [0; 3] && valid[terminal] && clut[terminal] == [0; 3] {
            return Some(terminal as u8);
        }
        if rgb == [u16::MAX; 3] && valid[0] && clut[0] == [u16::MAX; 3] {
            return Some(0);
        }
    }
    let target = ppc_rgb_color_to_rgb555(color);
    let target_r = i64::from((target >> 10) & 0x1f);
    let target_g = i64::from((target >> 5) & 0x1f);
    let target_b = i64::from(target & 0x1f);
    clut.iter()
        .take(entry_count)
        .enumerate()
        .filter(|(index, _)| valid[*index])
        .min_by_key(|(_, [red, green, blue])| {
            let red = i64::from(*red >> 11);
            let green = i64::from(*green >> 11);
            let blue = i64::from(*blue >> 11);
            (red - target_r).pow(2) + (green - target_g).pow(2) + (blue - target_b).pow(2)
        })
        .map(|(index, _)| index as u8)
}

pub(crate) fn ppc_quickdraw_surface_color_pixel(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    color: PpcRgbColor,
) -> Option<u16> {
    match surface.front_buffer.depth {
        depth @ (1 | 2 | 4 | 8) => {
            // Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-81--4-82:
            // Color2Index maps an RGBColor through the destination GDevice's
            // inverse table. For an offscreen PixMap, its own ColorTable is the
            // destination palette, so RGB QuickDraw primitives must not assume
            // the canonical system palette.
            // The same volume, pp. 4-14--4-16 and 4-46--4-47, defines indexed
            // pixel values at 1, 2, 4, and 8 bits. Match only the entries that
            // the destination pixel can represent; matching all 256 and then
            // truncating would select a different color and corrupt its index.
            let clut = ppc_quickdraw_surface_clut(memory, surface, depth);
            Some(u16::from(ppc_rgb_color_to_index_in_clut(
                color,
                &clut,
                ppc_indexed_depth_entry_count(depth)?,
            )))
        }
        16 => Some(ppc_rgb_color_to_rgb555(color)),
        _ => None,
    }
}

/// The colour table RGB colours are matched against on an indexed surface:
/// its own table, or the standard table for `depth`.
#[inline(always)]
pub(crate) fn ppc_quickdraw_surface_clut(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    depth: u32,
) -> [[u16; 3]; 256] {
    let fallback = TrapDispatcher::standard_mac_indexed_clut(depth as u16)
        .map(|(clut, _)| clut)
        .unwrap_or_else(TrapDispatcher::standard_mac_8bpp_clut);
    surface
        .ctable_handle
        .and_then(|handle| ppc_read_ctable_clut(memory, handle, &fallback))
        .unwrap_or(fallback)
}

/// The foreground and background pixels of a two-colour pattern draw, each
/// resolved as [`ppc_quickdraw_surface_fore_pixel`] does, but reading the
/// surface's colour table at most once. A colour passed as `None` (the
/// pattern has no bits of it) is not resolved and comes back as 0.
pub(crate) fn ppc_quickdraw_surface_pattern_pixels(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    fore: Option<(PpcRgbColor, Option<u8>)>,
    back: Option<(PpcRgbColor, Option<u8>)>,
) -> Option<(u16, u16)> {
    let depth = surface.front_buffer.depth;
    let Some(entry_count) = ppc_indexed_depth_entry_count(depth) else {
        let direct = |color: Option<(PpcRgbColor, Option<u8>)>| {
            color.map_or(0, |(color, _)| ppc_rgb_color_to_rgb555(color))
        };
        return (depth == 16).then(|| (direct(fore), direct(back)));
    };
    let mut clut = None;
    let mut resolve = |color: Option<(PpcRgbColor, Option<u8>)>| {
        let Some((color, explicit_index)) = color else {
            return 0;
        };
        if let Some(index) = explicit_index {
            return u16::from(index) & (entry_count as u16 - 1);
        }
        let clut = clut.get_or_insert_with(|| ppc_quickdraw_surface_clut(memory, surface, depth));
        u16::from(ppc_rgb_color_to_index_in_clut(color, clut, entry_count))
    };
    let fore = resolve(fore);
    let back = resolve(back);
    Some((fore, back))
}

pub(crate) fn ppc_quickdraw_surface_fore_pixel(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
) -> Option<u16> {
    if let Some(entry_count) = ppc_indexed_depth_entry_count(surface.front_buffer.depth) {
        if let Some(index) = explicit_index {
            return Some(u16::from(index) & (entry_count as u16 - 1));
        }
    }
    ppc_quickdraw_surface_color_pixel(memory, surface, color)
}

pub(crate) fn ppc_quickdraw_write_pixel(
    memory: &mut PpcSectionMem,
    front_buffer: PpcFrontBuffer,
    point: (i32, i32),
    color: PpcRgbColor,
) -> bool {
    match front_buffer.depth {
        depth @ (1 | 2 | 4 | 8) => {
            let fallback = TrapDispatcher::standard_mac_indexed_clut(depth as u16)
                .map(|(clut, _)| clut)
                .unwrap_or_else(TrapDispatcher::standard_mac_8bpp_clut);
            let clut = if front_buffer.base_addr == PPC_MAIN_SCREEN_BASE {
                ppc_read_ctable_clut(memory, PPC_MAIN_CTABLE_HANDLE, &fallback).unwrap_or(fallback)
            } else {
                fallback
            };
            let pixel = ppc_rgb_color_to_index_in_clut(
                color,
                &clut,
                ppc_indexed_depth_entry_count(depth).unwrap_or(1),
            );
            ppc_quickdraw_write_raw_pixel(memory, front_buffer, point, u16::from(pixel))
        }
        16 => {
            ppc_q3_write_software_pixel(memory, front_buffer, point, ppc_rgb_color_to_rgb555(color))
        }
        _ => false,
    }
}

pub(crate) fn ppc_quickdraw_read_pixel(
    memory: &mut PpcSectionMem,
    front_buffer: PpcFrontBuffer,
    point: (i32, i32),
) -> Option<u16> {
    match front_buffer.depth {
        depth @ (1 | 2 | 4) => {
            let (x, y) = point;
            let x = u32::try_from(x).ok()?;
            let y = u32::try_from(y).ok()?;
            if x >= front_buffer.width || y >= front_buffer.height {
                return None;
            }
            let pixels_per_byte = 8 / depth;
            let byte_offset = x / pixels_per_byte;
            if byte_offset >= front_buffer.row_bytes {
                return None;
            }
            let byte = memory.read_u8(
                front_buffer
                    .base_addr
                    .checked_add(y.checked_mul(front_buffer.row_bytes)?)?
                    .checked_add(byte_offset)?,
            )?;
            let shift = 8 - depth - (x % pixels_per_byte) * depth;
            let mask = (1u8 << depth) - 1;
            Some(u16::from((byte >> shift) & mask))
        }
        8 => memory
            .read_u8(ppc_front_buffer_8bpp_pixel_addr(front_buffer, point)?)
            .map(u16::from),
        16 => ppc_q3_read_software_pixel(memory, front_buffer, point),
        _ => None,
    }
}

pub(crate) fn ppc_quickdraw_write_raw_pixel(
    memory: &mut PpcSectionMem,
    front_buffer: PpcFrontBuffer,
    point: (i32, i32),
    value: u16,
) -> bool {
    match front_buffer.depth {
        depth @ (1 | 2 | 4) => {
            let (x, y) = point;
            let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
                return false;
            };
            if x >= front_buffer.width || y >= front_buffer.height {
                return false;
            }
            let Some(row_offset) = y.checked_mul(front_buffer.row_bytes) else {
                return false;
            };
            let pixels_per_byte = 8 / depth;
            let byte_offset = x / pixels_per_byte;
            if byte_offset >= front_buffer.row_bytes {
                return false;
            }
            let Some(addr) = front_buffer
                .base_addr
                .checked_add(row_offset)
                .and_then(|row| row.checked_add(byte_offset))
            else {
                return false;
            };
            let Some(byte) = memory.read_u8(addr) else {
                return false;
            };
            let shift = 8 - depth - (x % pixels_per_byte) * depth;
            let value_mask = (1u8 << depth) - 1;
            let pixel_mask = value_mask << shift;
            let packed = ((value as u8) & value_mask) << shift;
            memory
                .write_u8(addr, (byte & !pixel_mask) | packed)
                .is_some()
        }
        8 => {
            let Some(addr) = ppc_front_buffer_8bpp_pixel_addr(front_buffer, point) else {
                return false;
            };
            memory.write_u8(addr, value as u8).is_some()
        }
        16 => ppc_q3_write_software_pixel(memory, front_buffer, point, value),
        _ => false,
    }
}

pub(crate) fn ppc_zero_guest_bytes(memory: &mut PpcSectionMem, addr: u32, len: u32) -> bool {
    if addr == 0 || !ppc_memory_can_write_bytes(memory, addr, len) {
        return false;
    }
    for offset in 0..len {
        if memory.write_u8(addr + offset, 0).is_none() {
            return false;
        }
    }
    true
}

pub(crate) fn ppc_front_buffer_for_gworld(
    gworlds: &[PpcGWorldRecord],
    gworld: u32,
) -> Option<PpcFrontBuffer> {
    gworlds
        .iter()
        .find(|record| record.port == gworld)
        .map(|record| PpcFrontBuffer {
            base_addr: record.base_addr,
            row_bytes: record.row_bytes,
            width: record.width,
            height: record.height,
            depth: record.depth,
        })
}

pub(crate) fn ppc_live_front_buffer_for_gworld(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    gworld: u32,
) -> Option<PpcFrontBuffer> {
    ppc_live_quickdraw_surface(memory, gworlds, gworld).map(|surface| surface.front_buffer)
}

/// The live colour table of `gdevice` when `ctable_handle` is a device
/// table (ctFlags high bit) for a PixMap of the device's indexed depth.
///
/// Such a PixMap's pixel values are device indices, and Color QuickDraw
/// matches RGB colours through the current GDevice's inverse table rather
/// than the port's pmTable. Imaging With QuickDraw (1994), pp. 4-81--4-82;
/// Inside Macintosh Volume V (1986), p. V-135. Escape Velocity copies the
/// screen's table with HandToHand while the screen is faded to black, then
/// draws its main menu into a CGrafPort using that copy after fading back
/// in; matching against the stale all-black copy loses every colour.
///
/// A GWorld made by NewGWorld without `noNewDevice` is drawn through its own
/// private GDevice, whose table is the GWorld's pmTable (Imaging With
/// QuickDraw (1994), pp. 6-16--6-20). Its device-flagged table therefore
/// stays authoritative: ShadowWraith draws its menu art into such GWorlds
/// with a 'clut' resource while the screen still shows the previous scene.
fn ppc_device_ctable_for_device_indexed_pixmap(
    memory: &mut PpcSectionMem,
    ctable_handle: u32,
    record: &PpcGWorldRecord,
    depth: u32,
) -> Option<u32> {
    let gdevice = record.gdevice;
    if !matches!(depth, 1 | 2 | 4 | 8) || gdevice == 0 || record.private_gdevice {
        return None;
    }
    let table = memory.read_u32_be(ctable_handle)?;
    if memory.read_u16_be(table.checked_add(4)?)? & 0x8000 == 0 {
        return None;
    }
    let device_ctable = ppc_gdevice_ctable_handle(memory, gdevice)?;
    if device_ctable == ctable_handle {
        return None;
    }
    let device = memory.read_u32_be(gdevice)?;
    let device_pixmap_handle = memory.read_u32_be(device.checked_add(22)?)?;
    let device_pixmap = memory.read_u32_be(device_pixmap_handle)?;
    (ppc_read_pixmap_bits(memory, device_pixmap)?.depth == depth).then_some(device_ctable)
}

pub(crate) fn ppc_live_quickdraw_surface(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    gworld: u32,
) -> Option<PpcQuickDrawSurface> {
    ppc_live_quickdraw_surface_with(memory, gworlds, gworld, true)
}

/// The live surface's pixels and origin, without its color table. Its
/// `ctable_handle` is the PixMap's own pmTable, not the device table a
/// device-indexed PixMap draws through; use this only when the table is
/// not read.
pub(crate) fn ppc_live_quickdraw_surface_pixels(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    gworld: u32,
) -> Option<PpcQuickDrawSurface> {
    ppc_live_quickdraw_surface_with(memory, gworlds, gworld, false)
}

fn ppc_live_quickdraw_surface_with(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    gworld: u32,
    device_ctable: bool,
) -> Option<PpcQuickDrawSurface> {
    let record = gworlds.iter().find(|record| record.port == gworld);
    // Color QuickDraw permits callers to replace a CGrafPort's portPixMap
    // after OpenCPort. Resolve that live Handle on every drawing operation;
    // the host-side GWorld record describes the port at creation time only.
    // A monochrome GrafPort embeds a BitMap at portBits instead.
    let live_bits = gworld.checked_add(6).and_then(|row_bytes| {
        let is_color = memory.read_u16_be(row_bytes)? & 0x8000 != 0;
        let port_bits = gworld.checked_add(2)?;
        if is_color {
            let pixmap_handle = memory.read_u32_be(port_bits)?;
            let pixmap = memory.read_u32_be(pixmap_handle)?;
            let bits = ppc_read_pixmap_bits(memory, pixmap)?;
            let ctable_handle = pixmap
                .checked_add(42)
                .and_then(|pm_table| memory.read_u32_be(pm_table))
                .filter(|handle| *handle != 0);
            let ctable_handle = ctable_handle.map(|handle| {
                record
                    .filter(|_| device_ctable)
                    .and_then(|record| {
                        ppc_device_ctable_for_device_indexed_pixmap(
                            memory, handle, record, bits.depth,
                        )
                    })
                    .unwrap_or(handle)
            });
            Some((bits, ctable_handle))
        } else {
            // Inside Macintosh: Imaging With QuickDraw (1994), pp. 2-38--2-40
            // and 4-5: a basic GrafPort opened with OpenPort starts with
            // screenBits in portBits, and when portBits addresses the screen
            // Color QuickDraw draws through the screen's PixMap and ColorTable
            // at the screen's pixel depth.
            let raw_bits = ppc_read_pixmap_bits(memory, port_bits)?;
            let mut bits = ppc_screen_bitmap_as_screen_pixmap(memory, port_bits, raw_bits);
            let ctable_handle = ppc_screen_bitmap_pixmap(memory, port_bits)
                .and_then(|pixmap| pixmap.checked_add(42))
                .and_then(|pm_table| memory.read_u32_be(pm_table))
                .filter(|handle| *handle != 0)
                .map(|handle| {
                    record
                        .filter(|_| device_ctable)
                        .and_then(|record| {
                            ppc_device_ctable_for_device_indexed_pixmap(
                                memory, handle, record, bits.depth,
                            )
                        })
                        .unwrap_or(handle)
                });
            let row_capacity = bits.row_bytes.checked_mul(8)?.checked_div(bits.depth)?;
            if bits.width > row_capacity {
                // Basic GrafPorts commonly start as a copy of screenBits and
                // are then converted to an offscreen port by replacing only
                // baseAddr/rowBytes and portRect. In that idiom the copied
                // BitMap.bounds can remain screen-sized even though portRect
                // and rowBytes describe the actual backing store. QuickDraw
                // clips drawing to portRect; recover that live extent when
                // the stale bounds cannot possibly fit in one bitmap row.
                // Imaging With QuickDraw (1994), pp. 2-38--2-40, 2-46.
                let (top, left, bottom, right) = ppc_read_rect(memory, gworld + 16)?;
                let (width, height) = ppc_rect_dimensions(top, left, bottom, right);
                if width == 0 || height == 0 || width > row_capacity {
                    return None;
                }
                bits.top = top;
                bits.left = left;
                bits.bottom = bottom;
                bits.right = right;
                bits.width = width;
                bits.height = height;
            }
            Some((bits, ctable_handle))
        }
    });
    live_bits
        .map(|(bits, ctable_handle)| PpcQuickDrawSurface {
            front_buffer: PpcFrontBuffer {
                base_addr: bits.base_addr,
                row_bytes: bits.row_bytes,
                width: bits.width,
                height: bits.height,
                depth: bits.depth,
            },
            top: bits.top,
            left: bits.left,
            ctable_handle,
        })
        .or_else(|| {
            let record = record?;
            let ctable_handle = (record.pixmap != 0)
                .then_some(record.pixmap)
                .and_then(|pixmap| pixmap.checked_add(42))
                .and_then(|pm_table| memory.read_u32_be(pm_table))
                .filter(|handle| *handle != 0);
            Some(PpcQuickDrawSurface {
                front_buffer: PpcFrontBuffer {
                    base_addr: record.base_addr,
                    row_bytes: record.row_bytes,
                    width: record.width,
                    height: record.height,
                    depth: record.depth,
                },
                top: 0,
                left: 0,
                ctable_handle,
            })
        })
}

pub(crate) fn ppc_write_rect(
    memory: &mut PpcSectionMem,
    rect_ptr: u32,
    top: i16,
    left: i16,
    bottom: i16,
    right: i16,
) -> Option<()> {
    let mut bytes = [0u8; 8];
    bytes[0..2].copy_from_slice(&(top as u16).to_be_bytes());
    bytes[2..4].copy_from_slice(&(left as u16).to_be_bytes());
    bytes[4..6].copy_from_slice(&(bottom as u16).to_be_bytes());
    bytes[6..8].copy_from_slice(&(right as u16).to_be_bytes());
    memory.write_bytes(rect_ptr, &bytes)
}

pub(crate) fn ppc_read_rect(
    memory: &mut PpcSectionMem,
    rect_ptr: u32,
) -> Option<(i16, i16, i16, i16)> {
    let mut bytes = [0u8; 8];
    memory.read_bytes_into(rect_ptr, &mut bytes)?;
    let top = i16::from_be_bytes([bytes[0], bytes[1]]);
    let left = i16::from_be_bytes([bytes[2], bytes[3]]);
    let bottom = i16::from_be_bytes([bytes[4], bytes[5]]);
    let right = i16::from_be_bytes([bytes[6], bytes[7]]);
    Some((top, left, bottom, right))
}
