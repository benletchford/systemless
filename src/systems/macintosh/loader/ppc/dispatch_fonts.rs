//! Typed Font Manager and text-measurement dispatch for PowerPC imports.

use super::*;

pub(super) struct PpcFontDispatchContext<'a> {
    pub(super) binding: &'a PpcImportBinding,
    pub(super) cpu: &'a mut PpcCpu,
    pub(super) memory: &'a mut PpcSectionMem,
    pub(super) toolbox_startup: &'a mut PpcToolboxStartupState,
    pub(super) gworlds: &'a [PpcGWorldRecord],
    pub(super) current_gworld: u32,
    pub(super) quickdraw_text_mode: &'a mut i16,
    pub(super) quickdraw_text_size: &'a mut i16,
    pub(super) quickdraw_fore_color: &'a PpcRgbColor,
    pub(super) quickdraw_fore_indices: &'a HashMap<u32, u8>,
    pub(super) quickdraw_pen_h: &'a mut i16,
    pub(super) quickdraw_pen_v: &'a mut i16,
    pub(super) vfs_resources: &'a mut ProcessVfsResourceRecords,
    pub(super) process_memory_manager: &'a mut ProcessNativeMemoryManager,
    pub(super) heap_cursor: &'a mut u32,
    pub(super) heap_limit: u32,
    pub(super) last_mem_error: &'a mut i16,
    pub(super) handles: &'a mut Vec<PpcHandleRecord>,
    pub(super) current_resource_refnum: i16,
    pub(super) last_resource_error: &'a mut i16,
}

pub(super) fn dispatch_font_import(context: PpcFontDispatchContext<'_>) -> Option<PpcImportAction> {
    let PpcFontDispatchContext {
        binding,
        cpu,
        memory,
        toolbox_startup,
        gworlds,
        current_gworld,
        quickdraw_text_mode,
        quickdraw_text_size,
        quickdraw_fore_color,
        quickdraw_fore_indices,
        quickdraw_pen_h,
        quickdraw_pen_v,
        vfs_resources,
        process_memory_manager,
        heap_cursor,
        heap_limit,
        last_mem_error,
        handles,
        current_resource_refnum,
        last_resource_error,
    } = context;

    if let Some(action) = ppc_call_replaced_text_proc(binding, cpu, memory, current_gworld) {
        return Some(action);
    }
    match binding.dispatcher_target {
        PpcImportDispatcherTarget::FMSwapFont => {
            let result = font_swap::swap_font(
                cpu.gpr[3],
                memory,
                process_memory_manager,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                current_resource_refnum,
                last_resource_error,
            );
            Some(PpcImportAction::Return(result))
        }
        PpcImportDispatcherTarget::SetPreserveGlyph => {
            // Inside Macintosh: Text (1993), 4-62 through 4-63.
            toolbox_startup.preserve_glyph = cpu.gpr[3] != 0;
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetPreserveGlyph => {
            Some(PpcImportAction::Return(u32::from(toolbox_startup.preserve_glyph)))
        }
        PpcImportDispatcherTarget::SetOutlinePreferred => {
            toolbox_startup.outline_preferred = cpu.gpr[3] != 0;
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetOutlinePreferred => Some(PpcImportAction::Return(u32::from(
            toolbox_startup.outline_preferred,
        ))),
        PpcImportDispatcherTarget::IsMetric => {
            // The active Roman numeric-format resource has metricSys = 0.
            // Inside Macintosh: Operating System Utilities (1994), 4-48.
            Some(PpcImportAction::Return(0))
        }
        // Inside Macintosh: Text (1993), p. 4-53: GetSysFont returns the
        // system font ID. Systemless models the standard systemFont value.
        PpcImportDispatcherTarget::GetSysFont => Some(PpcImportAction::Return(0)),
        // Inside Macintosh: Text (1993), p. 4-54: GetAppFont returns ApFontID.
        // The global starts as Geneva (family ID 3), the standard Roman
        // application font.
        PpcImportDispatcherTarget::GetAppFont => Some(PpcImportAction::Return(ppc_i16_result(
            memory
                .read_u16_be(crate::memory::globals::addr::AP_FONT_ID)
                .unwrap_or(crate::memory::globals::DEFAULT_AP_FONT_ID) as i16,
        ))),
        PpcImportDispatcherTarget::FontToScript => {
            // FontToScript maps a font family ID to an enabled script.
            // Inside Macintosh: Text (1993), pp. 6-22 to 6-24, 6-82 to 6-83.
            let script = crate::text_utils::font_id_to_enabled_script(cpu.gpr[3] as i16);
            Some(PpcImportAction::Return(script as u32))
        }
        PpcImportDispatcherTarget::VisibleLength => {
            // VisibleLength excludes whitespace at the display end of a
            // Roman, left-to-right style run without changing its contents.
            // Inside Macintosh: Text (1993), pp. 3-36 to 3-38, 3-82.
            let len = (cpu.gpr[4] as i32).max(0) as usize;
            if len == 0 {
                return Some(PpcImportAction::Return(0));
            }
            if !ppc_memory_can_read_bytes(memory, cpu.gpr[3], len as u32) {
                return None;
            }
            let bytes = ppc_memory_read_bytes(memory, cpu.gpr[3], len as u32)?;
            let visible = crate::text_utils::evaluate_visible_length(&bytes) as u32;
            Some(PpcImportAction::Return(visible))
        }
        // The same reference specifies that GetDefFontSize returns
        // SysFontSize, using 12 points when that low-memory value is zero.
        // Systemless currently models the default system font at 12 points.
        PpcImportDispatcherTarget::GetDefFontSize => Some(PpcImportAction::Return(12)),
        PpcImportDispatcherTarget::GetFontName | PpcImportDispatcherTarget::GetFontNameCString => {
            let font_id = cpu.gpr[3] as u16 as i16;
            let name = font_name_for_id(font_id)
                .map(str::to_owned)
                .or_else(|| ppc_vfs_font_name_for_id(vfs_resources, font_id))
                .unwrap_or_default();
            if binding.dispatcher_target == PpcImportDispatcherTarget::GetFontNameCString {
                let mut bytes = name.into_bytes();
                bytes.truncate(255);
                bytes.push(0);
                let _ = memory.write_bytes(cpu.gpr[4], &bytes);
            } else {
                let _ = ppc_write_pstring_bytes(memory, cpu.gpr[4], name.as_bytes());
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::InitFonts => {
            toolbox_startup.fonts_initialized = true;
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::MeasureText => {
            let count = cpu.gpr[3] as u16 as i16;
            let text_font = ppc_current_text_font(memory, current_gworld);
            let text_face = ppc_current_text_style(memory, current_gworld);
            let extra = PpcTextExtra::of_port(memory, current_gworld);
            ppc_measure_text(
                memory,
                count,
                cpu.gpr[4],
                cpu.gpr[5],
                text_font,
                *quickdraw_text_size,
                text_face,
                extra,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::RealFont => {
            let font = cpu.gpr[3] as u16 as i16;
            let size = cpu.gpr[4] as u16 as i16;
            Some(PpcImportAction::Return(u32::from(
                font != FONT_APPLICATION
                    && get_font_face(font, ppc_te_font_lookup_size(size)).is_some(),
            )))
        }
        PpcImportDispatcherTarget::TextWidth => {
            let text_font = ppc_current_text_font(memory, current_gworld);
            let text_face = ppc_current_text_style(memory, current_gworld);
            Some(PpcImportAction::Return(ppc_text_width(
                cpu,
                memory,
                text_font,
                *quickdraw_text_size,
                text_face,
                current_gworld,
            )))
        }
        PpcImportDispatcherTarget::TruncString => {
            let font = ppc_current_text_font(memory, current_gworld);
            let style = ppc_current_text_style(memory, current_gworld);
            let extra = PpcTextExtra::of_port(memory, current_gworld);
            Some(PpcImportAction::Return(ppc_i16_result(ppc_trunc_string(
                memory,
                cpu.gpr[4],
                cpu.gpr[3] as u16 as i16,
                cpu.gpr[5] as u16,
                font,
                *quickdraw_text_size,
                style,
                extra,
            ))))
        }
        PpcImportDispatcherTarget::StringWidth | PpcImportDispatcherTarget::StringWidthCString => {
            // stringwidth converts the caller's C string to Pascal form in place
            // for the call and back afterwards, like drawstring.
            let c_string = binding.dispatcher_target == PpcImportDispatcherTarget::StringWidthCString;
            if c_string {
                ppc_c2pstr(cpu, memory);
            }
            let text_font = ppc_current_text_font(memory, current_gworld);
            let text_face = ppc_current_text_style(memory, current_gworld);
            let width = ppc_read_pascal_string(memory, cpu.gpr[3])
                .map(|bytes| {
                    (i32::from(ppc_text_width_bytes(
                        text_font,
                        *quickdraw_text_size,
                        text_face,
                        &bytes,
                    )) + PpcTextExtra::of_port(memory, current_gworld)
                        .width(*quickdraw_text_size, &bytes))
                    .max(0) as u32
                })
                .unwrap_or(0);
            if c_string {
                ppc_p2cstr(cpu, memory);
            }
            Some(PpcImportAction::Return(width))
        }
        PpcImportDispatcherTarget::CharWidth => {
            let text_font = ppc_current_text_font(memory, current_gworld);
            let text_face = ppc_current_text_style(memory, current_gworld);
            let bytes = [(cpu.gpr[3] & 0xff) as u8];
            Some(PpcImportAction::Return(
                (i32::from(ppc_text_width_bytes(
                    text_font,
                    *quickdraw_text_size,
                    text_face,
                    &bytes,
                )) + PpcTextExtra::of_port(memory, current_gworld)
                    .width(*quickdraw_text_size, &bytes))
                .max(0) as u32,
            ))
        }
        PpcImportDispatcherTarget::GetFontInfo => {
            let text_font = ppc_current_text_font(memory, current_gworld);
            let text_face = ppc_current_text_style(memory, current_gworld);
            ppc_get_font_info(
                memory,
                cpu.gpr[3],
                text_font,
                *quickdraw_text_size,
                text_face,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FontMetrics => {
            if cpu.gpr[3] == 0 || !ppc_memory_can_write_bytes(memory, cpu.gpr[3], 20) {
                return Some(PpcImportAction::ReturnPreserve);
            }
            let text_font = ppc_current_text_font(memory, current_gworld);
            let style = ppc_current_text_style(memory, current_gworld);
            ppc_font_metrics(memory, cpu.gpr[3], text_font, *quickdraw_text_size, style);
            let table = ppc_width_table_bytes(text_font, *quickdraw_text_size, style);
            let mut handle = memory.read_u32_be(PPC_WIDTH_TAB_HANDLE_ADDR).unwrap_or(0);
            // Reuse the table only while it is still a live handle that holds it; a
            // disposed, emptied or resized handle must not become a stray write.
            let table_ptr = handles
                .iter()
                .any(|record| record.handle == handle && record.size >= table.len() as u32)
                .then(|| memory.read_u32_be(handle))
                .flatten()
                .filter(|ptr| *ptr != 0 && ppc_memory_can_write_bytes(memory, *ptr, table.len() as u32));
            if let Some(table_ptr) = table_ptr {
                let _ = memory.write_bytes(table_ptr, &table);
            } else {
                let mut allocator = PpcProcessAllocatorView {
                    memory_manager: process_memory_manager,
                };
                handle = ppc_allocator_view_allocate_handle_with_bytes(
                    Some(&mut allocator),
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    &table,
                );
                let _ = memory.write_u32_be(PPC_WIDTH_TAB_HANDLE_ADDR, handle);
            }
            let _ = memory.write_u32_be(cpu.gpr[3] + 16, handle);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::DrawChar => {
            let ch = (cpu.gpr[3] & 0xff) as u8;
            let advance = ppc_draw_port_text(
                memory,
                gworlds,
                toolbox_startup,
                current_gworld,
                PpcPortText {
                    pen: (*quickdraw_pen_h, *quickdraw_pen_v),
                    size: *quickdraw_text_size,
                    mode: *quickdraw_text_mode,
                    color: *quickdraw_fore_color,
                    index: quickdraw_fore_indices.get(&current_gworld).copied(),
                    scale: (PPC_TEXT_UNIT_SCALE, PPC_TEXT_UNIT_SCALE),
                },
                &[ch],
            );
            *quickdraw_pen_h = (*quickdraw_pen_h).saturating_add(advance);
            ppc_sync_gworld_pen(memory, current_gworld, *quickdraw_pen_h, *quickdraw_pen_v);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::DrawText => {
            let (text, byte_count) = ppc_text_buffer_range(cpu);
            let mut bytes = Vec::with_capacity(byte_count as usize);
            for offset in 0..byte_count {
                let Some(byte) = text
                    .checked_add(offset)
                    .and_then(|addr| memory.read_u8(addr))
                else {
                    break;
                };
                bytes.push(byte);
            }
            let advance = ppc_draw_port_text(
                memory,
                gworlds,
                toolbox_startup,
                current_gworld,
                PpcPortText {
                    pen: (*quickdraw_pen_h, *quickdraw_pen_v),
                    size: *quickdraw_text_size,
                    mode: *quickdraw_text_mode,
                    color: *quickdraw_fore_color,
                    index: quickdraw_fore_indices.get(&current_gworld).copied(),
                    scale: (PPC_TEXT_UNIT_SCALE, PPC_TEXT_UNIT_SCALE),
                },
                &bytes,
            );
            *quickdraw_pen_h = (*quickdraw_pen_h).saturating_add(advance);
            ppc_sync_gworld_pen(memory, current_gworld, *quickdraw_pen_h, *quickdraw_pen_v);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::StdText => {
            // Inside Macintosh: Imaging With QuickDraw (StdText): the text
            // bottleneck draws byteCount bytes at the pen, scaled by
            // numer/denom. Text is drawn at the vertically scaled size, and
            // what the horizontal ratio adds to or takes from that
            // stretches its columns and the pen advance.
            let count = ppc_text_byte_count(cpu.gpr[3]);
            let bytes = ppc_memory_read_bytes(memory, cpu.gpr[4], count).unwrap_or_default();
            let advance = ppc_draw_port_text(
                memory,
                gworlds,
                toolbox_startup,
                current_gworld,
                PpcPortText {
                    pen: (*quickdraw_pen_h, *quickdraw_pen_v),
                    size: *quickdraw_text_size,
                    mode: *quickdraw_text_mode,
                    color: *quickdraw_fore_color,
                    index: quickdraw_fore_indices.get(&current_gworld).copied(),
                    scale: (cpu.gpr[5], cpu.gpr[6]),
                },
                &bytes,
            );
            *quickdraw_pen_h = (*quickdraw_pen_h).saturating_add(advance);
            ppc_sync_gworld_pen(memory, current_gworld, *quickdraw_pen_h, *quickdraw_pen_v);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::StdTxMeas => {
            // Inside Macintosh: Imaging With QuickDraw (StdTxMeas): returns
            // the unscaled width of byteCount bytes and fills FontInfo.
            // numer and denom return the scaling the caller still has to
            // apply to both. None of it is applied here, so they are left
            // as passed: the width times numer.h/denom.h is the pen advance
            // of StdText with the same Points.
            let (count, text, info) = (ppc_text_byte_count(cpu.gpr[3]), cpu.gpr[4], cpu.gpr[7]);
            let mut call = cpu.clone();
            call.gpr[3] = text;
            call.gpr[4] = 0;
            call.gpr[5] = count;
            let text_font = ppc_current_text_font(memory, current_gworld);
            let text_face = ppc_current_text_style(memory, current_gworld);
            let width = ppc_text_width(
                &mut call,
                memory,
                text_font,
                *quickdraw_text_size,
                text_face,
                current_gworld,
            );
            ppc_get_font_info(memory, info, text_font, *quickdraw_text_size, text_face);
            Some(PpcImportAction::Return(width))
        }
        // Inside Macintosh: Text (IsOutline, OutlineMetrics): the Font
        // Manager gives applications bitmap strikes for each size, so the
        // current font is never reported as an outline font, and the
        // outline-only metrics call returns fontNotOutlineErr.
        PpcImportDispatcherTarget::IsOutline => Some(PpcImportAction::Return(0)),
        PpcImportDispatcherTarget::OutlineMetrics => {
            const FONT_NOT_OUTLINE_ERR: i16 = -32615;
            Some(PpcImportAction::Return(ppc_i16_result(
                FONT_NOT_OUTLINE_ERR,
            )))
        }
        PpcImportDispatcherTarget::DrawString | PpcImportDispatcherTarget::DrawCString => {
            // drawstring is the C glue for DrawString: it converts the caller's
            // string to Pascal form in place for the call and back afterwards.
            let c_string = binding.dispatcher_target == PpcImportDispatcherTarget::DrawCString;
            if c_string {
                ppc_c2pstr(cpu, memory);
            }
            if let Some(bytes) = ppc_read_pascal_string(memory, cpu.gpr[3]) {
                if std::env::var_os("SYSTEMLESS_TRACE_FONT_TRAPS").is_some() {
                    eprintln!(
                        "[FONT] PPC DrawString port=${:08X} font={} size={} text={:?}",
                        current_gworld,
                        ppc_current_text_font(memory, current_gworld),
                        *quickdraw_text_size,
                        decode_mac_roman(&bytes),
                    );
                }
                let advance = ppc_draw_port_text(
                    memory,
                    gworlds,
                    toolbox_startup,
                    current_gworld,
                    PpcPortText {
                        pen: (*quickdraw_pen_h, *quickdraw_pen_v),
                        size: *quickdraw_text_size,
                        mode: *quickdraw_text_mode,
                        color: *quickdraw_fore_color,
                        index: quickdraw_fore_indices.get(&current_gworld).copied(),
                        scale: (PPC_TEXT_UNIT_SCALE, PPC_TEXT_UNIT_SCALE),
                    },
                    &bytes,
                );
                *quickdraw_pen_h = (*quickdraw_pen_h).saturating_add(advance);
                ppc_sync_gworld_pen(memory, current_gworld, *quickdraw_pen_h, *quickdraw_pen_v);
            }
            if c_string {
                ppc_p2cstr(cpu, memory);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TextFont => {
            if std::env::var_os("SYSTEMLESS_TRACE_FONT_TRAPS").is_some() {
                eprintln!(
                    "[FONT] PPC TextFont port=${:08X} font={}",
                    current_gworld, cpu.gpr[3] as u16 as i16,
                );
            }
            if current_gworld != 0 {
                let _ = memory.write_u16_be(
                    current_gworld + PPC_CGRAF_PORT_TX_FONT_OFFSET,
                    cpu.gpr[3] as u16,
                );
            }
            if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                pict::recording_push_word(commands, 0x0003);
                pict::recording_push_word(commands, cpu.gpr[3] as u16);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TextFace => {
            if current_gworld != 0 {
                let _ = memory.write_u8(
                    current_gworld + PPC_CGRAF_PORT_TX_FACE_OFFSET,
                    cpu.gpr[3] as u8,
                );
            }
            if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                pict::recording_push_word(commands, 0x0004);
                commands.extend_from_slice(&[cpu.gpr[3] as u8, 0]);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TextMode => {
            *quickdraw_text_mode = cpu.gpr[3] as u16 as i16;
            ppc_sync_gworld_text(
                memory,
                current_gworld,
                *quickdraw_text_mode,
                *quickdraw_text_size,
            );
            if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                pict::recording_push_word(commands, 0x0005);
                pict::recording_push_word(commands, *quickdraw_text_mode as u16);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::TextSize => {
            if std::env::var_os("SYSTEMLESS_TRACE_FONT_TRAPS").is_some() {
                eprintln!(
                    "[FONT] PPC TextSize port=${:08X} size={}",
                    current_gworld, cpu.gpr[3] as u16 as i16,
                );
            }
            *quickdraw_text_size = cpu.gpr[3] as u16 as i16;
            ppc_sync_gworld_text(
                memory,
                current_gworld,
                *quickdraw_text_mode,
                *quickdraw_text_size,
            );
            if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                pict::recording_push_word(commands, 0x000D);
                pict::recording_push_word(commands, *quickdraw_text_size as u16);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::CharExtra => {
            // Inside Macintosh: Text (1993), p. 3-23: CharExtra stores the
            // Fixed pixel amount as signed 4.12 per txSize in a CGrafPort.
            // A monochrome GrafPort has no chExtra field.
            if current_gworld != 0
                && memory
                    .read_u16_be(current_gworld + 6)
                    .is_some_and(|version| version & 0xc000 == 0xc000)
            {
                let text_size = if *quickdraw_text_size == PPC_QD_TEXT_SIZE_SYSTEM {
                    12
                } else {
                    i32::from((*quickdraw_text_size).max(1))
                };
                let packed = ((cpu.gpr[3] as i32) / (text_size * 16))
                    .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                    as i16;
                let _ = memory.write_u16_be(
                    current_gworld + PPC_CGRAF_PORT_CH_EXTRA_OFFSET,
                    packed as u16,
                );
                if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                    pict::recording_push_char_extra(commands, packed);
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::SpaceExtra => {
            // Inside Macintosh Volume I (1985), p. I-171: SpaceExtra stores
            // the Fixed amount added to each space in the port's spExtra.
            if current_gworld != 0 {
                let _ = memory
                    .write_u32_be(current_gworld + PPC_CGRAF_PORT_SP_EXTRA_OFFSET, cpu.gpr[3]);
                if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                    pict::recording_push_space_extra(commands, cpu.gpr[3] as i32);
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetFNum | PpcImportDispatcherTarget::GetFNumCString => {
            // Inside Macintosh: Text (1993), 4-52: GetFNum maps a Str255 font
            // family name to its ID and returns zero when no family matches.
            let c_string = binding.dispatcher_target == PpcImportDispatcherTarget::GetFNumCString;
            if c_string {
                ppc_c2pstr(cpu, memory);
            }
            let font_id = ppc_read_pstring_bytes(memory, cpu.gpr[3])
                .map(|name| decode_mac_roman(&name))
                .and_then(|name| {
                    font_id_for_name(&name)
                        .or_else(|| ppc_vfs_font_id_for_name(vfs_resources, &name))
                })
                .unwrap_or(0);
            if cpu.gpr[4] != 0 {
                let _ = memory.write_u16_be(cpu.gpr[4], font_id as u16);
            }
            if c_string {
                ppc_p2cstr(cpu, memory);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        _ => None,
    }
}

/// The byteCount of a text call, a signed 16-bit integer. A negative count is
/// no text.
fn ppc_text_byte_count(register: u32) -> u32 {
    u32::from((register as u16 as i16).max(0) as u16)
}

/// The address and length of the text DrawText and TextWidth take as textBuf,
/// firstByte and byteCount.
fn ppc_text_buffer_range(cpu: &PpcCpu) -> (u32, u32) {
    let first_byte = i32::from(cpu.gpr[4] as u16 as i16);
    (
        cpu.gpr[3].wrapping_add_signed(first_byte),
        ppc_text_byte_count(cpu.gpr[5]),
    )
}

fn ppc_text_width(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    text_font: i16,
    text_size: i16,
    text_face: u8,
    current_gworld: u32,
) -> u32 {
    let (text, byte_count) = ppc_text_buffer_range(cpu);
    let mut bytes = Vec::with_capacity(byte_count as usize);
    for offset in 0..byte_count {
        let Some(addr) = text.checked_add(offset) else {
            break;
        };
        bytes.push(memory.read_u8(addr).unwrap_or(0));
    }
    (i32::from(ppc_text_width_bytes(
        text_font, text_size, text_face, &bytes,
    )) + PpcTextExtra::of_port(memory, current_gworld).width(text_size, &bytes))
    .max(0) as u32
}

fn ppc_get_font_info(
    memory: &mut PpcSectionMem,
    info_ptr: u32,
    text_font: i16,
    text_size: i16,
    text_face: u8,
) {
    if info_ptr == 0 || !ppc_memory_can_write_bytes(memory, info_ptr, 8) {
        return;
    }
    // Inside Macintosh Volume I (1985), p. I-173: FontInfo contains the
    // current port font's ascent, descent, maximum advance, and leading.
    let metrics = ppc_reported_font_info(text_font, text_size, text_face);
    let _ = memory.write_u16_be(info_ptr, metrics.ascent as u16);
    let _ = memory.write_u16_be(info_ptr + 2, metrics.descent as u16);
    let _ = memory.write_u16_be(info_ptr + 4, metrics.wid_max as u16);
    let _ = memory.write_u16_be(info_ptr + 6, metrics.leading as u16);
}

/// The line metrics `GetFontInfo`, `FontMetrics` and `StdTxMeas` report: a
/// built-in family's classic metrics, or the drawn face's own, scaled to the
/// requested size.
fn ppc_reported_font_info(
    text_font: i16,
    text_size: i16,
    text_face: u8,
) -> crate::quickdraw::fonts::FontMetrics {
    if let Some(metrics) =
        crate::quickdraw::fonts::classic_font_info(text_font, text_size, text_face)
    {
        return metrics;
    }
    let (face, numerator, denominator) = get_font_face_scale_ratio(text_font, text_size);
    let scale = |value: i16| ppc_scale_font_value(i32::from(value), numerator, denominator);
    crate::quickdraw::fonts::FontMetrics {
        ascent: scale(face.metrics.ascent),
        descent: scale(face.metrics.descent),
        wid_max: scale(face.metrics.wid_max),
        leading: scale(face.metrics.leading),
    }
}

/// How the current port draws a run of text. `pen` is (h, v), and `scale` is
/// numer and denom as StdText takes them.
struct PpcPortText {
    pen: (i16, i16),
    size: i16,
    mode: i16,
    color: PpcRgbColor,
    index: Option<u8>,
    scale: (u32, u32),
}

/// Draws `bytes` at the pen and returns the pen advance. Text is recorded
/// instead of drawn while the port has a picture open, and a hidden pen draws
/// nothing; the pen moves in both cases (Inside Macintosh Volume I, 1985,
/// pp. I-168 and I-189).
fn ppc_draw_port_text(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    toolbox_startup: &mut PpcToolboxStartupState,
    port: u32,
    text: PpcPortText,
    bytes: &[u8],
) -> i16 {
    if bytes.is_empty() {
        return 0;
    }
    let font = ppc_current_text_font(memory, port);
    let style = ppc_current_text_style(memory, port);
    let (size, stretch) = ppc_std_text_scale(text.size, text.scale.0, text.scale.1);
    let mut measure = PpcTextMeasure::new(memory, port, font, size, style, stretch);
    if let Some(commands) = ppc_open_picture_commands(toolbox_startup, port) {
        let scaled = size != text.size || !stretch.is_none();
        if scaled {
            pict::recording_push_text_ratio(commands, text.scale.0, text.scale.1);
        }
        // LongText holds at most 255 bytes. Each run starts where the text
        // before it ends, so rounding does not add up from run to run.
        let (pen_h, v) = text.pen;
        for run in bytes.chunks(usize::from(u8::MAX)) {
            // A run past the last QuickDraw coordinate cannot be recorded.
            if let Ok(h) = i16::try_from(i64::from(pen_h) + measure.distance()) {
                pict::recording_push_long_text(commands, v, h, run);
            }
            measure.add(run);
        }
        if scaled {
            pict::recording_push_text_ratio(commands, PPC_TEXT_UNIT_SCALE, PPC_TEXT_UNIT_SCALE);
        }
    } else if !ppc_port_pen_hidden(memory, port) {
        return ppc_draw_text_bytes_styled_stretched(
            memory, gworlds, port, text.pen, font, size, text.mode, text.color, text.index, style,
            None, stretch, bytes,
        );
    } else {
        measure.add(bytes);
    }
    measure.advance()
}

/// The size StdText draws and the horizontal stretch left for its columns,
/// from numer and denom as PowerPC passes a Point: v in the high word, h in
/// the low word. A ratio with a term that is not positive leaves its axis
/// unscaled.
fn ppc_std_text_scale(text_size: i16, numer: u32, denom: u32) -> (i16, PpcTextStretch) {
    let ratio = |numer: u32, denom: u32| {
        let (numer, denom) = (numer as u16 as i16, denom as u16 as i16);
        if numer > 0 && denom > 0 {
            (i32::from(numer), i32::from(denom))
        } else {
            (1, 1)
        }
    };
    let (v_numer, v_denom) = ratio(numer >> 16, denom >> 16);
    let (h_numer, h_denom) = ratio(numer, denom);
    if v_numer == v_denom {
        return (text_size, PpcTextStretch::new(h_numer, h_denom));
    }
    let port_size = if text_size == PPC_QD_TEXT_SIZE_SYSTEM {
        12
    } else {
        i32::from(text_size).max(1)
    };
    let size = (port_size * v_numer / v_denom).clamp(1, i32::from(i16::MAX));
    // The strike is already `size / port_size` as wide. Text scaled alike on
    // both axes keeps the strike's own widths.
    let stretch = if h_numer * v_denom == h_denom * v_numer {
        PpcTextStretch::NONE
    } else {
        PpcTextStretch::new(h_numer * port_size, h_denom * size)
    };
    (size as i16, stretch)
}

/// StdText, the textProc that SetStdProcs and SetStdCProcs install.
const PPC_STD_TEXT_TRAP: u16 = 0xA882;
/// numer and denom of text that is not scaled: the Point (1, 1).
const PPC_TEXT_UNIT_SCALE: u32 = 0x0001_0001;

/// DrawChar, DrawString and DrawText draw through the port's textProc
/// (Inside Macintosh: Imaging With QuickDraw (1994), QDProcs; Volume I
/// (1985), p. I-197). When an application has replaced it with a PowerPC
/// routine, call `textProc(byteCount, textAddr, numer, denom)` with unit
/// scale in place of the native renderer and return from it to the
/// import's caller: the routine draws, usually through StdText, which moves
/// the pen. NIL grafProcs, a NIL textProc, the standard StdText entry and
/// 68K routines keep the native renderer.
fn ppc_call_replaced_text_proc(
    binding: &PpcImportBinding,
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    port: u32,
) -> Option<PpcImportAction> {
    if !matches!(
        binding.dispatcher_target,
        PpcImportDispatcherTarget::DrawChar
            | PpcImportDispatcherTarget::DrawText
            | PpcImportDispatcherTarget::DrawString
            | PpcImportDispatcherTarget::DrawCString
    ) || port == 0
    {
        return None;
    }
    let procs = memory
        .read_u32_be(port.checked_add(0x68)?)
        .filter(|procs| *procs != 0)?;
    let text_proc = memory.read_u32_be(procs).filter(|proc| *proc != 0)?;
    if ppc_logical_trap_address(memory, PPC_STD_TEXT_TRAP, true) == Some(text_proc)
        || memory.system_code_isa(text_proc) == Some(GuestIsa::M68k)
    {
        return None;
    }
    let (final_pc, restore_rtoc) = (cpu.lr, cpu.gpr[2]);
    let target = ppc_resolve_callback_target(memory, text_proc, restore_rtoc, None)?;
    memory.read_u32_be(target.entry)?;
    let unit = PPC_TEXT_UNIT_SCALE;
    let arguments = match binding.dispatcher_target {
        PpcImportDispatcherTarget::DrawChar => {
            // The character needs an address. It rides in the fifth
            // parameter word of the caller's parameter area, which a
            // four-parameter routine has no reason to store into.
            let text = ppc_parameter_area_slot_addr(cpu.gpr[1], 4)?;
            vec![1, text, unit, unit, (cpu.gpr[3] & 0xff) << 24]
        }
        PpcImportDispatcherTarget::DrawText => {
            let (text, count) = ppc_text_buffer_range(cpu);
            vec![count, text, unit, unit]
        }
        PpcImportDispatcherTarget::DrawString => {
            let count = memory.read_u8(cpu.gpr[3])?;
            vec![u32::from(count), cpu.gpr[3].checked_add(1)?, unit, unit]
        }
        _ => {
            // drawstring's glue passes at most the 255 bytes of a Str255.
            let mut count = 0u32;
            while count < 255 && memory.read_u8(cpu.gpr[3].checked_add(count)?)? != 0 {
                count += 1;
            }
            vec![count, cpu.gpr[3], unit, unit]
        }
    };
    if arguments[0] == 0 {
        return None;
    }
    install_powerpc_call_arguments(cpu, memory, &arguments)?;
    GuestCallEffect::call_guest(
        GuestCallRequest::new(GuestCallTarget {
            isa: GuestIsa::PowerPc,
            entry: target.entry,
            rtoc: target.rtoc,
        }),
        GuestCallContinuation::to_powerpc(
            PPC_GUEST_CALL_RETURN_PC,
            final_pc,
            restore_rtoc,
            PpcNativeReturnGpr3::Preserve,
        ),
    )
    .into_ppc_import_action()
}

const PPC_WIDTH_TAB_HANDLE_ADDR: u32 = 0x0B2A;

/// A WidthTable: 256 Fixed character widths followed by the font it describes.
/// The tabFont and fHand handles are left NIL.
fn ppc_width_table_bytes(text_font: i16, text_size: i16, style: u8) -> Vec<u8> {
    let mut table = vec![0; 0x430];
    for ch in 0..=255u8 {
        let width = i32::from(ppc_text_width_bytes(text_font, text_size, style, &[ch])) << 16;
        table[usize::from(ch) * 4..][..4].copy_from_slice(&width.to_be_bytes());
    }
    table[1036..1038].copy_from_slice(&text_font.to_be_bytes());
    table[1038..1040].copy_from_slice(&text_size.to_be_bytes());
    table[1040..1042].copy_from_slice(&i16::from(style).to_be_bytes());
    // inNumer and inDenom are 1:1 Points.
    table[1044..1052].copy_from_slice(&[0, 1, 0, 1, 0, 1, 0, 1]);
    table[1052..1054].copy_from_slice(&text_font.to_be_bytes());
    // vOutput, hOutput, vFactor and hFactor are 8.8 Fixed 1.0; the font is not scaled.
    table[1060..1068].copy_from_slice(&[1, 0, 1, 0, 1, 0, 1, 0]);
    table[1068..1070].copy_from_slice(&text_size.to_be_bytes());
    table[1070..1072].copy_from_slice(&0x430u16.to_be_bytes());
    table
}

fn ppc_font_metrics(
    memory: &mut PpcSectionMem,
    metrics_ptr: u32,
    text_font: i16,
    text_size: i16,
    text_face: u8,
) {
    if metrics_ptr == 0 || !ppc_memory_can_write_bytes(memory, metrics_ptr, 20) {
        return;
    }
    // Inside Macintosh: Text (1993), pp. 4-54--4-55: FMetricRec stores
    // ascent, descent, leading, and maximum width as Fixed values, followed
    // by a handle to the global width table, which the caller fills in.
    let metrics = ppc_reported_font_info(text_font, text_size, text_face);
    let to_fixed = |value: i16| -> u32 { (i32::from(value) as u32) << 16 };
    let _ = memory.write_u32_be(metrics_ptr, to_fixed(metrics.ascent));
    let _ = memory.write_u32_be(metrics_ptr + 4, to_fixed(metrics.descent));
    let _ = memory.write_u32_be(metrics_ptr + 8, to_fixed(metrics.leading));
    let _ = memory.write_u32_be(metrics_ptr + 12, to_fixed(metrics.wid_max));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_table_reports_actual_size_and_unit_scaling() {
        let table = ppc_width_table_bytes(20, 12, 0);
        assert_eq!(table.len(), 1072);
        assert_eq!(&table[1060..1068], &[1, 0, 1, 0, 1, 0, 1, 0]);
        assert_eq!(&table[1068..1070], &12i16.to_be_bytes());
        assert_eq!(&table[1070..1072], &1072u16.to_be_bytes());
    }

    #[test]
    fn times_reports_mac_os_9_line_metrics_at_twelve_plain_and_twenty_bold() {
        // GetFontInfo on Mac OS 9.0: Times 12 plain 9 / 3 / 12 / 0 and Times 20
        // bold 15 / 5 / 20 / 0 (ascent / descent / widMax / leading).
        let mut memory = PpcSectionMem::new();
        memory.add_region(0x1000, vec![0xaa; 32]);
        let word = |memory: &mut PpcSectionMem, at| memory.read_u16_be(at).unwrap();
        for (size, face, expected) in [(12, 0, [9, 3, 12, 0]), (20, 1, [15, 5, 20, 0])] {
            ppc_get_font_info(&mut memory, 0x1000, 20, size, face);
            let info: Vec<u16> = (0..4).map(|i| word(&mut memory, 0x1000 + 2 * i)).collect();
            assert_eq!(info, expected, "GetFontInfo Times {size}");
            ppc_font_metrics(&mut memory, 0x1000, 20, size, face);
            let fixed: Vec<u32> = (0..4)
                .map(|i| memory.read_u32_be(0x1000 + 4 * i).unwrap() >> 16)
                .collect();
            // FMetricRec order: ascent, descent, leading, widMax.
            let [ascent, descent, wid_max, leading] = expected.map(u32::from);
            assert_eq!(
                fixed,
                [ascent, descent, leading, wid_max],
                "FontMetrics Times {size}"
            );
        }
    }
}
