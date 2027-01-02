//! PowerPC QuickDraw regions, polygons, and coordinate transformations.

use super::graphics::*;
use super::*;
use crate::quickdraw::raster::region_rows;

pub(crate) fn ppc_port_bounds_rect_addr(memory: &mut PpcSectionMem, port: u32) -> Option<u32> {
    if port == 0 {
        return None;
    }
    let is_color = memory.read_u16_be(port.checked_add(6)?)? & 0x8000 != 0;
    if is_color {
        let pixmap_handle = memory.read_u32_be(port.checked_add(2)?)?;
        let pixmap = memory.read_u32_be(pixmap_handle)?;
        pixmap.checked_add(6)
    } else {
        port.checked_add(8)
    }
}

pub(super) fn ppc_transform_port_point(
    memory: &mut PpcSectionMem,
    port: u32,
    point_ptr: u32,
    local_to_global: bool,
) -> Option<()> {
    if port == 0 || point_ptr == 0 {
        return None;
    }
    let bounds_addr = ppc_port_bounds_rect_addr(memory, port)?;
    let origin = memory.read_u32_be(bounds_addr)?;
    let pixel_top = (origin >> 16) as i16;
    let pixel_left = origin as i16;
    let point = memory.read_u32_be(point_ptr)?;
    let v = (point >> 16) as i16;
    let h = point as i16;
    let (v, h) = if local_to_global {
        (v.wrapping_sub(pixel_top), h.wrapping_sub(pixel_left))
    } else {
        (v.wrapping_add(pixel_top), h.wrapping_add(pixel_left))
    };

    // Inside Macintosh: Imaging With QuickDraw (1994), Basic QuickDraw
    // pp. 2-9–2-10 and 2-51–2-52: the boundary rectangle's upper-left
    // coordinates are subtracted from a local point to convert it to global.
    let packed = (u32::from(v as u16) << 16) | u32::from(h as u16);
    memory.write_u32_be(point_ptr, packed)?;
    Some(())
}

pub(super) fn ppc_set_port_origin(memory: &mut PpcSectionMem, port: u32, h: i16, v: i16) -> Option<()> {
    let bounds_addr = ppc_port_bounds_rect_addr(memory, port)?;
    let (pixel_top, pixel_left, pixel_bottom, pixel_right) = ppc_read_rect(memory, bounds_addr)?;
    let (port_top, port_left, port_bottom, port_right) =
        ppc_read_rect(memory, port.checked_add(16)?)?;
    let vertical_delta = v.wrapping_sub(port_top);
    let horizontal_delta = h.wrapping_sub(port_left);
    ppc_write_rect(
        memory,
        bounds_addr,
        pixel_top.wrapping_add(vertical_delta),
        pixel_left.wrapping_add(horizontal_delta),
        pixel_bottom.wrapping_add(vertical_delta),
        pixel_right.wrapping_add(horizontal_delta),
    )?;

    let port_height = port_bottom.wrapping_sub(port_top);
    let port_width = port_right.wrapping_sub(port_left);
    // Inside Macintosh: Imaging With QuickDraw (1994), Basic QuickDraw
    // p. 2-45: SetOrigin redefines the local coordinates of the portRect
    // without moving the underlying pixels or clipping region.
    ppc_write_rect(
        memory,
        port + 16,
        v,
        h,
        v.wrapping_add(port_height),
        h.wrapping_add(port_width),
    )?;
    // Imaging With QuickDraw (1994), p. 2-45: SetOrigin preserves the
    // visible region's position on screen while leaving clipRgn in its old
    // local coordinates. Move visRgn with the port's coordinate system.
    let vis_rgn = memory.read_u32_be(port + PPC_CGRAF_PORT_VIS_RGN_OFFSET)?;
    if vis_rgn != 0
        && ppc_offset_rgn(
            memory,
            vis_rgn,
            horizontal_delta,
            vertical_delta,
        ) != PPC_NO_ERR
    {
        return None;
    }
    Some(())
}

pub(super) fn ppc_open_region_include_point(startup: &mut PpcToolboxStartupState, h: i16, v: i16) {
    startup.open_region_bounds = Some(match startup.open_region_bounds {
        Some((top, left, bottom, right)) => (top.min(v), left.min(h), bottom.max(v), right.max(h)),
        None => (v, h, v, h),
    });
}

pub(super) fn ppc_open_picture_commands(
    startup: &mut PpcToolboxStartupState,
    current_gworld: u32,
) -> Option<&mut Vec<u8>> {
    startup
        .open_picture
        .as_mut()
        .filter(|(_, port, _, _)| *port == current_gworld)
        .map(|(_, _, _, commands)| commands)
}

pub(super) fn ppc_open_region_include_rows(
    startup: &mut PpcToolboxStartupState,
    rows_top: i16,
    rows: Vec<Vec<i16>>,
) {
    let Some(first) = rows.iter().position(|row| !row.is_empty()) else {
        return;
    };
    let Some(last) = rows.iter().rposition(|row| !row.is_empty()) else {
        return;
    };
    let shape_top = i32::from(rows_top) + first as i32;
    let shape_bottom = i32::from(rows_top) + last as i32 + 1;
    let (Ok(shape_top), Ok(shape_bottom)) = (i16::try_from(shape_top), i16::try_from(shape_bottom))
    else {
        return;
    };
    let shape_left = rows
        .iter()
        .filter_map(|row| row.first().copied())
        .min()
        .unwrap_or(0);
    let shape_right = rows
        .iter()
        .filter_map(|row| row.last().copied())
        .max()
        .unwrap_or(0);
    startup.open_region_bounds = Some(match startup.open_region_bounds {
        Some((top, left, bottom, right)) => (
            top.min(shape_top),
            left.min(shape_left),
            bottom.max(shape_bottom),
            right.max(shape_right),
        ),
        None => (shape_top, shape_left, shape_bottom, shape_right),
    });

    let (combined_top, combined_bottom) = startup
        .open_region_rows
        .as_ref()
        .map(|(top, existing)| {
            (
                (*top).min(rows_top),
                (i32::from(*top) + existing.len() as i32)
                    .max(i32::from(rows_top) + rows.len() as i32),
            )
        })
        .unwrap_or((rows_top, i32::from(rows_top) + rows.len() as i32));
    let Ok(combined_bottom) = i16::try_from(combined_bottom) else {
        return;
    };
    let Ok(combined_height) = usize::try_from(i32::from(combined_bottom) - i32::from(combined_top))
    else {
        return;
    };
    let previous = startup.open_region_rows.take();
    let mut combined = Vec::with_capacity(combined_height);
    for row_offset in 0..combined_height {
        let y = i32::from(combined_top) + row_offset as i32;
        let existing_row = previous
            .as_ref()
            .and_then(|(top, existing)| {
                usize::try_from(y - i32::from(*top))
                    .ok()
                    .and_then(|index| existing.get(index))
            })
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let new_row = usize::try_from(y - i32::from(rows_top))
            .ok()
            .and_then(|index| rows.get(index))
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        combined.push(ppc_region_combine_rows(
            existing_row,
            new_row,
            PpcRegionBooleanOp::Xor,
        ));
    }
    startup.open_region_rows = Some((combined_top, combined));
}

pub(super) fn ppc_open_region_include_rect(
    startup: &mut PpcToolboxStartupState,
    memory: &mut PpcSectionMem,
    rect_ptr: u32,
) {
    let Some((rect_top, rect_left, rect_bottom, rect_right)) = ppc_read_rect(memory, rect_ptr)
    else {
        return;
    };
    let Ok(height) = usize::try_from(i32::from(rect_bottom) - i32::from(rect_top)) else {
        return;
    };
    ppc_open_region_include_rows(startup, rect_top, vec![vec![rect_left, rect_right]; height]);
}

pub(super) fn ppc_open_region_include_region(
    startup: &mut PpcToolboxStartupState,
    memory: &mut PpcSectionMem,
    region_handle: u32,
) {
    // Inside Macintosh: Imaging With QuickDraw, pp. 3-87–3-89: while a
    // region is open, drawing commands contribute to its collected outline.
    let Some(storage) = ppc_region_storage(memory, region_handle) else {
        return;
    };
    let Some((rect_top, _, rect_bottom, _)) = ppc_region_storage_bbox(&storage) else {
        return;
    };
    let Some(rows) = ppc_region_rows_for_band(&storage, rect_top, rect_bottom) else {
        return;
    };
    ppc_open_region_include_rows(startup, rect_top, rows);
}

pub(super) fn ppc_open_region_include_polygon(
    startup: &mut PpcToolboxStartupState,
    memory: &mut PpcSectionMem,
    polygon_handle: u32,
) {
    // Inside Macintosh: Imaging With QuickDraw, p. 3-82: framing a polygon
    // while a region is open adds the polygon outline to that region.
    let Some(ptr) = memory.read_u32_be(polygon_handle) else {
        return;
    };
    let Some((rect_top, rect_left, rect_bottom, rect_right)) = ppc_read_rect(memory, ptr + 2)
    else {
        return;
    };
    startup.open_region_bounds = Some(match startup.open_region_bounds {
        Some((top, left, bottom, right)) => (
            top.min(rect_top),
            left.min(rect_left),
            bottom.max(rect_bottom),
            right.max(rect_right),
        ),
        None => (rect_top, rect_left, rect_bottom, rect_right),
    });
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_open_rgn(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    current_gworld: u32,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    mut legacy_handle_states: Option<&mut Vec<PpcHandleStateRecord>>,
    startup: &mut PpcToolboxStartupState,
) {
    if startup.open_region_save_handle != 0 {
        let _ = ppc_allocator_view_dispose_handle(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            legacy_handle_states.as_deref_mut(),
            startup.open_region_save_handle,
        );
    }
    let save_handle = ppc_allocator_view_new_rgn(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
    );
    if save_handle == 0 {
        startup.open_region_port = 0;
        startup.open_region_save_handle = 0;
        startup.open_region_bounds = None;
        startup.open_region_rows = None;
        return;
    }
    startup.open_region_port = current_gworld;
    startup.open_region_save_handle = save_handle;
    startup.open_region_bounds = None;
    startup.open_region_rows = None;

    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 3-88--3-89:
    // OpenRgn installs temporary rgnSave state in the current port and calls
    // HidePen so collected outlines are not also drawn to the screen.
    if current_gworld != 0 {
        let _ = memory.write_u32_be(
            current_gworld.wrapping_add(PPC_CGRAF_PORT_RGN_SAVE_OFFSET),
            save_handle,
        );
        if let Some(pn_vis) = memory
            .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_VIS_OFFSET))
            .map(|value| value as i16)
        {
            let _ = memory.write_u16_be(
                current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_VIS_OFFSET),
                pn_vis.saturating_sub(1) as u16,
            );
        }
    }
    *last_mem_error = PPC_NO_ERR;
}

pub(super) fn ppc_close_rgn(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    destination: u32,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    mut legacy_handle_states: Option<&mut Vec<PpcHandleStateRecord>>,
    startup: &mut PpcToolboxStartupState,
) {
    *last_mem_error = if let Some((top, rows)) = startup.open_region_rows.take() {
        ppc_region_storage_from_rows(top, &rows).map_or(PPC_PARAM_ERR, |storage| {
            ppc_write_region_storage(
                allocator.as_deref_mut(),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                destination,
                &storage,
            )
        })
    } else {
        match startup.open_region_bounds {
            Some((top, left, bottom, right)) if bottom > top && right > left => {
                if ppc_write_rgn_bbox(memory, destination, top, left, bottom, right).is_some() {
                    PPC_NO_ERR
                } else {
                    PPC_PARAM_ERR
                }
            }
            _ => {
                if ppc_set_empty_rgn(memory, destination).is_some() {
                    PPC_NO_ERR
                } else {
                    PPC_PARAM_ERR
                }
            }
        }
    };

    let port = startup.open_region_port;
    if port != 0 {
        let _ = memory.write_u32_be(port.wrapping_add(PPC_CGRAF_PORT_RGN_SAVE_OFFSET), 0);
        if let Some(pn_vis) = memory
            .read_u16_be(port.wrapping_add(PPC_CGRAF_PORT_PN_VIS_OFFSET))
            .map(|value| value as i16)
        {
            let _ = memory.write_u16_be(
                port.wrapping_add(PPC_CGRAF_PORT_PN_VIS_OFFSET),
                pn_vis.saturating_add(1) as u16,
            );
        }
    }
    if startup.open_region_save_handle != 0 {
        let _ = ppc_allocator_view_dispose_handle(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            legacy_handle_states.as_deref_mut(),
            startup.open_region_save_handle,
        );
    }
    startup.open_region_port = 0;
    startup.open_region_save_handle = 0;
    startup.open_region_bounds = None;
    startup.open_region_rows = None;
}

pub(super) fn ppc_bitmap_to_region(
    cpu: &PpcCpu,
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
) -> i16 {
    let region_handle = cpu.gpr[3];
    let bitmap = cpu.gpr[4];
    if ppc_rgn_ptr(memory, region_handle).is_none() || bitmap == 0 {
        return PPC_PARAM_ERR;
    }
    let (Some(base_addr), Some(raw_row_bytes), Some(bounds)) = (
        memory.read_u32_be(bitmap),
        memory.read_u16_be(bitmap + 4),
        ppc_read_rect(memory, bitmap + 6),
    ) else {
        return PPC_PARAM_ERR;
    };
    let row_bytes = u32::from(raw_row_bytes & 0x3fff);
    let pixel_size = if raw_row_bytes & 0x8000 != 0 {
        memory.read_u16_be(bitmap + 32).unwrap_or(0)
    } else {
        1
    };
    if pixel_size != 1 {
        return PPC_PIXMAP_TOO_DEEP_ERR;
    }
    let (top, left, bottom, right) = bounds;
    if bottom <= top || right <= left || row_bytes == 0 {
        return if ppc_set_empty_rgn(memory, region_handle).is_some() {
            PPC_NO_ERR
        } else {
            PPC_PARAM_ERR
        };
    }

    let mut rows = Vec::with_capacity((i32::from(bottom) - i32::from(top)) as usize);
    for v in top..bottom {
        let mut endpoints = Vec::new();
        let mut in_run = false;
        for h in left..right {
            let inked = ppc_read_packed_bitmap_index(memory, base_addr, row_bytes, 1, bounds, v, h)
                == Some(1);
            if inked != in_run {
                endpoints.push(h);
                in_run = inked;
            }
        }
        if in_run {
            endpoints.push(right);
        }
        rows.push(endpoints);
    }
    let Some(storage) = ppc_region_storage_from_rows(top, &rows) else {
        return PPC_RGN_TOO_BIG_ERR;
    };
    if storage.len() > usize::from(u16::MAX) {
        return PPC_RGN_TOO_BIG_ERR;
    }
    let result = ppc_write_region_storage(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        region_handle,
        &storage,
    );
    if ppc_hle_trace_enabled() {
        eprintln!(
            "[PPC-TRACE] BitMapToRegion bitmap=${:08X} base=${:08X} row_bytes={} bounds=({}, {}, {}, {}) region=${:08X} size={} result={}",
            bitmap,
            base_addr,
            row_bytes,
            top,
            left,
            bottom,
            right,
            region_handle,
            storage.len(),
            result
        );
    }
    result
}

#[cfg(test)]
pub(super) fn ppc_new_rgn(
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
) -> u32 {
    let handle = ppc_alloc_handle(memory, heap_cursor, heap_limit, handles, 10, true);
    if handle == 0 {
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    }
    if ppc_set_empty_rgn(memory, handle).is_none() {
        *last_mem_error = PPC_PARAM_ERR;
        return 0;
    }
    *last_mem_error = PPC_NO_ERR;
    handle
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_process_new_rgn(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
) -> u32 {
    let handle = ppc_process_alloc_handle(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        10,
        true,
    );
    if handle == 0 {
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    }
    if ppc_set_empty_rgn(memory, handle).is_none() {
        *last_mem_error = PPC_PARAM_ERR;
        return 0;
    }
    *last_mem_error = PPC_NO_ERR;
    handle
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_allocator_view_new_rgn(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
) -> u32 {
    let handle = ppc_allocator_view_allocate_handle(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        10,
        true,
    );
    if handle == 0 {
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    }
    if ppc_set_empty_rgn(memory, handle).is_none() {
        *last_mem_error = PPC_PARAM_ERR;
        return 0;
    }
    *last_mem_error = PPC_NO_ERR;
    handle
}

pub(super) fn ppc_clip_rect(
    cpu: &PpcCpu,
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    current_gworld: u32,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
) {
    // Inside Macintosh: Imaging With QuickDraw (1994), p. 2-42: ClipRect
    // replaces the current port's clipping-region contents while retaining
    // the region handle itself.
    let Some((top, left, bottom, right)) = ppc_read_rect(memory, cpu.gpr[3]) else {
        *last_mem_error = PPC_PARAM_ERR;
        return;
    };
    let Some(clip_addr) = current_gworld.checked_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET) else {
        *last_mem_error = PPC_PARAM_ERR;
        return;
    };
    let mut clip_rgn = memory.read_u32_be(clip_addr).unwrap_or(0);
    if ppc_rgn_ptr(memory, clip_rgn).is_none() {
        clip_rgn = ppc_allocator_view_new_rgn(
            allocator,
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
        );
        if clip_rgn == 0 || memory.write_u32_be(clip_addr, clip_rgn).is_none() {
            *last_mem_error = PPC_PARAM_ERR;
            return;
        }
    }
    if ppc_write_rgn_bbox(memory, clip_rgn, top, left, bottom, right).is_none() {
        *last_mem_error = PPC_PARAM_ERR;
        return;
    }
    *last_mem_error = PPC_NO_ERR;
}

pub(super) fn ppc_rgn_ptr(memory: &mut PpcSectionMem, rgn_handle: u32) -> Option<u32> {
    if rgn_handle == 0 {
        return None;
    }
    let ptr = memory.read_u32_be(rgn_handle)?;
    if ptr == 0 {
        None
    } else {
        Some(ptr)
    }
}

pub(super) fn ppc_write_rgn_bbox(
    memory: &mut PpcSectionMem,
    rgn_handle: u32,
    top: i16,
    left: i16,
    bottom: i16,
    right: i16,
) -> Option<()> {
    let ptr = ppc_rgn_ptr(memory, rgn_handle)?;
    let mut bytes = [0u8; 10];
    bytes[0..2].copy_from_slice(&10u16.to_be_bytes());
    bytes[2..4].copy_from_slice(&(top as u16).to_be_bytes());
    bytes[4..6].copy_from_slice(&(left as u16).to_be_bytes());
    bytes[6..8].copy_from_slice(&(bottom as u16).to_be_bytes());
    bytes[8..10].copy_from_slice(&(right as u16).to_be_bytes());
    memory.write_bytes(ptr, &bytes)
}

pub(super) fn ppc_read_rgn_bbox(memory: &mut PpcSectionMem, rgn_handle: u32) -> Option<(i16, i16, i16, i16)> {
    let ptr = ppc_rgn_ptr(memory, rgn_handle)?;
    ppc_read_rect(memory, ptr + 2)
}

pub(super) fn ppc_set_empty_rgn(memory: &mut PpcSectionMem, rgn_handle: u32) -> Option<()> {
    ppc_write_rgn_bbox(memory, rgn_handle, 0, 0, 0, 0)
}

pub(super) fn ppc_copy_rgn(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    src_rgn: u32,
    dst_rgn: u32,
) -> i16 {
    if src_rgn == dst_rgn {
        return if ppc_rgn_ptr(memory, src_rgn).is_some() {
            PPC_NO_ERR
        } else {
            PPC_PARAM_ERR
        };
    }
    let Some(src_ptr) = ppc_rgn_ptr(memory, src_rgn) else {
        return PPC_PARAM_ERR;
    };
    let Some(size) = memory.read_u16_be(src_ptr).map(u32::from) else {
        return PPC_PARAM_ERR;
    };
    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 3-90–3-91:
    // CopyRgn duplicates the complete mathematical region into an existing
    // destination so later changes to either region remain independent.
    if size < 10 || !ppc_memory_can_read_bytes(memory, src_ptr, size) {
        return PPC_PARAM_ERR;
    }
    let bytes = (0..size)
        .map(|offset| memory.read_u8(src_ptr + offset))
        .collect::<Option<Vec<_>>>();
    let Some(bytes) = bytes else {
        return PPC_PARAM_ERR;
    };
    if !handles.iter().any(|record| record.handle == dst_rgn) {
        let Some(dst_ptr) = ppc_rgn_ptr(memory, dst_rgn) else {
            return PPC_PARAM_ERR;
        };
        let Some(dst_size) = memory.read_u16_be(dst_ptr).map(u32::from) else {
            return PPC_PARAM_ERR;
        };
        if dst_size < size || !ppc_memory_can_write_bytes(memory, dst_ptr, size) {
            return PPC_PARAM_ERR;
        }
        return if memory.write_bytes(dst_ptr, &bytes).is_some() {
            PPC_NO_ERR
        } else {
            PPC_PARAM_ERR
        };
    }
    let result = ppc_allocator_view_resize_handle(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        dst_rgn,
        size,
    );
    if result != PPC_NO_ERR {
        return result;
    }
    let Some(dst_ptr) = ppc_rgn_ptr(memory, dst_rgn) else {
        return PPC_PARAM_ERR;
    };
    for (offset, byte) in bytes.into_iter().enumerate() {
        if memory.write_u8(dst_ptr + offset as u32, byte).is_none() {
            return PPC_PARAM_ERR;
        }
    }
    PPC_NO_ERR
}

pub(super) use crate::quickdraw::raster::region_rows::{
    difference_rows as ppc_region_difference_rows,
    endpoints_to_intervals as ppc_region_endpoints_to_intervals,
    intersect_rows as ppc_region_intersect_rows,
    intervals_to_endpoints as ppc_region_intervals_to_endpoints,
    merge_endpoints as ppc_region_merge_endpoints, union_rows as ppc_region_union_rows,
};

#[derive(Clone, Copy)]
pub(super) enum PpcRegionBooleanOp {
    Intersection,
    Union,
    Difference,
    Xor,
}

pub(super) fn ppc_region_storage(memory: &mut PpcSectionMem, rgn_handle: u32) -> Option<Vec<u8>> {
    let ptr = ppc_rgn_ptr(memory, rgn_handle)?;
    let size = u32::from(memory.read_u16_be(ptr)?);
    if size < 10 || !ppc_memory_can_read_bytes(memory, ptr, size) {
        return None;
    }
    let mut storage = vec![0; size as usize];
    if memory.read_bytes_into(ptr, &mut storage).is_some() {
        return Some(storage);
    }
    (0..size)
        .map(|offset| memory.read_u8(ptr + offset))
        .collect()
}

/// The port's clipRgn storage, further intersected with `clip_rect` when the
/// caller imposes its own bound (TextEdit's viewRect). Imaging With QuickDraw
/// (1994), p. 3-94: an empty intersection is an empty region, which clips
/// every pixel.
pub(super) fn ppc_port_clip_storage(
    memory: &mut PpcSectionMem,
    port: u32,
    clip_rect: Option<(i16, i16, i16, i16)>,
) -> Option<Vec<u8>> {
    let clip_storage = memory
        .read_u32_be(port.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|clip_rgn| ppc_region_storage(memory, clip_rgn));
    let Some((top, left, bottom, right)) = clip_rect else {
        return clip_storage;
    };
    const EMPTY_REGION: [u8; 10] = [0, 10, 0, 0, 0, 0, 0, 0, 0, 0];
    if bottom <= top || right <= left {
        return Some(EMPTY_REGION.to_vec());
    }
    let mut rect_storage = vec![0, 10];
    for word in [top, left, bottom, right] {
        rect_storage.extend_from_slice(&word.to_be_bytes());
    }
    let Some(clip_storage) = clip_storage else {
        return Some(rect_storage);
    };
    let Some(bbox) = ppc_region_storage_bbox(&clip_storage) else {
        return Some(EMPTY_REGION.to_vec());
    };
    let (band_top, band_bottom) = (bbox.0.max(top), bbox.2.min(bottom));
    if band_bottom <= band_top {
        return Some(EMPTY_REGION.to_vec());
    }
    let (Some(clip_rows), Some(rect_rows)) = (
        ppc_region_rows_for_band(&clip_storage, band_top, band_bottom),
        ppc_region_rows_for_band(&rect_storage, band_top, band_bottom),
    ) else {
        return Some(clip_storage);
    };
    let rows = clip_rows
        .iter()
        .zip(&rect_rows)
        .map(|(clip, rect)| ppc_region_intersect_rows(clip, rect))
        .collect::<Vec<_>>();
    Some(ppc_region_storage_from_rows(band_top, &rows).unwrap_or_else(|| EMPTY_REGION.to_vec()))
}

pub(super) fn ppc_region_storage_bbox(storage: &[u8]) -> Option<(i16, i16, i16, i16)> {
    if storage.len() < 10 {
        return None;
    }
    let word = |offset: usize| i16::from_be_bytes([storage[offset], storage[offset + 1]]);
    let bbox = (word(2), word(4), word(6), word(8));
    (bbox.2 > bbox.0 && bbox.3 > bbox.1).then_some(bbox)
}

pub(super) fn ppc_region_rows_for_band(storage: &[u8], top: i16, bottom: i16) -> Option<Vec<Vec<i16>>> {
    let height = (i32::from(bottom) - i32::from(top)).max(0) as usize;
    let mut rows = vec![Vec::new(); height];
    let Some((rgn_top, rgn_left, rgn_bottom, rgn_right)) = ppc_region_storage_bbox(storage) else {
        return Some(rows);
    };
    let overlap_top = top.max(rgn_top);
    let overlap_bottom = bottom.min(rgn_bottom);
    if overlap_bottom <= overlap_top {
        return Some(rows);
    }
    if storage.len() == 10 {
        for y in overlap_top..overlap_bottom {
            rows[(i32::from(y) - i32::from(top)) as usize] = vec![rgn_left, rgn_right];
        }
        return Some(rows);
    }

    let decoded = region_rows::decode_rows(storage, overlap_top, overlap_bottom)?;
    let first = (i32::from(overlap_top) - i32::from(top)) as usize;
    for (offset, row) in decoded.into_iter().enumerate() {
        rows[first + offset] = row;
    }
    Some(rows)
}

pub(super) fn ppc_region_combine_rows(lhs: &[i16], rhs: &[i16], operation: PpcRegionBooleanOp) -> Vec<i16> {
    match operation {
        PpcRegionBooleanOp::Intersection => ppc_region_intersect_rows(lhs, rhs),
        PpcRegionBooleanOp::Union => ppc_region_union_rows(lhs, rhs),
        PpcRegionBooleanOp::Difference => ppc_region_difference_rows(lhs, rhs),
        PpcRegionBooleanOp::Xor => region_rows::xor_rows(lhs, rhs),
    }
}

pub(super) fn ppc_region_storage_from_rows(top: i16, rows: &[Vec<i16>]) -> Option<Vec<u8>> {
    const REGION_STOP: i16 = i16::MAX;
    let mut bbox: Option<(i16, i16, i16, i16)> = None;
    for (row_index, row) in rows.iter().enumerate() {
        if row.is_empty() {
            continue;
        }
        let y = i32::from(top).checked_add(i32::try_from(row_index).ok()?)?;
        let y = i16::try_from(y).ok()?;
        let bottom = y.checked_add(1)?;
        let left = row[0];
        let right = *row.last()?;
        bbox = Some(match bbox {
            Some((current_top, current_left, current_bottom, current_right)) => (
                current_top,
                current_left.min(left),
                current_bottom.max(bottom),
                current_right.max(right),
            ),
            None => (y, left, bottom, right),
        });
    }
    let Some((bbox_top, left, bottom, right)) = bbox else {
        return Some(vec![0, 10, 0, 0, 0, 0, 0, 0, 0, 0]);
    };
    let first = &rows[(i32::from(bbox_top) - i32::from(top)) as usize];
    let rectangular = first == &[left, right]
        && (i32::from(bbox_top)..i32::from(bottom))
            .all(|y| rows[(y - i32::from(top)) as usize] == *first);

    let mut words = Vec::new();
    if !rectangular {
        let mut previous = Vec::new();
        for y32 in i32::from(bbox_top)..=i32::from(bottom) {
            let current = if y32 < i32::from(bottom) {
                rows[(y32 - i32::from(top)) as usize].clone()
            } else {
                Vec::new()
            };
            let delta = ppc_region_merge_endpoints(&previous, &current);
            if !delta.is_empty() {
                words.push(y32 as i16);
                words.extend(delta);
                words.push(REGION_STOP);
            }
            previous = current;
        }
        words.push(REGION_STOP);
    }
    let size = 10usize.checked_add(words.len().checked_mul(2)?)?;
    let size = u16::try_from(size).ok()?;
    let mut storage = Vec::with_capacity(usize::from(size));
    storage.extend_from_slice(&size.to_be_bytes());
    for value in [bbox_top, left, bottom, right] {
        storage.extend_from_slice(&value.to_be_bytes());
    }
    for word in words {
        storage.extend_from_slice(&word.to_be_bytes());
    }
    Some(storage)
}

pub(super) fn ppc_write_region_storage(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    rgn_handle: u32,
    storage: &[u8],
) -> i16 {
    let result = ppc_allocator_view_resize_handle(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        rgn_handle,
        u32::try_from(storage.len()).unwrap_or(u32::MAX),
    );
    if result != PPC_NO_ERR {
        // System regions such as GrayRgn live in fixed storage outside the
        // application heap, so they cannot be resized. Apps still rewrite
        // them, e.g. UnionRgn(saved, menuBarRgn, GetGrayRgn()) to hide the
        // menu bar; like CopyRgn, write in place when the result fits.
        return ppc_write_region_storage_in_place(memory, rgn_handle, storage).unwrap_or(result);
    }
    let Some(ptr) = ppc_rgn_ptr(memory, rgn_handle) else {
        return PPC_PARAM_ERR;
    };
    for (offset, byte) in storage.iter().copied().enumerate() {
        if memory.write_u8(ptr + offset as u32, byte).is_none() {
            return PPC_PARAM_ERR;
        }
    }
    PPC_NO_ERR
}

fn ppc_write_region_storage_in_place(
    memory: &mut PpcSectionMem,
    rgn_handle: u32,
    storage: &[u8],
) -> Option<i16> {
    let ptr = ppc_rgn_ptr(memory, rgn_handle)?;
    let capacity = u32::from(memory.read_u16_be(ptr)?);
    let size = u32::try_from(storage.len()).ok()?;
    if size > capacity || !ppc_memory_can_write_bytes(memory, ptr, size) {
        return None;
    }
    memory.write_bytes(ptr, storage)?;
    Some(PPC_NO_ERR)
}

/// Combine two rectangular (or empty) regions at their vertical change points.
/// This is equivalent to expanding each scanline, but its work is bounded by
/// the number of rectangle edges rather than the height of the coordinate space.
pub(super) fn ppc_rectangular_region_boolean(
    a: &[u8], b: &[u8], operation: PpcRegionBooleanOp,
) -> Option<Vec<u8>> {
    if a.len() != 10 || b.len() != 10 {
        return None;
    }
    let a = ppc_region_storage_bbox(a);
    let b = ppc_region_storage_bbox(b);
    let mut edges = Vec::new();
    for (top, _, bottom, _) in [a, b].into_iter().flatten() {
        edges.extend([top, bottom]);
    }
    edges.sort_unstable();
    edges.dedup();
    let mut segments = Vec::new();
    let row_at = |rect: Option<(i16, i16, i16, i16)>, y| match rect {
        Some((top, left, bottom, right)) if top <= y && y < bottom => vec![left, right],
        _ => Vec::new(),
    };
    for pair in edges.windows(2) {
        let row = ppc_region_combine_rows(&row_at(a, pair[0]), &row_at(b, pair[0]), operation);
        segments.push((pair[0], pair[1], row));
    }
    let Some((top, _, first)) = segments.iter().find(|(_, _, row)| !row.is_empty()) else {
        return Some(vec![0, 10, 0, 0, 0, 0, 0, 0, 0, 0]);
    };
    let bottom = segments.iter().rev().find(|(_, _, row)| !row.is_empty())?.1;
    let left = segments.iter().filter_map(|(_, _, row)| row.first().copied()).min()?;
    let right = segments.iter().filter_map(|(_, _, row)| row.last().copied()).max()?;
    let rectangular = first.as_slice() == [left, right]
        && segments.iter().filter(|(start, end, _)| *end > *top && *start < bottom)
            .all(|(_, _, row)| row == first);
    let mut words = Vec::new();
    if !rectangular {
        let mut previous = Vec::new();
        for (start, _, row) in segments.iter().filter(|(start, end, _)| *end > *top && *start < bottom) {
            let delta = ppc_region_merge_endpoints(&previous, row);
            if !delta.is_empty() {
                words.push(*start);
                words.extend(delta);
                words.push(i16::MAX);
            }
            previous = row.clone();
        }
        let delta = ppc_region_merge_endpoints(&previous, &[]);
        if !delta.is_empty() {
            words.push(bottom);
            words.extend(delta);
            words.push(i16::MAX);
        }
        words.push(i16::MAX);
    }
    let size = u16::try_from(10usize.checked_add(words.len().checked_mul(2)?)?).ok()?;
    let mut output = Vec::with_capacity(usize::from(size));
    output.extend_from_slice(&size.to_be_bytes());
    for value in [*top, left, bottom, right] {
        output.extend_from_slice(&value.to_be_bytes());
    }
    for word in words {
        output.extend_from_slice(&word.to_be_bytes());
    }
    Some(output)
}

pub(super) fn ppc_region_boolean_op(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    src_a: u32,
    src_b: u32,
    dst: u32,
    operation: PpcRegionBooleanOp,
) -> i16 {
    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 3-93–3-96:
    // region Boolean operations preserve the complete mathematical shape,
    // allow a destination to alias either source, and write into an existing
    // destination handle.
    let Some(storage_a) = ppc_region_storage(memory, src_a) else {
        return PPC_PARAM_ERR;
    };
    let Some(storage_b) = ppc_region_storage(memory, src_b) else {
        return PPC_PARAM_ERR;
    };
    let output = match ppc_region_storage_boolean(&storage_a, &storage_b, operation) {
        Ok(output) => output,
        Err(error) => return error,
    };
    ppc_write_region_storage(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        dst,
        &output,
    )
}

/// Region Boolean operation on raw region storage (see ppc_region_boolean_op).
pub(super) fn ppc_region_storage_boolean(
    storage_a: &[u8],
    storage_b: &[u8],
    operation: PpcRegionBooleanOp,
) -> Result<Vec<u8>, i16> {
    let bbox_a = ppc_region_storage_bbox(storage_a);
    let bbox_b = ppc_region_storage_bbox(storage_b);
    let band = match operation {
        PpcRegionBooleanOp::Intersection => match (bbox_a, bbox_b) {
            (Some(a), Some(b)) if a.2.min(b.2) > a.0.max(b.0) => Some((a.0.max(b.0), a.2.min(b.2))),
            _ => None,
        },
        PpcRegionBooleanOp::Difference => bbox_a.map(|a| (a.0, a.2)),
        PpcRegionBooleanOp::Union | PpcRegionBooleanOp::Xor => match (bbox_a, bbox_b) {
            (Some(a), Some(b)) => Some((a.0.min(b.0), a.2.max(b.2))),
            (Some(a), None) => Some((a.0, a.2)),
            (None, Some(b)) => Some((b.0, b.2)),
            (None, None) => None,
        },
    };
    let output = if let Some(output) = ppc_rectangular_region_boolean(storage_a, storage_b, operation) {
        output
    } else if let Some((top, bottom)) = band {
        let Some(rows_a) = ppc_region_rows_for_band(storage_a, top, bottom) else {
            return Err(PPC_PARAM_ERR);
        };
        let Some(rows_b) = ppc_region_rows_for_band(storage_b, top, bottom) else {
            return Err(PPC_PARAM_ERR);
        };
        let rows = rows_a
            .iter()
            .zip(&rows_b)
            .map(|(lhs, rhs)| ppc_region_combine_rows(lhs, rhs, operation))
            .collect::<Vec<_>>();
        let Some(output) = ppc_region_storage_from_rows(top, &rows) else {
            return Err(PPC_MEM_FULL_ERR);
        };
        output
    } else {
        vec![0, 10, 0, 0, 0, 0, 0, 0, 0, 0]
    };
    Ok(output)
}

pub(super) fn ppc_set_rect_rgn(
    memory: &mut PpcSectionMem,
    rgn_handle: u32,
    left: i16,
    top: i16,
    right: i16,
    bottom: i16,
) -> Option<()> {
    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 3-86--3-87:
    // empty rectangles (right <= left or bottom <= top) yield the empty region (0, 0, 0, 0).
    let (top, left, bottom, right) = if right <= left || bottom <= top {
        (0, 0, 0, 0)
    } else {
        (top, left, bottom, right)
    };
    ppc_write_rgn_bbox(memory, rgn_handle, top, left, bottom, right)
}

pub(super) fn ppc_rect_rgn(memory: &mut PpcSectionMem, rgn_handle: u32, rect_ptr: u32) -> Option<()> {
    let (top, left, bottom, right) = ppc_read_rect(memory, rect_ptr)?;
    ppc_set_rect_rgn(memory, rgn_handle, left, top, right, bottom)
}

pub(super) fn ppc_inset_rgn(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    rgn_handle: u32,
    dh: i16,
    dv: i16,
) -> i16 {
    // InsetRgn contracts each horizontal interval by dh and intersects rows
    // within dv; negative values expand by union. This preserves nonrectangular
    // shapes as well as rectangular region headers. Inside Macintosh I-184.
    let Some(ptr) = ppc_rgn_ptr(memory, rgn_handle) else { return PPC_PARAM_ERR };
    let Some(size) = memory.read_u16_be(ptr).map(u32::from) else { return PPC_PARAM_ERR };
    if size < 10 { return PPC_PARAM_ERR; }
    let Some(storage) = ppc_memory_read_bytes(memory, ptr, size) else { return PPC_PARAM_ERR };
    let Some((top, left, bottom, right)) = ppc_region_storage_bbox(&storage) else {
        return PPC_PARAM_ERR;
    };
    let output = if bottom <= top || right <= left {
        vec![0, 10, 0, 0, 0, 0, 0, 0, 0, 0]
    } else {
        let clamp = |n: i32| n.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        let new_top = clamp(i32::from(top) + i32::from(dv));
        let new_left = clamp(i32::from(left) + i32::from(dh));
        let new_bottom = clamp(i32::from(bottom) - i32::from(dv));
        let new_right = clamp(i32::from(right) - i32::from(dh));
        if new_bottom <= new_top || new_right <= new_left {
            vec![0, 10, 0, 0, 0, 0, 0, 0, 0, 0]
        } else {
            let Some(source_rows) = ppc_region_rows_for_band(&storage, top, bottom) else {
                return PPC_PARAM_ERR;
            };
            let horizontal = source_rows.iter().map(|row| {
                ppc_region_intervals_to_endpoints(
                    ppc_region_endpoints_to_intervals(row).into_iter().filter_map(|(l, r)| {
                        let l = clamp(i32::from(l) + i32::from(dh));
                        let r = clamp(i32::from(r) - i32::from(dh));
                        (l < r).then_some((l, r))
                    }).collect()
                )
            }).collect::<Vec<_>>();
            let radius = i32::from(dv).abs();
            let mut rows = Vec::with_capacity((i32::from(new_bottom) - i32::from(new_top)) as usize);
            for y in i32::from(new_top)..i32::from(new_bottom) {
                let first = y - radius;
                let last = y + radius;
                if dv >= 0 && (first < i32::from(top) || last >= i32::from(bottom)) {
                    rows.push(Vec::new());
                    continue;
                }
                let first = first.max(i32::from(top));
                let last = last.min(i32::from(bottom) - 1);
                let mut combined = if dv >= 0 { None } else { Some(Vec::new()) };
                for source_y in first..=last {
                    let row = &horizontal[(source_y - i32::from(top)) as usize];
                    combined = Some(match combined {
                        Some(current) if dv >= 0 => ppc_region_intersect_rows(&current, row),
                        Some(current) => ppc_region_union_rows(&current, row),
                        None => row.clone(),
                    });
                }
                rows.push(combined.unwrap_or_default());
            }
            let Some(output) = ppc_region_storage_from_rows(new_top, &rows) else {
                return PPC_MEM_FULL_ERR;
            };
            output
        }
    };
    ppc_write_region_storage(allocator, memory, heap_cursor, heap_limit, last_mem_error, handles, rgn_handle, &output)
}

pub(super) fn ppc_rect_region_storage(rect: (i16, i16, i16, i16)) -> Vec<u8> {
    let (top, left, bottom, right) = rect;
    if bottom <= top || right <= left {
        return vec![0, 10, 0, 0, 0, 0, 0, 0, 0, 0];
    }
    let mut out = Vec::with_capacity(10);
    out.extend_from_slice(&10u16.to_be_bytes());
    out.extend_from_slice(&top.to_be_bytes());
    out.extend_from_slice(&left.to_be_bytes());
    out.extend_from_slice(&bottom.to_be_bytes());
    out.extend_from_slice(&right.to_be_bytes());
    out
}

pub(super) fn ppc_offset_region_storage(storage: &[u8], dh: i16, dv: i16) -> Option<Vec<u8>> {
    if storage.len() < 10 {
        return None;
    }
    let size = usize::from(u16::from_be_bytes([storage[0], storage[1]]));
    if size < 10 || size > storage.len() {
        return None;
    }
    let top = i16::from_be_bytes([storage[2], storage[3]]);
    let left = i16::from_be_bytes([storage[4], storage[5]]);
    let bottom = i16::from_be_bytes([storage[6], storage[7]]);
    let right = i16::from_be_bytes([storage[8], storage[9]]);
    if bottom <= top || right <= left {
        return Some(vec![0, 10, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
    if size == 10
        && (top, left, bottom, right) == (i16::MIN, i16::MIN, i16::MAX, i16::MAX)
    {
        return Some(storage[..10].to_vec());
    }
    let mut out = storage[..size].to_vec();
    out[2..4].copy_from_slice(&top.wrapping_add(dv).to_be_bytes());
    out[4..6].copy_from_slice(&left.wrapping_add(dh).to_be_bytes());
    out[6..8].copy_from_slice(&bottom.wrapping_add(dv).to_be_bytes());
    out[8..10].copy_from_slice(&right.wrapping_add(dh).to_be_bytes());
    if size == 10 {
        return Some(out);
    }
    let mut offset = 10usize;
    while offset + 2 <= size {
        let y = u16::from_be_bytes([out[offset], out[offset + 1]]);
        if y == 0x7fff {
            return Some(out);
        }
        out[offset..offset + 2]
            .copy_from_slice(&(y as i16).wrapping_add(dv).to_be_bytes());
        offset += 2;
        loop {
            if offset + 2 > size {
                return None;
            }
            let x = u16::from_be_bytes([out[offset], out[offset + 1]]);
            if x == 0x7fff {
                offset += 2;
                break;
            }
            out[offset..offset + 2]
                .copy_from_slice(&(x as i16).wrapping_add(dh).to_be_bytes());
            offset += 2;
        }
    }
    None
}

pub(super) fn ppc_offset_rgn(memory: &mut PpcSectionMem, rgn_handle: u32, dh: i16, dv: i16) -> i16 {
    let Some(ptr) = ppc_rgn_ptr(memory, rgn_handle) else {
        return PPC_PARAM_ERR;
    };
    let Some(size) = memory.read_u16_be(ptr).map(u32::from) else {
        return PPC_PARAM_ERR;
    };
    if size < 10 || !ppc_memory_can_write_bytes(memory, ptr, size) {
        return PPC_PARAM_ERR;
    }
    let Some((top, left, bottom, right)) = ppc_read_rect(memory, ptr + 2) else {
        return PPC_PARAM_ERR;
    };
    if bottom <= top || right <= left {
        return PPC_NO_ERR;
    }
    // The full-coordinate rectangle stands in for an unbounded clip region.
    // Moving it cannot change what it clips; wrapping either edge would turn
    // it into an empty rectangle after even a one-pixel offset.
    if size == 10
        && (top, left, bottom, right) == (i16::MIN, i16::MIN, i16::MAX, i16::MAX)
    {
        return PPC_NO_ERR;
    }
    if ppc_write_rect(
        memory,
        ptr + 2,
        top.wrapping_add(dv),
        left.wrapping_add(dh),
        bottom.wrapping_add(dv),
        right.wrapping_add(dh),
    )
    .is_none()
    {
        return PPC_PARAM_ERR;
    }
    if size == 10 {
        return PPC_NO_ERR;
    }

    // Imaging With QuickDraw (1994), p. 3-93: the nonrectangular region
    // payload alternates vertical change coordinates with horizontal boundary
    // coordinates; $7FFF terminates each row and then the complete region.
    let mut offset = 10u32;
    while offset + 2 <= size {
        let Some(y) = memory.read_u16_be(ptr + offset) else {
            return PPC_PARAM_ERR;
        };
        if y == 0x7fff {
            return PPC_NO_ERR;
        }
        if memory
            .write_u16_be(ptr + offset, (y as i16).wrapping_add(dv) as u16)
            .is_none()
        {
            return PPC_PARAM_ERR;
        }
        offset += 2;
        loop {
            if offset + 2 > size {
                return PPC_PARAM_ERR;
            }
            let Some(x) = memory.read_u16_be(ptr + offset) else {
                return PPC_PARAM_ERR;
            };
            if x == 0x7fff {
                offset += 2;
                break;
            }
            if memory
                .write_u16_be(ptr + offset, (x as i16).wrapping_add(dh) as u16)
                .is_none()
            {
                return PPC_PARAM_ERR;
            }
            offset += 2;
        }
    }
    PPC_PARAM_ERR
}

pub(super) fn ppc_empty_rgn(memory: &mut PpcSectionMem, rgn_handle: u32) -> bool {
    let Some((top, left, bottom, right)) = ppc_read_rgn_bbox(memory, rgn_handle) else {
        return true;
    };
    bottom <= top || right <= left
}

pub(super) fn ppc_equal_rgn(memory: &mut PpcSectionMem, first: u32, second: u32) -> bool {
    // EqualRgn ($A8E3)
    // Compares region size, shape, and location; any two empty regions are equal.
    // FUNCTION EqualRgn(rgnA, rgnB: RgnHandle): Boolean;
    // Inside Macintosh: Imaging With QuickDraw (1994), p. 3-98.
    let Some(first_storage) = ppc_region_storage(memory, first) else {
        return false;
    };
    let Some(second_storage) = ppc_region_storage(memory, second) else {
        return false;
    };
    (ppc_empty_rgn(memory, first) && ppc_empty_rgn(memory, second))
        || first_storage == second_storage
}

pub(super) fn ppc_point_in_region(memory: &mut PpcSectionMem, rgn_handle: u32, v: i16, h: i16) -> bool {
    let Some(storage) = ppc_region_storage(memory, rgn_handle) else {
        return false;
    };
    ppc_point_in_region_storage(&storage, v, h)
}

#[derive(Clone, Copy)]
pub(super) enum PpcRegionRowIntervals<'a> {
    All,
    Rect(i16, i16),
    Intervals(&'a [i16]),
}

// Reuse decoded intervals across point and row queries in a QuickDraw region.
pub(super) struct PpcRegionRowCache<'a> {
    storage: Option<&'a [u8]>,
    bbox: Option<(i16, i16, i16, i16)>,
    band_top: i16,
    band_rows: Option<Vec<Vec<i16>>>,
    fallback_rows: Vec<(i16, Vec<i16>)>,
}

impl<'a> PpcRegionRowCache<'a> {
    pub(super) fn new(storage: Option<&'a [u8]>) -> Self {
        Self {
            storage,
            bbox: storage.and_then(ppc_region_storage_bbox),
            band_top: 0,
            band_rows: None,
            fallback_rows: Vec::new(),
        }
    }

    pub(super) fn for_band(storage: Option<&'a [u8]>, top: i16, bottom: i16) -> Self {
        let mut cache = Self::new(storage);
        let Some(storage) = storage.filter(|storage| storage.len() > 10) else {
            return cache;
        };
        let Some((rgn_top, _, rgn_bottom, _)) = cache.bbox else {
            return cache;
        };
        let band_top = top.max(rgn_top);
        let band_bottom = bottom.min(rgn_bottom);
        if i32::from(band_bottom) - i32::from(band_top) > 4096 || band_bottom <= band_top {
            return cache;
        }
        if let Some(rows) = ppc_region_rows_for_band(storage, band_top, band_bottom) {
            cache.band_top = band_top;
            cache.band_rows = Some(rows);
        }
        cache
    }

    pub(super) fn band_rows(&self) -> Option<(i16, &[Vec<i16>])> {
        self.band_rows.as_deref().map(|rows| (self.band_top, rows))
    }

    pub(super) fn row_intervals(&mut self, v: i16) -> PpcRegionRowIntervals<'_> {
        let Some(storage) = self.storage else {
            return PpcRegionRowIntervals::All;
        };
        let Some((top, left, bottom, right)) = self.bbox else {
            return PpcRegionRowIntervals::Intervals(&[]);
        };
        if v < top || v >= bottom || left >= right {
            return PpcRegionRowIntervals::Intervals(&[]);
        }
        if storage.len() == 10 {
            return PpcRegionRowIntervals::Rect(left, right);
        }
        if self.band_rows.is_none()
            && self.fallback_rows.is_empty()
            && i32::from(bottom) - i32::from(top) <= 4096
        {
            if let Some(rows) = ppc_region_rows_for_band(storage, top, bottom) {
                self.band_top = top;
                self.band_rows = Some(rows);
            }
        }
        if let Some(offset) = self.band_rows.as_deref().and_then(|rows| {
            usize::try_from(i32::from(v) - i32::from(self.band_top))
                .ok()
                .filter(|&offset| offset < rows.len())
        }) {
            return PpcRegionRowIntervals::Intervals(
                &self.band_rows.as_deref().unwrap()[offset],
            );
        }
        let index = match self.fallback_rows.binary_search_by_key(&v, |&(rv, _)| rv) {
            Ok(index) => index,
            Err(insert_at) => {
                let decoded = ppc_region_rows_for_band(storage, v, v.saturating_add(1))
                    .and_then(|mut rows| {
                        if rows.is_empty() {
                            None
                        } else {
                            Some(rows.remove(0))
                        }
                    })
                    .unwrap_or_default();
                self.fallback_rows.insert(insert_at, (v, decoded));
                insert_at
            }
        };
        PpcRegionRowIntervals::Intervals(&self.fallback_rows[index].1)
    }

    pub(super) fn contains(&mut self, v: i16, h: i16) -> bool {
        if let Some((_, left, _, right)) = self.bbox {
            if h < left || h >= right {
                return false;
            }
        }
        match self.row_intervals(v) {
            PpcRegionRowIntervals::All => true,
            PpcRegionRowIntervals::Rect(left, right) => h >= left && h < right,
            PpcRegionRowIntervals::Intervals(row) => row
                .chunks_exact(2)
                .any(|interval| h >= interval[0] && h < interval[1]),
        }
    }
}

pub(super) fn ppc_point_in_region_storage(storage: &[u8], v: i16, h: i16) -> bool {
    let Some((top, left, bottom, right)) = ppc_region_storage_bbox(&storage) else {
        return false;
    };
    if v < top || v >= bottom || h < left || h >= right {
        return false;
    }
    if storage.len() == 10 {
        return true;
    }
    ppc_region_rows_for_band(&storage, v, v.saturating_add(1)).is_some_and(|rows| {
        rows.first().is_some_and(|row| {
            row.chunks_exact(2)
                .any(|interval| h >= interval[0] && h < interval[1])
        })
    })
}

pub(super) fn ppc_rect_in_region(memory: &mut PpcSectionMem, rect_ptr: u32, rgn_handle: u32) -> bool {
    let Some((rect_top, rect_left, rect_bottom, rect_right)) = ppc_read_rect(memory, rect_ptr)
    else {
        return false;
    };
    let Some(storage) = ppc_region_storage(memory, rgn_handle) else {
        return false;
    };
    let Some((rgn_top, rgn_left, rgn_bottom, rgn_right)) = ppc_region_storage_bbox(&storage) else {
        return false;
    };
    let top = rect_top.max(rgn_top);
    let bottom = rect_bottom.min(rgn_bottom);
    if top >= bottom || rect_left.max(rgn_left) >= rect_right.min(rgn_right) {
        return false;
    }
    ppc_region_rows_for_band(&storage, top, bottom).is_some_and(|rows| {
        rows.iter().any(|row| {
            row.chunks_exact(2)
                .any(|interval| rect_left < interval[1] && rect_right > interval[0])
        })
    })
}

pub(super) fn ppc_open_polygon(memory: &mut PpcSectionMem, current_gworld: u32) -> Option<u32> {
    (current_gworld != 0)
        .then(|| memory.read_u32_be(current_gworld.wrapping_add(100)))
        .flatten()
        .filter(|handle| *handle != 0)
}

pub(super) fn ppc_open_poly(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    current_gworld: u32,
) -> u32 {
    if current_gworld == 0 || ppc_open_polygon(memory, current_gworld).is_some() {
        *last_mem_error = PPC_PARAM_ERR;
        return 0;
    }
    let handle = ppc_process_alloc_handle(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        10,
        true,
    );
    let Some(ptr) = memory.read_u32_be(handle).filter(|ptr| *ptr != 0) else {
        *last_mem_error = PPC_MEM_FULL_ERR;
        return 0;
    };
    if memory.write_u16_be(ptr, 10).is_none()
        || ppc_write_rect(memory, ptr + 2, 0, 0, 0, 0).is_none()
        || memory
            .write_u32_be(current_gworld.wrapping_add(100), handle)
            .is_none()
    {
        *last_mem_error = PPC_PARAM_ERR;
        return 0;
    }
    // Imaging With QuickDraw (1994), pp. 3-77--3-81: OpenPoly allocates a
    // PolyHandle, installs it in polySave, and records subsequent Move/Line
    // vertices until ClosePoly clears polySave.
    *last_mem_error = PPC_NO_ERR;
    handle
}

pub(super) fn ppc_record_polygon_point(
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    handle: u32,
    h: i16,
    v: i16,
) -> i16 {
    let Some(ptr) = memory.read_u32_be(handle).filter(|ptr| *ptr != 0) else {
        return PPC_PARAM_ERR;
    };
    let Some(size) = memory.read_u16_be(ptr).map(u32::from) else {
        return PPC_PARAM_ERR;
    };
    if size < 10 || (size - 10) % 4 != 0 {
        return PPC_PARAM_ERR;
    }
    if size >= 14
        && memory.read_u16_be(ptr + size - 4) == Some(v as u16)
        && memory.read_u16_be(ptr + size - 2) == Some(h as u16)
    {
        return PPC_NO_ERR;
    }
    let Some(new_size) = size.checked_add(4) else {
        return PPC_MEM_FULL_ERR;
    };
    let result = process_memory_manager.set_native_handle_size(memory, handle, new_size);
    ppc_apply_process_native_resource_handle(
        process_memory_manager,
        memory,
        heap_cursor,
        last_mem_error,
        handles,
        handle,
    );
    if result != PPC_NO_ERR {
        return result;
    }
    let Some(ptr) = memory.read_u32_be(handle).filter(|ptr| *ptr != 0) else {
        return PPC_PARAM_ERR;
    };
    if memory.write_u16_be(ptr + size, v as u16).is_none()
        || memory.write_u16_be(ptr + size + 2, h as u16).is_none()
        || memory.write_u16_be(ptr, new_size as u16).is_none()
    {
        return PPC_PARAM_ERR;
    }
    let bounds = if size == 10 {
        (v, h, v.saturating_add(1), h.saturating_add(1))
    } else {
        let Some((top, left, bottom, right)) = ppc_read_rect(memory, ptr + 2) else {
            return PPC_PARAM_ERR;
        };
        (
            top.min(v),
            left.min(h),
            bottom.max(v.saturating_add(1)),
            right.max(h.saturating_add(1)),
        )
    };
    if ppc_write_rect(memory, ptr + 2, bounds.0, bounds.1, bounds.2, bounds.3).is_none() {
        return PPC_PARAM_ERR;
    }
    PPC_NO_ERR
}

pub(super) fn ppc_polygon_points(memory: &mut PpcSectionMem, handle: u32) -> Option<Vec<(i16, i16)>> {
    let ptr = memory.read_u32_be(handle).filter(|ptr| *ptr != 0)?;
    let size = u32::from(memory.read_u16_be(ptr)?);
    if size < 10 || (size - 10) % 4 != 0 {
        return None;
    }
    (10..size)
        .step_by(4)
        .map(|offset| {
            Some((
                memory.read_u16_be(ptr + offset + 2)? as i16,
                memory.read_u16_be(ptr + offset)? as i16,
            ))
        })
        .collect()
}

/// The addresses of a polygon's stored Points: the topLeft and botRight of
/// polyBBox, then each vertex. Points are vertical first.
fn ppc_polygon_point_addresses(memory: &mut PpcSectionMem, handle: u32) -> Option<Vec<u32>> {
    let points = ppc_polygon_points(memory, handle)?.len() as u32;
    let ptr = memory.read_u32_be(handle)?;
    Some(
        [ptr + 2, ptr + 6]
            .into_iter()
            .chain((0..points).map(|index| ptr + 10 + index * 4))
            .collect(),
    )
}

/// OffsetPoly moves polyBBox and every vertex without changing the polygon's
/// shape (Imaging With QuickDraw (1994), p. 3-86).
pub(super) fn ppc_offset_polygon(memory: &mut PpcSectionMem, handle: u32, dh: i16, dv: i16) {
    let Some(addresses) = ppc_polygon_point_addresses(memory, handle) else {
        return;
    };
    for address in addresses {
        if let (Some(v), Some(h)) = (
            memory.read_u16_be(address),
            memory.read_u16_be(address + 2),
        ) {
            let _ = memory.write_u16_be(address, (v as i16).wrapping_add(dv) as u16);
            let _ = memory.write_u16_be(address + 2, (h as i16).wrapping_add(dh) as u16);
        }
    }
}

/// MapPoly maps every point that defines the polygon with MapPt (Inside
/// Macintosh Volume I (1985), p. I-197). polyBBox's corners map the same way.
pub(super) fn ppc_map_polygon(memory: &mut PpcSectionMem, handle: u32, src_ptr: u32, dst_ptr: u32) {
    let Some(addresses) = ppc_polygon_point_addresses(memory, handle) else {
        return;
    };
    for address in addresses {
        ppc_map_pt(memory, address, src_ptr, dst_ptr);
    }
}

/// The polygon's interior as interval lists per row, limited to the port's
/// pixel image, with the first row's port coordinate. Uses the even-odd
/// crossings of PowerPC PaintPoly and the 68K `draw_poly`: a pixel is inside
/// when an odd number of edges cross at or to its left.
pub(super) fn ppc_polygon_rows(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    handle: u32,
) -> Option<(i16, Vec<Vec<i16>>)> {
    let points = ppc_polygon_points(memory, handle).filter(|points| points.len() >= 2)?;
    let ptr = memory.read_u32_be(handle)?;
    let (top, left, bottom, right) = ppc_read_rect(memory, ptr + 2)?;
    if bottom <= top || right <= left {
        return None;
    }
    let surface = ppc_live_quickdraw_surface(memory, gworlds, current_gworld)?;
    let image_top = i32::from(surface.top);
    let image_left = i32::from(surface.left);
    let y0 = i32::from(top).max(image_top);
    let y1 = i32::from(bottom).min(image_top + surface.front_buffer.height as i32);
    let x0 = i32::from(left).max(image_left);
    let x1 = i32::from(right).min(image_left + surface.front_buffer.width as i32);
    if y0 >= y1 || x0 >= x1 {
        return None;
    }
    let rows = (y0..y1)
        .map(|y| {
            let mut crossings = Vec::new();
            for index in 0..points.len() {
                let (h0, v0) = points[index];
                let (h1, v1) = points[(index + 1) % points.len()];
                let (h0, v0, h1, v1) =
                    (f64::from(h0), f64::from(v0), f64::from(h1), f64::from(v1));
                let (y_min, y_max, x_at_min, x_at_max) = if v0 < v1 {
                    (v0, v1, h0, h1)
                } else {
                    (v1, v0, h1, h0)
                };
                let line = f64::from(y);
                if v0 != v1 && line >= y_min && line < y_max {
                    let crossing =
                        x_at_min + (line - y_min) * (x_at_max - x_at_min) / (y_max - y_min);
                    crossings.push(crossing.ceil() as i32);
                }
            }
            crossings.sort_unstable();
            let mut row = Vec::new();
            for pair in crossings.chunks_exact(2) {
                let (from, to) = (pair[0].max(x0), pair[1].min(x1));
                if from < to {
                    row.extend([from as i16, to as i16]);
                }
            }
            row
        })
        .collect();
    Some((i16::try_from(y0).ok()?, rows))
}

pub(super) fn ppc_paint_polygon(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    handle: u32,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
) -> bool {
    ppc_fill_polygon_interior(
        memory,
        gworlds,
        current_gworld,
        handle,
        |memory, surface| {
            let color_pixel =
                ppc_quickdraw_surface_fore_pixel(memory, surface, color, explicit_index)?;
            Some((
                move |_: &mut PpcSectionMem, _: (i32, i32)| Some(color_pixel),
                [255; 8],
                [color_pixel, color_pixel],
            ))
        },
    )
}

/// FillPoly draws the polygon's interior with the caller's pattern in
/// patCopy mode, ignoring the port's pen pattern, pen mode and background
/// pattern (Inside Macintosh Volume I (1985), p. I-192; Imaging With QuickDraw
/// (1994), p. 3-83). Above 1 bit per pixel, patCopy gives black pattern bits
/// the foreground color and white bits the background color (Imaging With
/// QuickDraw, p. 4-32).
#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_fill_polygon_pattern(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    handle: u32,
    pattern: [u8; 8],
    fore_color: PpcRgbColor,
    explicit_fore_index: Option<u8>,
    back_color: PpcRgbColor,
    explicit_back_index: Option<u8>,
) -> bool {
    ppc_fill_polygon_interior(
        memory,
        gworlds,
        current_gworld,
        handle,
        |memory, surface| {
            let fore =
                ppc_quickdraw_surface_fore_pixel(memory, surface, fore_color, explicit_fore_index)?;
            // A solid pattern never samples the background.
            let back = if pattern == [0xff; 8] {
                fore
            } else {
                ppc_quickdraw_surface_fore_pixel(memory, surface, back_color, explicit_back_index)?
            };
            // Patterns align to the port's coordinate system.
            let (origin_x, origin_y) = (i32::from(surface.left), i32::from(surface.top));
            Some((
                move |_: &mut PpcSectionMem, (x, y): (i32, i32)| {
                    let row = pattern[(y + origin_y).rem_euclid(8) as usize];
                    let set = row & (0x80 >> (x + origin_x).rem_euclid(8)) != 0;
                    Some(if set { fore } else { back })
                },
                pattern,
                [back, fore],
            ))
        },
    )
}

/// Tessellate scanlines with the same f64 crossings as the native software
/// rasterizer, then let the GPU sample the pattern and fill the covered spans.
fn ppc_gpu_polygon_rows(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    points: &[(i32, i32)],
    bounds: (i32, i32, i32, i32),
    pattern: [u8; 8],
    colors: [u16; 2],
) -> Option<bool> {
    let fb = surface.front_buffer;
    if memory.quickdraw_gpu_renderer().is_none() || fb.width > 32767 || fb.height > 32767 {
        return None;
    }
    let top = bounds.0.max(0);
    let bottom = bounds.2.min(fb.height as i32);
    let left = bounds.1.max(0);
    let right = bounds.3.min(fb.width as i32);
    if top >= bottom || left >= right {
        return Some(false);
    }
    if (bottom - top) as usize * points.len() > 64_000_000 {
        return None;
    }
    let port_top = i16::try_from(top + i32::from(surface.top)).ok()?;
    let mut rows = Vec::with_capacity((bottom - top) as usize);
    let mut total = 0usize;
    for y in top..bottom {
        let mut crossings = Vec::new();
        for i in 0..points.len() {
            let (x1, y1) = points[i];
            let (x2, y2) = points[(i + 1) % points.len()];
            let (y_min, y_max, x_min, x_max) = if y1 < y2 {
                (y1, y2, x1, x2)
            } else {
                (y2, y1, x2, x1)
            };
            if y1 != y2 && y >= y_min && y < y_max {
                let intersection = f64::from(x_min)
                    + f64::from(y - y_min) * f64::from(x_max - x_min) / f64::from(y_max - y_min);
                crossings.push(intersection.ceil() as i32);
            }
        }
        crossings.sort_unstable();
        let mut row = Vec::new();
        for pair in crossings.chunks_exact(2) {
            let start = pair[0].max(left);
            let end = pair[1].min(right);
            if start < end {
                row.push(i16::try_from(start + i32::from(surface.left)).ok()?);
                row.push(i16::try_from(end + i32::from(surface.left)).ok()?);
            }
        }
        total += row.len();
        if total > 1_048_576 {
            return None;
        }
        rows.push(row);
    }
    super::quickdraw::ppc_gpu_region_rows(
        memory,
        surface,
        port_top,
        &rows,
        pattern,
        [[0, u32::from(colors[0])], [0, u32::from(colors[1])]],
    )
}

/// Writes every pixel inside the polygon (even-odd rule over its bounding
/// box) with the value `pixel_for` chooses for that surface-relative point.
fn ppc_fill_polygon_interior<P, F>(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    handle: u32,
    prepare: P,
) -> bool
where
    P: FnOnce(&mut PpcSectionMem, PpcQuickDrawSurface) -> Option<(F, [u8; 8], [u16; 2])>,
    F: FnMut(&mut PpcSectionMem, (i32, i32)) -> Option<u16>,
{
    let Some(points) = ppc_polygon_points(memory, handle).filter(|points| points.len() >= 3) else {
        return false;
    };
    let Some(ptr) = memory.read_u32_be(handle) else {
        return false;
    };
    let Some(bounds) = ppc_read_rect(memory, ptr + 2) else {
        return false;
    };
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return false;
    };
    let front_buffer = surface.front_buffer;
    let Some((mut pixel_for, pattern, colors)) = prepare(memory, surface) else {
        return false;
    };
    let (top, left, bottom, right) = surface.local_rect(bounds);
    let points = points
        .into_iter()
        .map(|(h, v)| surface.local_point((i32::from(h), i32::from(v))))
        .collect::<Vec<_>>();
    if let Some(wrote) = ppc_gpu_polygon_rows(
        memory,
        surface,
        &points,
        (top, left, bottom, right),
        pattern,
        colors,
    ) {
        return wrote;
    }
    let mut wrote = false;
    for y in top..bottom {
        for x in left..right {
            let mut crossings = 0u32;
            for index in 0..points.len() {
                let (x1, y1) = points[index];
                let (x2, y2) = points[(index + 1) % points.len()];
                let (x1, y1, x2, y2) = (f64::from(x1), f64::from(y1), f64::from(x2), f64::from(y2));
                let (y_min, y_max, x_at_min, x_at_max) = if y1 < y2 {
                    (y1, y2, x1, x2)
                } else {
                    (y2, y1, x2, x1)
                };
                if y1 != y2 && f64::from(y) >= y_min && f64::from(y) < y_max {
                    let intersection =
                        x_at_min + (f64::from(y) - y_min) * (x_at_max - x_at_min) / (y_max - y_min);
                    if intersection <= f64::from(x) {
                        crossings += 1;
                    }
                }
            }
            if crossings & 1 != 0 {
                if let Some(pixel) = pixel_for(memory, (x, y)) {
                    wrote |= ppc_quickdraw_write_raw_pixel(memory, front_buffer, (x, y), pixel);
                }
            }
        }
    }
    wrote
}

pub(super) fn ppc_frame_polygon(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    handle: u32,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
    back_color: PpcRgbColor,
) -> bool {
    // Inside Macintosh: Imaging With QuickDraw, pp. 3-81–3-82: FramePoly
    // plays back the polygon's line-drawing commands with the current pen.
    // Each line combines with the destination on its own, so patXor lines
    // cancel where they meet, as separate LineTo calls do.
    let Some(points) = ppc_polygon_points(memory, handle).filter(|points| points.len() >= 2) else {
        return false;
    };
    // A solid pen still draws in patCopy mode.
    let pen_mode = PpcPatternPen::for_port(
        memory,
        gworlds,
        current_gworld,
        (color, explicit_index),
        back_color,
    )
    .map(|pen| pen.mode);
    let mut wrote = false;
    for i in 0..points.len() {
        let from = points[i];
        let to = points[(i + 1) % points.len()];
        // A polygon that ends where it started needs no closing line.
        if i + 1 == points.len() && from == to {
            break;
        }
        wrote |= match pen_mode {
            Some(pen_mode) => ppc_line_to_with_pen_pattern(
                memory,
                gworlds,
                current_gworld,
                from,
                to,
                color,
                explicit_index,
                back_color,
                pen_mode,
            ),
            None => ppc_line_to(
                memory,
                gworlds,
                current_gworld,
                from,
                to,
                color,
                explicit_index,
            ),
        };
    }
    wrote
}

pub(super) fn ppc_offset_rect(memory: &mut PpcSectionMem, rect_ptr: u32, dh: i16, dv: i16) -> Option<()> {
    let (top, left, bottom, right) = ppc_read_rect(memory, rect_ptr)?;
    ppc_write_rect(
        memory,
        rect_ptr,
        top.wrapping_add(dv),
        left.wrapping_add(dh),
        bottom.wrapping_add(dv),
        right.wrapping_add(dh),
    )
}

/// MapRgn (InterfaceLib / $A8FB) maps every coordinate of a region
/// proportionally from srcRect to dstRect, as MapPt maps a point.
/// PROCEDURE MapRgn(rgn: RgnHandle; srcRect, dstRect: Rect);
/// Inside Macintosh: Imaging With QuickDraw (1994), p. 3-108.
pub(super) fn ppc_map_rgn(memory: &mut PpcSectionMem, rgn_handle: u32, src_ptr: u32, dst_ptr: u32) {
    let (Some(ptr), Some(src), Some(dst)) = (
        ppc_rgn_ptr(memory, rgn_handle),
        ppc_read_rect(memory, src_ptr),
        ppc_read_rect(memory, dst_ptr),
    ) else {
        return;
    };
    let Some(size) = memory.read_u16_be(ptr).map(u32::from) else {
        return;
    };
    if size < 10 || !ppc_memory_can_write_bytes(memory, ptr, size) {
        return;
    }
    let map = |value: i16, from: i16, to: i16, onto_from: i16, onto_to: i16| -> i16 {
        let span = i64::from(to) - i64::from(from);
        if span == 0 {
            return value;
        }
        let mapped = i64::from(onto_from)
            + (i64::from(value) - i64::from(from)) * (i64::from(onto_to) - i64::from(onto_from))
                / span;
        mapped.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16
    };
    let map_v = |v: i16| map(v, src.0, src.2, dst.0, dst.2);
    let map_h = |h: i16| map(h, src.1, src.3, dst.1, dst.3);
    let Some((top, left, bottom, right)) = ppc_read_rect(memory, ptr + 2) else {
        return;
    };
    let _ = ppc_write_rect(
        memory,
        ptr + 2,
        map_v(top),
        map_h(left),
        map_v(bottom),
        map_h(right),
    );
    // Imaging With QuickDraw (1994), p. 3-93: rows alternate a vertical
    // coordinate with horizontal boundaries, each list ending in $7FFF.
    let mut offset = 10u32;
    while offset + 2 <= size {
        let Some(y) = memory.read_u16_be(ptr + offset) else {
            return;
        };
        if y == 0x7fff {
            return;
        }
        let _ = memory.write_u16_be(ptr + offset, map_v(y as i16) as u16);
        offset += 2;
        while offset + 2 <= size {
            let Some(x) = memory.read_u16_be(ptr + offset) else {
                return;
            };
            offset += 2;
            if x == 0x7fff {
                break;
            }
            let _ = memory.write_u16_be(ptr + offset - 2, map_h(x as i16) as u16);
        }
    }
}

pub(super) fn ppc_map_pt(memory: &mut PpcSectionMem, point_ptr: u32, src_ptr: u32, dst_ptr: u32) {
    // MapPt (InterfaceLib / $A8F9)
    // Maps a point proportionally between two rectangles.
    // PROCEDURE MapPt(VAR pt: Point; srcRect,dstRect: Rect);
    // Inside Macintosh: Imaging With QuickDraw (1994), p. 3-106.
    let (
        Some(vertical),
        Some(horizontal),
        Some((src_top, src_left, src_bottom, src_right)),
        Some((dst_top, dst_left, dst_bottom, dst_right)),
    ) = (
        memory.read_u16_be(point_ptr).map(|value| value as i16),
        memory.read_u16_be(point_ptr + 2).map(|value| value as i16),
        ppc_read_rect(memory, src_ptr),
        ppc_read_rect(memory, dst_ptr),
    )
    else {
        return;
    };
    if !ppc_memory_can_write_bytes(memory, point_ptr, 4) {
        return;
    }
    let src_width = i64::from(src_right) - i64::from(src_left);
    let src_height = i64::from(src_bottom) - i64::from(src_top);
    let dst_width = i64::from(dst_right) - i64::from(dst_left);
    let dst_height = i64::from(dst_bottom) - i64::from(dst_top);
    let mapped_horizontal = if src_width == 0 {
        horizontal
    } else {
        (i64::from(dst_left)
            + (i64::from(horizontal) - i64::from(src_left)) * dst_width / src_width)
            as i16
    };
    let mapped_vertical = if src_height == 0 {
        vertical
    } else {
        (i64::from(dst_top)
            + (i64::from(vertical) - i64::from(src_top)) * dst_height / src_height)
            as i16
    };
    let _ = memory.write_u16_be(point_ptr, mapped_vertical as u16);
    let _ = memory.write_u16_be(point_ptr + 2, mapped_horizontal as u16);
}

pub(super) fn ppc_map_rect(memory: &mut PpcSectionMem, rect_ptr: u32, src_ptr: u32, dst_ptr: u32) {
    // Inside Macintosh Volume I (1985), p. I-197: MapRect maps all four
    // coordinates proportionally from srcRect's coordinate space into
    // dstRect's coordinate space.
    let (
        Some((top, left, bottom, right)),
        Some((src_top, src_left, src_bottom, src_right)),
        Some((dst_top, dst_left, dst_bottom, dst_right)),
    ) = (
        ppc_read_rect(memory, rect_ptr),
        ppc_read_rect(memory, src_ptr),
        ppc_read_rect(memory, dst_ptr),
    )
    else {
        return;
    };
    let src_width = i64::from(src_right) - i64::from(src_left);
    let src_height = i64::from(src_bottom) - i64::from(src_top);
    let dst_width = i64::from(dst_right) - i64::from(dst_left);
    let dst_height = i64::from(dst_bottom) - i64::from(dst_top);
    let map_h = |value: i16| {
        if src_width == 0 {
            value
        } else {
            (i64::from(dst_left) + (i64::from(value) - i64::from(src_left)) * dst_width / src_width)
                as i16
        }
    };
    let map_v = |value: i16| {
        if src_height == 0 {
            value
        } else {
            (i64::from(dst_top) + (i64::from(value) - i64::from(src_top)) * dst_height / src_height)
                as i16
        }
    };
    let _ = ppc_write_rect(
        memory,
        rect_ptr,
        map_v(top),
        map_h(left),
        map_v(bottom),
        map_h(right),
    );
}
