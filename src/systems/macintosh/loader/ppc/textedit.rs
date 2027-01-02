//! PowerPC TextEdit records, styling, layout, drawing, and editing.

use super::graphics::*;
use super::*;

// Inside Macintosh: Text (1993), pp. 2-72 and 2-78 through 2-80. These are
// the public TERec and TEStyleRec layouts used by native PowerPC clients.
pub(crate) const PPC_TE_DEST_RECT_OFFSET: u32 = 0x00;
pub(crate) const PPC_TE_VIEW_RECT_OFFSET: u32 = 0x08;
pub(crate) const PPC_TE_SEL_RECT_OFFSET: u32 = 0x10;
pub(crate) const PPC_TE_LINE_HEIGHT_OFFSET: u32 = 0x18;
pub(crate) const PPC_TE_FONT_ASCENT_OFFSET: u32 = 0x1a;
pub(crate) const PPC_TE_SEL_POINT_OFFSET: u32 = 0x1c;
pub(crate) const PPC_TE_SEL_START_OFFSET: u32 = 0x20;
pub(crate) const PPC_TE_SEL_END_OFFSET: u32 = 0x22;
pub(crate) const PPC_TE_ACTIVE_OFFSET: u32 = 0x24;
pub(crate) const PPC_TE_CLIK_LOOP_OFFSET: u32 = 0x2a;
pub(crate) const PPC_TE_CLICK_TIME_OFFSET: u32 = 0x2e;
pub(crate) const PPC_TE_CLICK_LOC_OFFSET: u32 = 0x32;
pub(crate) const PPC_TE_CARET_TIME_OFFSET: u32 = 0x34;
pub(crate) const PPC_TE_CARET_STATE_OFFSET: u32 = 0x38;
pub(crate) const PPC_TE_JUST_OFFSET: u32 = 0x3a;
pub(crate) const PPC_TE_LENGTH_OFFSET: u32 = 0x3c;
pub(crate) const PPC_TE_HTEXT_OFFSET: u32 = 0x3e;
pub(crate) const PPC_TE_TX_FONT_OFFSET: u32 = 0x4a;
pub(crate) const PPC_TE_TX_FACE_OFFSET: u32 = 0x4c;
pub(crate) const PPC_TE_TX_MODE_OFFSET: u32 = 0x4e;
pub(crate) const PPC_TE_TX_SIZE_OFFSET: u32 = 0x50;
pub(crate) const PPC_TE_IN_PORT_OFFSET: u32 = 0x52;
pub(crate) const PPC_TE_N_LINES_OFFSET: u32 = 0x5e;
pub(crate) const PPC_TE_LINE_STARTS_OFFSET: u32 = 0x60;
pub(crate) const PPC_TE_REC_MIN_SIZE: u32 = 128;
pub(crate) const PPC_TE_STYLE_N_RUNS_OFFSET: u32 = 0x00;
pub(crate) const PPC_TE_STYLE_N_STYLES_OFFSET: u32 = 0x02;
pub(crate) const PPC_TE_STYLE_TABLE_OFFSET: u32 = 0x04;
pub(crate) const PPC_TE_STYLE_LH_TABLE_OFFSET: u32 = 0x08;
pub(crate) const PPC_TE_STYLE_NULL_STYLE_OFFSET: u32 = 0x10;
pub(crate) const PPC_TE_STYLE_RUNS_OFFSET: u32 = 0x14;
pub(crate) const PPC_TE_STYLE_REC_SIZE: u32 = 0x1c;
pub(crate) const PPC_TE_ST_ELEMENT_SIZE: u32 = 0x12;
pub(crate) const PPC_TE_LH_ELEMENT_SIZE: u32 = 0x04;
pub(crate) const PPC_TE_NULL_STYLE_SCRAP_OFFSET: u32 = 0x04;
pub(crate) const PPC_TE_NULL_STYLE_REC_SIZE: u32 = 0x08;
pub(crate) const PPC_TE_STYLE_SCRAP_REC_SIZE: u32 = 0x16;
pub(crate) const PPC_TE_SCRAP_N_STYLES_OFFSET: u32 = 0x00;
pub(crate) const PPC_TE_SCRAP_STYLE_TAB_OFFSET: u32 = 0x02;
pub(crate) const PPC_TE_SCRAP_STYLE_HEIGHT_OFFSET: u32 = 0x04;
pub(crate) const PPC_TE_SCRAP_STYLE_ASCENT_OFFSET: u32 = 0x06;
pub(crate) const PPC_TE_SCRAP_STYLE_FONT_OFFSET: u32 = 0x08;
pub(crate) const PPC_TE_SCRAP_STYLE_FACE_OFFSET: u32 = 0x0a;
pub(crate) const PPC_TE_SCRAP_STYLE_SIZE_OFFSET: u32 = 0x0c;
pub(crate) const PPC_TE_SCRAP_STYLE_COLOR_OFFSET: u32 = 0x0e;
pub(crate) const PPC_TE_SCRAP_ELEMENT_SIZE: u32 = 0x14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PpcTeResolvedStyle {
    pub(crate) font: i16,
    pub(crate) face: u8,
    pub(crate) size: i16,
    pub(crate) color: PpcRgbColor,
    pub(crate) line_height: i16,
    pub(crate) ascent: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PpcTeStyleRun {
    pub(crate) start: usize,
    pub(crate) style_index: usize,
    pub(crate) style: PpcTeResolvedStyle,
}

pub(super) fn ppc_te_read_rect(memory: &mut PpcSectionMem, rect_ptr: u32) -> Option<[u16; 4]> {
    Some([
        memory.read_u16_be(rect_ptr)?,
        memory.read_u16_be(rect_ptr.checked_add(2)?)?,
        memory.read_u16_be(rect_ptr.checked_add(4)?)?,
        memory.read_u16_be(rect_ptr.checked_add(6)?)?,
    ])
}

pub(super) fn ppc_te_write_rect(memory: &mut PpcSectionMem, rect_ptr: u32, rect: [u16; 4]) -> bool {
    rect.iter().copied().enumerate().all(|(index, value)| {
        memory
            .write_u16_be(rect_ptr + index as u32 * 2, value)
            .is_some()
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_te_initialize_record(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    dest_rect_ptr: u32,
    view_rect_ptr: u32,
    current_port: u32,
    tick_count: u32,
    text_mode: i16,
    text_size: i16,
    fore_color: PpcRgbColor,
    styled: bool,
) -> u32 {
    let (Some(dest_rect), Some(view_rect)) = (
        ppc_te_read_rect(memory, dest_rect_ptr),
        ppc_te_read_rect(memory, view_rect_ptr),
    ) else {
        return 0;
    };
    let te_handle = ppc_allocator_view_allocate_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        PPC_TE_REC_MIN_SIZE,
        true,
    );
    if te_handle == 0 {
        return 0;
    }
    let Some(te_ptr) = memory.read_u32_be(te_handle).filter(|ptr| *ptr != 0) else {
        ppc_te_cleanup_handles(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            &[te_handle],
        );
        return 0;
    };
    let mut allocated_handles = vec![te_handle];
    let h_text = ppc_allocator_view_allocate_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        0,
        true,
    );
    if h_text == 0 {
        ppc_te_cleanup_handles(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            &allocated_handles,
        );
        return 0;
    }
    allocated_handles.push(h_text);
    let text_font = ppc_current_text_font(memory, current_port);
    let text_face = memory
        .read_u8(current_port.wrapping_add(PPC_CGRAF_PORT_TX_FACE_OFFSET))
        .unwrap_or(0);
    let (font_face, scale) = get_font_face_scaled(text_font, text_size);
    let metrics = font_face.metrics;
    let ascent = metrics.ascent.saturating_mul(scale);
    let line_height = ascent
        .saturating_add(metrics.descent.saturating_mul(scale))
        .saturating_add(metrics.leading.saturating_mul(scale));

    let _ = ppc_te_write_rect(memory, te_ptr + PPC_TE_DEST_RECT_OFFSET, dest_rect);
    let _ = ppc_te_write_rect(memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET, view_rect);
    let _ = ppc_te_write_rect(memory, te_ptr + PPC_TE_SEL_RECT_OFFSET, dest_rect);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_POINT_OFFSET, dest_rect[0]);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_POINT_OFFSET + 2, dest_rect[1]);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, 0);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, 0);
    let (caret_time, caret_state) = crate::text_edit::restarted_caret(tick_count);
    let _ = memory.write_u32_be(te_ptr + PPC_TE_CARET_TIME_OFFSET, caret_time);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_CARET_STATE_OFFSET, caret_state);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_JUST_OFFSET, 0);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_LENGTH_OFFSET, 0);
    let _ = memory.write_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET, h_text);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_TX_MODE_OFFSET, text_mode as u16);
    let _ = memory.write_u32_be(te_ptr + PPC_TE_IN_PORT_OFFSET, current_port);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET, 0);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET, 0);

    if !styled {
        let _ = memory.write_u16_be(te_ptr + PPC_TE_LINE_HEIGHT_OFFSET, line_height as u16);
        let _ = memory.write_u16_be(te_ptr + PPC_TE_FONT_ASCENT_OFFSET, ascent as u16);
        let _ = memory.write_u16_be(te_ptr + PPC_TE_TX_FONT_OFFSET, text_font as u16);
        let _ = memory.write_u8(te_ptr + PPC_TE_TX_FACE_OFFSET, text_face);
        let _ = memory.write_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET, text_size as u16);
        return te_handle;
    }

    // Inside Macintosh: Text (1993), p. 2-78: TEStyleNew installs -1 in
    // txSize, lineHeight, and fontAscent, overlays a TEStyleHandle on
    // txFont/txFace, and creates the null style scrap used for its lifetime.
    let style_table = ppc_allocator_view_allocate_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        PPC_TE_ST_ELEMENT_SIZE,
        true,
    );
    if style_table == 0 {
        ppc_te_cleanup_handles(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            &allocated_handles,
        );
        return 0;
    }
    allocated_handles.push(style_table);
    let lh_table = ppc_allocator_view_allocate_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        PPC_TE_LH_ELEMENT_SIZE,
        true,
    );
    if lh_table == 0 {
        ppc_te_cleanup_handles(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            &allocated_handles,
        );
        return 0;
    }
    allocated_handles.push(lh_table);
    let null_scrap = ppc_allocator_view_allocate_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        PPC_TE_STYLE_SCRAP_REC_SIZE,
        true,
    );
    if null_scrap == 0 {
        ppc_te_cleanup_handles(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            &allocated_handles,
        );
        return 0;
    }
    allocated_handles.push(null_scrap);
    let null_style = ppc_allocator_view_allocate_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        PPC_TE_NULL_STYLE_REC_SIZE,
        true,
    );
    if null_style == 0 {
        ppc_te_cleanup_handles(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            &allocated_handles,
        );
        return 0;
    }
    allocated_handles.push(null_style);
    let style_handle = ppc_allocator_view_allocate_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        PPC_TE_STYLE_REC_SIZE,
        true,
    );
    if style_handle == 0 {
        ppc_te_cleanup_handles(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            &allocated_handles,
        );
        return 0;
    }
    allocated_handles.push(style_handle);

    if let Some(style_table_ptr) = memory.read_u32_be(style_table).filter(|ptr| *ptr != 0) {
        let _ = memory.write_u16_be(style_table_ptr, 1);
        let _ = memory.write_u16_be(style_table_ptr + 2, line_height as u16);
        let _ = memory.write_u16_be(style_table_ptr + 4, ascent as u16);
        let _ = memory.write_u16_be(style_table_ptr + 6, text_font as u16);
        let _ = memory.write_u8(style_table_ptr + 8, text_face);
        let _ = memory.write_u16_be(style_table_ptr + 10, text_size as u16);
        let _ = memory.write_u16_be(style_table_ptr + 12, fore_color.red);
        let _ = memory.write_u16_be(style_table_ptr + 14, fore_color.green);
        let _ = memory.write_u16_be(style_table_ptr + 16, fore_color.blue);
    }
    if let Some(lh_table_ptr) = memory.read_u32_be(lh_table).filter(|ptr| *ptr != 0) {
        let _ = memory.write_u16_be(lh_table_ptr, line_height as u16);
        let _ = memory.write_u16_be(lh_table_ptr + 2, ascent as u16);
    }
    if let Some(scrap_ptr) = memory.read_u32_be(null_scrap).filter(|ptr| *ptr != 0) {
        let _ = memory.write_u16_be(scrap_ptr, 0);
        let _ = memory.write_u32_be(scrap_ptr + 2, 0);
        let _ = memory.write_u16_be(scrap_ptr + 6, line_height as u16);
        let _ = memory.write_u16_be(scrap_ptr + 8, ascent as u16);
        let _ = memory.write_u16_be(scrap_ptr + 10, text_font as u16);
        let _ = memory.write_u8(scrap_ptr + 12, text_face);
        let _ = memory.write_u16_be(scrap_ptr + 14, text_size as u16);
        let _ = memory.write_u16_be(scrap_ptr + 16, fore_color.red);
        let _ = memory.write_u16_be(scrap_ptr + 18, fore_color.green);
        let _ = memory.write_u16_be(scrap_ptr + 20, fore_color.blue);
    }
    if let Some(null_style_ptr) = memory.read_u32_be(null_style).filter(|ptr| *ptr != 0) {
        let _ = memory.write_u32_be(null_style_ptr + PPC_TE_NULL_STYLE_SCRAP_OFFSET, null_scrap);
    }
    if let Some(style_ptr) = memory.read_u32_be(style_handle).filter(|ptr| *ptr != 0) {
        let _ = memory.write_u16_be(style_ptr + PPC_TE_STYLE_N_RUNS_OFFSET, 1);
        let _ = memory.write_u16_be(style_ptr + PPC_TE_STYLE_N_STYLES_OFFSET, 1);
        let _ = memory.write_u32_be(style_ptr + PPC_TE_STYLE_TABLE_OFFSET, style_table);
        let _ = memory.write_u32_be(style_ptr + PPC_TE_STYLE_LH_TABLE_OFFSET, lh_table);
        let _ = memory.write_u32_be(style_ptr + PPC_TE_STYLE_NULL_STYLE_OFFSET, null_style);
        let _ = memory.write_u16_be(style_ptr + PPC_TE_STYLE_RUNS_OFFSET, 0);
        let _ = memory.write_u16_be(style_ptr + PPC_TE_STYLE_RUNS_OFFSET + 2, 0);
        let _ = memory.write_u16_be(style_ptr + PPC_TE_STYLE_RUNS_OFFSET + 4, 1);
        let _ = memory.write_u16_be(style_ptr + PPC_TE_STYLE_RUNS_OFFSET + 6, 0xffff);
    }
    let _ = memory.write_u16_be(te_ptr + PPC_TE_LINE_HEIGHT_OFFSET, 0xffff);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_FONT_ASCENT_OFFSET, 0xffff);
    let _ = memory.write_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET, style_handle);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET, 0xffff);
    te_handle
}

pub(super) fn ppc_te_record_ptr(memory: &mut PpcSectionMem, te_handle: u32) -> Option<u32> {
    memory.read_u32_be(te_handle).filter(|ptr| *ptr != 0)
}

pub(super) fn ppc_te_text_bytes(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    te_handle: u32,
) -> Option<Vec<u8>> {
    let te_ptr = ppc_te_record_ptr(memory, te_handle)?;
    let text_handle = memory.read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET)?;
    let text_ptr = memory.read_u32_be(text_handle)?;
    let length = u32::from(memory.read_u16_be(te_ptr + PPC_TE_LENGTH_OFFSET)?);
    ppc_memory_read_bytes(memory, text_ptr, length).or_else(|| {
        handles
            .iter()
            .find(|record| record.handle == text_handle && record.size == 0)
            .map(|_| Vec::new())
    })
}

pub(super) fn ppc_te_font_lookup_size(size: i16) -> i16 {
    if size == 0 {
        PPC_QD_TEXT_SIZE_SYSTEM
    } else {
        size.max(1)
    }
}

pub(super) fn ppc_te_resolved_style_from_parts(
    font: i16,
    face: u8,
    size: i16,
    color: PpcRgbColor,
    line_height: i16,
    ascent: i16,
) -> PpcTeResolvedStyle {
    let size = ppc_te_font_lookup_size(size);
    let metrics = get_font_metrics(font, size);
    let fallback_height = metrics
        .ascent
        .saturating_add(metrics.descent)
        .saturating_add(metrics.leading);
    PpcTeResolvedStyle {
        font,
        face,
        size,
        color,
        line_height: if line_height > 0 {
            line_height
        } else {
            fallback_height.max(1)
        },
        ascent: if ascent > 0 {
            ascent
        } else {
            metrics.ascent.max(0)
        },
    }
}

pub(super) fn ppc_te_style_from_table_element(
    memory: &mut PpcSectionMem,
    style_ptr: u32,
) -> Option<PpcTeResolvedStyle> {
    Some(ppc_te_resolved_style_from_parts(
        memory.read_u16_be(style_ptr + 6)? as i16,
        memory.read_u8(style_ptr + 8)?,
        memory.read_u16_be(style_ptr + 10)? as i16,
        PpcRgbColor {
            red: memory.read_u16_be(style_ptr + 12)?,
            green: memory.read_u16_be(style_ptr + 14)?,
            blue: memory.read_u16_be(style_ptr + 16)?,
        },
        memory.read_u16_be(style_ptr + 2)? as i16,
        memory.read_u16_be(style_ptr + 4)? as i16,
    ))
}

pub(super) fn ppc_te_null_style_scrap_handle(memory: &mut PpcSectionMem, te_handle: u32) -> u32 {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return 0;
    };
    let style_handle = memory
        .read_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
        .unwrap_or(0);
    let style_ptr = memory
        .read_u32_be(style_handle)
        .filter(|ptr| *ptr != 0)
        .unwrap_or(0);
    let null_style_handle = memory
        .read_u32_be(style_ptr + PPC_TE_STYLE_NULL_STYLE_OFFSET)
        .unwrap_or(0);
    let null_style_ptr = memory
        .read_u32_be(null_style_handle)
        .filter(|ptr| *ptr != 0)
        .unwrap_or(0);
    memory
        .read_u32_be(null_style_ptr + PPC_TE_NULL_STYLE_SCRAP_OFFSET)
        .unwrap_or(0)
}

pub(super) fn ppc_te_null_style_resolved_style(
    memory: &mut PpcSectionMem,
    te_handle: u32,
) -> Option<PpcTeResolvedStyle> {
    let scrap_handle = ppc_te_null_style_scrap_handle(memory, te_handle);
    let scrap_ptr = memory.read_u32_be(scrap_handle).filter(|ptr| *ptr != 0)?;
    if memory.read_u16_be(scrap_ptr + PPC_TE_SCRAP_N_STYLES_OFFSET)? == 0 {
        return None;
    }
    let element = scrap_ptr + PPC_TE_SCRAP_STYLE_TAB_OFFSET;
    Some(ppc_te_resolved_style_from_parts(
        memory.read_u16_be(element + PPC_TE_SCRAP_STYLE_FONT_OFFSET)? as i16,
        memory.read_u8(element + PPC_TE_SCRAP_STYLE_FACE_OFFSET)?,
        memory.read_u16_be(element + PPC_TE_SCRAP_STYLE_SIZE_OFFSET)? as i16,
        PpcRgbColor {
            red: memory.read_u16_be(element + PPC_TE_SCRAP_STYLE_COLOR_OFFSET)?,
            green: memory.read_u16_be(element + PPC_TE_SCRAP_STYLE_COLOR_OFFSET + 2)?,
            blue: memory.read_u16_be(element + PPC_TE_SCRAP_STYLE_COLOR_OFFSET + 4)?,
        },
        memory.read_u16_be(element + PPC_TE_SCRAP_STYLE_HEIGHT_OFFSET)? as i16,
        memory.read_u16_be(element + PPC_TE_SCRAP_STYLE_ASCENT_OFFSET)? as i16,
    ))
}

pub(super) fn ppc_te_set_null_style(
    memory: &mut PpcSectionMem,
    te_handle: u32,
    mode: u16,
    text_style_ptr: u32,
) -> bool {
    if text_style_ptr == 0 {
        return false;
    }
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return false;
    };
    if memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) != Some(0xffff) {
        return false;
    }
    let scrap_handle = ppc_te_null_style_scrap_handle(memory, te_handle);
    let Some(scrap_ptr) = memory.read_u32_be(scrap_handle).filter(|ptr| *ptr != 0) else {
        return false;
    };
    let element = scrap_ptr + PPC_TE_SCRAP_STYLE_TAB_OFFSET;
    let source_font = memory.read_u16_be(text_style_ptr).unwrap_or(0);
    let source_face = memory.read_u8(text_style_ptr + 2).unwrap_or(0);
    let source_size = memory.read_u16_be(text_style_ptr + 4).unwrap_or(0);
    let source_color = [
        memory.read_u16_be(text_style_ptr + 6).unwrap_or(0),
        memory.read_u16_be(text_style_ptr + 8).unwrap_or(0),
        memory.read_u16_be(text_style_ptr + 10).unwrap_or(0),
    ];
    let _ = memory.write_u16_be(scrap_ptr + PPC_TE_SCRAP_N_STYLES_OFFSET, 1);
    if mode & 0x0001 != 0 {
        let _ = memory.write_u16_be(
            element + PPC_TE_SCRAP_STYLE_FONT_OFFSET,
            source_font,
        );
    }
    if mode & 0x0002 != 0 {
        let _ = memory.write_u8(
            element + PPC_TE_SCRAP_STYLE_FACE_OFFSET,
            source_face,
        );
    }
    if mode & 0x0004 != 0 {
        let _ = memory.write_u16_be(
            element + PPC_TE_SCRAP_STYLE_SIZE_OFFSET,
            source_size,
        );
    }
    if mode & 0x0008 != 0 {
        for (offset, color) in [0u32, 2, 4].into_iter().zip(source_color) {
            let _ = memory.write_u16_be(
                element + PPC_TE_SCRAP_STYLE_COLOR_OFFSET + offset,
                color,
            );
        }
    }
    let font = memory
        .read_u16_be(element + PPC_TE_SCRAP_STYLE_FONT_OFFSET)
        .unwrap_or(0) as i16;
    let size = ppc_te_font_lookup_size(
        memory
            .read_u16_be(element + PPC_TE_SCRAP_STYLE_SIZE_OFFSET)
            .unwrap_or(0) as i16,
    );
    let metrics = get_font_metrics(font, size);
    let _ = memory.write_u16_be(
        element + PPC_TE_SCRAP_STYLE_HEIGHT_OFFSET,
        metrics
            .ascent
            .saturating_add(metrics.descent)
            .saturating_add(metrics.leading) as u16,
    );
    let _ = memory.write_u16_be(
        element + PPC_TE_SCRAP_STYLE_ASCENT_OFFSET,
        metrics.ascent as u16,
    );
    true
}

pub(super) fn ppc_te_fallback_style(memory: &mut PpcSectionMem, te_ptr: u32) -> PpcTeResolvedStyle {
    let font = memory
        .read_u16_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
        .unwrap_or(PPC_QD_TEXT_FONT_DEFAULT as u16) as i16;
    let size = memory
        .read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET)
        .unwrap_or(PPC_QD_TEXT_SIZE_SYSTEM as u16) as i16;
    let face = memory.read_u8(te_ptr + PPC_TE_TX_FACE_OFFSET).unwrap_or(0);
    let size = ppc_te_font_lookup_size(size);
    let (font_face, scale) = get_font_face_scaled(font, size);
    let ascent = font_face.metrics.ascent.saturating_mul(scale);
    let line_height = ascent
        .saturating_add(font_face.metrics.descent.saturating_mul(scale))
        .saturating_add(font_face.metrics.leading.saturating_mul(scale));
    ppc_te_resolved_style_from_parts(font, face, size, PPC_RGB_BLACK, line_height, ascent)
}

pub(super) fn ppc_te_style_at_offset(runs: &[PpcTeStyleRun], offset: usize) -> PpcTeResolvedStyle {
    let mut style = runs
        .first()
        .map(|run| run.style)
        .unwrap_or_else(|| ppc_te_resolved_style_from_parts(0, 0, 0, PPC_RGB_BLACK, 0, 0));
    for run in runs {
        if run.start > offset {
            break;
        }
        style = run.style;
    }
    style
}

pub(super) fn ppc_te_style_runs(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    te_handle: u32,
    text_len: usize,
) -> Vec<PpcTeStyleRun> {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return Vec::new();
    };
    let fallback = ppc_te_fallback_style(memory, te_ptr);
    if memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) != Some(0xffff) {
        return vec![PpcTeStyleRun {
            start: 0,
            style_index: 0,
            style: fallback,
        }];
    }
    let style_handle = memory
        .read_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
        .unwrap_or(0);
    let Some(style_ptr) = memory.read_u32_be(style_handle).filter(|ptr| *ptr != 0) else {
        return vec![PpcTeStyleRun {
            start: 0,
            style_index: 0,
            style: fallback,
        }];
    };
    let Some(style_table_handle) = memory
        .read_u32_be(style_ptr + PPC_TE_STYLE_TABLE_OFFSET)
        .filter(|handle| *handle != 0)
    else {
        return vec![PpcTeStyleRun {
            start: 0,
            style_index: 0,
            style: fallback,
        }];
    };
    let Some(style_table_ptr) = memory
        .read_u32_be(style_table_handle)
        .filter(|ptr| *ptr != 0)
    else {
        return vec![PpcTeStyleRun {
            start: 0,
            style_index: 0,
            style: fallback,
        }];
    };
    let n_runs = usize::from(
        memory
            .read_u16_be(style_ptr + PPC_TE_STYLE_N_RUNS_OFFSET)
            .unwrap_or(0),
    );
    let n_styles = usize::from(
        memory
            .read_u16_be(style_ptr + PPC_TE_STYLE_N_STYLES_OFFSET)
            .unwrap_or(0),
    );
    let max_runs = handles
        .iter()
        .find(|record| record.handle == style_handle)
        .map(|record| {
            usize::try_from(record.size.saturating_sub(PPC_TE_STYLE_RUNS_OFFSET) / 4)
                .unwrap_or(usize::MAX)
        })
        .unwrap_or(n_runs);
    let max_styles = handles
        .iter()
        .find(|record| record.handle == style_table_handle)
        .map(|record| usize::try_from(record.size / PPC_TE_ST_ELEMENT_SIZE).unwrap_or(usize::MAX))
        .unwrap_or(n_styles);
    let run_count = n_runs.min(max_runs).min(4096);
    let style_count = n_styles.min(max_styles).min(4096);
    if run_count == 0 || style_count == 0 {
        return vec![PpcTeStyleRun {
            start: 0,
            style_index: 0,
            style: fallback,
        }];
    }

    let mut runs = Vec::with_capacity(run_count);
    for run_index in 0..run_count {
        let run_ptr = style_ptr + PPC_TE_STYLE_RUNS_OFFSET + (run_index as u32 * 4);
        let style_index_word = memory.read_u16_be(run_ptr + 2).unwrap_or(0xffff);
        if style_index_word == 0xffff {
            break;
        }
        let style_index = usize::from(style_index_word);
        if style_index >= style_count {
            continue;
        }
        let element_ptr = style_table_ptr + style_index as u32 * PPC_TE_ST_ELEMENT_SIZE;
        let Some(style) = ppc_te_style_from_table_element(memory, element_ptr) else {
            continue;
        };
        runs.push(PpcTeStyleRun {
            start: usize::from(memory.read_u16_be(run_ptr).unwrap_or(0)).min(text_len),
            style_index,
            style,
        });
    }
    if runs.is_empty() {
        return vec![PpcTeStyleRun {
            start: 0,
            style_index: 0,
            style: fallback,
        }];
    }
    runs.sort_by_key(|run| run.start);
    let mut folded: Vec<PpcTeStyleRun> = Vec::with_capacity(runs.len() + 1);
    for run in runs {
        if let Some(last) = folded.last_mut() {
            if last.start == run.start {
                *last = run;
                continue;
            }
            if last.style == run.style {
                continue;
            }
        }
        folded.push(run);
    }
    if folded.first().is_none_or(|run| run.start != 0) {
        folded.insert(
            0,
            PpcTeStyleRun {
                start: 0,
                style_index: 0,
                style: fallback,
            },
        );
    }
    folded
}

pub(super) fn ppc_te_measure_text_width_styled(
    runs: &[PpcTeStyleRun],
    text: &[u8],
    start: usize,
    end: usize,
) -> i16 {
    let start = start.min(text.len());
    let end = end.min(text.len());
    text[start..end]
        .iter()
        .enumerate()
        .fold(0i16, |width, (index, byte)| {
            let style = ppc_te_style_at_offset(runs, start + index);
            width.saturating_add(ppc_text_width_bytes(
                style.font,
                style.size,
                style.face,
                &[*byte],
            ))
        })
}

pub(super) fn ppc_te_line_metrics_for_range(runs: &[PpcTeStyleRun], start: usize, end: usize) -> (i16, i16) {
    if start >= end {
        let style = ppc_te_style_at_offset(runs, start);
        return (style.line_height, style.ascent);
    }
    let mut line_height = 1i16;
    let mut ascent = 0i16;
    for offset in start..end {
        let style = ppc_te_style_at_offset(runs, offset);
        line_height = line_height.max(style.line_height);
        ascent = ascent.max(style.ascent);
    }
    (line_height, ascent)
}

pub(super) fn ppc_te_primary_font_and_size(memory: &mut PpcSectionMem, te_ptr: u32) -> (i16, i16) {
    if memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff) {
        let style_handle = memory
            .read_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
            .unwrap_or(0);
        let style_table = memory
            .read_u32_be(style_handle)
            .filter(|ptr| *ptr != 0)
            .and_then(|style_ptr| memory.read_u32_be(style_ptr + PPC_TE_STYLE_TABLE_OFFSET))
            .unwrap_or(0);
        if let Some(table_ptr) = memory.read_u32_be(style_table).filter(|ptr| *ptr != 0) {
            return (
                memory.read_u16_be(table_ptr + 6).unwrap_or(0) as i16,
                memory.read_u16_be(table_ptr + 10).unwrap_or(0) as i16,
            );
        }
    }
    (
        memory
            .read_u16_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
            .unwrap_or(0) as i16,
        memory
            .read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET)
            .unwrap_or(0) as i16,
    )
}

fn is_break(byte: u8, literal_lf: bool) -> bool {
    byte == b'\r' || (byte == b'\n' && !literal_lf)
}

// Chicago displays Control-J as a forward-delete symbol in a single-line
// dialog field. Ordinary TextEdit records still interpret LF as a break.
fn ppc_te_literal_lf(memory: &mut PpcSectionMem, te_handle: u32, te_ptr: u32, text: &[u8]) -> bool {
    if !text.contains(&b'\n') || text.contains(&b'\r') {
        return false;
    }
    let port = memory.read_u32_be(te_ptr + PPC_TE_IN_PORT_OFFSET).unwrap_or(0);
    let field = port.wrapping_add(crate::dialog_manager::DIALOG_TEXT_HANDLE_OFFSET);
    if port == 0 || memory.read_u32_be(field) != Some(te_handle)
        || memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff)
    {
        return false;
    }
    let (_, _, height, _) = ppc_te_metrics(memory, te_ptr);
    ppc_read_rect(memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET)
        .is_some_and(|(top, _, bottom, _)| bottom.saturating_sub(top) < height.saturating_mul(2))
}

#[allow(clippy::too_many_arguments)]
fn ppc_te_resize_handle_preserving_state(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    handle: u32,
    required_size: u32,
) -> i16 {
    // Classic TextEdit (TextEdit.a, TECalText / CalLines) unlocks its internal
    // handle around SetHandleSize when growing tables such as lineStarts and
    // restores the handle's state afterwards; callers that HLock(hTE) before
    // TEInsert/TECalText (such as Giza 2.1.7's welcome and story dialogs)
    // otherwise hit memFullErr and leave nLines at zero.
    let saved_state = allocator
        .as_deref()
        .and_then(|view| view.memory_manager.state_for_handle(handle));
    if let Some(state) = saved_state.filter(|state| state & 0x80 != 0) {
        if let Some(view) = allocator.as_deref_mut() {
            view.memory_manager
                .set_state_for_handle(handle, state & !0x80);
        }
    }
    let result = ppc_allocator_view_resize_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        handle,
        required_size,
    );
    if let Some(state) = saved_state.filter(|state| state & 0x80 != 0) {
        if let Some(view) = allocator.as_deref_mut() {
            view.memory_manager.set_state_for_handle(handle, state);
        }
    }
    result
}

pub(super) fn ppc_te_recalculate_layout(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    te_handle: u32,
) -> i16 {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return PPC_NIL_HANDLE_ERR;
    };
    let Some(text) = ppc_te_text_bytes(memory, handles, te_handle) else {
        return PPC_PARAM_ERR;
    };
    let (_, left, _, right) =
        ppc_read_rect(memory, te_ptr + PPC_TE_DEST_RECT_OFFSET).unwrap_or((0, 0, 0, i16::MAX));
    let max_width = right.saturating_sub(left).max(1);
    let styled = memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff);
    let style_runs = if styled {
        ppc_te_style_runs(memory, handles, te_handle, text.len())
    } else {
        Vec::new()
    };
    let (font, size) = ppc_te_primary_font_and_size(memory, te_ptr);
    let lines = if ppc_te_literal_lf(memory, te_handle, te_ptr, &text) {
        vec![crate::quickdraw::text::WrappedTextLine {
            start: 0,
            visible_end: text.len(),
            next: text.len(),
        }]
    } else {
        crate::quickdraw::text::wrap_classic_text(&text, max_width, |index, byte| {
            if styled {
                let style = ppc_te_style_at_offset(&style_runs, index);
                ppc_text_width_bytes(style.font, style.size, style.face, &[byte])
            } else {
                ppc_text_byte_advance_for_font(byte, font, size)
            }
        })
    };
    let starts = lines
        .iter()
        .map(|line| line.start.min(u16::MAX as usize) as u16)
        .collect::<Vec<_>>();
    let required_size = PPC_TE_REC_MIN_SIZE.max(
        PPC_TE_LINE_STARTS_OFFSET
            .saturating_add((starts.len() as u32).saturating_add(2).saturating_mul(2)),
    );
    let result = ppc_te_resize_handle_preserving_state(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        te_handle,
        required_size,
    );
    if result != PPC_NO_ERR {
        return result;
    }
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return PPC_PARAM_ERR;
    };
    let _ = memory.write_u16_be(
        te_ptr + PPC_TE_N_LINES_OFFSET,
        starts.len().min(u16::MAX as usize) as u16,
    );
    for (index, start) in starts.iter().copied().enumerate() {
        let _ = memory.write_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + index as u32 * 2, start);
    }
    let _ = memory.write_u16_be(
        te_ptr + PPC_TE_LINE_STARTS_OFFSET + starts.len() as u32 * 2,
        text.len().min(u16::MAX as usize) as u16,
    );
    let _ = memory.write_u16_be(
        te_ptr + PPC_TE_LINE_STARTS_OFFSET + starts.len().saturating_add(1) as u32 * 2,
        0,
    );
    if styled {
        let style_handle = memory
            .read_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
            .unwrap_or(0);
        if let Some(style_ptr) = memory.read_u32_be(style_handle).filter(|ptr| *ptr != 0) {
            let run_count = usize::from(
                memory
                    .read_u16_be(style_ptr + PPC_TE_STYLE_N_RUNS_OFFSET)
                    .unwrap_or(0),
            );
            let _ = memory.write_u16_be(
                style_ptr
                    .saturating_add(PPC_TE_STYLE_RUNS_OFFSET)
                    .saturating_add((run_count as u32).saturating_mul(4)),
                    text.len()
                        .saturating_add(1)
                        .min(u16::MAX as usize) as u16,
            );
            let _ = memory.write_u16_be(
                style_ptr
                    .saturating_add(PPC_TE_STYLE_RUNS_OFFSET)
                    .saturating_add((run_count as u32).saturating_mul(4))
                    .saturating_add(2),
                0xffff,
            );

            let lh_handle = memory
                .read_u32_be(style_ptr + PPC_TE_STYLE_LH_TABLE_OFFSET)
                .unwrap_or(0);
            if lh_handle != 0 {
                let required_lh_size = (lines.len().saturating_add(1) as u32)
                    .saturating_mul(PPC_TE_LH_ELEMENT_SIZE);
                let result = ppc_te_resize_handle_preserving_state(
                    allocator.as_deref_mut(),
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    lh_handle,
                    required_lh_size,
                );
                if result == PPC_NO_ERR {
                    if let Some(lh_ptr) = memory.read_u32_be(lh_handle).filter(|ptr| *ptr != 0) {
                        for line_index in 0..=lines.len() {
                            let (line_height, ascent) = if let Some(line) = lines.get(line_index) {
                                ppc_te_line_metrics_for_range(
                                    &style_runs,
                                    line.start.min(text.len()),
                                    line.next.min(text.len()),
                                )
                            } else {
                                ppc_te_line_metrics_for_range(
                                    &style_runs,
                                    text.len(),
                                    text.len(),
                                )
                            };
                            let offset =
                                lh_ptr.saturating_add(line_index as u32 * PPC_TE_LH_ELEMENT_SIZE);
                            let _ = memory.write_u16_be(offset, line_height as u16);
                            let _ = memory.write_u16_be(offset + 2, ascent as u16);
                        }
                    }
                }
            }
        }
    }
    PPC_NO_ERR
}

pub(super) fn ppc_te_write_style_table_element(
    memory: &mut PpcSectionMem,
    style_ptr: u32,
    style: PpcTeResolvedStyle,
) {
    let _ = memory.write_u16_be(style_ptr, 1);
    let _ = memory.write_u16_be(style_ptr + 2, style.line_height as u16);
    let _ = memory.write_u16_be(style_ptr + 4, style.ascent as u16);
    let _ = memory.write_u16_be(style_ptr + 6, style.font as u16);
    let _ = memory.write_u8(style_ptr + 8, style.face);
    let _ = memory.write_u16_be(style_ptr + 10, style.size as u16);
    let _ = memory.write_u16_be(style_ptr + 12, style.color.red);
    let _ = memory.write_u16_be(style_ptr + 14, style.color.green);
    let _ = memory.write_u16_be(style_ptr + 16, style.color.blue);
}

pub(super) fn ppc_te_set_style_for_range(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    te_handle: u32,
    range_start: usize,
    range_end: usize,
    mode: u16,
    text_style_ptr: u32,
    stored_metrics: Option<(i16, i16)>,
) -> bool {
    if text_style_ptr == 0 {
        return false;
    }
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return false;
    };
    if memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) != Some(0xffff) {
        return false;
    }
    let Some(text) = ppc_te_text_bytes(memory, handles, te_handle) else {
        return false;
    };
    let text_len = text.len();
    let range_start = range_start.min(text_len);
    let range_end = range_end.min(text_len);
    if range_start >= range_end {
        return false;
    }
    let existing_runs = ppc_te_style_runs(memory, handles, te_handle, text_len);
    if existing_runs.is_empty() {
        return false;
    }
    let requested_face = memory.read_u8(text_style_ptr + 2).unwrap_or(0);
    let toggle_face = mode & 0x0020 != 0 && mode & 0x0002 != 0;
    let remove_toggled_face = toggle_face
        && existing_runs.iter().enumerate().all(|(index, run)| {
            let run_end = existing_runs
                .get(index + 1)
                .map(|next| next.start)
                .unwrap_or(text_len);
            run_end <= range_start
                || run.start >= range_end
                || run.style.face & requested_face == requested_face
        });
    let mut transform = |mut style: PpcTeResolvedStyle| {
        if mode & 0x0001 != 0 {
            style.font = memory.read_u16_be(text_style_ptr).unwrap_or(0) as i16;
        }
        if mode & 0x0002 != 0 {
            style.face = if toggle_face {
                if remove_toggled_face {
                    style.face & !requested_face
                } else {
                    style.face | requested_face
                }
            } else {
                requested_face
            };
        }
        if mode & 0x0010 != 0 {
            let delta = memory.read_u16_be(text_style_ptr + 4).unwrap_or(0) as i16;
            style.size = style.size.saturating_add(delta).max(1);
        } else if mode & 0x0004 != 0 {
            style.size = memory.read_u16_be(text_style_ptr + 4).unwrap_or(0) as i16;
        }
        if mode & 0x0008 != 0 {
            style.color = PpcRgbColor {
                red: memory
                    .read_u16_be(text_style_ptr + 6)
                    .unwrap_or(style.color.red),
                green: memory
                    .read_u16_be(text_style_ptr + 8)
                    .unwrap_or(style.color.green),
                blue: memory
                    .read_u16_be(text_style_ptr + 10)
                    .unwrap_or(style.color.blue),
            };
        }
        style.size = ppc_te_font_lookup_size(style.size);
        if let Some((line_height, ascent)) = stored_metrics {
            style.line_height = line_height;
            style.ascent = ascent;
        } else {
            let metrics = get_font_metrics(style.font, style.size);
            style.line_height = metrics
                .ascent
                .saturating_add(metrics.descent)
                .saturating_add(metrics.leading)
                .max(1);
            style.ascent = metrics.ascent.max(0);
        }
        style
    };
    let old_range_end_style = ppc_te_style_at_offset(&existing_runs, range_end);
    let mut merged = Vec::with_capacity(existing_runs.len() + 2);
    for run in &existing_runs {
        if run.start < range_start || run.start >= range_end {
            merged.push((run.start, run.style));
        } else {
            merged.push((run.start, transform(run.style)));
        }
    }
    if !existing_runs.iter().any(|run| run.start == range_start) {
        merged.push((
            range_start,
            transform(ppc_te_style_at_offset(&existing_runs, range_start)),
        ));
    }
    if range_end < text_len && !existing_runs.iter().any(|run| run.start == range_end) {
        merged.push((range_end, old_range_end_style));
    }
    merged.sort_by_key(|(start, _)| *start);
    let mut folded = Vec::with_capacity(merged.len());
    for (start, style) in merged {
        if let Some((last_start, last_style)) = folded.last_mut() {
            if *last_start == start {
                *last_style = style;
                continue;
            }
            if *last_style == style {
                continue;
            }
        }
        folded.push((start, style));
    }
    if folded.first().is_none_or(|(start, _)| *start != 0) {
        folded.insert(0, (0, ppc_te_style_at_offset(&existing_runs, 0)));
    }
    let run_count = folded.len().min(u16::MAX as usize);
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return false;
    };
    let style_handle = memory
        .read_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
        .unwrap_or(0);
    if style_handle == 0 {
        return false;
    }
    let required_style_size =
        PPC_TE_STYLE_RUNS_OFFSET.saturating_add((run_count as u32 + 1).saturating_mul(4));
    if ppc_allocator_view_resize_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        style_handle,
        required_style_size,
    ) != PPC_NO_ERR
    {
        return false;
    }
    let Some(style_ptr) = memory.read_u32_be(style_handle).filter(|ptr| *ptr != 0) else {
        return false;
    };
    let mut style_table_handle = memory
        .read_u32_be(style_ptr + PPC_TE_STYLE_TABLE_OFFSET)
        .unwrap_or(0);
    if style_table_handle == 0 {
        style_table_handle = ppc_allocator_view_allocate_handle(
            allocator.as_deref_mut(),
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            (run_count as u32).saturating_mul(PPC_TE_ST_ELEMENT_SIZE),
            true,
        );
        if style_table_handle == 0 {
            return false;
        }
        let _ = memory.write_u32_be(style_ptr + PPC_TE_STYLE_TABLE_OFFSET, style_table_handle);
    }
    if ppc_allocator_view_resize_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        style_table_handle,
        (run_count as u32).saturating_mul(PPC_TE_ST_ELEMENT_SIZE),
    ) != PPC_NO_ERR
    {
        return false;
    }
    let Some(style_ptr) = memory.read_u32_be(style_handle).filter(|ptr| *ptr != 0) else {
        return false;
    };
    let Some(style_table_ptr) = memory
        .read_u32_be(style_table_handle)
        .filter(|ptr| *ptr != 0)
    else {
        return false;
    };
    let _ = memory.write_u16_be(style_ptr + PPC_TE_STYLE_N_RUNS_OFFSET, run_count as u16);
    let _ = memory.write_u16_be(style_ptr + PPC_TE_STYLE_N_STYLES_OFFSET, run_count as u16);
    for (index, (start, style)) in folded.iter().take(run_count).enumerate() {
        ppc_te_write_style_table_element(
            memory,
            style_table_ptr + index as u32 * PPC_TE_ST_ELEMENT_SIZE,
            *style,
        );
        let run_ptr = style_ptr + PPC_TE_STYLE_RUNS_OFFSET + index as u32 * 4;
        let _ = memory.write_u16_be(run_ptr, (*start).min(u16::MAX as usize) as u16);
        let _ = memory.write_u16_be(run_ptr + 2, index as u16);
    }
    let sentinel = style_ptr + PPC_TE_STYLE_RUNS_OFFSET + run_count as u32 * 4;
    let _ = memory.write_u16_be(
        sentinel,
        text_len.saturating_add(1).min(u16::MAX as usize) as u16,
    );
    let _ = memory.write_u16_be(sentinel + 2, 0xffff);
    true
}

pub(super) fn ppc_te_continuous_style(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    mode_ptr: u32,
    style_ptr: u32,
    te_handle: u32,
) -> bool {
    if mode_ptr == 0 || style_ptr == 0 {
        return false;
    }
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return false;
    };
    let Some(text) = ppc_te_text_bytes(memory, handles, te_handle) else {
        return false;
    };
    let requested_mode = memory.read_u16_be(mode_ptr).unwrap_or(0);
    let mut start = usize::from(
        memory
            .read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)
            .unwrap_or(0),
    );
    let mut end = usize::from(
        memory
            .read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)
            .unwrap_or(0),
    );
    if end < start {
        std::mem::swap(&mut start, &mut end);
    }
    start = start.min(text.len());
    end = end.min(text.len());
    let runs = ppc_te_style_runs(memory, handles, te_handle, text.len());
    let first = if start == end {
        ppc_te_null_style_resolved_style(memory, te_handle).unwrap_or_else(|| {
            ppc_te_style_at_offset(
                &runs,
                start.saturating_sub(1).min(text.len().saturating_sub(1)),
            )
        })
    } else {
        ppc_te_style_at_offset(&runs, start)
    };
    let mut common_mode = requested_mode;
    let mut common_face = first.face;
    let mut all_faces_equal = true;
    if start < end {
        for offset in start..end {
            let style = ppc_te_style_at_offset(&runs, offset);
            if requested_mode & 0x0001 != 0 && style.font != first.font {
                common_mode &= !0x0001;
            }
            if requested_mode & 0x0002 != 0 {
                if style.face != first.face {
                    all_faces_equal = false;
                }
                common_face &= style.face;
            }
            if requested_mode & 0x0004 != 0 && style.size != first.size {
                common_mode &= !0x0004;
            }
            if requested_mode & 0x0008 != 0 && style.color != first.color {
                common_mode &= !0x0008;
            }
        }
    }
    if requested_mode & 0x0002 != 0 && !all_faces_equal && common_face == 0 {
        common_mode &= !0x0002;
    }
    let _ = memory.write_u16_be(mode_ptr, common_mode);
    if requested_mode & 0x0001 != 0 {
        let _ = memory.write_u16_be(style_ptr, first.font as u16);
    }
    if requested_mode & 0x0002 != 0 {
        let _ = memory.write_u8(style_ptr + 2, common_face);
    }
    if requested_mode & 0x0004 != 0 {
        let _ = memory.write_u16_be(style_ptr + 4, first.size as u16);
    }
    if requested_mode & 0x0008 != 0 {
        let _ = memory.write_u16_be(style_ptr + 6, first.color.red);
        let _ = memory.write_u16_be(style_ptr + 8, first.color.green);
        let _ = memory.write_u16_be(style_ptr + 10, first.color.blue);
    }
    common_mode == requested_mode
}

pub(super) fn ppc_measure_text(
    memory: &mut PpcSectionMem,
    count: i16,
    text_ptr: u32,
    char_locs_ptr: u32,
    text_font: i16,
    text_size: i16,
    text_face: u8,
    extra: PpcTextExtra,
) {
    if count < 0 || char_locs_ptr == 0 {
        return;
    }
    let count = count as u32;
    let mut width = 0i16;
    let (mut spaces, mut nonspaces) = (0i32, 0i32);
    let mut previous_extra = 0i32;
    let _ = memory.write_u16_be(char_locs_ptr, 0);
    for index in 0..count {
        let byte = memory.read_u8(text_ptr.saturating_add(index)).unwrap_or(0);
        width = width.saturating_add(ppc_text_width_bytes(
            text_font,
            text_size,
            text_face,
            &[byte],
        ));
        spaces += i32::from(byte == b' ');
        nonspaces += i32::from(byte != b' ');
        let extra_width = extra.pixels(text_size, spaces, nonspaces);
        width = width.saturating_add(
            (extra_width - previous_extra).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16,
        );
        previous_extra = extra_width;
        let _ = memory.write_u16_be(
            char_locs_ptr.saturating_add((index + 1).saturating_mul(2)),
            width as u16,
        );
    }
}

pub(super) fn ppc_te_set_text(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    te_handle: u32,
    text: &[u8],
) -> i16 {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return PPC_NIL_HANDLE_ERR;
    };
    let text_handle = memory
        .read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET)
        .unwrap_or(0);
    if text_handle == 0 {
        return PPC_NIL_HANDLE_ERR;
    }
    let length = text.len().min(i16::MAX as usize);
    let result = ppc_allocator_view_resize_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        text_handle,
        length as u32,
    );
    if result != PPC_NO_ERR {
        return result;
    }
    let Some(text_ptr) = memory.read_u32_be(text_handle) else {
        return PPC_PARAM_ERR;
    };
    if !text.is_empty() && memory.write_bytes(text_ptr, &text[..length]).is_none() {
        return PPC_PARAM_ERR;
    }
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return PPC_PARAM_ERR;
    };
    // A click before the text was replaced cannot start a double-click in the new text.
    let _ = memory.write_u32_be(te_ptr + PPC_TE_CLICK_TIME_OFFSET, 0);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_LENGTH_OFFSET, length as u16);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, length as u16);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, length as u16);
    ppc_te_recalculate_layout(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        te_handle,
    )
}

pub(super) fn ppc_te_replace_selection(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    te_handle: u32,
    inserted: &[u8],
) -> i16 {
    let Some(mut buffer) = ppc_te_edit_buffer(memory, handles, te_handle) else {
        return PPC_NIL_HANDLE_ERR;
    };
    // An empty paste at the caret must preserve the previous click time.
    // With a selection, the same paste still deletes the selected text.
    if inserted.is_empty() && buffer.selection().is_empty() {
        return PPC_NO_ERR;
    }
    buffer.replace_selection(inserted);
    ppc_te_commit_edit_buffer(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        te_handle,
        &buffer,
    )
}

pub(super) fn ppc_te_edit_buffer(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    te_handle: u32,
) -> Option<crate::text_edit::TextEditBuffer> {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return None;
    };
    Some(crate::text_edit::TextEditBuffer::new(
        ppc_te_text_bytes(memory, handles, te_handle)?,
        usize::from(memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)?),
        usize::from(memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)?),
    ))
}

/// Moves a styled record's run starts across an edit so every run keeps the
/// characters it styled. Text (1993), pp. 2-21--2-22: deleted text takes its
/// runs with it, and inserted text takes the style of the character before
/// the insertion point (the first character's style at offset 0).
///
/// The edit is the span between the common prefix (no further than the old
/// selection start) and the common suffix of the old and new text.
pub(super) fn ppc_te_shift_style_runs_for_edit(
    memory: &mut PpcSectionMem,
    te_handle: u32,
    old_text: &[u8],
    new_text: &[u8],
    selection_start: usize,
) {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return;
    };
    if memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) != Some(0xffff) || old_text == new_text {
        return;
    }
    let Some(style_ptr) = memory
        .read_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
        .filter(|handle| *handle != 0)
        .and_then(|handle| memory.read_u32_be(handle))
        .filter(|ptr| *ptr != 0)
    else {
        return;
    };
    let shared = old_text.len().min(new_text.len());
    let prefix = old_text
        .iter()
        .zip(new_text)
        .take_while(|(old, new)| old == new)
        .count()
        .min(selection_start)
        .min(shared);
    let suffix = old_text
        .iter()
        .rev()
        .zip(new_text.iter().rev())
        .take_while(|(old, new)| old == new)
        .count()
        .min(shared - prefix);
    let deleted_end = old_text.len() - suffix;
    let inserted_end = new_text.len() - suffix;
    let run_count = memory
        .read_u16_be(style_ptr + PPC_TE_STYLE_N_RUNS_OFFSET)
        .unwrap_or(0)
        .min(4096);
    for run in 0..u32::from(run_count) {
        let run_ptr = style_ptr + PPC_TE_STYLE_RUNS_OFFSET + run * 4;
        let Some(start) = memory.read_u16_be(run_ptr).map(usize::from) else {
            continue;
        };
        if start == 0 || start < prefix {
            continue;
        }
        let moved = if start <= deleted_end {
            inserted_end
        } else {
            start - deleted_end + inserted_end
        };
        let _ = memory.write_u16_be(run_ptr, moved.min(u16::MAX as usize) as u16);
    }
}

pub(super) fn ppc_te_commit_edit_buffer(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    te_handle: u32,
    buffer: &crate::text_edit::TextEditBuffer,
) -> i16 {
    let previous = ppc_te_record_ptr(memory, te_handle).and_then(|te_ptr| {
        let start = memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)?;
        let end = memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)?;
        Some((
            ppc_te_text_bytes(memory, handles, te_handle)?,
            usize::from(start.min(end)),
        ))
    });
    if let Some((old_text, selection_start)) = previous {
        ppc_te_shift_style_runs_for_edit(memory, te_handle, &old_text, buffer.text(), selection_start);
    }
    let result = ppc_te_set_text(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        te_handle,
        buffer.text(),
    );
    if result != PPC_NO_ERR {
        return result;
    }
    if let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) {
        let selection = buffer.selection();
        let _ = memory.write_u16_be(
            te_ptr + PPC_TE_SEL_START_OFFSET,
            selection.start.min(i16::MAX as usize) as u16,
        );
        let _ = memory.write_u16_be(
            te_ptr + PPC_TE_SEL_END_OFFSET,
            selection.end.min(i16::MAX as usize) as u16,
        );
    }
    PPC_NO_ERR
}

pub(super) fn ppc_te_key(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    te_handle: u32,
    key: u8,
) -> i16 {
    let Some(mut buffer) = ppc_te_edit_buffer(memory, handles, te_handle) else {
        return PPC_NIL_HANDLE_ERR;
    };
    // A deletion at the corresponding boundary leaves the text unchanged.
    // Reinstalling it would discard the first click of a double-click.
    let selection = buffer.selection();
    if selection.is_empty()
        && ((key == 0x08 && selection.start == 0)
            || (key == 0x7f && selection.end == buffer.text().len()))
    {
        return PPC_NO_ERR;
    }
    if key == 0x7f {
        buffer.delete_forward();
    } else {
        buffer.apply_key(key);
    }
    ppc_te_commit_edit_buffer(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        te_handle,
        &buffer,
    )
}

pub(super) fn ppc_te_line_range(
    memory: &mut PpcSectionMem,
    te_ptr: u32,
    line: usize,
    text_len: usize,
) -> Option<(usize, usize)> {
    let line_count = usize::from(memory.read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET)?);
    if line >= line_count {
        return None;
    }
    let start =
        usize::from(memory.read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + line as u32 * 2)?)
            .min(text_len);
    let end = if line + 1 < line_count {
        usize::from(memory.read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + (line + 1) as u32 * 2)?)
            .min(text_len)
    } else {
        text_len
    };
    Some((start, end.max(start)))
}

pub(super) fn ppc_te_metrics(memory: &mut PpcSectionMem, te_ptr: u32) -> (i16, i16, i16, i16) {
    let (font, size) = ppc_te_primary_font_and_size(memory, te_ptr);
    let mut line_height = memory
        .read_u16_be(te_ptr + PPC_TE_LINE_HEIGHT_OFFSET)
        .unwrap_or(0) as i16;
    let mut ascent = memory
        .read_u16_be(te_ptr + PPC_TE_FONT_ASCENT_OFFSET)
        .unwrap_or(0) as i16;
    if line_height <= 0 || ascent < 0 {
        let (face, scale) = get_font_face_scaled(font, size);
        ascent = face.metrics.ascent.saturating_mul(scale);
        line_height = ascent
            .saturating_add(face.metrics.descent.saturating_mul(scale))
            .saturating_add(face.metrics.leading.saturating_mul(scale));
    }
    (font, size, line_height.max(1), ascent.max(0))
}

pub(super) fn ppc_te_point_to_offset(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    te_handle: u32,
    v: i16,
    h: i16,
) -> Option<usize> {
    ppc_te_hit_test(memory, handles, te_handle, v, h, PpcCaretMode::TextEdit)
        .map(|(caret, _)| caret)
}

#[derive(Clone, Copy)]
pub(super) enum PpcCaretMode {
    TextEdit,
    Dialog,
}

// The caret snaps to the nearest edge, but a double-click anywhere
// within a character selects the word containing that character.
pub(super) fn ppc_te_hit_test(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    te_handle: u32,
    v: i16,
    h: i16,
    mode: PpcCaretMode,
) -> Option<(usize, usize)> {
    let te_ptr = ppc_te_record_ptr(memory, te_handle)?;
    let text = ppc_te_text_bytes(memory, handles, te_handle)?;
    let (top, left, _, right) =
        ppc_read_rect(memory, te_ptr + PPC_TE_DEST_RECT_OFFSET).unwrap_or((0, 0, 0, 0));
    let styled = memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff);
    let style_runs = if styled {
        ppc_te_style_runs(memory, handles, te_handle, text.len())
    } else {
        Vec::new()
    };
    let (font, size, fallback_line_height, _) = ppc_te_metrics(memory, te_ptr);
    let line_count = usize::from(
        memory
            .read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET)
            .unwrap_or(0),
    );
    let target_v = i32::from(v.saturating_sub(top)).max(0);
    let mut line = 0;
    if line_count != 0 {
        let mut line_top = 0i32;
        for candidate in 0..line_count {
            let candidate_height = if styled {
                ppc_te_line_height(memory, te_ptr, candidate).max(1)
            } else {
                fallback_line_height
            };
            if target_v < line_top.saturating_add(i32::from(candidate_height))
                || candidate + 1 == line_count
            {
                line = candidate;
                break;
            }
            line_top = line_top.saturating_add(i32::from(candidate_height));
        }
    }
    let (start, end) =
        ppc_te_line_range(memory, te_ptr, line, text.len()).unwrap_or((text.len(), text.len()));
    let literal_lf = ppc_te_literal_lf(memory, te_handle, te_ptr, &text);
    let visible_end = (start..end)
        .rev()
        .find(|index| !is_break(text[*index], literal_lf))
        .map_or(start, |index| index + 1);
    let width = if styled {
        ppc_te_measure_text_width_styled(&style_runs, &text, start, visible_end)
    } else {
        ppc_text_bytes_advance_for_font(&text[start..visible_end], font, size)
    };
    let alignment = memory.read_u16_be(te_ptr + PPC_TE_JUST_OFFSET).unwrap_or(0) as i16;
    let line_left = crate::text_edit::aligned_line_left(left, right, width, alignment, 1);
    let target_x = h.saturating_sub(line_left);
    let mut advance = 0i16;
    for (index, byte) in text[start..visible_end].iter().copied().enumerate() {
        let char_width = if styled {
            let style = ppc_te_style_at_offset(&style_runs, start + index);
            ppc_text_width_bytes(style.font, style.size, style.face, &[byte])
        } else {
            ppc_text_byte_advance_for_font(byte, font, size)
        };
        let next = advance.saturating_add(char_width);
        // At a shared edge the Roman dialog caret follows the character,
        // but a double-click still targets that character.
        if matches!(mode, PpcCaretMode::Dialog) && target_x == next && char_width > 0 {
            return Some((start + index + 1, start + index));
        }
        if target_x < next {
            let glyph = start + index;
            let midpoint = advance.saturating_add(char_width / 2);
            // Roman dialog fields retain the leading caret through the
            // midpoint on both mouse-down and drag tracking.
            let trailing = match mode {
                PpcCaretMode::TextEdit => target_x >= midpoint,
                PpcCaretMode::Dialog => target_x > midpoint,
            };
            return Some((glyph + usize::from(trailing), glyph));
        }
        advance = next;
    }

    Some((visible_end, visible_end))
}

pub(super) fn ppc_te_record_word_bounds(
    memory: &mut PpcSectionMem,
    handle: u32,
    ptr: u32,
    text: &[u8],
    offset: usize,
) -> (usize, usize) {
    let literal_lf = ppc_te_literal_lf(memory, handle, ptr, text);
    ppc_te_word_bounds_with_lf(text, offset, literal_lf)
}

#[cfg(test)]
pub(super) fn ppc_te_word_bounds(text: &[u8], offset: usize) -> (usize, usize) {
    ppc_te_word_bounds_with_lf(text, offset, false)
}

pub(super) fn ppc_te_word_bounds_with_lf(
    text: &[u8],
    offset: usize,
    literal_lf: bool,
) -> (usize, usize) {
    let mut word_start = offset.min(text.len().saturating_sub(1));
    let mut word_end = word_start;
    let is_space = |b: u8| matches!(b, b' ' | 0xCA); // MacRoman nonbreaking space
    // Roman TextEdit joins hyphenated letters, but splits numeric ranges
    // and repeated hyphens. Keep accented MacRoman letters eligible.
    // A literal Forward Delete byte in stored text splits words like punctuation.
    let macroman_separator = |b: u8| {
        matches!(
            b,
            0x7F | 0xA0..=0xA6 | 0xA8..=0xAD | 0xB0..=0xBD | 0xC0..=0xC9
                | 0xD0..=0xD7 | 0xDA..=0xDD | 0xE0..=0xE4 | 0xF0
        )
    };
    let letter = |b: u8| {
        b.is_ascii_alphabetic() || (!b.is_ascii() && !is_space(b) && !macroman_separator(b))
    };
    // MacRoman £, ¥ and the currency sign (0xDB) prefix amounts like $.
    let prefix_mark = |b: u8| matches!(b, b'.' | b'$' | 0xA3 | 0xB4 | 0xDB);
    let prefix = |i: usize| {
        text.get(i).copied().is_some_and(prefix_mark)
            && text.get(i + 1).is_some_and(u8::is_ascii_digit)
    };
    let numeric_sign = |b: u8| matches!(b, b'%' | 0xA2 | 0xE4);
    let suffix = |i: usize| {
        i > 0 && text.get(i).copied().is_some_and(numeric_sign) && text[i - 1].is_ascii_digit()
    };
    // Visible control glyphs bind like punctuation on either side of
    // Option-Space. Control-J is a glyph only in single-line fields.
    let punctuation = |b: u8| {
        b.is_ascii_punctuation()
            || macroman_separator(b)
            || (matches!(b, 0x01..=0x08 | 0x0A..=0x1F) && !is_break(b, literal_lf))
    };
    let trailing_mark = |i: usize| {
        i > 0
            && text[i - 1] == 0xCA
            && text.get(i).copied().is_some_and(punctuation)
            && !prefix(i)
    };
    // Roman TextEdit keeps an embedded nonbreaking space inside a word.
    // Use the same boundary for clicks on the gap and scans from either side.
    let word_char = |b: u8| letter(b) || b.is_ascii_digit();
    // Classify consecutive nonbreaking spaces by their outer neighbors.
    // Cache the run so scanning a long gap in either direction stays linear.
    let mut last_gap = (0, 0, false);
    let mut space_break = |i: usize| match text.get(i) {
        Some(b' ') => true,
        Some(0xCA) => {
            let (start, end, breaks) = last_gap;
            if (start..end).contains(&i) {
                return breaks;
            }
            let mut start = i;
            let mut end = i + 1;
            while start > 0 && text[start - 1] == 0xCA {
                start -= 1;
            }
            while text.get(end) == Some(&0xCA) {
                end += 1;
            }
            // Beside a regular space, keep the run with the word on
            // its other side. Standalone whitespace still groups together.
            let left_space = start > 0 && text[start - 1] == b' ';
            let right_space = text.get(end) == Some(&b' ');
            let joins_left =
                start > 0 && (word_char(text[start - 1]) || punctuation(text[start - 1]));
            let joins_right =
                text.get(end).copied().is_some_and(word_char) || prefix(end) || trailing_mark(end);
            let breaks = if left_space {
                !joins_right
            } else if right_space {
                !joins_left
            } else {
                (start > 0 && !joins_left) || (end < text.len() && !joins_right)
            };
            last_gap = (start, end, breaks);
            breaks
        }
        _ => false,
    };
    if space_break(word_start) {
        while word_start > 0 && space_break(word_start - 1) {
            word_start -= 1;
        }
        while space_break(word_end) {
            word_end += 1;
        }
        return (word_start, word_end);
    }
    if trailing_mark(word_start) && !space_break(word_start - 1) {
        word_start -= 1;
    }
    let mut is_separator = |i: usize| match text[i] {
        // A numeric prefix following an embedded nonbreaking space
        // belongs to the same word even when scanning from the left.
        _ if i > 0 && text[i - 1] == 0xCA && prefix(i) => space_break(i - 1),
        // A mark already attached to the left can join the next word.
        _ if trailing_mark(i) && text.get(i + 1) == Some(&0xCA) => space_break(i + 1),
        0x00..=0x20 => true,
        // Periods and both forms of apostrophe join like neighbors only.
        b'.' | b'\'' | 0xD5 => {
            if i == 0 || i + 1 == text.len() {
                return true;
            }
            let (prev, next) = (text[i - 1], text[i + 1]);
            !((letter(prev) && letter(next)) || (prev.is_ascii_digit() && next.is_ascii_digit()))
        }
        // Like a comma, the MacRoman fraction slash joins adjacent digits.
        // ASCII '/' remains ordinary punctuation.
        b',' | 0xDA => {
            !(i > 0
                && text[i - 1].is_ascii_digit()
                && text.get(i + 1).is_some_and(u8::is_ascii_digit))
        }
        0xCA => space_break(i),
        // A numeric suffix normally ends the word, but an embedded
        // nonbreaking space connects it to the following word.
        _ if suffix(i) && text.get(i + 1) == Some(&0xCA) => space_break(i + 1),
        b if macroman_separator(b) => true,
        b'-' => !(i > 0 && letter(text[i - 1]) && text.get(i + 1).copied().is_some_and(letter)),
        b => b.is_ascii_punctuation(),
    };
    // Roman TextEdit attaches these marks on one side only. Start a
    // click on the mark at its digit, then include the mark after scanning
    // so it still separates adjacent words ("a$12", "12%34").
    // In "a.<NBSP>b" the period starts the second word. Keep it a
    // separator when scanning from the left, just like a numeric prefix.
    let starts_word = |i: usize| {
        prefix(i)
            || (text.get(i + 1) == Some(&0xCA)
                && punctuation(text[i])
                && !suffix(i)
                && !trailing_mark(i))
    };
    if starts_word(word_start) {
        word_start += 1;
    } else if suffix(word_start) {
        word_start -= 1;
    } else if word_start < text.len() && is_separator(word_start) {
        return (word_start, word_start + 1);
    }
    word_end = word_start;
    while word_start > 0 && !is_separator(word_start - 1) {
        word_start -= 1;
    }
    if word_start > 0 && starts_word(word_start - 1) {
        word_start -= 1;
    }
    while word_end < text.len() && !is_separator(word_end) {
        word_end += 1;
    }
    if suffix(word_end) || trailing_mark(word_end) {
        word_end += 1;
    }
    (word_start, word_end)
}

/// Returns the fixed caret or word bounds for subsequent drag tracking.
pub(super) fn ppc_te_click(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    te_handle: u32,
    (v, h): (i16, i16),
    mode: PpcCaretMode,
    extend: bool,
    tick_count: u32,
    direction: Option<&mut Option<(u32, u16, u16)>>,
) -> Option<(u16, u16)> {
    let previous = direction.as_deref().copied().flatten();
    let te_ptr = ppc_te_record_ptr(memory, te_handle)?;
    let text = ppc_te_text_bytes(memory, handles, te_handle)?;
    let (offset, glyph) = ppc_te_hit_test(memory, handles, te_handle, v, h, mode)?;

    let previous_time = memory
        .read_u32_be(te_ptr + PPC_TE_CLICK_TIME_OFFSET)
        .unwrap_or(0);
    let previous_offset = memory
        .read_u16_be(te_ptr + PPC_TE_CLICK_LOC_OFFSET)
        .unwrap_or(u16::MAX);
    let double_time = memory
        .read_u32_be(crate::memory::globals::addr::DOUBLE_TIME)
        .unwrap_or(PPC_DEFAULT_DOUBLE_TIME_TICKS);
    let repeated = previous_time != 0
        && previous_offset == offset as u16
        && tick_count.wrapping_sub(previous_time) <= double_time;
    // A prompt Shift-click can continue a whole-word selection, but
    // must not turn a lone insertion point into a selected word.
    let word = (repeated && !text.is_empty())
        .then(|| ppc_te_record_word_bounds(memory, te_handle, te_ptr, &text, glyph))
        .and_then(|(start, end)| {
            if !extend {
                return Some((start, end));
            }
            if !matches!(mode, PpcCaretMode::Dialog) {
                return None;
            }
            // A word drag can extend past the clicked word in either direction.
            // Keep the selection's left edge and snap back to the word end.
            let left = usize::from(memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)?);
            let right = usize::from(memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)?);
            // At the first caret, only an exact word selection can resume
            // word tracking. A wider selection uses ordinary Shift-click.
            if offset == start {
                return ((left, right) == (start, end)).then_some((start, end));
            }
            (left <= start && start < end && end <= right).then_some((left, end))
        });
    let (selection_start, selection_end, anchor) = if let Some((start, end)) = word {
        (start, end, (start, end))
    } else if extend {
        let old_start = usize::from(
            memory
                .read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)
                .unwrap_or(0),
        );
        let old_end = usize::from(
            memory
                .read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)
                .unwrap_or(0),
        );
        // Mac OS 8.1 single-line dialogs anchor each new Shift-click
        // from the sorted selection, even after a right-to-left drag.
        // Multiline fields keep the moving edge used by Shift-arrows.
        let previous = previous.filter(|_| {
            !matches!(mode, PpcCaretMode::Dialog)
                || memory.read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET).is_some_and(|n| n > 1)
        });
        let fixed = match previous {
            Some((handle, a, f)) if handle == te_handle
                && (usize::from(a.min(f)), usize::from(a.max(f))) == (old_start, old_end) =>
            {
                usize::from(a)
            }
            // With no tracked direction, Shift-clicking the start of a
            // selected word keeps its far edge anchored (Mac OS 8.1).
            _ if offset <= old_start => old_end,
            _ => old_start,
        };
        (fixed.min(offset), fixed.max(offset), (fixed, fixed))
    } else {
        (offset, offset, (offset, offset))
    };
    if let Some(direction) = direction {
        *direction = (extend && word.is_none()).then_some((te_handle, anchor.0 as u16, offset as u16));
    }
    let _ = memory.write_u16_be(
        te_ptr + PPC_TE_SEL_START_OFFSET,
        selection_start.min(i16::MAX as usize) as u16,
    );
    let _ = memory.write_u16_be(
        te_ptr + PPC_TE_SEL_END_OFFSET,
        selection_end.min(i16::MAX as usize) as u16,
    );
    let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_POINT_OFFSET, v as u16);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_SEL_POINT_OFFSET + 2, h as u16);
    let _ = memory.write_u16_be(te_ptr + PPC_TE_CLICK_LOC_OFFSET, offset as u16);
    let _ = memory.write_u32_be(te_ptr + PPC_TE_CLICK_TIME_OFFSET, tick_count);
    if matches!(mode, PpcCaretMode::Dialog) {
        let (_, state) = crate::text_edit::restarted_caret(tick_count);
        let _ = memory.write_u16_be(te_ptr + PPC_TE_CARET_STATE_OFFSET, state);
    }
    let _ = memory.write_u32_be(te_ptr + PPC_TE_CARET_TIME_OFFSET, tick_count);
    Some((
        anchor.0.min(i16::MAX as usize) as u16,
        anchor.1.min(i16::MAX as usize) as u16,
    ))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_te_draw_text_box(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    port: u32,
    text: &[u8],
    rect_ptr: u32,
    alignment: i16,
    text_mode: i16,
    text_size: i16,
    color: PpcRgbColor,
    explicit_index: Option<u8>,
) {
    let Some((top, left, bottom, right)) = ppc_read_rect(memory, rect_ptr) else {
        return;
    };
    let font = ppc_current_text_font(memory, port);
    let (face, scale) = get_font_face_scaled(font, text_size);
    let ascent = face.metrics.ascent.saturating_mul(scale);
    let line_height = ascent
        .saturating_add(face.metrics.descent.saturating_mul(scale))
        .saturating_add(face.metrics.leading.saturating_mul(scale))
        .max(1);
    let max_width = right.saturating_sub(left).max(1);
    let lines = crate::quickdraw::text::wrap_classic_text(text, max_width, |_, byte| {
        ppc_text_byte_advance_for_font(byte, font, text_size)
    });
    for (line_index, line) in lines.into_iter().enumerate() {
        let baseline = top
            .saturating_add(ascent)
            .saturating_add((line_index as i16).saturating_mul(line_height));
        if baseline.saturating_sub(ascent) >= bottom {
            break;
        }
        let bytes = &text[line.start..line.visible_end];
        let width = ppc_text_bytes_advance_for_font(bytes, font, text_size);
        let x = crate::text_edit::aligned_line_left(left, right, width, alignment, 1);
        let _ = ppc_draw_text_bytes(
            memory,
            gworlds,
            port,
            (x, baseline),
            font,
            text_size,
            text_mode,
            color,
            explicit_index,
            bytes,
        );
    }
}

pub(super) fn ppc_te_line_height(memory: &mut PpcSectionMem, te_ptr: u32, line: usize) -> i16 {
    if memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) != Some(0xffff) {
        return memory
            .read_u16_be(te_ptr + PPC_TE_LINE_HEIGHT_OFFSET)
            .unwrap_or(0) as i16;
    }
    let line_height_table = memory
        .read_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
        .filter(|handle| *handle != 0)
        .and_then(|handle| memory.read_u32_be(handle))
        .filter(|ptr| *ptr != 0)
        .and_then(|ptr| memory.read_u32_be(ptr + PPC_TE_STYLE_LH_TABLE_OFFSET))
        .filter(|handle| *handle != 0)
        .and_then(|handle| memory.read_u32_be(handle))
        .filter(|ptr| *ptr != 0);
    line_height_table
        .and_then(|ptr| memory.read_u16_be(ptr.wrapping_add(line as u32 * 4)))
        .unwrap_or(0) as i16
}

pub(super) fn ppc_te_get_height(
    memory: &mut PpcSectionMem,
    te_handle: u32,
    start_line: i32,
    end_line: i32,
) -> u32 {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return 0;
    };
    let line_count = i32::from(
        memory
            .read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET)
            .unwrap_or(0),
    );
    // Classic applications commonly pass 0 for the first line when asking
    // for the full text height (for example TEGetHeight(32767, 0, hTE)).
    // Line 0 is the first line in that convention.
    if start_line < 0 || end_line < start_line || line_count == 0 {
        return 0;
    }
    let start = (start_line.max(1) - 1).min(line_count) as usize;
    let end = end_line.min(line_count) as usize;
    let (_, _, fallback_height, _) = ppc_te_metrics(memory, te_ptr);
    let height = (start..end).fold(0i32, |height, line| {
        let line_height = ppc_te_line_height(memory, te_ptr, line);
        height.saturating_add(i32::from(if line_height > 0 {
            line_height
        } else {
            fallback_height
        }))
    });
    height.max(0) as u32
}

pub(super) fn ppc_te_get_point(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    te_handle: u32,
    offset: u16,
) -> u32 {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return 0;
    };
    let text = ppc_te_text_bytes(memory, handles, te_handle).unwrap_or_default();
    let offset = usize::from(offset).min(text.len());
    let line_count = usize::from(
        memory
            .read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET)
            .unwrap_or(0),
    );
    let mut line = 0usize;
    for candidate in 1..line_count {
        let start = usize::from(
            memory
                .read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + candidate as u32 * 2)
                .unwrap_or(u16::MAX),
        );
        if start <= offset {
            line = candidate;
        } else {
            break;
        }
    }
    let start = if line_count == 0 {
        0
    } else {
        ppc_te_line_range(memory, te_ptr, line, text.len())
            .map(|range| range.0)
            .unwrap_or(0)
    };
    let (top, left, _, right) =
        ppc_read_rect(memory, te_ptr + PPC_TE_DEST_RECT_OFFSET).unwrap_or((0, 0, 0, 0));
    let styled = memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff);
    let style_runs = if styled {
        ppc_te_style_runs(memory, handles, te_handle, text.len())
    } else {
        Vec::new()
    };
    let (font, size, fallback_line_height, _) = ppc_te_metrics(memory, te_ptr);
    let line_end = if line_count == 0 {
        0
    } else {
        ppc_te_line_range(memory, te_ptr, line, text.len())
            .map(|range| range.1)
            .unwrap_or(text.len())
    };
    let literal_lf = ppc_te_literal_lf(memory, te_handle, te_ptr, &text);
    let visible_end = (start..line_end)
        .rev()
        .find(|index| !is_break(text[*index], literal_lf))
        .map_or(start, |index| index + 1);
    let line_width = if styled {
        ppc_te_measure_text_width_styled(&style_runs, &text, start, visible_end)
    } else {
        ppc_text_bytes_advance_for_font(&text[start..visible_end], font, size)
    };
    let alignment = memory.read_u16_be(te_ptr + PPC_TE_JUST_OFFSET).unwrap_or(0) as i16;
    let line_left = crate::text_edit::aligned_line_left(left, right, line_width, alignment, 1);
    let prefix_end = offset.min(visible_end);
    let prefix_width = if styled {
        ppc_te_measure_text_width_styled(&style_runs, &text, start, prefix_end)
    } else {
        ppc_text_bytes_advance_for_font(&text[start..prefix_end], font, size)
    };
    let h = line_left.saturating_add(prefix_width);
    let mut v = top;
    for previous_line in 0..line {
        let previous_height = if styled {
            ppc_te_line_height(memory, te_ptr, previous_line).max(1)
        } else {
            fallback_line_height
        };
        v = v.saturating_add(previous_height);
    }
    (u32::from(v as u16) << 16) | u32::from(h as u16)
}

/// Inside Macintosh: Text (1993), p. 2-91: TESelView scrolls the text the
/// least distance that brings the selection start inside viewRect. Returns
/// the (dh, dv) TEScroll would need, or None when nothing has to move.
pub(super) fn ppc_te_sel_view_delta(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    te_handle: u32,
) -> Option<(i16, i16)> {
    let te_ptr = ppc_te_record_ptr(memory, te_handle)?;
    let sel_start = memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)?;
    let point = ppc_te_get_point(memory, handles, te_handle, sel_start);
    let (top, h) = ((point >> 16) as u16 as i16, point as u16 as i16);
    let styled = memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff);
    let line_height = if styled {
        let text_len = ppc_te_text_bytes(memory, handles, te_handle)
            .map(|text| text.len())
            .unwrap_or(0);
        let runs = ppc_te_style_runs(memory, handles, te_handle, text_len);
        ppc_te_style_at_offset(&runs, usize::from(sel_start)).line_height
    } else {
        ppc_te_metrics(memory, te_ptr).2
    }
    .max(1);
    let (view_top, view_left, view_bottom, view_right) =
        ppc_read_rect(memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET)?;
    let bottom = top.saturating_add(line_height);
    let dv = if top < view_top {
        view_top - top
    } else if bottom > view_bottom {
        (view_bottom - bottom).max(view_top - top)
    } else {
        0
    };
    let dh = if h < view_left {
        view_left - h
    } else if h >= view_right {
        view_right - 1 - h
    } else {
        0
    };
    (dh != 0 || dv != 0).then_some((dh, dv))
}

/// Moves destRect by (dh, dv), pinned to the text when requested. Returns
/// whether destRect actually moved.
pub(super) fn ppc_te_scroll(memory: &mut PpcSectionMem, te_handle: u32, dh: i16, dv: i16, pinned: bool) -> bool {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return false;
    };
    let Some((top, left, bottom, right)) = ppc_read_rect(memory, te_ptr + PPC_TE_DEST_RECT_OFFSET)
    else {
        return false;
    };
    let mut next_top = top.saturating_add(dv);
    let mut next_left = left.saturating_add(dh);
    let height = bottom.saturating_sub(top);
    let width = right.saturating_sub(left);
    if pinned {
        let (view_top, view_left, view_bottom, view_right) =
            ppc_read_rect(memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET)
                .unwrap_or((top, left, bottom, right));
        let line_count = usize::from(
            memory
                .read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET)
                .unwrap_or(0),
        );
        let (_, _, fallback_height, _) = ppc_te_metrics(memory, te_ptr);
        let content_height = (0..line_count).fold(0i16, |height, line| {
            let line_height = ppc_te_line_height(memory, te_ptr, line);
            height.saturating_add(if line_height > 0 {
                line_height
            } else {
                fallback_height
            })
        });
        next_top = if content_height <= view_bottom.saturating_sub(view_top) {
            view_top
        } else {
            next_top.clamp(view_bottom.saturating_sub(content_height), view_top)
        };
        next_left = if width <= view_right.saturating_sub(view_left) {
            view_left
        } else {
            next_left.clamp(view_right.saturating_sub(width), view_left)
        };
    }
    let _ = ppc_write_rect(
        memory,
        te_ptr + PPC_TE_DEST_RECT_OFFSET,
        next_top,
        next_left,
        next_top.saturating_add(height),
        next_left.saturating_add(width),
    );
    (next_top, next_left) != (top, left)
}

pub(super) fn ppc_te_scrap_handle(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
) -> u32 {
    let existing = memory
        .read_u32_be(crate::memory::globals::addr::TE_SCRP_HANDLE)
        .unwrap_or(0);
    if existing != 0 && memory.read_u32_be(existing).is_some() {
        return existing;
    }
    let handle = ppc_allocator_view_allocate_handle(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        0,
        true,
    );
    if handle != 0 {
        let _ = memory.write_u32_be(crate::memory::globals::addr::TE_SCRP_HANDLE, handle);
        let _ = memory.write_u16_be(crate::memory::globals::addr::TE_SCRP_LENGTH, 0);
    }
    handle
}

/// Inside Macintosh: Text (1993), p. 2-91: TEGetStyleScrapHandle returns a
/// new StScrpHandle describing each style run in the current selection, or
/// NIL for a monostyled record. An insertion point yields the style that
/// typing would use there.
pub(super) fn ppc_te_style_scrap_for_selection(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    te_handle: u32,
) -> u32 {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return 0;
    };
    if memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) != Some(0xffff) {
        return 0;
    }
    let text_len = ppc_te_text_bytes(memory, handles, te_handle)
        .map(|text| text.len())
        .unwrap_or(0);
    let mut start = usize::from(
        memory
            .read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)
            .unwrap_or(0),
    );
    let mut end = usize::from(
        memory
            .read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)
            .unwrap_or(0),
    );
    if end < start {
        std::mem::swap(&mut start, &mut end);
    }
    start = start.min(text_len);
    end = end.min(text_len);
    let runs = ppc_te_style_runs(memory, handles, te_handle, text_len);
    let mut elements: Vec<(u32, PpcTeResolvedStyle)> = Vec::new();
    if start == end {
        let style = ppc_te_null_style_resolved_style(memory, te_handle).unwrap_or_else(|| {
            ppc_te_style_at_offset(
                &runs,
                start.saturating_sub(1).min(text_len.saturating_sub(1)),
            )
        });
        elements.push((0, style));
    } else {
        elements.push((0, ppc_te_style_at_offset(&runs, start)));
        for run in runs
            .iter()
            .filter(|run| run.start > start && run.start < end)
        {
            if elements.last().map(|(_, style)| *style) != Some(run.style) {
                elements.push(((run.start - start) as u32, run.style));
            }
        }
    }
    let size = PPC_TE_SCRAP_STYLE_TAB_OFFSET + PPC_TE_SCRAP_ELEMENT_SIZE * elements.len() as u32;
    let handle = ppc_allocator_view_allocate_handle(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        size,
        true,
    );
    let Some(ptr) = memory.read_u32_be(handle).filter(|ptr| *ptr != 0) else {
        return 0;
    };
    let _ = memory.write_u16_be(ptr + PPC_TE_SCRAP_N_STYLES_OFFSET, elements.len() as u16);
    for (index, (start_char, style)) in elements.iter().enumerate() {
        let element =
            ptr + PPC_TE_SCRAP_STYLE_TAB_OFFSET + PPC_TE_SCRAP_ELEMENT_SIZE * index as u32;
        let _ = memory.write_u32_be(element, *start_char);
        let _ = memory.write_u16_be(
            element + PPC_TE_SCRAP_STYLE_HEIGHT_OFFSET,
            style.line_height as u16,
        );
        let _ = memory.write_u16_be(
            element + PPC_TE_SCRAP_STYLE_ASCENT_OFFSET,
            style.ascent as u16,
        );
        let _ = memory.write_u16_be(element + PPC_TE_SCRAP_STYLE_FONT_OFFSET, style.font as u16);
        let _ = memory.write_u8(element + PPC_TE_SCRAP_STYLE_FACE_OFFSET, style.face);
        let _ = memory.write_u16_be(element + PPC_TE_SCRAP_STYLE_SIZE_OFFSET, style.size as u16);
        for (offset, component) in [style.color.red, style.color.green, style.color.blue]
            .into_iter()
            .enumerate()
        {
            let _ = memory.write_u16_be(
                element + PPC_TE_SCRAP_STYLE_COLOR_OFFSET + 2 * offset as u32,
                component,
            );
        }
    }
    handle
}

pub(super) fn ppc_te_scrap_bytes(memory: &mut PpcSectionMem) -> Vec<u8> {
    let handle = memory
        .read_u32_be(crate::memory::globals::addr::TE_SCRP_HANDLE)
        .unwrap_or(0);
    let length = usize::from(
        memory
            .read_u16_be(crate::memory::globals::addr::TE_SCRP_LENGTH)
            .unwrap_or(0),
    );
    let Some(ptr) = memory.read_u32_be(handle).filter(|ptr| *ptr != 0) else {
        return Vec::new();
    };
    u32::try_from(length)
        .ok()
        .and_then(|length| ppc_memory_read_bytes(memory, ptr, length))
        .unwrap_or_default()
}

pub(super) fn ppc_te_set_scrap_bytes(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    bytes: &[u8],
) -> i16 {
    let handle = ppc_te_scrap_handle(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
    );
    if handle == 0 {
        return PPC_MEM_FULL_ERR;
    }
    let length = bytes.len().min(i16::MAX as usize);
    let result = ppc_allocator_view_resize_handle(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        handle,
        length as u32,
    );
    if result != PPC_NO_ERR {
        return result;
    }
    if length != 0 {
        let Some(ptr) = memory.read_u32_be(handle).filter(|ptr| *ptr != 0) else {
            return PPC_PARAM_ERR;
        };
        if memory.write_bytes(ptr, &bytes[..length]).is_none() {
            return PPC_PARAM_ERR;
        }
    }
    let _ = memory.write_u16_be(
        crate::memory::globals::addr::TE_SCRP_LENGTH,
        length as u16,
    );
    PPC_NO_ERR
}

pub(super) fn ppc_te_selected_bytes(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    te_handle: u32,
) -> Option<Vec<u8>> {
    Some(
        ppc_te_edit_buffer(memory, handles, te_handle)?
            .selected_text()
            .to_vec(),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_te_copy_or_cut(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    te_handle: u32,
    cut: bool,
) -> i16 {
    let Some(selected) = ppc_te_selected_bytes(memory, handles, te_handle) else {
        return PPC_NIL_HANDLE_ERR;
    };
    // Copy and Cut at an insertion point clear the previous TextEdit scrap.
    let result = ppc_te_set_scrap_bytes(
        allocator.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        &selected,
    );
    if result != PPC_NO_ERR || !cut || selected.is_empty() {
        return result;
    }
    ppc_te_replace_selection(
        allocator,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        te_handle,
        &[],
    )
}

/// Returns the top of every line, each line starting below the full height of
/// the lines before it. A styled record's lines have their own heights from
/// the line-height table, so a taller line pushes later lines down rather
/// than every line being placed at `index * its own height`.
/// Inside Macintosh: Text (1993), pp. 2-17 and 2-71.
#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_te_line_tops(
    memory: &mut PpcSectionMem,
    te_ptr: u32,
    text: &[u8],
    style_runs: &[PpcTeStyleRun],
    styled: bool,
    line_count: usize,
    top: i16,
    fallback_line_height: i16,
) -> Vec<i16> {
    let mut tops = Vec::with_capacity(line_count);
    let mut line_top = top;
    for line in 0..line_count {
        tops.push(line_top);
        let line_height = if styled {
            let start = usize::from(
                memory
                    .read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + line as u32 * 2)
                    .unwrap_or(0),
            )
            .min(text.len());
            let end = if line + 1 < line_count {
                usize::from(
                    memory
                        .read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + (line + 1) as u32 * 2)
                        .unwrap_or(text.len() as u16),
                )
                .min(text.len())
            } else {
                text.len()
            };
            ppc_te_line_metrics_for_range(style_runs, start, end).0
        } else {
            fallback_line_height
        };
        line_top = line_top.saturating_add(line_height);
    }
    tops
}

pub(super) fn ppc_te_draw(
    memory: &mut PpcSectionMem,
    handles: &[PpcHandleRecord],
    gworlds: &[PpcGWorldRecord],
    te_handle: u32,
    fallback_port: u32,
    fallback_color: PpcRgbColor,
    fore_indices: &HashMap<u32, u8>,
) {
    let Some(te_ptr) = ppc_te_record_ptr(memory, te_handle) else {
        return;
    };
    let Some(text) = ppc_te_text_bytes(memory, handles, te_handle) else {
        return;
    };
    let (top, left, _, right) =
        ppc_read_rect(memory, te_ptr + PPC_TE_DEST_RECT_OFFSET).unwrap_or((0, 0, 0, 0));
    let styled = memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET) == Some(0xffff);
    let (font, size, fallback_line_height, fallback_ascent) = ppc_te_metrics(memory, te_ptr);
    let style_runs = if styled {
        ppc_te_style_runs(memory, handles, te_handle, text.len())
    } else {
        Vec::new()
    };
    let port = memory
        .read_u32_be(te_ptr + PPC_TE_IN_PORT_OFFSET)
        .filter(|port| *port != 0 && ppc_port_is_open(gworlds, *port))
        .unwrap_or(fallback_port);
    let explicit_index = (!styled)
        .then(|| fore_indices.get(&port).copied())
        .flatten();
    let mode = memory
        .read_u16_be(te_ptr + PPC_TE_TX_MODE_OFFSET)
        .unwrap_or(PPC_QD_TEXT_MODE_SRC_OR as u16) as i16;
    let n_lines = usize::from(
        memory
            .read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET)
            .unwrap_or(0),
    );
    let lines = crate::text_edit::record_lines(
        n_lines,
        |line| {
            memory
                .read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + line as u32 * 2)
                .map(usize::from)
        },
        text.len(),
    );
    let line_count = lines.len();
    let active = memory
        .read_u16_be(te_ptr + PPC_TE_ACTIVE_OFFSET)
        .unwrap_or(0)
        != 0;
    let selection_start = memory
        .read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)
        .unwrap_or(0) as usize;
    let selection_end = memory
        .read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)
        .unwrap_or(0) as usize;
    // Text (1993), pp. 2-16 and 2-29: viewRect bounds the visible portion of
    // the text, so drawing is clipped to it.
    let view_clip = ppc_read_rect(memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET);
    let view = view_clip.unwrap_or((0, 0, 0, 0));
    let line_tops = ppc_te_line_tops(
        memory,
        te_ptr,
        &text,
        &style_runs,
        styled,
        line_count,
        top,
        fallback_line_height,
    );
    let literal_lf = ppc_te_literal_lf(memory, te_handle, te_ptr, &text);
    let trailing = |byte| byte == b' ' || is_break(byte, literal_lf);
    for (line, &(start, end)) in lines.iter().enumerate() {
        let mut visible_end = end;
        while visible_end > start && trailing(text[visible_end - 1]) {
            visible_end -= 1;
        }
        let width = if styled {
            ppc_te_measure_text_width_styled(&style_runs, &text, start, visible_end)
        } else {
            ppc_text_width_bytes(
                font,
                size,
                ppc_current_text_style(memory, port),
                &text[start..visible_end],
            )
        };
        let alignment = memory.read_u16_be(te_ptr + PPC_TE_JUST_OFFSET).unwrap_or(0) as i16;
        let line_left = crate::text_edit::aligned_line_left(left, right, width, alignment, 1);
        let (line_height, ascent) = if styled {
            ppc_te_line_metrics_for_range(&style_runs, start, end)
        } else {
            (fallback_line_height, fallback_ascent)
        };
        let baseline = line_tops[line].saturating_add(ascent);
        if styled {
            let mut offset = start;
            let mut pen = line_left;
            while offset < visible_end {
                let style = ppc_te_style_at_offset(&style_runs, offset);
                let run_end = style_runs
                    .iter()
                    .find(|run| run.start > offset)
                    .map(|run| run.start)
                    .unwrap_or(visible_end)
                    .min(visible_end)
                    .max(offset + 1);
                let advance = ppc_draw_text_bytes_styled_clipped(
                    memory,
                    gworlds,
                    port,
                    (pen, baseline),
                    style.font,
                    style.size,
                    mode,
                    style.color,
                    None,
                    style.face,
                    view_clip,
                    &text[offset..run_end],
                );
                pen = pen.saturating_add(advance);
                offset = run_end;
            }
        } else {
            let _ = ppc_draw_text_bytes_clipped(
                memory,
                gworlds,
                port,
                (line_left, baseline),
                font,
                size,
                mode,
                fallback_color,
                explicit_index,
                view_clip,
                &text[start..visible_end],
            );
        }
        if active && selection_start != selection_end {
            // Text (1993), pp. 2-51--2-52: highlight each selected line segment.
            let selected_start = selection_start.min(selection_end).max(start);
            let selected_end = selection_start.max(selection_end).min(visible_end);
            // TextEdit.a (ChkBounds): a block that ends at the end of its
            // line is unbounded on the right in left-to-right text, so the
            // highlight runs to the view edge, even over trailing spaces.
            let reaches_line_end = selection_start.max(selection_end) >= end
                && matches!(alignment, 0 | -2);
            if selected_start < selected_end || (reaches_line_end && selected_start < end) {
                let measure = |end| {
                    if styled {
                        ppc_te_measure_text_width_styled(&style_runs, &text, start, end)
                    } else {
                        ppc_text_bytes_advance_for_font(&text[start..end], font, size)
                    }
                };
                let selection_left = if selected_start == start && matches!(alignment, 0 | -2) {
                    left
                } else {
                    line_left.saturating_add(measure(selected_start))
                };
                let selection_right = if reaches_line_end {
                    view.3
                } else {
                    line_left.saturating_add(measure(selected_end))
                };
                let line_top = baseline.saturating_sub(ascent);
                let selection = (
                    line_top.max(view.0),
                    selection_left.max(view.1),
                    line_top.saturating_add(line_height).min(view.2),
                    selection_right.min(view.3),
                );
                if !ppc_draw_themed_selection(memory, gworlds, port, selection) {
                    ppc_invert_rect_bounds(memory, gworlds, port, selection);
                }
            }
        }
    }

    let sel_start = usize::from(
        memory
            .read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET)
            .unwrap_or(0),
    );
    let sel_end = usize::from(
        memory
            .read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET)
            .unwrap_or(0),
    );
    let caret_state = memory
        .read_u16_be(te_ptr + PPC_TE_CARET_STATE_OFFSET)
        .unwrap_or(0);
    if crate::text_edit::caret_shown(active, (sel_start, sel_end), caret_state) {
        if let Some(line) = crate::text_edit::caret_line(lines.iter().copied(), sel_start) {
            let (start, end) = lines[line];
            'caret: {
                let mut visible_end = end;
                while visible_end > start && trailing(text[visible_end - 1]) {
                    visible_end -= 1;
                }
                let (line_height, _) = if styled {
                    ppc_te_line_metrics_for_range(&style_runs, start, end)
                } else {
                    (fallback_line_height, fallback_ascent)
                };
                let width = if styled {
                    ppc_te_measure_text_width_styled(&style_runs, &text, start, visible_end)
                } else {
                    ppc_text_width_bytes(
                        font,
                        size,
                        ppc_current_text_style(memory, port),
                        &text[start..visible_end],
                    )
                };
                let alignment = memory.read_u16_be(te_ptr + PPC_TE_JUST_OFFSET).unwrap_or(0) as i16;
                let line_left =
                    crate::text_edit::aligned_line_left(left, right, width, alignment, 1);
                // Text (1993), p. 2-11: the insertion point follows every
                // character before it, including trailing spaces; only a
                // line's closing break is not measured.
                let mut break_start = end;
                while break_start > start && is_break(text[break_start - 1], literal_lf) {
                    break_start -= 1;
                }
                let caret_offset = sel_start.min(break_start).max(start);
                let measured = if styled {
                    ppc_te_measure_text_width_styled(&style_runs, &text, start, caret_offset)
                } else {
                    ppc_text_width_bytes(
                        font,
                        size,
                        ppc_current_text_style(memory, port),
                        &text[start..caret_offset],
                    )
                };
                let line_top = line_tops[line];
                let line_bottom = line_top.saturating_add(line_height);
                let caret_width = ppc_ui_theme(gworlds).provider().text_theme().caret_width;
                let Some(caret) = crate::text_edit::caret_rect(
                    (line_top, line_bottom),
                    line_left,
                    measured,
                    caret_offset > start,
                    caret_width,
                    view_clip.unwrap_or((i16::MIN, i16::MIN, i16::MAX, i16::MAX)),
                ) else {
                    break 'caret;
                };
                let theme = ppc_ui_theme(gworlds);
                if theme == UiThemeId::ClassicSystem7 {
                    // The insertion point overlaps the previous glyph's last
                    // column. Invert its ink as well as the background.
                    ppc_invert_rect_bounds(memory, gworlds, port, caret);
                } else {
                    let _ = ppc_paint_rect_bounds(
                        memory,
                        gworlds,
                        port,
                        caret,
                        ppc_theme_rgb(theme.provider().palette().selection),
                        explicit_index,
                    );
                }
                break 'caret;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_te_cleanup_handles(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    allocated: &[u32],
) {
    for handle in allocated.iter().copied().rev() {
        ppc_te_forget_handle(
            allocator.as_deref_mut(),
            None,
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            handle,
        );
    }
}

pub(super) fn ppc_te_forget_handle(
    allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    legacy_handle_states: Option<&mut Vec<PpcHandleStateRecord>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    handle: u32,
) {
    if handle == 0 {
        return;
    }
    if let Some(allocator) = allocator {
        let _ = allocator.dispose_handle(
            memory,
            heap_cursor,
            heap_limit,
            last_mem_error,
            handles,
            handle,
        );
    } else {
        if let Some(index) = handles.iter().position(|record| record.handle == handle) {
            handles.remove(index);
            let _ = memory.write_u32_be(handle, 0);
        }
        if let Some(handle_states) = legacy_handle_states {
            ppc_forget_handle_state(handle, handle_states);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_te_dispose(
    mut allocator: Option<&mut PpcProcessAllocatorView<'_>>,
    mut legacy_handle_states: Option<&mut Vec<PpcHandleStateRecord>>,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    te_handle: u32,
) {
    let Some(te_ptr) = memory.read_u32_be(te_handle).filter(|ptr| *ptr != 0) else {
        return;
    };
    let h_text = memory
        .read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET)
        .unwrap_or(0);
    let styled = memory
        .read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET)
        .is_some_and(|size| size == 0xffff);
    if styled {
        let style_handle = memory
            .read_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
            .unwrap_or(0);
        if let Some(style_ptr) = memory.read_u32_be(style_handle).filter(|ptr| *ptr != 0) {
            let style_table = memory
                .read_u32_be(style_ptr + PPC_TE_STYLE_TABLE_OFFSET)
                .unwrap_or(0);
            let lh_table = memory
                .read_u32_be(style_ptr + PPC_TE_STYLE_LH_TABLE_OFFSET)
                .unwrap_or(0);
            let null_style = memory
                .read_u32_be(style_ptr + PPC_TE_STYLE_NULL_STYLE_OFFSET)
                .unwrap_or(0);
            let null_scrap = memory
                .read_u32_be(null_style)
                .filter(|ptr| *ptr != 0)
                .and_then(|ptr| memory.read_u32_be(ptr + PPC_TE_NULL_STYLE_SCRAP_OFFSET))
                .unwrap_or(0);
            for nested in [style_table, lh_table, null_scrap, null_style, style_handle] {
                ppc_te_forget_handle(
                    allocator.as_deref_mut(),
                    legacy_handle_states.as_deref_mut(),
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    nested,
                );
            }
        }
    }
    ppc_te_forget_handle(
        allocator.as_deref_mut(),
        legacy_handle_states.as_deref_mut(),
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        h_text,
    );
    ppc_te_forget_handle(
        allocator,
        legacy_handle_states,
        memory,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        te_handle,
    );
}
